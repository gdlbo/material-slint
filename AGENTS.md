# AGENTS.md — `material-slint`

Guide for AI coding agents working inside `material-slint` **or** integrating `material-slint` into a Desktop (Windows / Linux) or Android Slint app.

## Repository Map

| Path | What |
|---|---|
| `crates/material-slint-build/` | Self-contained `slint-build` helper bundling `ui/` (all `.slint` files and Material Symbols SVGs) for `@material` — `crates.io`-ready |
| `crates/material-slint-build/ui/index.slint` | Barrel export for `@material` (import everything from here) |
| `crates/material-slint-build/ui/theme.slint` | Complete M3 `M3Theme` (light/dark/system, fixed & surface roles, brand overrides, Material You 40-color palette) |
| `crates/material-slint-build/ui/{density,shape,elevation,type,haptics,back_gesture}.slint` | `M3Density`, `M3Shape` (M3 1.5.0), `M3Elevation` (L0–L5), `M3Type` (15 roles) + text components, `M3Haptics`, `M3BackStyle` + `M3BackGesture` |
| `crates/material-slint-build/ui/motion.slint` | `M3Motion` 6-token M3 motion scheme (`spatial-fast/default/slow`, `effects-fast/default/slow`, `expressive-motion`, `reduced-motion`) |
| `crates/material-slint-build/ui/adaptive.slint` | `M3WidthClass`, `M3HeightClass`, `M3Adaptive` |
| `crates/material-slint-build/ui/icons.slint` | `M3Symbol` (34 unmodified Google Material Symbols Rounded 24dp SVGs, Apache-2.0), `M3Icon`, `M3IconTile` |
| `crates/material-slint-build/ui/components/` | Complete M3 / M3 Expressive component catalog (89 files, one public component or variant per file plus re-export shims for the former grouped files, e.g. `m3_slider` + `m3_range_slider`, `m3_date_picker` + `m3_date_picker_popup`, `m3_sheet` + `m3_standard_sheet`, `m3_dialog` + `m3_full_screen_dialog`) |
| `crates/material-slint/src/lib.rs` | `ThemeMode`, `HapticKind`, `BackEdge`, `DynamicPalette`, `WindowWidthClass`, `WindowHeightClass`, `desktop::default_code_font_family()` |
| `crates/material-slint/src/color/` | Feature `scheme` (default): built-in pure-Rust HCT/CAM16 engine (`math`, `cam16`, `hct`, `contrast`, `dislike`, `blend`) |
| `crates/material-slint/src/scheme.rs` | Feature `scheme` (default): `SchemeVariant`, `ColorSpecVersion` (`Spec2021`/`Spec2025`), `ContrastLevel`, `SchemeConfig`, `MaterialColorScheme`, `DynamicScheme`, `DynamicPalette::from_seed` / `from_config` |
| `crates/material-slint/src/android.rs` | Feature `android`: JNI bridge state & entry points for `dev.materialslint.android.MaterialSlintBridge` |
| `crates/i-slint-backend-android-activity/` | Patched Slint Android backend (excluded from workspace; consumed via `[patch.crates-io]`) |
| `android/` | Android Gradle library module (`dev.materialslint.android.*` + patched `dev.slint.android.SlintAndroidJavaHelper`) |
| `examples/gallery/` | Shared component gallery UI, desktop launcher, HCT scheme tester, predictive-back simulator, and headless `i-slint-backend-testing` behavioral tests |
| `examples/gallery-android/` | Android launcher and Gradle project for the shared component gallery |
| `web/` | [Material Slint documentation](https://gdlbo.github.io/material-slint/) source: integration guides in `guide/`, design tokens in `foundations/`, component reference in `components/` |

## Material 3 Expressive Design Contract

1. **Semantic color pairs only**: Always pair `primary` / `on-primary`, `primary-container` / `on-primary-container`, `secondary-container` / `on-secondary-container`, `tertiary-container` / `on-tertiary-container`, `error-container` / `on-error-container`, `surface` / `on-surface`, and `inverse-surface` / `inverse-on-surface`.
2. **Tonal hierarchy over shadows**: Group content with surface containers, whitespace, and `M3Divider`. Reserve drop shadows for `CardVariant.elevated`, `ButtonVariant.elevated`, `M3Fab` / `M3ExtendedFab` / `M3FabMenu`, `M3FloatingToolbar`, and active predictive-back previews. Do not add glass, blur, glow, or decorative gradients.
3. **Motion physics**: Use `M3Motion.spatial-easing` for position/size/shape changes (automatically switches between Expressive spring and Standard emphasized via `M3Motion.expressive-motion`) and `M3Motion.effects-easing` for color/opacity changes (never overshoots). Gate every duration on `M3Motion.reduced-motion ? 0ms : ...`.
4. **Adaptive layout**: Use `M3Adaptive.width-class(root.width)` (`compact < 600px`, `medium < 840px`, `expanded < 1200px`, `large < 1600px`, `extra-large >= 1600px`) instead of hardcoded device names. Prefer `M3NavigationSuiteScaffold` to switch bar/dock, rail, and permanent drawer automatically, and compose canonical layouts with `M3MasterPane`, `M3DetailPane`, and `M3SupportingPane`.
5. **Containment & stroke discipline**: Follow the `1:3` containment heuristic (at most 1 nested explicit container per 3 meaningful content units, max 2 nesting levels from region surface to content, no nested cards). Give each stroke one job: `outline` for required interactive boundaries, `outline-variant` for low-emphasis dividers.
6. **Density modes**: Set `M3Density.touch-mode = true` on Android (48dp touch targets); keep `false` on desktop.
7. **Layout binding safety**: On inner layouts whose children depend on `root.width` / `parent.width`, set `x: 0px; y: 0px;` so Slint does not form layout size binding loops.
8. **Locale-safe SVG paths**: Append `.replace-all(",", ".")` on computed `Path.commands` strings.
9. **Library strings**: Do not hardcode `@tr(...)` inside `crates/material-slint-build/ui/`. Expose `in property <string>` labels with English defaults.

## Predictive Back Architecture

1. Wrap root window content in `M3BackHost { can-go-back: ...; back-committed => { ... }; }`.
2. Forward host back methods to `M3BackHost`: `start-back-gesture(edge)`, `update-back-gesture(progress, edge)`, `cancel-back-gesture()`, `commit-back()`.
3. Priority order for `back-preview: true` (only the single topmost open layer should set it):
   - `M3Dialog` / `M3SheetDialog` > `M3RadioSheet` > `M3Sheet` > `M3SideSheet` > `M3NavigationDrawer` > `M3SubScreen` > `M3TabPage.back-tab`.
4. Below Android 13, `M3BackHost` captures `Key.Back` automatically when `can-go-back` is `true`.

## Desktop Integration Checklist

1. `Cargo.toml`:
   - `material-slint = { path = "...", features = ["slint-runtime"] }` (includes default `scheme` feature for `DynamicPalette::from_seed`)
   - `slint = { version = "<slint-version>", features = ["renderer-skia", "unstable-winit-030"] }` (match `crates/material-slint/Cargo.toml` / `README.md#compatibility`)
   - `[build-dependencies]`: `material-slint-build = { path = "..." }` and `slint-build = "<slint-version>"`
2. `build.rs`: call `material_slint_build::configure(slint_build::CompilerConfiguration::new())`.
3. `main.rs`: select `"winit"` + `"skia"`, set `M3Type.code-family` from `material_slint::desktop::default_code_font_family()`, optionally call `DynamicPalette::from_seed(argb, SchemeVariant::Expressive)` for custom themes.

## Android Integration Checklist

1. **Rust `Cargo.toml`**:
   - `material-slint = { path = "...", features = ["android"] }`
   - `slint = { version = "<slint-version>", default-features = false, features = ["std", "accessibility", "compat-1-2", "compat-1-18"] }` (match `crates/material-slint/Cargo.toml` / `README.md#compatibility`)
   - `i-slint-backend-android-activity = { version = "<slint-version>", features = ["aa-06", "game-activity"] }`
   - `[patch.crates-io]`: `i-slint-backend-android-activity = { path = "<path-to>/material-slint/crates/i-slint-backend-android-activity" }`
2. **Kotlin module**: include `android/` as a Gradle module or copy `android/src/main/kotlin/` (`dev.slint.android.SlintAndroidJavaHelper` + `dev.materialslint.android.*`), preserving `android/consumer-rules.pro`.
3. **`AndroidManifest.xml`**: set `android:enableOnBackInvokedCallback="true"` on both `<application>` and `<activity>`, and configure `configChanges="orientation|keyboardHidden|screenSize|screenLayout|smallestScreenSize|uiMode|locale|layoutDirection|fontScale|density|colorMode"`.
4. **`MainActivity` lifecycle**: load `.so` first; before `super.onCreate`, create `MaterialSlintBackHandler` & `MaterialSlintHaptics` and call `MaterialSlintBridge.attach(...)`; after `super.onCreate`, attach `MaterialSlintAppearance`; refresh in `onResume`/`onConfigurationChanged`; detach in `onDestroy`.
5. **Rust `android_main`**: register `material_slint::android::register_back_callbacks(...)`, set `M3Density.touch-mode = true`, wire `M3Haptics.on_perform(perform_haptic)`, and poll `push_back_enabled`, `system_dark`, `font_scale`, and `take_dirty_palette` on a ~33 ms timer.

## Verification Commands

```sh
cargo test --workspace
cargo build --workspace
cargo check --manifest-path crates/material-slint/Cargo.toml --features android
cargo check --manifest-path crates/material-slint/Cargo.toml --no-default-features
cargo package --list --allow-dirty --manifest-path crates/material-slint-build/Cargo.toml
```
