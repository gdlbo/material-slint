#![cfg(feature = "scheme")]

use material_slint::color::blend;
use material_slint::color::contrast::{darker, lighter, ratio_of_tones, ContrastCurve};
use material_slint::color::dislike::{fix_if_disliked, is_disliked};
use material_slint::color::math::{difference_degrees, lstar_from_argb};
use material_slint::{
    ColorSpecVersion, ContrastLevel, DynamicPalette, DynamicScheme, Hct, SchemeConfig,
    SchemeVariant,
};

#[test]
fn hct_endpoints_and_round_trip_accuracy() {
    assert_eq!(Hct::from(210.0, 48.0, 0.0).to_argb(), 0xFF00_0000);
    assert_eq!(Hct::from(210.0, 48.0, 100.0).to_argb(), 0xFFFF_FFFF);

    let neutral = Hct::from(140.0, 0.0, 50.0);
    let r = (neutral.to_argb() >> 16) & 0xFF;
    let g = (neutral.to_argb() >> 8) & 0xFF;
    let b = neutral.to_argb() & 0xFF;
    assert_eq!(r, g, "neutral gray should be achromatic RGB");
    assert_eq!(g, b, "neutral gray should be achromatic RGB");
    assert!(
        neutral.chroma() < 3.0,
        "expected low CAM16 chroma for sRGB gray under partial adaptation, got {}",
        neutral.chroma()
    );
    assert!((lstar_from_argb(neutral.to_argb()) - 50.0).abs() <= 1.0);

    for &argb in &[
        0xFF41_5F91, // Blue
        0xFFD9_4426, // Terracotta
        0xFF2E_6B4F, // Sage
        0xFF67_50A4, // M3 Violet
        0xFF00_6874, // Teal
    ] {
        let orig = Hct::from_argb(argb);
        let rebuilt = Hct::from(orig.hue(), orig.chroma(), orig.tone());
        assert!(
            (lstar_from_argb(rebuilt.to_argb()) - orig.tone()).abs() <= 1.0,
            "tone mismatch for {argb:#010X}: orig={} rebuilt={}",
            orig.tone(),
            lstar_from_argb(rebuilt.to_argb())
        );
        assert!(
            difference_degrees(rebuilt.hue(), orig.hue()) <= 2.0,
            "hue mismatch for {argb:#010X}: orig={} rebuilt={}",
            orig.hue(),
            rebuilt.hue()
        );
    }
}

#[test]
fn wcag_contrast_math_and_helpers() {
    assert!((ratio_of_tones(0.0, 100.0) - 21.0).abs() < 0.05);
    assert!((ratio_of_tones(50.0, 50.0) - 1.0).abs() < 0.001);

    let light_t = lighter(40.0, 4.5).expect("lighter tone exists");
    assert!(ratio_of_tones(40.0, light_t) >= 4.5);

    let dark_t = darker(90.0, 4.5).expect("darker tone exists");
    assert!(ratio_of_tones(90.0, dark_t) >= 4.5);

    let curve = ContrastCurve::new(3.0, 4.5, 7.0, 11.0);
    assert_eq!(curve.get(-1.0), 3.0);
    assert_eq!(curve.get(0.0), 4.5);
    assert_eq!(curve.get(0.5), 7.0);
    assert_eq!(curve.get(1.0), 11.0);
}

#[test]
fn contrast_level_increases_scheme_separation_monotonically() {
    let seed = 0xFF67_50A4;
    let std_s = DynamicScheme::new(
        SchemeConfig::new(seed)
            .variant(SchemeVariant::TonalSpot)
            .contrast(ContrastLevel::Standard),
    )
    .color_scheme(false);
    let med_s = DynamicScheme::new(
        SchemeConfig::new(seed)
            .variant(SchemeVariant::TonalSpot)
            .contrast(ContrastLevel::Medium),
    )
    .color_scheme(false);
    let high_s = DynamicScheme::new(
        SchemeConfig::new(seed)
            .variant(SchemeVariant::TonalSpot)
            .contrast(ContrastLevel::High),
    )
    .color_scheme(false);

    let ratio = |a: u32, b: u32| ratio_of_tones(lstar_from_argb(a), lstar_from_argb(b));

    assert!(ratio(med_s.primary, med_s.surface) >= ratio(std_s.primary, std_s.surface));
    assert!(ratio(high_s.primary, high_s.surface) >= ratio(med_s.primary, med_s.surface));
    assert!(ratio(med_s.on_primary, med_s.primary) >= ratio(std_s.on_primary, std_s.primary));
    assert!(ratio(high_s.on_primary, high_s.primary) >= ratio(med_s.on_primary, med_s.primary));
    assert!(ratio(med_s.on_surface, med_s.surface) >= ratio(std_s.on_surface, std_s.surface));
    assert!(ratio(high_s.on_surface, high_s.surface) >= ratio(med_s.on_surface, med_s.surface));
}

#[test]
fn dislike_analyzer_fixes_dark_yellow_green() {
    let ugly = Hct::from(100.0, 50.0, 40.0);
    assert!(is_disliked(ugly));
    let fixed = fix_if_disliked(ugly);
    assert!(!is_disliked(fixed));
    assert!((fixed.tone() - 70.0).abs() <= 1.0);
}

#[test]
fn harmonize_shifts_hue_toward_source_by_at_most_15_degrees() {
    let design = 0xFF1B_6E3B; // green
    let source = 0xFFD9_4426; // terracotta red
    let harmonized = blend::harmonize(design, source);

    let orig = Hct::from_argb(design);
    let src = Hct::from_argb(source);
    let out = Hct::from_argb(harmonized);

    let shift = difference_degrees(orig.hue(), out.hue());
    assert!(shift > 0.5 && shift <= 15.5, "unexpected hue shift: {shift}");
    assert!(
        difference_degrees(out.hue(), src.hue()) < difference_degrees(orig.hue(), src.hue()),
        "harmonized hue should move closer to source"
    );
}

#[test]
fn from_seed_builds_valid_palettes_for_all_variants() {
    let seed = 0xFF41_5F91;
    for variant in [
        SchemeVariant::TonalSpot,
        SchemeVariant::Expressive,
        SchemeVariant::Vibrant,
        SchemeVariant::Neutral,
        SchemeVariant::Monochrome,
        SchemeVariant::Fidelity,
        SchemeVariant::Content,
        SchemeVariant::Rainbow,
        SchemeVariant::FruitSalad,
    ] {
        let palette = DynamicPalette::from_seed(seed, variant);
        assert_eq!(palette.as_argb().len(), DynamicPalette::PALETTE_LEN);
        assert_eq!(palette.as_argb()[14], 0xFFFF_FFFF); // neutral1 tone 100
        assert_eq!(palette.as_argb()[26], 0xFF00_0000); // neutral1 tone 0
    }
}

#[test]
fn monochrome_is_low_chroma_and_vivid_variants_are_not() {
    let seed = 0xFFD9_4426;
    assert!(DynamicPalette::from_seed(seed, SchemeVariant::Monochrome).is_low_chroma());
    assert!(!DynamicPalette::from_seed(seed, SchemeVariant::TonalSpot).is_low_chroma());
    assert!(!DynamicPalette::from_seed(seed, SchemeVariant::Expressive).is_low_chroma());
    assert!(!DynamicPalette::from_seed(seed, SchemeVariant::Vibrant).is_low_chroma());
}

#[test]
fn spec_version_chroma_scale_and_hue_shift_customize_scheme() {
    let seed = 0xFF41_5F91;
    let s2021 = DynamicScheme::new(
        SchemeConfig::new(seed)
            .variant(SchemeVariant::Expressive)
            .spec_version(ColorSpecVersion::Spec2021),
    );
    let s2025 = DynamicScheme::new(
        SchemeConfig::new(seed)
            .variant(SchemeVariant::Expressive)
            .spec_version(ColorSpecVersion::Spec2025),
    );
    assert!(s2025.primary_palette().chroma() > s2021.primary_palette().chroma());
    assert!(s2025.neutral_palette().chroma() > s2021.neutral_palette().chroma());

    let mono_scaled = DynamicPalette::from_config(SchemeConfig::new(seed).chroma_scale(0.0));
    assert!(mono_scaled.is_low_chroma());

    let boosted = DynamicScheme::new(SchemeConfig::new(seed).chroma_scale(1.5));
    let base = DynamicScheme::new(SchemeConfig::new(seed).chroma_scale(1.0));
    assert!(boosted.primary_palette().chroma() > base.primary_palette().chroma());

    let shifted = DynamicScheme::new(SchemeConfig::new(seed).hue_shift(90.0));
    let diff = difference_degrees(shifted.primary_palette().hue(), base.primary_palette().hue());
    assert!((diff - 90.0).abs() <= 2.5, "expected ~90° shift, got {diff}");
}

#[test]
fn cam16_hct_matches_reference_vectors() {
    let cases: &[(u32, f64, f64, f64, &str)] = &[
        (0xFFFF_0000, 27.4, 113.4, 53.2, "Red"),
        (0xFF00_FF00, 142.1, 108.4, 87.7, "Green"),
        (0xFF00_00FF, 282.8, 87.2, 32.3, "Blue"),
        (0xFF67_50A4, 298.98, 47.86, 40.08, "M3 Violet"),
    ];
    for &(argb, exp_h, exp_c, exp_t, name) in cases {
        let hct = Hct::from_argb(argb);
        assert!(
            difference_degrees(hct.hue(), exp_h) <= 1.0,
            "{name} hue mismatch: got {}, expected {exp_h}",
            hct.hue()
        );
        assert!(
            (hct.chroma() - exp_c).abs() <= 1.0,
            "{name} chroma mismatch: got {}, expected {exp_c}",
            hct.chroma()
        );
        assert!(
            (hct.tone() - exp_t).abs() <= 1.0,
            "{name} tone mismatch: got {}, expected {exp_t}",
            hct.tone()
        );
    }

    assert!((Hct::from_argb(0xFFFF_FFFF).tone() - 100.0).abs() < 0.1);
    assert_eq!(Hct::from_argb(0xFF00_0000).tone(), 0.0);
}

#[test]
fn hct_solver_sweep_stays_accurate_across_hue_chroma_tone() {
    for &hue in &[0.0, 15.0, 45.0, 90.0, 150.0, 210.0, 270.0, 330.0, 355.0] {
        for &chroma in &[16.0, 48.0, 100.0] {
            for &tone in &[10.0, 30.0, 50.0, 70.0, 90.0] {
                let hct = Hct::from(hue, chroma, tone);
                let actual_tone = lstar_from_argb(hct.to_argb());
                assert!(
                    (actual_tone - tone).abs() <= 1.0,
                    "tone drift at H={hue} C={chroma} T={tone}: got {actual_tone}"
                );
                assert!(
                    difference_degrees(hct.hue(), hue) <= 2.5,
                    "hue drift at H={hue} C={chroma} T={tone}: got {}",
                    hct.hue()
                );
            }
        }
    }
}

#[test]
fn scheme_pairs_and_theme_indices_meet_wcag_contrast() {
    let ratio = |a: u32, b: u32| ratio_of_tones(lstar_from_argb(a), lstar_from_argb(b));
    let seeds = [0xFF41_5F91, 0xFFD9_4426, 0xFF2E_6B4F, 0xFF67_50A4];
    let variants = [
        SchemeVariant::TonalSpot,
        SchemeVariant::Expressive,
        SchemeVariant::Vibrant,
        SchemeVariant::Monochrome,
    ];

    for &seed in &seeds {
        for &variant in &variants {
            for &(level, min_ratio) in &[
                (ContrastLevel::Standard, 4.5),
                (ContrastLevel::High, 7.0),
            ] {
                let scheme = DynamicScheme::new(
                    SchemeConfig::new(seed)
                        .variant(variant)
                        .contrast(level),
                );
                for &is_dark in &[false, true] {
                    let s = scheme.color_scheme(is_dark);
                    for &(name, fg, bg) in &[
                        ("on_primary/primary", s.on_primary, s.primary),
                        ("on_primary_container/primary_container", s.on_primary_container, s.primary_container),
                        ("on_secondary/secondary", s.on_secondary, s.secondary),
                        ("on_secondary_container/secondary_container", s.on_secondary_container, s.secondary_container),
                        ("on_surface/surface", s.on_surface, s.surface),
                        ("on_error/error", s.on_error, s.error),
                    ] {
                        let r = ratio(fg, bg);
                        assert!(
                            r >= min_ratio,
                            "WCAG fail ({name}) seed={seed:#010X} variant={variant:?} level={level:?} dark={is_dark}: {r:.2} < {min_ratio}"
                        );
                    }
                }

                // Matches theme.slint dark on-secondary mapping: index 10 over index 13.
                let pal = scheme.to_dynamic_palette();
                let dark_on_sec_ratio = ratio(pal.as_argb()[10], pal.as_argb()[13]);
                assert!(
                    dark_on_sec_ratio >= min_ratio,
                    "theme.slint dark on-secondary fail seed={seed:#010X} variant={variant:?} level={level:?}: {dark_on_sec_ratio:.2} < {min_ratio}"
                );
            }
        }
    }
}

#[test]
fn harmonize_semantics_toggle_changes_semantic_roles() {
    let seed = 0xFFD9_4426; // terracotta red
    let raw = DynamicScheme::new(
        SchemeConfig::new(seed).harmonize_semantics(false),
    )
    .color_scheme(false);
    let harm = DynamicScheme::new(
        SchemeConfig::new(seed).harmonize_semantics(true),
    )
    .color_scheme(false);

    assert_ne!(raw.success, harm.success);
    assert_ne!(raw.warning, harm.warning);
    assert_ne!(raw.info, harm.info);
}
