# AGENTS.md — `material-slint`

Guide for AI coding agents working inside `material-slint` **or** integrating `material-slint` into a Desktop (Windows / Linux) or Android Slint app.

## Repository Map

| Path | What |
|---|---|
| `crates/material-slint/ui/index.slint` | Barrel export for `@material` (import everything from here) |
| `crates/material-slint/ui/theme.slint` | `M3Theme` (dark/light/system, brand overrides, Material You 40-color dynamic palette), `M3Density`, `M3Shape`, `M3Type`, `M3Haptics`, `M3BackGesture`, typography helpers |
| `crates/material-slint/ui/motion.slint` | `M3Motion` Expressive timings, easing curves, `reduced-motion` |
| `crates/material-slint/ui/icons.slint` | `M3Symbol` enum, `M3Icon` (bundled Material Symbols Rounded OR custom `source: image`), `M3IconTile` |
| `crates/material-slint/ui/components/` | Unified M3 Expressive components (`m3_control`, `m3_button`, `m3_icon_button`, `m3_card`, `m3_list_item`, `m3_switch`, `m3_checkbox`, `m3_slider`, `m3_segmented`, `m3_chip`, `m3_select`, `m3_loading`, `m3_scroll_view`, `m3_collapsible`, `m3_tabs`, `m3_navigation`, `m3_sheet`, `m3_radio_sheet`, `m3_dialog`, `m3_snackbar`, `m3_tooltip`, `m3_overflow_menu`, `m3_status`, `m3_back_host`) |
| `crates/material-slint/src/lib.rs` | `ThemeMode`, `HapticKind`, `BackEdge`, `DynamicPalette`, `desktop::default_code_font_family()` |
| `crates/material-slint/src/android.rs` | Optional `android` feature: JNI bridge state & entry points for `dev.materialslint.android.MaterialSlintBridge` |
| `crates/material-slint-build/src/lib.rs` | `configure(CompilerConfiguration)` registering `@material` and `cargo:rerun-if-changed` |
| `crates/i-slint-backend-android-activity/` | Patched Slint `1.19.1` Android backend (excluded from default workspace; consumed via `[patch.crates-io]`) |
| `android/` | Android Gradle library module (`dev.materialslint.android.*` + patched `dev.slint.android.SlintAndroidJavaHelper`) |
| `examples/gallery/` | Desktop showcase app, predictive-back simulator, and headless `i-slint-backend-testing` behavioral tests |

## Material 3 Expressive Design Contract

When building or modifying UI with `material-slint`:

1. **Semantic color pairs only**: Always pair `primary` / `on-primary`, `primary-container` / `on-primary-container`, `secondary-container` / `on-secondary-container`, `error-container` / `on-error-container`, `surface` / `on-surface`, and `inverse-surface` / `inverse-on-surface`. Do not hardcode light/dark hex colors in app views.
2. **Tonal hierarchy over shadows**: Group content with surface containers (`surface-container-lowest/low/default/high/highest`), spacing, and alignment. Reserve drop shadows for `CardVariant.elevated` and active predictive-back previews. Do not add glass, blur, glow, or decorative gradients.
3. **Density modes**: Set `M3Density.touch-mode = true` on Android so interactive targets enforce 48dp touch sizing; keep `false` on desktop for compact controls.
4. **Reduced motion**: Gate every new animation duration on `M3Motion.reduced-motion ? 0ms : ...` and keep visual state readable when motion is disabled.
5. **Grouped Expressive lists**: Use `M3ListItem` with `first` / `last` flags so outer rows use `radius-group-outer` (20px) and inner corners use `radius-group-inner` (4px).
6. **Locale-safe SVG paths**: Whenever building dynamic `Path.commands` strings from floats, append `.replace-all(",", ".")` so comma-decimal locales never break Skia parsing.
7. **Library strings**: Do not put `@tr(...)` inside `material-slint/ui/` components. Expose `in property <string>` labels with English defaults so consuming apps pass their own translated strings.
8. **Brand customization**: Override `M3Theme.brand-primary-light`, `brand-primary-dark`, and their matching `on-primary` / container tokens at startup instead of editing `ui/theme.slint`.

## Predictive Back Architecture

1. Wrap your root window content in `M3BackHost { can-go-back: ...; back-committed => { ... }; }`.
2. Forward host back methods to `M3BackHost`:
   - `start-back-gesture(edge: int)` (`0` = left edge / swipe right, `1` = right edge / swipe left)
   - `update-back-gesture(progress: float, edge: int)`
   - `cancel-back-gesture()`
   - `commit-back()`
3. Priority order for `back-preview` on overlays and pages:
   - Only **one** topmost destination sets `back-preview: true` at a time (dialog > sheet > sub-screen > tab page).
   - Set `M3TabPage.back-tab` to the previous tab index only when no overlay or sub-screen is open.
4. Below Android 13, `M3BackHost` captures `Key.Back` automatically when `can-go-back` is `true`.

## Desktop Integration Checklist (Windows / Linux)

1. `Cargo.toml`:
   - Depend on `material-slint = { path = "...", features = ["slint-runtime"] }`
   - Depend on `slint = { version = "1.19.1", features = ["renderer-skia", "unstable-winit-030"] }`
   - Build-dep on `material-slint-build` and `slint-build = "1.19.1"`
2. `build.rs`:
   - Call `material_slint_build::configure(slint_build::CompilerConfiguration::new())` before `compile_with_config`.
3. `main.rs`:
   - Select backend `"winit"` and renderer `"skia"`.
   - Set `ui.global::<M3Type>().set_code_family(material_slint::desktop::default_code_font_family().into());`
   - Persist and restore `M3Theme.mode` (`0` = system, `1` = light, `2` = dark) via `ThemeMode`.
4. `app.slint`:
   - Import from `@material`.
   - Keep `M3Density.touch-mode` at `false`.

## Android Integration Checklist

1. **Rust `Cargo.toml`**:
   - Depend on `material-slint = { path = "...", features = ["android"] }`.
   - Depend on `slint = { version = "1.19.1", default-features = false, features = ["std", "accessibility", "compat-1-2"] }`.
   - Depend on `i-slint-backend-android-activity = { version = "1.19.1", features = ["aa-06", "game-activity"] }`.
   - Add `[patch.crates-io]`:
     ```toml
     i-slint-backend-android-activity = { path = "<path-to>/material-slint/crates/i-slint-backend-android-activity" }
     ```
2. **Kotlin module**:
   - Include `android/` as a Gradle library module (`implementation(project(":material-slint-android"))`) **or** copy both:
     - `android/src/main/kotlin/dev/slint/android/SlintAndroidJavaHelper.kt`
     - `android/src/main/kotlin/dev/materialslint/android/*.kt`
   - Ensure ProGuard/R8 keeps `dev.slint.android.**` and `dev.materialslint.android.MaterialSlintBridge` (included in `android/consumer-rules.pro`).
3. **`AndroidManifest.xml`**:
   - Add `android:enableOnBackInvokedCallback="true"` on both `<application>` and `<activity>`.
   - Add `configChanges="orientation|keyboardHidden|screenSize|screenLayout|smallestScreenSize|uiMode|locale|layoutDirection|fontScale|density|colorMode"` so theme, font, and locale changes apply live without recreating `android_main`.
4. **`MainActivity` lifecycle order**:
   - Load your native `.so` library first.
   - In `onCreate` **before** `super.onCreate(savedInstanceState)`: create `MaterialSlintBackHandler(this)` and `MaterialSlintHaptics(this)` and call `MaterialSlintBridge.attach(backHandler, haptics)`.
   - After `super.onCreate`: create `MaterialSlintAppearance(this)` and call `appearance.attach(savedThemeMode)`.
   - In `onResume`: call `appearance.refresh()` and `backHandler.refresh()`.
   - In `onConfigurationChanged`: call `appearance.refresh()`.
   - In `onDestroy`: call `backHandler.detach()` and `MaterialSlintBridge.detach(backHandler, haptics)`.
5. **Rust `android_main`**:
   - Call `material_slint::android::register_back_callbacks(...)` forwarding events via `Weak::upgrade_in_event_loop` to `ui.invoke_start_back_gesture`, `ui.invoke_update_back_gesture`, `ui.invoke_cancel_back_gesture`, and `ui.invoke_commit_back`.
   - Set `ui.global::<M3Density>().set_touch_mode(true);`
   - Wire `ui.global::<M3Haptics>().on_perform(material_slint::android::perform_haptic);`
   - On a ~33 ms `slint::Timer`, call:
     - `material_slint::android::push_back_enabled(ui.get_can_go_back());`
     - `material_slint::android::system_dark()` -> `M3Theme.system-dark`
     - `material_slint::android::font_scale()` -> `M3Type.font-scale`
     - `material_slint::android::take_dirty_palette()` -> `M3Theme.dynamic-low-chroma` + `M3Theme.system-accents`
6. **Hardware truth**: Always state plainly when Android APK compilation or on-device Material You / predictive-back behavior has not been tested on real hardware.

## JNI Signatures (`dev.materialslint.android.MaterialSlintBridge`)

- `private external fun initNativeBridge()`
- `external fun setSystemDark(dark: Boolean)`
- `external fun setFontScale(scale: Float)`
- `external fun setSystemAccents(colors: IntArray)` (must have length 40)
- `external fun backGestureStart(edge: Int)`
- `external fun backGestureProgress(progress: Float, edge: Int)`
- `external fun backGestureCancel()`
- `external fun backPressed()`
- `@JvmStatic fun setBackEnabled(enabled: Int)` (called from Rust)
- `@JvmStatic fun haptic(kind: Int)` (called from Rust)

## Verification Commands

Run from `Z:\GitHub\material-slint`:

```sh
cargo test --workspace
cargo build --workspace
cargo check --manifest-path crates/material-slint/Cargo.toml --features android
```
