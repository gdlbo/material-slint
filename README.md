# material-slint

Reusable **Material 3 Expressive** UI library and **predictive back gesture** integration for [Slint](https://slint.dev) (`1.19.1`), targeting **Desktop (Windows / Linux)** and **Android**.

Extracted and generalized from the Material 3 Expressive components, Material You dynamic color mapping, and Android predictive-back patches built for `stadia-plus`.

## Features

- **Material 3 Expressive tokens**: `M3Theme` (Light / Dark / System + Android 12+ Material You 40-color palette + low-chroma fallback + overridable brand accents), `M3Motion` (spring/emphasized curves + `reduced-motion`), `M3Density` (desktop compact vs Android 48dp touch mode), `M3Shape`, `M3Type` (with `font-scale`), `M3Haptics`, and `M3BackGesture`.
- **Unified component catalog (`@material`)**: Buttons (including Expressive connected shapes), icon buttons, switches, checkboxes, sliders, range sliders, segmented buttons, chips, exposed dropdown select, cards, grouped list items, collapsible sections, tabs, adaptive navigation bar & rail/drawer, morphing loading indicator, wavy progress bar, snackbar, tooltip, overflow menu, status pills/bar, modal bottom sheet, radio sheet, and desktop/sheet confirmation dialogs.
- **Predictive back gestures**: End-to-end pipeline from Android 14+ `OnBackAnimationCallback` (with API 33 `OnBackInvokedCallback` and API `<33` `Key.Back` fallbacks) into a reusable Slint `M3BackHost` state machine plus gesture-aware `M3TabPage`, `M3SubScreen`, `M3Sheet`, and `M3SheetDialog`.
- **Patched Android backend**: Includes `crates/i-slint-backend-android-activity` (`1.19.1`) and `android/src/main/kotlin/dev/slint/android/SlintAndroidJavaHelper.kt` so apps own back dispatch for predictive back animations and root exit.
- **Desktop gallery + simulator**: Interactive showcase in `examples/gallery` with a live predictive-back gesture simulator and Material You palette tester.

## Repository Layout

| Path | Purpose |
|---|---|
| `crates/material-slint` | Rust helpers (`ThemeMode`, `HapticKind`, `BackEdge`, `DynamicPalette`), optional `android` JNI bridge, and the `@material` Slint UI files under `ui/` |
| `crates/material-slint-build` | `slint-build` helper registering the `@material` import alias |
| `crates/i-slint-backend-android-activity` | Patched Slint `1.19.1` Android Activity backend for `[patch.crates-io]` |
| `android/` | Reusable Android Gradle library module (`dev.materialslint.android` + patched `dev.slint.android.SlintAndroidJavaHelper`) |
| `examples/gallery` | Desktop showcase app and headless Slint behavioral tests |

## Quickstart — Desktop (Windows / Linux)

1. Add dependencies in your `Cargo.toml`:

```toml
[dependencies]
material-slint = { path = "../material-slint/crates/material-slint", features = ["slint-runtime"] }
slint = { version = "1.19.1", features = ["renderer-skia", "unstable-winit-030"] }

[build-dependencies]
material-slint-build = { path = "../material-slint/crates/material-slint-build" }
slint-build = "1.19.1"
```

2. Register `@material` in `build.rs`:

```rust
fn main() {
    let config = material_slint_build::configure(slint_build::CompilerConfiguration::new());
    slint_build::compile_with_config("ui/app.slint", config).expect("slint build failed");
}
```

3. Import components in `ui/app.slint`:

```slint
import { M3Theme, M3Button, M3Card, M3BackHost } from "@material";
```

4. In `main.rs`, select the Winit + Skia backend and set the monospace font family:

```rust
ui.global::<M3Type>()
    .set_code_family(material_slint::desktop::default_code_font_family().into());
```

## Quickstart — Android

1. Add the patched backend and `android` feature to your Android Rust crate's `Cargo.toml`:

```toml
[dependencies]
material-slint = { path = "../../material-slint/crates/material-slint", features = ["android"] }
slint = { version = "1.19.1", default-features = false, features = ["std", "accessibility", "compat-1-2"] }
i-slint-backend-android-activity = { version = "1.19.1", features = ["aa-06", "game-activity"] }

[patch.crates-io]
i-slint-backend-android-activity = { path = "../../material-slint/crates/i-slint-backend-android-activity" }
```

2. Include `android/` as a Gradle module (or copy `android/src/main/kotlin/` into your app) and enable predictive back in `AndroidManifest.xml`:

```xml
<application android:enableOnBackInvokedCallback="true">
    <activity
        android:name=".MainActivity"
        android:enableOnBackInvokedCallback="true"
        android:configChanges="orientation|keyboardHidden|screenSize|screenLayout|smallestScreenSize|uiMode|locale|layoutDirection|fontScale|density|colorMode" />
</application>
```

3. Wire `MaterialSlintBackHandler`, `MaterialSlintAppearance`, `MaterialSlintHaptics`, and `MaterialSlintBridge` in `MainActivity.onCreate` / `onResume` / `onDestroy`. See [AGENTS.md](AGENTS.md) for the exact lifecycle order and JNI details.

## Running the Gallery & Tests

```sh
cargo run -p material-slint-gallery
cargo test --workspace
cargo build --workspace
cargo check --manifest-path crates/material-slint/Cargo.toml --features android
```

> **Hardware Verification Note:** Desktop builds and headless Slint tests run locally in this repository. Android APK compilation, Material You dynamic palettes, and on-device Android 14+ predictive back animations are **not** verified on hardware from this repo alone and must be tested in a consuming Android app on a real device or emulator.

## Licenses

- Library code: **MIT** ([LICENSE](LICENSE))
- Material Symbols Rounded SVGs: **Apache-2.0** (`crates/material-slint/ui/licenses/material-symbols-LICENSE.txt`)
- Patched `i-slint-backend-android-activity` & `SlintAndroidJavaHelper.kt`: Slint original license (`GPL-3.0-only OR LicenseRef-Slint-Royalty-free-2.0 OR LicenseRef-Slint-Software-3.0`), see `crates/i-slint-backend-android-activity/LICENSES/`.
