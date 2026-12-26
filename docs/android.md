# Android Integration

This guide covers wiring **material-slint** into an Android Slint application with:

- Edge-to-edge rendering and display cutout handling (API 26–35+)
- 120 Hz preferred refresh-rate voting
- Android 12+ Material You 40-color dynamic palettes
- Live system dark mode and clamped `fontScale` updates
- Semantic haptic feedback (API 30 / 34 guards + tick throttling)
- Android 14+ predictive back animations via the patched `i-slint-backend-android-activity` backend and `SlintAndroidJavaHelper.kt`

## 1. Rust `Cargo.toml`

Add `material-slint` with the `android` feature and patch `i-slint-backend-android-activity` to use the version included in this repository:

```toml
[lib]
crate-type = ["cdylib"]

[dependencies]
material-slint = { git = "https://github.com/gdlbo/material-slint", features = ["android"] }
slint = { version = "<slint-version>", default-features = false, features = ["std", "accessibility", "compat-1-2", "compat-1-18"] } # match README.md#compatibility
i-slint-backend-android-activity = { version = "<slint-version>", features = ["aa-06", "game-activity"] }

[patch.crates-io]
i-slint-backend-android-activity = { path = "<path-to>/material-slint/crates/i-slint-backend-android-activity" }

[build-dependencies]
material-slint-build = { git = "https://github.com/gdlbo/material-slint" }
slint-build = "<slint-version>" # match README.md#compatibility
```

### What the patched backend changes over upstream

1. Loads `dev.slint.android.SlintAndroidJavaHelper` from your app/module Kotlin sources instead of embedded DEX bytecode.
2. Removes Slint's unconditional `OnBackInvokedCallback` at `PRIORITY_DEFAULT` so `MaterialSlintBackHandler` owns predictive back dispatch and root exit behavior.
3. Attaches `WindowInsetsAnimation.Callback` to `inputView` rather than the decor root to avoid IME surface glitches.
4. Uses `androidx.appcompat.widget.AppCompatImageView` for text selection handles.
5. Leaves gamepad/joystick axes for Java `dispatchGenericMotionEvent` handling when needed.

## 2. Add the Android Kotlin module

Choose either option:

- **Option A — Gradle library module:** Include `android/` in your `settings.gradle.kts` and add `implementation(project(":material-slint-android"))` to your app's `dependencies`.
- **Option B — Copy sources:** Copy both directories into your app module:
  - `android/src/main/kotlin/dev/slint/android/SlintAndroidJavaHelper.kt`
  - `android/src/main/kotlin/dev/materialslint/android/*.kt`

Keep the ProGuard/R8 rules from `android/consumer-rules.pro`:

```pro
-keep class dev.slint.android.** { *; }
-keep class dev.materialslint.android.MaterialSlintBridge { *; }
```

## 3. Configure `AndroidManifest.xml`

Enable predictive back on both `<application>` and `<activity>`, and list `configChanges` so theme, font scale, and orientation updates apply live without recreating `android_main`:

```xml
<application
    android:enableOnBackInvokedCallback="true"
    ...>

    <activity
        android:name=".MainActivity"
        android:exported="true"
        android:enableOnBackInvokedCallback="true"
        android:configChanges="orientation|keyboardHidden|screenSize|screenLayout|smallestScreenSize|uiMode|locale|layoutDirection|fontScale|density|colorMode">
        <meta-data
            android:name="android.app.lib_name"
            android:value="my_android_app" />
    </activity>
</application>
```

## 4. Wire `MainActivity.kt`

The initialization order matters: attach `MaterialSlintBackHandler`, `MaterialSlintHaptics`, and `MaterialSlintBridge` **before** `super.onCreate(savedInstanceState)` starts the native thread.

```kotlin
package com.example.myapp

import android.content.res.Configuration
import android.os.Bundle
import com.google.androidgamesdk.GameActivity
import dev.materialslint.android.MaterialSlintAppearance
import dev.materialslint.android.MaterialSlintBackHandler
import dev.materialslint.android.MaterialSlintBridge
import dev.materialslint.android.MaterialSlintHaptics

class MainActivity : GameActivity() {
    private lateinit var backHandler: MaterialSlintBackHandler
    private lateinit var haptics: MaterialSlintHaptics
    private lateinit var appearance: MaterialSlintAppearance

    companion object {
        init {
            System.loadLibrary("my_android_app")
        }
    }

    override fun onCreate(savedInstanceState: Bundle?) {
        backHandler = MaterialSlintBackHandler(this)
        haptics = MaterialSlintHaptics(this)
        MaterialSlintBridge.attach(backHandler, haptics)

        super.onCreate(savedInstanceState)

        appearance = MaterialSlintAppearance(
            activity = this,
            darkSurfaceColor = 0xFF111318.toInt(),
            lightSurfaceColor = 0xFFF5F6FA.toInt(),
        )
        appearance.attach(initialTheme = 0)
    }

    override fun onResume() {
        super.onResume()
        if (::appearance.isInitialized) appearance.refresh()
        backHandler.refresh()
    }

    override fun onConfigurationChanged(newConfig: Configuration) {
        super.onConfigurationChanged(newConfig)
        if (::appearance.isInitialized) appearance.refresh()
    }

    override fun onDestroy() {
        backHandler.detach()
        MaterialSlintBridge.detach(backHandler, haptics)
        super.onDestroy()
    }
}
```

## 5. Wire `android_main` in Rust

```rust
use std::time::Duration;

use material_slint::android::{
    self, BackGestureCallbacks, font_scale, perform_haptic, push_back_enabled,
    register_back_callbacks, system_dark, take_dirty_palette,
};
use slint::{ModelRc, VecModel};

slint::include_modules!();

#[no_mangle]
fn android_main(app: i_slint_backend_android_activity::AndroidApp) {
    slint::platform::set_platform(Box::new(
        i_slint_backend_android_activity::AndroidPlatform::new(app),
    ))
    .expect("slint android init");

    let ui = AppWindow::new().expect("ui");
    ui.global::<M3Density>().set_touch_mode(true);
    ui.global::<M3Haptics>().on_perform(perform_haptic);
    ui.global::<M3Theme>().set_system_dark(system_dark());
    ui.global::<M3Type>().set_font_scale(font_scale());

    let weak = ui.as_weak();
    let _ = register_back_callbacks(BackGestureCallbacks {
        on_start: {
            let w = weak.clone();
            Box::new(move |edge| {
                let _ = w.upgrade_in_event_loop(move |ui| ui.invoke_start_back_gesture(edge));
            })
        },
        on_progress: {
            let w = weak.clone();
            Box::new(move |progress, edge| {
                let _ = w.upgrade_in_event_loop(move |ui| {
                    ui.invoke_update_back_gesture(progress, edge)
                });
            })
        },
        on_cancel: {
            let w = weak.clone();
            Box::new(move || {
                let _ = w.upgrade_in_event_loop(|ui| ui.invoke_cancel_back_gesture());
            })
        },
        on_commit: {
            let w = weak.clone();
            Box::new(move || {
                let _ = w.upgrade_in_event_loop(|ui| ui.invoke_commit_back());
            })
        },
    });

    let timer = slint::Timer::default();
    let timer_ui = ui.as_weak();
    timer.start(
        slint::TimerMode::Repeated,
        Duration::from_millis(33),
        move || {
            let Some(ui) = timer_ui.upgrade() else { return };
            push_back_enabled(ui.get_can_go_back());

            let dark = system_dark();
            if ui.global::<M3Theme>().get_system_dark() != dark {
                ui.global::<M3Theme>().set_system_dark(dark);
            }

            let scale = font_scale();
            if (ui.global::<M3Type>().get_font_scale() - scale).abs() > 0.001 {
                ui.global::<M3Type>().set_font_scale(scale);
            }

            if let Some(palette) = take_dirty_palette() {
                let theme = ui.global::<M3Theme>();
                theme.set_dynamic_low_chroma(palette.is_low_chroma());
                theme.set_system_accents(ModelRc::new(VecModel::from(palette.to_slint_colors())));
            }
        },
    );

    let _ = ui.run();
}
```

## Reference Tables

### JNI Signatures (`dev.materialslint.android.MaterialSlintBridge`)

| Direction | Signature |
|---|---|
| Kotlin -> Rust | `private external fun initNativeBridge()` |
| Kotlin -> Rust | `external fun setSystemDark(dark: Boolean)` |
| Kotlin -> Rust | `external fun setFontScale(scale: Float)` |
| Kotlin -> Rust | `external fun setSystemAccents(colors: IntArray)` (length 40) |
| Kotlin -> Rust | `external fun backGestureStart(edge: Int)` |
| Kotlin -> Rust | `external fun backGestureProgress(progress: Float, edge: Int)` |
| Kotlin -> Rust | `external fun backGestureCancel()` |
| Kotlin -> Rust | `external fun backPressed()` |
| Rust -> Kotlin | `@JvmStatic fun setBackEnabled(enabled: Int)` |
| Rust -> Kotlin | `@JvmStatic fun haptic(kind: Int)` |

### Semantic Haptics (`M3Haptics.perform(int)` / `HapticKind`)

| Value | Rust enum | Android API 34+ constant | Fallback |
|---|---|---|---|
| `0` | `HapticKind::Tick` | `CLOCK_TICK` (throttled 40 ms) | `CLOCK_TICK` |
| `1` | `HapticKind::Confirm` | `CONFIRM` (API 30+) | `KEYBOARD_TAP` |
| `2` | `HapticKind::Segment` | `SEGMENT_TICK` (throttled 40 ms) | `CLOCK_TICK` |
| `3` | `HapticKind::ToggleOn` | `TOGGLE_ON` | `CLOCK_TICK` |
| `4` | `HapticKind::ToggleOff` | `TOGGLE_OFF` | `CLOCK_TICK` |
| `5` | `HapticKind::Reject` | `REJECT` (API 30+) | `LONG_PRESS` |
| `6` | `HapticKind::GestureThreshold` | `GESTURE_THRESHOLD_ACTIVATE` | `GESTURE_START` (API 30+) / `CLOCK_TICK` |

### Material You 40-Color Palette Layout

| Indices | Contents |
|---|---|
| `0..14` | Light/dark accent pairs: primary, on-primary, primary-container, on-primary-container, secondary-container, on-secondary-container, secondary |
| `14..27` | `neutral1` ramp, HCT tone 100 down to 0 |
| `27..40` | `neutral2` (neutral-variant) ramp, HCT tone 100 down to 0 |
