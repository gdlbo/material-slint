#![cfg(target_os = "android")]

use std::{
    cell::RefCell,
    rc::Rc,
    sync::{Mutex, Once},
    time::Duration,
};

use i_slint_backend_android_activity::{AndroidApp, AndroidPlatform};
use material_slint::android::{self, BackGestureCallbacks};
use material_slint::DynamicPalette;
use material_slint_gallery::{
    apply_scheme_config, GalleryWindow, M3Density, M3Haptics, M3Theme, M3Type,
};
use slint::{ComponentHandle, ModelRc, Timer, TimerMode, VecModel, Weak};

static BACK_WINDOW: Mutex<Option<Weak<GalleryWindow>>> = Mutex::new(None);
static REGISTER_BACK_HANDLERS: Once = Once::new();

fn apply_system_palette(ui: &GalleryWindow, palette: &DynamicPalette) {
    let theme = ui.global::<M3Theme>();
    theme.set_dynamic_low_chroma(palette.is_low_chroma());
    theme.set_system_accents(ModelRc::new(VecModel::from(palette.to_slint_colors())));
    theme.set_use_system_colors(true);
}

fn default_palette(ui: &GalleryWindow) -> bool {
    ui.get_palette_index() == 0
        && ui.get_variant_index() == 0
        && ui.get_contrast_index() == 0
        && ui.get_spec_index() == 1
        && ui.get_chroma_percent() == 100
        && ui.get_hue_shift_deg() == 0
}

fn dispatch_back(action: impl FnOnce(GalleryWindow) + Send + 'static) {
    let window = BACK_WINDOW.lock().unwrap().clone();
    if let Some(window) = window {
        let _ = window.upgrade_in_event_loop(action);
    }
}

fn register_back_handlers(weak: &Weak<GalleryWindow>) {
    // The JNI callbacks live for the whole process, while the window belongs to an activity.
    *BACK_WINDOW.lock().unwrap() = Some(weak.clone());
    REGISTER_BACK_HANDLERS.call_once(|| {
        let _ = android::register_back_callbacks(BackGestureCallbacks {
            on_start: Box::new(|edge| {
                dispatch_back(move |ui| ui.invoke_start_back_gesture(edge));
            }),
            on_progress: Box::new(|value, edge| {
                dispatch_back(move |ui| ui.invoke_update_back_gesture(value, edge));
            }),
            on_cancel: Box::new(|| dispatch_back(|ui| ui.invoke_cancel_back_gesture())),
            on_commit: Box::new(|| dispatch_back(|ui| ui.invoke_commit_back())),
        });
    });
}

#[no_mangle]
fn android_main(app: AndroidApp) {
    slint::platform::set_platform(Box::new(AndroidPlatform::new(app)))
        .expect("initialize Android Slint platform");

    let ui = GalleryWindow::new().expect("create Material Slint gallery");
    ui.set_nav_mode(0);
    ui.global::<M3Density>().set_touch_mode(true);
    ui.global::<M3Haptics>().on_perform(android::perform_haptic);
    ui.global::<M3Theme>()
        .set_system_dark(android::system_dark());
    ui.global::<M3Type>().set_font_scale(android::font_scale());

    let weak = ui.as_weak();
    register_back_handlers(&weak);
    let system_palette = Rc::new(RefCell::new(None));
    let palette_for_controls = system_palette.clone();
    let palette_ui = weak.clone();
    ui.on_apply_palette(move |seed, variant, contrast, spec, chroma, hue| {
        let Some(ui) = palette_ui.upgrade() else {
            return;
        };
        apply_scheme_config(&ui, seed, variant, contrast, spec, chroma, hue);
        if default_palette(&ui) {
            if let Some(palette) = palette_for_controls.borrow().as_ref() {
                apply_system_palette(&ui, palette);
            }
        }
    });

    let timer = Timer::default();
    timer.start(TimerMode::Repeated, Duration::from_millis(33), move || {
        let Some(ui) = weak.upgrade() else { return };
        android::push_back_enabled(ui.get_can_go_back());

        let theme = ui.global::<M3Theme>();
        let dark = android::system_dark();
        if theme.get_system_dark() != dark {
            theme.set_system_dark(dark);
        }
        let typography = ui.global::<M3Type>();
        let scale = android::font_scale();
        if (typography.get_font_scale() - scale).abs() > 0.001 {
            typography.set_font_scale(scale);
        }
        if let Some(palette) = android::take_dirty_palette() {
            if default_palette(&ui) {
                apply_system_palette(&ui, &palette);
            }
            system_palette.replace(Some(palette));
        }
    });

    let result = ui.run();
    *BACK_WINDOW.lock().unwrap() = None;
    result.expect("run Material Slint gallery");
}
