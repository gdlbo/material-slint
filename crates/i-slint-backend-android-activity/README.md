# Patched `i-slint-backend-android-activity`

This crate is a patched fork of Slint's internal
`i-slint-backend-android-activity` crate intended to be wired into
Android consumer apps via `[patch.crates-io]`.

It retains Slint's original license (`GPL-3.0-only OR
LicenseRef-Slint-Royalty-free-2.0 OR LicenseRef-Slint-Software-3.0`); see
[`LICENSES/`](LICENSES/).

## Patches over upstream

1. **Kotlin helper compiled from app/library sources**:
   `javahelper.rs` resolves `dev.slint.android.SlintAndroidJavaHelper` directly
   from the Android module classpath
   (`android/src/main/kotlin/dev/slint/android/SlintAndroidJavaHelper.kt`)
   instead of loading compiled DEX bytecode embedded by `build.rs`.
2. **Predictive back ownership**:
   `SlintAndroidJavaHelper.kt` no longer registers an unconditional
   `OnBackInvokedCallback` at `PRIORITY_DEFAULT`. This allows
   `MaterialSlintBackHandler` to register and unregister its Android 14+
   `OnBackAnimationCallback` cleanly, enabling predictive back animations on
   in-app layers and normal system exit at the root screen.
3. **IME inset animations on `inputView`**:
   `WindowInsetsAnimation.Callback` is attached to `inputView` rather than the
   decor root to avoid IME surface glitches on some Android ROMs.
4. **AppCompat selection handles**:
   `InputHandle` extends `androidx.appcompat.widget.AppCompatImageView`.
5. **Gamepad motion forwarding**:
   Pointer/input handling leaves gamepad/joystick axes for Java
   `dispatchGenericMotionEvent` when needed.

## Usage

In your Android Rust crate's `Cargo.toml`:

```toml
[dependencies]
slint = { version = "<slint-version>", default-features = false, features = ["std", "accessibility", "compat-1-2", "compat-1-18"] } # match Cargo.toml in this directory
i-slint-backend-android-activity = { version = "<slint-version>", features = ["aa-06", "game-activity"] }

[patch.crates-io]
i-slint-backend-android-activity = { path = "../material-slint/crates/i-slint-backend-android-activity" }
```

Always compile `android/src/main/kotlin/dev/slint/android/SlintAndroidJavaHelper.kt`
into your Android APK (either by depending on the `android/` Gradle library
module or by copying the file into your app's Kotlin sources) and keep
`dev.slint.android.**` in ProGuard/R8 rules.
