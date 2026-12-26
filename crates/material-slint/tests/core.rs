use material_slint::{
    desktop, BackEdge, DynamicPalette, HapticKind, ThemeMode, WindowHeightClass, WindowWidthClass,
};

#[test]
fn theme_mode_round_trip_and_dark_resolution() {
    assert_eq!(ThemeMode::from_i32(0), ThemeMode::System);
    assert_eq!(ThemeMode::from_i32(1), ThemeMode::Light);
    assert_eq!(ThemeMode::from_i32(2), ThemeMode::Dark);
    assert_eq!(ThemeMode::from_i32(99), ThemeMode::System);

    assert!(ThemeMode::System.is_dark(true));
    assert!(!ThemeMode::System.is_dark(false));
    assert!(!ThemeMode::Light.is_dark(true));
    assert!(ThemeMode::Dark.is_dark(false));
}

#[test]
fn haptic_kind_round_trip() {
    for raw in 0..=6 {
        let kind = HapticKind::from_i32(raw).expect("valid haptic kind");
        assert_eq!(kind.as_i32(), raw);
    }
    assert_eq!(HapticKind::from_i32(-1), None);
    assert_eq!(HapticKind::from_i32(7), None);
}

#[test]
fn back_edge_round_trip() {
    assert_eq!(BackEdge::from_i32(0), BackEdge::Left);
    assert_eq!(BackEdge::from_i32(1), BackEdge::Right);
    assert_eq!(BackEdge::from_i32(42), BackEdge::Left);
    assert_eq!(BackEdge::Right.as_i32(), 1);
}

#[test]
fn dynamic_palette_validates_length_and_chroma() {
    assert!(DynamicPalette::from_argb_slice(&[0xFF11_2233; 39]).is_none());
    assert!(DynamicPalette::from_argb_slice(&[0xFF11_2233; 41]).is_none());

    let mut vivid = [0xFF00_0000; DynamicPalette::PALETTE_LEN];
    vivid[0] = 0xFF41_5F91; // spread = 0x91 - 0x41 = 80
    let palette = DynamicPalette::from_argb_slice(&vivid).expect("40 colors");
    assert!(!palette.is_low_chroma());
    assert_eq!(palette.as_argb()[0], 0xFF41_5F91);

    let mut mono = [0xFF00_0000; DynamicPalette::PALETTE_LEN];
    mono[0] = 0xFF5A_5C60; // spread = 6
    let mono_palette = DynamicPalette::from_argb_array(mono);
    assert!(mono_palette.is_low_chroma());
}

#[test]
fn desktop_code_font_family_is_non_empty() {
    assert!(!desktop::default_code_font_family().is_empty());
}

#[test]
fn window_size_classes_match_material_breakpoints() {
    assert_eq!(WindowWidthClass::from_width(412.0), WindowWidthClass::Compact);
    assert_eq!(WindowWidthClass::from_width(600.0), WindowWidthClass::Medium);
    assert_eq!(WindowWidthClass::from_width(840.0), WindowWidthClass::Expanded);
    assert_eq!(WindowWidthClass::from_width(1200.0), WindowWidthClass::Large);
    assert_eq!(WindowWidthClass::from_width(1600.0), WindowWidthClass::ExtraLarge);

    assert_eq!(WindowHeightClass::from_height(400.0), WindowHeightClass::Compact);
    assert_eq!(WindowHeightClass::from_height(480.0), WindowHeightClass::Medium);
    assert_eq!(WindowHeightClass::from_height(900.0), WindowHeightClass::Expanded);
}
