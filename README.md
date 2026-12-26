# Material Slint

Material 3 & Material 3 Expressive UI library, pure-Rust HCT dynamic color engine, and Android predictive back gesture support for [Slint](https://slint.dev) on Windows, Linux, and Android.

## Why Material Slint?

Building a polished Material 3 / Material 3 Expressive app in Slint across desktop and Android usually means hand-rolling dozens of components, dynamic color math, adaptive breakpoints, and platform glue from scratch. Material Slint packages those pieces into a single reusable `@material` library with shared tokens and consistent behavior across platforms.

It also includes a minimal patched fork of `i-slint-backend-android-activity` (applied via `[patch.crates-io]`). Upstream Slint's Android backend does not expose Android 14+ `OnBackAnimationCallback` swipe progress/edge events or the hooks needed for Material You palettes and appearance updates; this fork bridges those events directly into Slint so predictive back previews work today.

## Key Advantages

- **Full Material 3 & 3 Expressive component catalog** with 34 unmodified Google Material Symbols Rounded icons — see the [component catalog](https://gdlbo.github.io/material-slint/components/)
- **Native Android 14+ predictive back gestures** (with API 33 and `<33` fallbacks) driving live swipe previews on drawers, sheets, dialogs, sub-screens, and tabs — see [Predictive Back Gestures](https://gdlbo.github.io/material-slint/guide/predictive-back.html)
- **Built-in pure-Rust HCT/CAM16 dynamic color engine** (contrast curves `-1.0..=1.0`, `Spec2021`/`Spec2025`, chroma scale, hue shift, semantic harmonization) plus Android 12+ Material You runtime extraction
- **Expressive spring motion, density, and adaptive layouts** via `M3Motion` (with `reduced-motion`), `M3Density` (desktop compact vs. 48dp touch targets), and `M3Adaptive` window size classes
- **Drop-in packaging** with a self-contained `material-slint-build` crate bundling `@material` and a ready-to-use Android Kotlin/Gradle module for back handling, appearance, and haptics

## Quick Start — AI Agent Prompt

Copy and paste this into your coding agent inside your project:

```text
Integrate Material Slint (https://github.com/gdlbo/material-slint) into this app.

1. Inspect this repository first to detect whether Slint is already used (desktop, Android, or both) and inventory existing `.slint` UI files, theme/color/motion globals, navigation/back handling, and any Android Kotlin or backend glue.
2. Read `AGENTS.md` in Material Slint and consult Getting Started, Components, and Predictive Back at https://gdlbo.github.io/material-slint/. For Android, also read Android Integration. The site sources are in `web/guide/` and `web/components/`. Align `slint`, `slint-build`, and `i-slint-backend-android-activity` to the version pinned in Material Slint's `Cargo.toml`.
3. If this project already has a Slint UI or custom widget/theme layer: migrate and replace the existing controls, theme tokens, palettes, and navigation/back plumbing with `@material` components, `M3Theme` / `M3Type` / `M3Motion` / `M3Density`, and `M3BackHost`. Remove superseded custom UI and glue files while keeping all business logic, callbacks, state, and translations intact.
4. If starting from scratch: add `material-slint` and `material-slint-build`, register `@material` via `material_slint_build::configure(...)` in `build.rs`, export the globals you need, and wrap the root window in `M3BackHost`.
5. If targeting Android: replace any existing `i-slint-backend-android-activity` or `SlintAndroidJavaHelper` setup with Material Slint's patched backend via `[patch.crates-io]`, integrate the `android/` Kotlin module (keeping `consumer-rules.pro`), and update `AndroidManifest.xml`, `MainActivity`, and `android_main`.
6. Build and run the project's tests to verify the integration.
```

## Quick Start — Manual Integration

The integration guides and full component reference are on the [Material Slint documentation site](https://gdlbo.github.io/material-slint/).

1. Add dependencies to `Cargo.toml`:

```toml
[dependencies]
material-slint = { git = "https://github.com/gdlbo/material-slint", features = ["slint-runtime"] }
slint = { version = "<slint-version>", features = ["renderer-skia", "unstable-winit-030"] } # see Compatibility below

[build-dependencies]
material-slint-build = { git = "https://github.com/gdlbo/material-slint" }
slint-build = "<slint-version>" # see Compatibility below
```

2. Register `@material` in `build.rs`:

```rust
fn main() {
    let config = material_slint_build::configure(slint_build::CompilerConfiguration::new());
    slint_build::compile_with_config("ui/app.slint", config).expect("slint build failed");
}
```

3. Import components and globals in `ui/app.slint`:

```slint
import { M3Theme, M3TopAppBar, M3Button, M3Card, M3BackHost } from "@material";
```

For Rust initialization and links to the theming and layout references, see [Getting Started](https://gdlbo.github.io/material-slint/guide/getting-started.html). For `[patch.crates-io]`, Gradle/Kotlin, `AndroidManifest.xml`, and JNI setup, see [Android Integration](https://gdlbo.github.io/material-slint/guide/android.html).

Run the interactive component gallery on desktop:

```sh
cargo run -p material-slint-gallery
```

The [Android gallery](examples/gallery-android/) runs the same catalog on a phone or emulator.

## Compatibility

Pinned Slint version: `1.19.1`. Keep `slint`, `slint-build`, and `i-slint-backend-android-activity` aligned with the version declared in `crates/material-slint/Cargo.toml`.

## Licenses

- Library code: MIT ([LICENSE](LICENSE))
- Material Symbols Rounded SVGs: Apache-2.0 (`crates/material-slint-build/ui/licenses/material-symbols-LICENSE.txt`)
- Patched `i-slint-backend-android-activity` & `SlintAndroidJavaHelper.kt`: original Slint license (`crates/i-slint-backend-android-activity/LICENSES/`)
