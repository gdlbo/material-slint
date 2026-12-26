# Dynamic Color Engine

<DemoLink tab="theme" label="Try HCT Color Schemes in Live Demo" />

`material-slint` includes a pure-Rust CAM16/HCT dynamic color engine behind the default `scheme` feature. It generates complete light and dark Material 3 color schemes, supports contrast levels and both `Spec2021` and `Spec2025`, and converts palettes directly into the 40-color format consumed by `M3Theme`

## Quick start

```rust
use material_slint::{
    ColorSpecVersion, ContrastLevel, DynamicPalette, SchemeConfig, SchemeVariant,
};
use slint::{ModelRc, VecModel};

let config = SchemeConfig::new(0xFF67_50A4)
    .variant(SchemeVariant::Expressive)
    .contrast(ContrastLevel::Medium)
    .spec_version(ColorSpecVersion::Spec2025)
    .chroma_scale(1.1)
    .hue_shift(15.0)
    .harmonize_semantics(true);

let palette = DynamicPalette::from_config(config);
let theme = ui.global::<M3Theme>();
theme.set_dynamic_low_chroma(palette.is_low_chroma());
theme.set_system_accents(ModelRc::new(VecModel::from(palette.to_slint_colors())));
theme.set_use_system_colors(true);
```

For quick defaults (`Spec2025`, `Standard` contrast, `chroma_scale = 1.0`, `hue_shift = 0.0`, harmonized semantics):

```rust
let palette = DynamicPalette::from_seed(0xFF67_50A4, SchemeVariant::TonalSpot);
```

## `SchemeConfig`

Builder options passed to `DynamicPalette::from_config` or `DynamicScheme::new`:

| Field / Method | Type | Default / Notes |
|---|---|---|
| `seed_argb` | `u32` | Packed `0xFFRRGGBB` source color passed to `SchemeConfig::new` |
| `variant(...)` | `SchemeVariant` | `SchemeVariant::TonalSpot` |
| `contrast(...)` | `ContrastLevel` | `ContrastLevel::Standard` (`0.0`) |
| `contrast_level(...)` | `f64` | Clamped to `-1.0..=1.0` |
| `spec_version(...)` | `ColorSpecVersion` | `ColorSpecVersion::Spec2025` |
| `chroma_scale(...)` | `f64` | Clamped to `0.0..=2.0`, default `1.0` |
| `hue_shift(...)` | `f64` | Clamped to `-180.0..=180.0` degrees, default `0.0` |
| `harmonize_semantics(...)` | `bool` | Default `true`; shifts `success`, `warning`, `info` toward seed hue |

## `SchemeVariant`

| Variant | Notes |
|---|---|
| `TonalSpot` | Default Material You scheme; balanced accent chroma and tinted neutrals |
| `Expressive` | Wide hue rotations for secondary and tertiary accents |
| `Vibrant` | High-chroma primary accent with subtle hue rotation |
| `Neutral` | Low-chroma restrained neutrals and subtle accents |
| `Monochrome` | Grayscale palette; sets `DynamicPalette::is_low_chroma() == true` |
| `Fidelity` | Preserves seed color tone/chroma accurately in primary container |
| `Content` | Similar to `Fidelity` with content-adapted secondary/tertiary roles |
| `Rainbow` | Saturated playful palette with chromatic accents on neutral surfaces |
| `FruitSalad` | Distinct hue-rotated primary and secondary accents |

## `ColorSpecVersion`

| Value | Notes |
|---|---|
| `Spec2021` | Classic Material 3 neutral and container chroma |
| `Spec2025` | Default; Material 3 Expressive richer accent and tinted neutral chroma |

## `ContrastLevel`

| Value | Numeric level |
|---|---|
| `Reduced` | `-1.0` |
| `Standard` | `0.0` |
| `Medium` | `0.5` |
| `High` | `1.0` |
| `Custom(f64)` | Clamped to `-1.0..=1.0` |

## `DynamicScheme` & `MaterialColorScheme`

To inspect every resolved light or dark role directly in Rust without going through `M3Theme`:

```rust
use material_slint::{DynamicScheme, SchemeConfig};

let scheme = DynamicScheme::new(SchemeConfig::new(0xFF41_5F91));
let light = scheme.color_scheme(false);
let dark = scheme.color_scheme(true);
println!("Light primary: #{:06X}", light.primary & 0x00FF_FFFF);
println!("Dark surface:  #{:06X}", dark.surface & 0x00FF_FFFF);
```

`MaterialColorScheme` exposes: `is_dark`, `primary`, `on_primary`, `primary_container`, `on_primary_container`, `secondary`, `on_secondary`, `secondary_container`, `on_secondary_container`, `tertiary`, `on_tertiary`, `tertiary_container`, `on_tertiary_container`, `error`, `on_error`, `error_container`, `on_error_container`, `surface`, `surface_dim`, `surface_bright`, `surface_container_lowest`, `surface_container_low`, `surface_container`, `surface_container_high`, `surface_container_highest`, `on_surface`, `on_surface_variant`, `outline`, `outline_variant`, `inverse_surface`, `inverse_on_surface`, `inverse_primary`, `scrim`, `shadow`, `success`, `warning`, `info`

## Low-level `material_slint::color` module

For custom color tooling or bespoke palette logic:

| Item | Description |
|---|---|
| `Hct` | Perceptually uniform Hue, Chroma, Tone representation (`Hct::from_argb`, `Hct::from`) |
| `Cam16` | CAM16 color appearance model (`Cam16::from_argb`, `ViewingConditions`) |
| `TonalPalette` | Key hue/chroma palette sampling any tone `0..=100` |
| `ContrastCurve` | Interpolates target contrast ratios across `-1.0..=1.0` |
| `blend::harmonize` | Shifts a semantic color hue gently toward a design hue |
| `dislike::fix_if_disliked` | Adjusts muddy dark yellow-green tones for pleasant UI rendering |

## 40-color `DynamicPalette` layout

`M3Theme.system-accents` consumes exactly 40 colors (matching Android 12+ Material You extraction):

| Indices | Contents |
|---|---|
| `0..14` | Light/dark accent pairs: `primary`, `on-primary`, `primary-container`, `on-primary-container`, `secondary-container`, `on-secondary-container`, `secondary` |
| `14..27` | `neutral1` tonal ramp (tone `100` down to `0`) |
| `27..40` | `neutral2` / neutral-variant tonal ramp (tone `100` down to `0`) |
