//! Pure-Rust Material 3 Dynamic Color schemes, `ContrastCurve`-driven roles,
//! `Spec2021` / `Spec2025`, and `DynamicPalette` generation.

use crate::color::blend::harmonize;
use crate::color::contrast::{darker_unsafe, lighter_unsafe, ContrastCurve};
use crate::color::dislike::fix_if_disliked;
use crate::color::hct::{Hct, TonalPalette};
use crate::color::math::sanitize_degrees;
use crate::DynamicPalette;

/// Material 3 Dynamic Color scheme variants.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum SchemeVariant {
    #[default]
    TonalSpot,
    Expressive,
    Vibrant,
    Neutral,
    Monochrome,
    Fidelity,
    Content,
    Rainbow,
    FruitSalad,
}

/// Material color specification version.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum ColorSpecVersion {
    /// Classic Material 3 (2021) neutral & container chroma.
    Spec2021,
    /// Material 3 Expressive (2025) richer accent & tinted neutral chroma.
    #[default]
    Spec2025,
}

/// Material 3 accessibility contrast level (`-1.0..=1.0`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ContrastLevel {
    Reduced,
    Standard,
    Medium,
    High,
    Custom(f64),
}

impl Default for ContrastLevel {
    fn default() -> Self {
        Self::Standard
    }
}

impl ContrastLevel {
    /// Returns the numeric contrast level clamped to `[-1.0, 1.0]`.
    pub fn as_f64(self) -> f64 {
        match self {
            Self::Reduced => -1.0,
            Self::Standard => 0.0,
            Self::Medium => 0.5,
            Self::High => 1.0,
            Self::Custom(v) => v.clamp(-1.0, 1.0),
        }
    }
}

/// Configuration for generating a [`DynamicScheme`] and [`DynamicPalette`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SchemeConfig {
    pub seed_argb: u32,
    pub variant: SchemeVariant,
    /// Contrast level clamped to `[-1.0, 1.0]` (`0.0` = Standard, `0.5` = Medium, `1.0` = High).
    pub contrast_level: f64,
    pub spec_version: ColorSpecVersion,
    /// Multiplier applied to non-monochrome palette chroma (`0.0..=2.0`, default `1.0`).
    pub chroma_scale: f64,
    /// Degrees added to the seed hue before applying variant rotations (`-180.0..=180.0`).
    pub hue_shift: f64,
    /// Harmonizes semantic roles (`success`, `warning`, `info`) toward the seed hue.
    pub harmonize_semantics: bool,
}

impl SchemeConfig {
    pub fn new(seed_argb: u32) -> Self {
        Self {
            seed_argb,
            variant: SchemeVariant::TonalSpot,
            contrast_level: 0.0,
            spec_version: ColorSpecVersion::Spec2025,
            chroma_scale: 1.0,
            hue_shift: 0.0,
            harmonize_semantics: true,
        }
    }

    pub fn variant(mut self, variant: SchemeVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn contrast(mut self, level: ContrastLevel) -> Self {
        self.contrast_level = level.as_f64();
        self
    }

    pub fn contrast_level(mut self, level: f64) -> Self {
        self.contrast_level = level.clamp(-1.0, 1.0);
        self
    }

    pub fn spec_version(mut self, spec_version: ColorSpecVersion) -> Self {
        self.spec_version = spec_version;
        self
    }

    pub fn chroma_scale(mut self, scale: f64) -> Self {
        self.chroma_scale = scale.clamp(0.0, 2.0);
        self
    }

    pub fn hue_shift(mut self, degrees: f64) -> Self {
        self.hue_shift = degrees.clamp(-180.0, 180.0);
        self
    }

    pub fn harmonize_semantics(mut self, enabled: bool) -> Self {
        self.harmonize_semantics = enabled;
        self
    }
}

/// Complete light or dark Material 3 color role set (packed `0xFFRRGGBB`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MaterialColorScheme {
    pub is_dark: bool,
    pub primary: u32,
    pub on_primary: u32,
    pub primary_container: u32,
    pub on_primary_container: u32,
    pub secondary: u32,
    pub on_secondary: u32,
    pub secondary_container: u32,
    pub on_secondary_container: u32,
    pub tertiary: u32,
    pub on_tertiary: u32,
    pub tertiary_container: u32,
    pub on_tertiary_container: u32,
    pub error: u32,
    pub on_error: u32,
    pub error_container: u32,
    pub on_error_container: u32,
    pub surface: u32,
    pub surface_dim: u32,
    pub surface_bright: u32,
    pub surface_container_lowest: u32,
    pub surface_container_low: u32,
    pub surface_container: u32,
    pub surface_container_high: u32,
    pub surface_container_highest: u32,
    pub on_surface: u32,
    pub on_surface_variant: u32,
    pub outline: u32,
    pub outline_variant: u32,
    pub inverse_surface: u32,
    pub inverse_on_surface: u32,
    pub inverse_primary: u32,
    pub scrim: u32,
    pub shadow: u32,
    pub success: u32,
    pub warning: u32,
    pub info: u32,
}

/// Piecewise hue rotation lookup for Expressive and Vibrant variants.
fn get_rotated_hue(source_hue: f64, hues: &[f64], rotations: &[f64]) -> f64 {
    let h = sanitize_degrees(source_hue);
    for i in 0..(hues.len() - 1) {
        if h >= hues[i] && h < hues[i + 1] {
            return sanitize_degrees(h + rotations[i]);
        }
    }
    sanitize_degrees(h + rotations[0])
}

const EXPRESSIVE_HUES: [f64; 9] = [0.0, 21.0, 51.0, 121.0, 151.0, 191.0, 271.0, 321.0, 360.0];
const EXPRESSIVE_SECONDARY_ROTATIONS: [f64; 9] =
    [45.0, 95.0, 45.0, 20.0, 45.0, 90.0, 45.0, 45.0, 45.0];
const EXPRESSIVE_TERTIARY_ROTATIONS: [f64; 9] =
    [120.0, 120.0, 20.0, 45.0, 20.0, 15.0, 20.0, 120.0, 120.0];

const VIBRANT_HUES: [f64; 9] = [0.0, 41.0, 61.0, 101.0, 131.0, 181.0, 251.0, 301.0, 360.0];
const VIBRANT_SECONDARY_ROTATIONS: [f64; 9] =
    [18.0, 15.0, 10.0, 12.0, 15.0, 18.0, 15.0, 12.0, 18.0];
const VIBRANT_TERTIARY_ROTATIONS: [f64; 9] =
    [35.0, 30.0, 20.0, 25.0, 30.0, 35.0, 30.0, 25.0, 35.0];

const RAMP_TONES: [i32; 13] = [100, 99, 95, 90, 80, 70, 60, 50, 40, 30, 20, 10, 0];

// Semantic reference colors (M3 harmonious defaults).
const SEMANTIC_SUCCESS_LIGHT: u32 = 0xFF1B_6E3B;
const SEMANTIC_SUCCESS_DARK: u32 = 0xFF7D_D898;
const SEMANTIC_WARNING_LIGHT: u32 = 0xFF8A_5000;
const SEMANTIC_WARNING_DARK: u32 = 0xFFFF_B95C;
const SEMANTIC_INFO_LIGHT: u32 = 0xFF0B_57D0;
const SEMANTIC_INFO_DARK: u32 = 0xFFA8_C7FA;

/// Generated Material 3 Dynamic Color scheme holding all tonal palettes and
/// configuration.
#[derive(Clone, Copy, Debug)]
pub struct DynamicScheme {
    config: SchemeConfig,
    source_hct: Hct,
    primary_palette: TonalPalette,
    secondary_palette: TonalPalette,
    tertiary_palette: TonalPalette,
    neutral_palette: TonalPalette,
    neutral_variant_palette: TonalPalette,
    error_palette: TonalPalette,
}

impl DynamicScheme {
    /// Builds a complete Material 3 dynamic scheme from `config`.
    pub fn new(config: SchemeConfig) -> Self {
        let base_hct = Hct::from_argb(config.seed_argb);
        let shifted_hue = sanitize_degrees(base_hct.hue() + config.hue_shift);
        let source_hct = if config.hue_shift.abs() > 1e-6 {
            Hct::from(shifted_hue, base_hct.chroma(), base_hct.tone())
        } else {
            base_hct
        };

        let h = shifted_hue;
        let c = base_hct.chroma();
        let is_2025 = matches!(config.spec_version, ColorSpecVersion::Spec2025);
        let scale = config.chroma_scale.clamp(0.0, 2.0);
        let s = |v: f64| (v * scale).max(0.0);

        let (p_h, p_c, s_h, s_c, t_h, t_c, n_h, n_c, nv_h, nv_c) = match config.variant {
            SchemeVariant::TonalSpot => (
                h,
                s(if is_2025 { 38.0 } else { 36.0 }),
                h,
                s(16.0),
                sanitize_degrees(h + 60.0),
                s(24.0),
                h,
                s(if is_2025 { 7.0 } else { 6.0 }),
                h,
                s(if is_2025 { 10.0 } else { 8.0 }),
            ),
            SchemeVariant::Expressive => (
                sanitize_degrees(h + 240.0),
                s(if is_2025 { 46.0 } else { 40.0 }),
                get_rotated_hue(h, &EXPRESSIVE_HUES, &EXPRESSIVE_SECONDARY_ROTATIONS),
                s(if is_2025 { 28.0 } else { 24.0 }),
                get_rotated_hue(h, &EXPRESSIVE_HUES, &EXPRESSIVE_TERTIARY_ROTATIONS),
                s(if is_2025 { 36.0 } else { 32.0 }),
                sanitize_degrees(h + 15.0),
                s(if is_2025 { 10.0 } else { 8.0 }),
                sanitize_degrees(h + 15.0),
                s(if is_2025 { 14.0 } else { 12.0 }),
            ),
            SchemeVariant::Vibrant => (
                h,
                s(200.0),
                get_rotated_hue(h, &VIBRANT_HUES, &VIBRANT_SECONDARY_ROTATIONS),
                s(if is_2025 { 28.0 } else { 24.0 }),
                get_rotated_hue(h, &VIBRANT_HUES, &VIBRANT_TERTIARY_ROTATIONS),
                s(if is_2025 { 36.0 } else { 32.0 }),
                h,
                s(if is_2025 { 12.0 } else { 10.0 }),
                h,
                s(if is_2025 { 14.0 } else { 12.0 }),
            ),
            SchemeVariant::Neutral => (
                h,
                s(12.0),
                h,
                s(8.0),
                h,
                s(16.0),
                h,
                s(2.0),
                h,
                s(2.0),
            ),
            SchemeVariant::Monochrome => (h, 0.0, h, 0.0, h, 0.0, h, 0.0, h, 0.0),
            SchemeVariant::Fidelity => {
                let comp = fix_if_disliked(Hct::from(
                    sanitize_degrees(h + 120.0),
                    c.max(24.0),
                    base_hct.tone().clamp(40.0, 75.0),
                ));
                (
                    h,
                    s(c),
                    h,
                    s((c - 32.0).max(c * 0.5)),
                    comp.hue(),
                    s(comp.chroma()),
                    h,
                    s(c / 8.0),
                    h,
                    s((c / 8.0) + 4.0),
                )
            }
            SchemeVariant::Content => {
                let tert = fix_if_disliked(Hct::from(
                    sanitize_degrees(h + 60.0),
                    (c * 0.85).max(20.0),
                    base_hct.tone().clamp(40.0, 75.0),
                ));
                (
                    h,
                    s(c),
                    h,
                    s((c - 32.0).max(c * 0.5)),
                    tert.hue(),
                    s(tert.chroma()),
                    h,
                    s(c / 8.0),
                    h,
                    s((c / 8.0) + 4.0),
                )
            }
            SchemeVariant::Rainbow => (
                h,
                s(48.0),
                h,
                s(16.0),
                sanitize_degrees(h + 60.0),
                s(24.0),
                h,
                0.0,
                h,
                0.0,
            ),
            SchemeVariant::FruitSalad => (
                sanitize_degrees(h - 50.0),
                s(48.0),
                sanitize_degrees(h - 50.0),
                s(36.0),
                h,
                s(36.0),
                h,
                s(10.0),
                h,
                s(16.0),
            ),
        };

        let fixed_tertiary = fix_if_disliked(Hct::from(t_h, t_c, 60.0));
        let error_chroma = if matches!(config.variant, SchemeVariant::Monochrome) {
            0.0
        } else {
            s(84.0)
        };

        Self {
            config,
            source_hct,
            primary_palette: TonalPalette::from_hue_and_chroma(p_h, p_c),
            secondary_palette: TonalPalette::from_hue_and_chroma(s_h, s_c),
            tertiary_palette: TonalPalette::from_hue_and_chroma(fixed_tertiary.hue(), t_c),
            neutral_palette: TonalPalette::from_hue_and_chroma(n_h, n_c),
            neutral_variant_palette: TonalPalette::from_hue_and_chroma(nv_h, nv_c),
            error_palette: TonalPalette::from_hue_and_chroma(25.0, error_chroma),
        }
    }

    pub const fn config(&self) -> SchemeConfig {
        self.config
    }

    pub const fn source_hct(&self) -> Hct {
        self.source_hct
    }

    pub const fn primary_palette(&self) -> TonalPalette {
        self.primary_palette
    }

    pub const fn secondary_palette(&self) -> TonalPalette {
        self.secondary_palette
    }

    pub const fn tertiary_palette(&self) -> TonalPalette {
        self.tertiary_palette
    }

    pub const fn neutral_palette(&self) -> TonalPalette {
        self.neutral_palette
    }

    pub const fn neutral_variant_palette(&self) -> TonalPalette {
        self.neutral_variant_palette
    }

    pub const fn error_palette(&self) -> TonalPalette {
        self.error_palette
    }

    /// Resolves all Material 3 roles for either light or dark mode using
    /// `ContrastCurve` adjustments driven by `config.contrast_level`.
    pub fn color_scheme(&self, is_dark: bool) -> MaterialColorScheme {
        let level = self.config.contrast_level.clamp(-1.0, 1.0);
        let accent_vs_surface = ContrastCurve::new(3.0, 4.5, 7.0, 11.0).get(level);
        let on_accent_ratio = ContrastCurve::new(4.5, 7.0, 11.0, 21.0).get(level);
        let on_container_ratio = ContrastCurve::new(3.0, 4.5, 7.0, 11.0).get(level);
        let on_surface_ratio = ContrastCurve::new(4.5, 7.0, 11.0, 21.0).get(level);
        let on_surface_var_ratio = ContrastCurve::new(3.0, 4.5, 7.0, 11.0).get(level);
        let outline_ratio = ContrastCurve::new(1.5, 3.0, 4.5, 7.0).get(level);

        let is_mono = matches!(self.config.variant, SchemeVariant::Monochrome);
        let is_2025 = matches!(self.config.spec_version, ColorSpecVersion::Spec2025);

        let resolve_accent = |pal: TonalPalette,
                              base_light: f64,
                              base_dark: f64,
                              base_on_light: f64,
                              base_on_dark: f64,
                              base_container_light: f64,
                              base_container_dark: f64,
                              surface_t: f64| {
            let base = if is_dark { base_dark } else { base_light };
            let target_t = if is_dark {
                base.max(lighter_unsafe(surface_t, accent_vs_surface))
            } else {
                base.min(darker_unsafe(surface_t, accent_vs_surface))
            };
            let on_t = if is_dark {
                base_on_dark.min(darker_unsafe(target_t, on_accent_ratio))
            } else {
                base_on_light.max(lighter_unsafe(target_t, on_accent_ratio))
            };
            let container_t = if is_dark {
                (base_container_dark - level * 8.0).clamp(10.0, 36.0)
            } else {
                (base_container_light + level * 6.0).clamp(84.0, 96.0)
            };
            let base_on_container: f64 = if is_dark {
                90.0
            } else if is_mono || !is_2025 {
                10.0
            } else {
                30.0
            };
            let on_container_t = if is_dark {
                base_on_container.max(lighter_unsafe(container_t, on_container_ratio))
            } else {
                base_on_container.min(darker_unsafe(container_t, on_container_ratio))
            };
            (
                pal.tone_f64(target_t),
                pal.tone_f64(on_t),
                pal.tone_f64(container_t),
                pal.tone_f64(on_container_t),
            )
        };

        let surface_t = if is_dark {
            if is_mono { 0.0 } else { 6.0 }
        } else if is_mono {
            100.0
        } else {
            98.0
        };

        let (primary, on_primary, primary_container, on_primary_container) = if is_mono {
            resolve_accent(self.primary_palette, 0.0, 100.0, 100.0, 0.0, 85.0, 25.0, surface_t)
        } else {
            resolve_accent(self.primary_palette, 40.0, 80.0, 100.0, 20.0, 90.0, 30.0, surface_t)
        };
        let on_dark_accent = if is_mono { 0.0 } else { 20.0 };
        let (secondary, on_secondary, secondary_container, on_secondary_container) =
            resolve_accent(self.secondary_palette, 40.0, 80.0, 100.0, on_dark_accent, 90.0, 30.0, surface_t);
        let (tertiary, on_tertiary, tertiary_container, on_tertiary_container) =
            resolve_accent(self.tertiary_palette, 40.0, 80.0, 100.0, on_dark_accent, 90.0, 30.0, surface_t);
        let (error, on_error, error_container, on_error_container) =
            resolve_accent(self.error_palette, 40.0, 80.0, 100.0, on_dark_accent, 90.0, 30.0, surface_t);

        let on_surface_t = if is_dark {
            90.0_f64.max(lighter_unsafe(surface_t, on_surface_ratio))
        } else {
            10.0_f64.min(darker_unsafe(surface_t, on_surface_ratio))
        };
        let on_surface_var_t = if is_dark {
            80.0_f64.max(lighter_unsafe(surface_t, on_surface_var_ratio))
        } else {
            30.0_f64.min(darker_unsafe(surface_t, on_surface_var_ratio))
        };
        let outline_t = if is_dark {
            60.0_f64.max(lighter_unsafe(surface_t, outline_ratio))
        } else {
            50.0_f64.min(darker_unsafe(surface_t, outline_ratio))
        };
        let outline_var_t = if is_dark {
            (30.0 + level * 15.0).clamp(25.0, 60.0)
        } else {
            (80.0 - level * 20.0).clamp(40.0, 85.0)
        };

        let n = self.neutral_palette;
        let nv = self.neutral_variant_palette;
        let inverse_surface_t = if is_dark { 90.0 } else { 20.0 };
        let inverse_on_surface_t = if is_dark { 20.0 } else { 95.0 };
        let inverse_primary_t = if is_dark { 40.0 } else { 80.0 };

        let sem = |light: u32, dark: u32| {
            let base = if is_dark { dark } else { light };
            if self.config.harmonize_semantics && !is_mono {
                harmonize(base, self.source_hct.to_argb())
            } else {
                base
            }
        };

        MaterialColorScheme {
            is_dark,
            primary,
            on_primary,
            primary_container,
            on_primary_container,
            secondary,
            on_secondary,
            secondary_container,
            on_secondary_container,
            tertiary,
            on_tertiary,
            tertiary_container,
            on_tertiary_container,
            error,
            on_error,
            error_container,
            on_error_container,
            surface: n.tone_f64(surface_t),
            surface_dim: n.tone_f64(if is_dark { surface_t } else { 87.0 }),
            surface_bright: n.tone_f64(if is_dark { 24.0 } else { surface_t }),
            surface_container_lowest: n.tone_f64(if is_dark { 4.0 } else { 100.0 }),
            surface_container_low: n.tone_f64(if is_dark { 10.0 } else { 96.0 }),
            surface_container: n.tone_f64(if is_dark { 12.0 } else { 94.0 }),
            surface_container_high: n.tone_f64(if is_dark { 17.0 } else { 92.0 }),
            surface_container_highest: n.tone_f64(if is_dark { 22.0 } else { 90.0 }),
            on_surface: n.tone_f64(on_surface_t),
            on_surface_variant: nv.tone_f64(on_surface_var_t),
            outline: nv.tone_f64(outline_t),
            outline_variant: nv.tone_f64(outline_var_t),
            inverse_surface: n.tone_f64(inverse_surface_t),
            inverse_on_surface: n.tone_f64(inverse_on_surface_t),
            inverse_primary: self.primary_palette.tone_f64(inverse_primary_t),
            scrim: 0xFF00_0000,
            shadow: 0xFF00_0000,
            success: sem(SEMANTIC_SUCCESS_LIGHT, SEMANTIC_SUCCESS_DARK),
            warning: sem(SEMANTIC_WARNING_LIGHT, SEMANTIC_WARNING_DARK),
            info: sem(SEMANTIC_INFO_LIGHT, SEMANTIC_INFO_DARK),
        }
    }

    /// Exports this scheme as the 40-color `DynamicPalette` consumed by
    /// `M3Theme.system-accents`.
    pub fn to_dynamic_palette(&self) -> DynamicPalette {
        let light = self.color_scheme(false);
        let dark = self.color_scheme(true);

        let mut out = [0xFF00_0000u32; DynamicPalette::PALETTE_LEN];

        // Light/dark accent pairs matching Android Material You order in theme.slint.
        out[0] = light.primary;
        out[1] = dark.primary;
        out[2] = light.on_primary;
        out[3] = dark.on_primary;
        out[4] = light.primary_container;
        out[5] = dark.primary_container;
        out[6] = light.on_primary_container;
        out[7] = dark.on_primary_container;
        out[8] = light.secondary_container;
        out[9] = dark.secondary_container;
        out[10] = light.on_secondary_container;
        out[11] = dark.on_secondary_container;
        out[12] = light.secondary;
        out[13] = dark.secondary;

        for (i, &tone) in RAMP_TONES.iter().enumerate() {
            out[14 + i] = self.neutral_palette.tone(tone);
            out[27 + i] = self.neutral_variant_palette.tone(tone);
        }

        DynamicPalette::from_argb_array(out)
    }
}

impl DynamicPalette {
    /// Generates a 40-color Material You tonal palette from an ARGB/RGB seed
    /// color using the built-in pure-Rust HCT color engine.
    pub fn from_seed(seed_argb: u32, variant: SchemeVariant) -> Self {
        Self::from_config(SchemeConfig::new(seed_argb).variant(variant))
    }

    /// Generates a 40-color Material You tonal palette using full
    /// [`SchemeConfig`] settings (contrast level, spec version, chroma scale,
    /// hue shift, harmonization).
    pub fn from_config(config: SchemeConfig) -> Self {
        DynamicScheme::new(config).to_dynamic_palette()
    }
}
