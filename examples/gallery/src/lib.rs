use material_slint::{
    ColorSpecVersion, ContrastLevel, DynamicPalette, SchemeConfig, SchemeVariant,
};
use slint::{ModelRc, VecModel};

slint::include_modules!();

pub fn apply_seed_palette(ui: &GalleryWindow, seed_index: i32, variant_index: i32) {
    apply_scheme_config(ui, seed_index, variant_index, 0, 1, 100, 0);
}

pub fn apply_scheme_config(
    ui: &GalleryWindow,
    seed_index: i32,
    variant_index: i32,
    contrast_index: i32,
    spec_index: i32,
    chroma_percent: i32,
    hue_shift_deg: i32,
) {
    let theme = ui.global::<M3Theme>();
    if seed_index == 0
        && variant_index == 0
        && contrast_index == 0
        && spec_index == 1
        && chroma_percent == 100
        && hue_shift_deg == 0
    {
        theme.set_use_system_colors(false);
        theme.set_dynamic_low_chroma(false);
        theme.set_system_accents(ModelRc::default());
        return;
    }

    let seed = match seed_index {
        1 => 0xFFD9_4426, // Terracotta
        2 => 0xFF2E_6B4F, // Sage
        3 => 0xFF67_50A4, // Baseline Violet
        _ => 0xFF41_5F91, // Blue
    };
    let variant = match variant_index {
        1 => SchemeVariant::Expressive,
        2 => SchemeVariant::Vibrant,
        3 => SchemeVariant::Monochrome,
        _ => SchemeVariant::TonalSpot,
    };
    let contrast = match contrast_index {
        1 => ContrastLevel::Medium,
        2 => ContrastLevel::High,
        _ => ContrastLevel::Standard,
    };
    let spec_version = match spec_index {
        0 => ColorSpecVersion::Spec2021,
        _ => ColorSpecVersion::Spec2025,
    };

    let config = SchemeConfig::new(seed)
        .variant(variant)
        .contrast(contrast)
        .spec_version(spec_version)
        .chroma_scale(f64::from(chroma_percent) / 100.0)
        .hue_shift(f64::from(hue_shift_deg));

    let palette = DynamicPalette::from_config(config);
    theme.set_dynamic_low_chroma(palette.is_low_chroma());
    theme.set_system_accents(ModelRc::new(VecModel::from(palette.to_slint_colors())));
    theme.set_use_system_colors(true);
}
