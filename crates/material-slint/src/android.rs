//! Reusable Android JNI bridge state and entry points matching
//! `dev.materialslint.android.MaterialSlintBridge`.
//!
//! Apps that enable the `android` feature call [`register_back_callbacks`]
//! once after creating their Slint window, then poll [`take_dirty_palette`],
//! [`system_dark`], and [`font_scale`] on their UI timer and forward
//! `M3Haptics::perform` to [`perform_haptic`] and `can-go-back` to
//! [`push_back_enabled`].

use std::sync::atomic::{AtomicBool, AtomicI32, AtomicU32, Ordering};
use std::sync::{Mutex, OnceLock};

use jni::objects::{Global, JClass, JIntArray};
use jni::{jni_sig, jni_str, Env, EnvUnowned};

use crate::DynamicPalette;

/// Callbacks invoked on the Android main thread when predictive back events
/// arrive from `MaterialSlintBridge`. Implementations should forward them to
/// the Slint event loop via `Weak::upgrade_in_event_loop`.
pub struct BackGestureCallbacks {
    pub on_start: Box<dyn Fn(i32) + Send + Sync>,
    pub on_progress: Box<dyn Fn(f32, i32) + Send + Sync>,
    pub on_cancel: Box<dyn Fn() + Send + Sync>,
    pub on_commit: Box<dyn Fn() + Send + Sync>,
}

static BRIDGE_CLASS: OnceLock<Global<JClass<'static>>> = OnceLock::new();
static BACK_CALLBACKS: OnceLock<BackGestureCallbacks> = OnceLock::new();

static SYSTEM_DARK: AtomicBool = AtomicBool::new(true);
static FONT_SCALE: AtomicU32 = AtomicU32::new(1.0f32.to_bits());
static SYSTEM_ACCENTS: Mutex<Option<DynamicPalette>> = Mutex::new(None);
static ACCENTS_DIRTY: AtomicBool = AtomicBool::new(false);

static BACK_ENABLED_PUSHED: AtomicI32 = AtomicI32::new(-1);
static BACK_PUSH_TICKS: AtomicU32 = AtomicU32::new(0);
static BACK_PUSH_ERROR_LOGGED: AtomicBool = AtomicBool::new(false);

/// Registers the callbacks that forward predictive back events into the Slint
/// UI (`M3BackHost`). Only the first registration takes effect.
pub fn register_back_callbacks(callbacks: BackGestureCallbacks) -> Result<(), BackGestureCallbacks> {
    BACK_CALLBACKS.set(callbacks)
}

/// Returns the latest system dark mode value pushed from Android.
pub fn system_dark() -> bool {
    SYSTEM_DARK.load(Ordering::Relaxed)
}

/// Returns the latest clamped `Configuration.fontScale` pushed from Android.
pub fn font_scale() -> f32 {
    f32::from_bits(FONT_SCALE.load(Ordering::Relaxed))
}

/// Returns the newest Material You palette if updated since the last call.
pub fn take_dirty_palette() -> Option<DynamicPalette> {
    if !ACCENTS_DIRTY.swap(false, Ordering::Relaxed) {
        return None;
    }
    SYSTEM_ACCENTS.lock().ok().and_then(|guard| guard.clone())
}

fn with_bridge_class<T>(
    call: impl FnOnce(&mut Env, &JClass) -> jni::errors::Result<T>,
) -> Result<T, String> {
    let class = BRIDGE_CLASS
        .get()
        .ok_or("MaterialSlintBridge JNI class is not initialized")?;
    let ctx = ndk_context::android_context();
    let vm = unsafe { jni::JavaVM::from_raw(ctx.vm().cast()) };
    vm.attach_current_thread(|env| call(env, class))
        .map_err(|error| format!("Android JNI: {error}"))
}

/// Plays semantic haptic feedback on the Android activity view.
/// Kinds match [`crate::HapticKind`] (0..=6).
pub fn perform_haptic(kind: i32) {
    if let Err(error) = with_bridge_class(|env, class| {
        env.call_static_method(class, jni_str!("haptic"), jni_sig!("(I)V"), &[kind.into()])?;
        Ok(())
    }) {
        eprintln!("material-slint haptic failed: {error}");
    }
}

/// Tells Kotlin whether Back currently has an in-app destination.
///
/// Re-pushes roughly once per second (every 30 calls on a 33 ms UI timer) so
/// activity recreation cannot leave the callback unregistered.
pub fn push_back_enabled(can_go_back: bool) {
    let enabled = i32::from(can_go_back);
    let force = BACK_PUSH_TICKS.fetch_add(1, Ordering::Relaxed) % 30 == 29;
    if !force && BACK_ENABLED_PUSHED.swap(enabled, Ordering::Relaxed) == enabled {
        return;
    }
    BACK_ENABLED_PUSHED.store(enabled, Ordering::Relaxed);
    match with_bridge_class(|env, class| {
        env.call_static_method(
            class,
            jni_str!("setBackEnabled"),
            jni_sig!("(I)V"),
            &[enabled.into()],
        )?;
        Ok(())
    }) {
        Ok(()) => BACK_PUSH_ERROR_LOGGED.store(false, Ordering::Relaxed),
        Err(error) => {
            if !BACK_PUSH_ERROR_LOGGED.swap(true, Ordering::Relaxed) {
                eprintln!("material-slint back toggle failed: {error}");
            }
        }
    }
}

#[no_mangle]
pub extern "system" fn Java_dev_materialslint_android_MaterialSlintBridge_initNativeBridge(
    mut env: EnvUnowned,
    bridge_class: JClass,
) {
    env.with_env(|env| -> jni::errors::Result<()> {
        if BRIDGE_CLASS.get().is_some() {
            return Ok(());
        }
        match env.new_global_ref(&bridge_class) {
            Ok(global) => {
                let _ = BRIDGE_CLASS.set(global);
            }
            Err(error) => {
                env.exception_clear();
                eprintln!("material-slint bridge init failed: {error}");
            }
        }
        Ok(())
    })
    .resolve::<jni::errors::LogErrorAndDefault>();
}

#[no_mangle]
pub extern "system" fn Java_dev_materialslint_android_MaterialSlintBridge_setSystemDark(
    _env: EnvUnowned,
    _class: JClass,
    dark: jni::sys::jboolean,
) {
    SYSTEM_DARK.store(dark, Ordering::Relaxed);
}

#[no_mangle]
pub extern "system" fn Java_dev_materialslint_android_MaterialSlintBridge_setFontScale(
    _env: EnvUnowned,
    _class: JClass,
    scale: jni::sys::jfloat,
) {
    FONT_SCALE.store(scale.clamp(0.85, 1.75).to_bits(), Ordering::Relaxed);
}

#[no_mangle]
pub extern "system" fn Java_dev_materialslint_android_MaterialSlintBridge_setSystemAccents(
    mut env: EnvUnowned,
    _class: JClass,
    colors: JIntArray,
) {
    env.with_env(|env| -> jni::errors::Result<()> {
        if colors.len(env)? != DynamicPalette::PALETTE_LEN {
            return Ok(());
        }
        let mut buf = [0i32; DynamicPalette::PALETTE_LEN];
        colors.get_region(env, 0, &mut buf)?;
        let raw: [u32; DynamicPalette::PALETTE_LEN] = buf.map(|v| v as u32);
        *SYSTEM_ACCENTS.lock().unwrap() = Some(DynamicPalette::from_argb_array(raw));
        ACCENTS_DIRTY.store(true, Ordering::Relaxed);
        Ok(())
    })
    .resolve::<jni::errors::LogErrorAndDefault>();
}

#[no_mangle]
pub extern "system" fn Java_dev_materialslint_android_MaterialSlintBridge_backGestureStart(
    _env: EnvUnowned,
    _class: JClass,
    edge: jni::sys::jint,
) {
    if let Some(cb) = BACK_CALLBACKS.get() {
        (cb.on_start)(edge);
    }
}

#[no_mangle]
pub extern "system" fn Java_dev_materialslint_android_MaterialSlintBridge_backGestureProgress(
    _env: EnvUnowned,
    _class: JClass,
    progress: jni::sys::jfloat,
    edge: jni::sys::jint,
) {
    if let Some(cb) = BACK_CALLBACKS.get() {
        (cb.on_progress)(progress.clamp(0.0, 1.0), edge);
    }
}

#[no_mangle]
pub extern "system" fn Java_dev_materialslint_android_MaterialSlintBridge_backGestureCancel(
    _env: EnvUnowned,
    _class: JClass,
) {
    if let Some(cb) = BACK_CALLBACKS.get() {
        (cb.on_cancel)();
    }
}

#[no_mangle]
pub extern "system" fn Java_dev_materialslint_android_MaterialSlintBridge_backPressed(
    _env: EnvUnowned,
    _class: JClass,
) {
    if let Some(cb) = BACK_CALLBACKS.get() {
        (cb.on_commit)();
    }
}
