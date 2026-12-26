# Getting Started

This guide walks through integrating **material-slint** into a Desktop (Windows or Linux) Slint application, customizing colors with HCT dynamic schemes, and configuring motion, density, typography, and adaptive window classes.

For Android setup, see [Android Integration](android.md).

## 1. Add dependencies

In your app's `Cargo.toml`, depend on `material-slint` (runtime helpers) and `material-slint-build` (bundles the `@material` Slint UI library):

```toml
[dependencies]
material-slint = { git = "https://github.com/gdlbo/material-slint", features = ["slint-runtime"] }
slint = { version = "<slint-version>", features = ["renderer-skia", "unstable-winit-030"] } # match README.md#compatibility

[build-dependencies]
material-slint-build = { git = "https://github.com/gdlbo/material-slint" }
slint-build = "<slint-version>" # match README.md#compatibility
```

### Cargo features (`material-slint`)

| Feature | Default | Description |
|---|---|---|
| `scheme` | yes | Enables the built-in pure-Rust HCT/CAM16 dynamic color engine (`color::*`, `Hct`, `Cam16`, `TonalPalette`, `ContrastCurve`, `DynamicScheme`, `SchemeConfig`, `MaterialColorScheme`, `DynamicPalette::from_seed` / `from_config`) |
| `slint-runtime` | no | Enables `DynamicPalette::to_slint_colors()` returning `Vec<slint::Color>` |
| `android` | no | Enables `material_slint::android` JNI bridge state and entry points (implies `slint-runtime`) |

Use `default-features = false` if you do not need HCT seed generation.

## 2. Register `@material` in `build.rs`

```rust
fn main() {
    println!("cargo:rerun-if-changed=ui");
    let config = material_slint_build::configure(slint_build::CompilerConfiguration::new());
    slint_build::compile_with_config("ui/app.slint", config).expect("slint build failed");
}
```

`material_slint_build::configure(...)` registers `@material` to the bundled `ui/index.slint` entry file and emits `cargo:rerun-if-changed` for the UI directory.

## 3. Import from `@material` in `ui/app.slint`

Always export the globals you need to drive from Rust (for example `M3Theme`, `M3Type`, `M3Motion`, `M3Density`):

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
    M3Adaptive,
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

## Theming & Dynamic Color

### Light, Dark, and System mode

```rust
use material_slint::ThemeMode;

ui.global::<M3Theme>().invoke_apply_mode(ThemeMode::Dark.as_i32());
```

`M3Theme.is-dark` updates `Palette.color-scheme` automatically so native popups and scrollbars stay in sync.

### Overriding brand colors (static palette)

To re-skin the default palette without dynamic color, override the `brand-*` properties on `M3Theme` at startup:

```slint
init => {
    M3Theme.brand-primary-light = #6750A4;
    M3Theme.brand-on-primary-light = #FFFFFF;
    M3Theme.brand-primary-container-light = #EADDFF;
    M3Theme.brand-on-primary-container-light = #21005D;

    M3Theme.brand-primary-dark = #D0BCFF;
    M3Theme.brand-on-primary-dark = #381E72;
    M3Theme.brand-primary-container-dark = #4F378B;
    M3Theme.brand-on-primary-container-dark = #EADDFF;
}
```

### Generating an HCT scheme from a seed color

With the default `scheme` feature and `slint-runtime`:

```rust
use material_slint::{
    ColorSpecVersion, ContrastLevel, DynamicPalette, SchemeConfig, SchemeVariant,
};
use slint::{ModelRc, VecModel};

let config = SchemeConfig::new(0xFF67_50A4)
    .variant(SchemeVariant::Expressive)
    .contrast(ContrastLevel::Medium)       // Reduced (-1.0), Standard (0.0), Medium (0.5), High (1.0), or Custom(f64)
    .spec_version(ColorSpecVersion::Spec2025)
    .chroma_scale(1.1)                     // 0.0..=2.0
    .hue_shift(15.0)                       // -180.0..=180.0
    .harmonize_semantics(true);

let palette = DynamicPalette::from_config(config);
let theme = ui.global::<M3Theme>();
theme.set_dynamic_low_chroma(palette.is_low_chroma());
theme.set_system_accents(ModelRc::new(VecModel::from(palette.to_slint_colors())));
theme.set_use_system_colors(true);
```

For quick defaults, `DynamicPalette::from_seed(seed_argb, SchemeVariant)` uses `Spec2025`, `Standard` contrast, `chroma_scale = 1.0`, `hue_shift = 0.0`, and harmonized semantics.

You can also inspect full light/dark role sets (`MaterialColorScheme`) directly via `DynamicScheme::new(config).color_scheme(is_dark)`, or call the lower-level color engine in `material_slint::color` (`Hct`, `Cam16`, `ViewingConditions`, `TonalPalette`, `ContrastCurve`, `blend::harmonize`, `dislike::fix_if_disliked`).

Available `SchemeVariant` values:

- `TonalSpot` (default Material You)
- `Expressive`
- `Vibrant`
- `Neutral`
- `Monochrome` (triggers `is_low_chroma() == true` so apps can keep brand accent contrast)
- `Fidelity`
- `Content`
- `Rainbow`
- `FruitSalad`

## Motion, Density, Typography & Adaptive Layouts

- **Motion (`M3Motion`)**:
  - `expressive-motion: true` (default) uses spring curves for `spatial-easing`. Set to `false` for tighter Standard emphasized easing.
  - `reduced-motion: true` collapses animation durations to `0ms`, stops wavy progress oscillation, and makes `M3Skeleton` static.
- **Density (`M3Density`)**:
  - `touch-mode: false` (default) uses compact desktop heights (34px buttons, 36px fields/icon buttons).
  - `touch-mode: true` enforces 48dp touch targets for Android.
- **Typography (`M3Type`)**:
  - All 15 official M3 roles (`display`, `headline`, `title`, `body`, `label` × `large`, `medium`, `small`) plus `code-small`.
  - Scale the entire hierarchy via `M3Type.font-scale`.
- **Adaptive layouts (`M3Adaptive` & Rust enums)**:
  - `M3Adaptive.width-class(root.width)` returns `M3WidthClass`:
    - `compact`: `< 600px`
    - `medium`: `600px..840px`
    - `expanded`: `840px..1200px`
    - `large`: `1200px..1600px`
    - `extra-large`: `>= 1600px`
  - `M3Adaptive.height-class(root.height)` returns `M3HeightClass`: `compact` (`< 480px`), `medium` (`480px..900px`), `expanded` (`>= 900px`).
  - Matching Rust helpers: `WindowWidthClass::from_width(f32)` and `WindowHeightClass::from_height(f32)`.

## Layout Binding Tip

When placing a `HorizontalLayout` or `VerticalLayout` inside a component whose children read `root.width` or `parent.width`, set `x: 0px; y: 0px;` on that layout so Slint does not create a size binding loop.
