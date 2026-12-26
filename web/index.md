---
layout: home

features:
  - title: Components
    details: Complete @material catalog covering actions, inputs, navigation, containers, overlays, and 34 Material Symbols Rounded icons
    link: /components/
  - title: Dynamic Color
    details: Pure-Rust HCT/CAM16 color engine with contrast levels, Spec2021/Spec2025 schemes, and Android 12+ Material You palettes
    link: /guide/color-engine
  - title: Predictive Back
    details: Android 14+ OnBackAnimationCallback progress and edge events bridged into Slint for live drawer, sheet, dialog, and page previews
    link: /guide/predictive-back
  - title: Adaptive & Motion
    details: Shared M3Motion spring curves with reduced-motion support, desktop vs. touch density, and responsive window size classes
    link: /foundations/adaptive-density
  - title: Live Demo
    details: Interactive WebAssembly gallery — test components, HCT palettes, navigation modes, and predictive back right in the browser
    link: /demo
---

<div class="vp-home-quickstart vp-doc">

## Quick Start with an AI Agent

Paste this prompt into your coding agent inside your app repository:

```text
Integrate Material Slint (https://github.com/gdlbo/material-slint) into this project.

1. Inspect the repository to see whether Slint is already used on desktop, Android,
   or both. Inventory existing `.slint` files, theme globals, and back handling.
2. Read Material Slint's `AGENTS.md` and consult Getting Started, Components,
   and Predictive Back at https://gdlbo.github.io/material-slint/. For Android,
   also read Android Integration. The site sources are in `web/guide/` and
   `web/components/`. Match `slint`, `slint-build`, and
   `i-slint-backend-android-activity` to the version pinned in Material Slint's
   `Cargo.toml`.
3. If an existing Slint UI or custom theme layer is present, migrate controls,
   tokens, palettes, and navigation to `@material`, `M3Theme`, `M3Type`, `M3Motion`,
   `M3Density`, and `M3BackHost`. Remove replaced UI files while preserving app
   logic, callbacks, state, and translations.
4. For a new app, add `material-slint` and `material-slint-build`, register
   `@material` via `material_slint_build::configure(...)` in `build.rs`, export
   the globals you need, and wrap the root window in `M3BackHost`.
5. On Android, apply the patched `i-slint-backend-android-activity` via
   `[patch.crates-io]`, wire the `android/` Kotlin module with `consumer-rules.pro`,
   and update `AndroidManifest.xml`, `MainActivity`, and `android_main`.
6. Build and run the project's tests to verify the integration.
```

## Manual Setup

1. Add the crates to `Cargo.toml`:

```toml
[dependencies]
material-slint = { git = "https://github.com/gdlbo/material-slint", features = ["slint-runtime"] }
slint = { version = "<slint-version>", features = ["renderer-skia", "unstable-winit-030"] }

[build-dependencies]
material-slint-build = { git = "https://github.com/gdlbo/material-slint" }
slint-build = "<slint-version>"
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

Continue with [Getting Started](/guide/getting-started) for desktop theming and initialization, or [Android Integration](/guide/android) for Material You, haptics, and predictive back setup

</div>
