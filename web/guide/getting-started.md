# Getting Started

This guide walks through integrating **Material Slint** into a Desktop (Windows or Linux) Slint application. For Android setup, see [Android Integration](/guide/android). For HCT seed generation, see [Dynamic Color Engine](/guide/color-engine)

## 1. Add dependencies

In your app's `Cargo.toml`, depend on `material-slint` (runtime helpers) and `material-slint-build` (bundles the `@material` Slint UI library):

```toml
[dependencies]
material-slint = { git = "https://github.com/gdlbo/material-slint", features = ["slint-runtime"] }
slint = { version = "<slint-version>", features = ["renderer-skia", "unstable-winit-030"] }

[build-dependencies]
material-slint-build = { git = "https://github.com/gdlbo/material-slint" }
slint-build = "<slint-version>"
```

### Cargo features (`material-slint`)

| Feature | Default | Description |
|---|---|---|
| `scheme` | yes | Enables the pure-Rust HCT/CAM16 dynamic color engine (`color::*`, `Hct`, `Cam16`, `TonalPalette`, `ContrastCurve`, `DynamicScheme`, `SchemeConfig`, `MaterialColorScheme`, `DynamicPalette`) |
| `slint-runtime` | no | Enables `DynamicPalette::to_slint_colors()` returning `Vec<slint::Color>` |
| `android` | no | Enables `material_slint::android` JNI bridge state and entry points (implies `slint-runtime`) |

Use `default-features = false` if you do not need HCT seed generation

## 2. Register `@material` in `build.rs`

```rust
fn main() {
    println!("cargo:rerun-if-changed=ui");
    let config = material_slint_build::configure(slint_build::CompilerConfiguration::new());
    slint_build::compile_with_config("ui/app.slint", config).expect("slint build failed");
}
```

`material_slint_build::configure(...)` registers `@material` to the bundled `ui/index.slint` entry file and emits `cargo:rerun-if-changed` for the UI directory

## 3. Import from `@material` in `ui/app.slint`

Export the globals you want to drive from Rust (`M3Theme`, `M3Type`, `M3Motion`, `M3Density`, `M3Haptics`):

```slint
import {
    M3BackHost,
    M3Button,
    M3Card,
    M3Headline,
    M3Theme,
    M3Type,
    M3Motion,
    M3Density,
} from "@material";

export { M3Theme, M3Type, M3Motion, M3Density }

export component AppWindow inherits Window {
    title: "My Material 3 App";
    preferred-width: 960px;
    preferred-height: 640px;
    background: M3Theme.surface;
    default-font-size: M3Type.body-medium;

    M3BackHost {
        width: parent.width;
        height: parent.height;
        can-go-back: false;

        VerticalLayout {
            x: 0px;
            y: 0px;
            width: parent.width;
            height: parent.height;
            padding: 24px;
            spacing: 16px;

            M3Headline { text: "Hello, Material 3"; }

            M3Card {
                VerticalLayout {
                    padding: 16px;
                    spacing: 12px;
                    M3Button { label: "Get started"; }
                }
            }
        }
    }
}
```

## 4. Initialize in `src/main.rs`

```rust
slint::include_modules!();

fn main() -> Result<(), slint::PlatformError> {
    slint::BackendSelector::new()
        .backend_name("winit".into())
        .renderer_name("skia".into())
        .select()?;

    let ui = AppWindow::new()?;
    ui.global::<M3Type>()
        .set_code_family(material_slint::desktop::default_code_font_family().into());

    // 0 = follow system, 1 = light, 2 = dark
    ui.global::<M3Theme>().invoke_apply_mode(0);

    ui.run()
}
```

## Layout binding tip

When placing a `HorizontalLayout` or `VerticalLayout` inside a component whose children read `root.width` or `parent.width`, set `x: 0px; y: 0px;` on that layout so Slint does not create a size binding loop

## Theme and layout references

- [Theme & Haptics](/foundations/theme) for light, dark, and system modes and brand color overrides
- [Dynamic Color Engine](/guide/color-engine) for HCT palettes generated from a seed
- [Motion, Shape & Elevation](/foundations/motion-shape) for spring motion and reduced motion
- [Typography](/foundations/typography) and [Adaptive & Density](/foundations/adaptive-density) for font scaling, window size classes, and touch targets

## Desktop gallery

Run the interactive desktop gallery from the repository root to preview components, themes, and predictive back simulations:

```sh
cargo run -p material-slint-gallery
```

## Compatibility

Pinned Slint version: `1.19.1`. Keep `slint`, `slint-build`, and `i-slint-backend-android-activity` aligned with `crates/material-slint/Cargo.toml`
