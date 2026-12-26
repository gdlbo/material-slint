use material_slint_gallery::{
    apply_scheme_config, apply_seed_palette, GalleryWindow, M3BackGesture, M3BackStyle,
    M3HeightClass, M3Motion, M3Theme, M3WidthClass,
};
use slint::ComponentHandle;

fn init_testing_backend() {
    i_slint_backend_testing::init_no_event_loop();
}

#[test]
fn theme_mode_and_hct_seed_palette_update_theme() {
    init_testing_backend();
    let ui = GalleryWindow::new().expect("gallery window builds");
    let theme = ui.global::<M3Theme>();

    theme.set_system_dark(false);
    theme.invoke_apply_mode(0);
    assert!(!theme.get_is_dark());
    theme.set_system_dark(true);
    assert!(theme.get_is_dark());
    theme.invoke_apply_mode(1);
    assert!(!theme.get_is_dark());
    theme.invoke_apply_mode(2);
    assert!(theme.get_is_dark());

    apply_seed_palette(&ui, 1, 1); // Terracotta + Expressive
    assert!(theme.get_dynamic());
    assert!(!theme.get_dynamic_low_chroma());

    apply_seed_palette(&ui, 1, 3); // Monochrome fallback
    assert!(theme.get_dynamic());
    assert!(theme.get_dynamic_low_chroma());

    // Custom SchemeConfig controls: Medium/High contrast, Spec2021 vs Spec2025,
    // chroma scale, and hue shift.
    apply_scheme_config(&ui, 1, 1, 2, 0, 140, 45);
    assert!(theme.get_dynamic());
    assert!(!theme.get_dynamic_low_chroma());
    let shifted_primary = theme.get_primary();

    apply_scheme_config(&ui, 1, 1, 1, 1, 0, 0);
    assert!(theme.get_dynamic());
    assert!(theme.get_dynamic_low_chroma());
    assert_ne!(shifted_primary, theme.get_primary());
}

#[test]
fn predictive_back_closes_tabs_drawer_and_side_sheet() {
    init_testing_backend();
    let ui = GalleryWindow::new().expect("gallery window builds");
    ui.global::<M3Motion>().set_reduced_motion(true);
    let gesture = ui.global::<M3BackGesture>();

    ui.invoke_navigate_tab(3);
    assert_eq!(ui.get_page(), 3);
    assert!(ui.get_can_go_back());

    ui.set_drawer_open(true);
    ui.invoke_start_back_gesture(0);
    assert!(gesture.get_active());
    ui.invoke_commit_back();
    assert!(!ui.get_drawer_open());
    assert_eq!(ui.get_page(), 3);

    // Advance past M3BackHost's 300 ms debounce window.
    i_slint_backend_testing::mock_elapsed_time(std::time::Duration::from_millis(350));
    ui.set_side_sheet_open(true);
    ui.invoke_commit_back();
    assert!(!ui.get_side_sheet_open());
    assert_eq!(ui.get_page(), 3);

    ui.invoke_start_back_gesture(0);
    ui.invoke_update_back_gesture(0.5, 1);
    assert_eq!(gesture.get_progress(), 0.5);
    assert_eq!(gesture.get_dir(), -1.0);
    assert!((gesture.get_eased() - 0.75).abs() < 0.001);
    ui.invoke_cancel_back_gesture();
    assert!(!gesture.get_active());
    assert_eq!(ui.get_page(), 3);

    i_slint_backend_testing::mock_elapsed_time(std::time::Duration::from_millis(350));
    ui.invoke_commit_back();
    assert_eq!(ui.get_page(), 0);
}

#[test]
fn adaptive_window_size_classes_classify_correctly() {
    init_testing_backend();
    let ui = GalleryWindow::new().expect("gallery window builds");

    ui.window().set_size(slint::LogicalSize::new(400.0, 400.0));
    assert_eq!(ui.get_width_class(), M3WidthClass::Compact);
    assert_eq!(ui.get_height_class(), M3HeightClass::Compact);

    ui.window().set_size(slint::LogicalSize::new(720.0, 640.0));
    assert_eq!(ui.get_width_class(), M3WidthClass::Medium);
    assert_eq!(ui.get_height_class(), M3HeightClass::Medium);

    ui.window().set_size(slint::LogicalSize::new(1120.0, 960.0));
    assert_eq!(ui.get_width_class(), M3WidthClass::Expanded);
    assert_eq!(ui.get_height_class(), M3HeightClass::Expanded);

    ui.window().set_size(slint::LogicalSize::new(1360.0, 900.0));
    assert_eq!(ui.get_width_class(), M3WidthClass::Large);

    ui.window().set_size(slint::LogicalSize::new(1680.0, 900.0));
    assert_eq!(ui.get_width_class(), M3WidthClass::ExtraLarge);
}

#[test]
fn keep_alive_preserves_state_and_overlays_close_on_back() {
    init_testing_backend();
    let ui = GalleryWindow::new().expect("gallery window builds");
    ui.global::<M3Motion>().set_reduced_motion(true);

    ui.invoke_navigate_tab(1);
    ui.set_notes_field("Preserved note".into());
    ui.invoke_navigate_tab(3);
    assert_eq!(ui.get_notes_field().as_str(), "Preserved note");

    ui.set_full_screen_dialog_open(true);
    ui.invoke_commit_back();
    assert!(!ui.get_full_screen_dialog_open());

    i_slint_backend_testing::mock_elapsed_time(std::time::Duration::from_millis(350));
    ui.set_search_view_open(true);
    ui.invoke_commit_back();
    assert!(!ui.get_search_view_open());

    ui.invoke_confirm_date_picker();
    ui.invoke_confirm_time_picker();
    assert_eq!(ui.get_date_confirm_count(), 1);
    assert_eq!(ui.get_time_confirm_count(), 1);
}

#[test]
fn predictive_back_style_and_touch_y_update_transforms() {
    init_testing_backend();
    let ui = GalleryWindow::new().expect("gallery window builds");
    ui.global::<M3Motion>().set_reduced_motion(true);
    let gesture = ui.global::<M3BackGesture>();

    gesture.set_style(M3BackStyle::AndroidV2);
    ui.invoke_start_back_gesture_at(0, 0.5);
    ui.invoke_update_back_gesture_at(0.5, 0, 0.9);
    assert!(gesture.get_active());
    assert!(gesture.get_vertical_shift() > 0.0);
    assert!(gesture.get_corner_radius() > 20.0);
    assert!(gesture.get_shrink_ratio() > 0.05);
    assert!(gesture.get_scrim_opacity() > 0.0);

    let v2_corner = gesture.get_corner_radius();
    let v2_shrink = gesture.get_shrink_ratio();

    gesture.set_style(M3BackStyle::Material);
    assert!(gesture.get_corner_radius() < v2_corner);
    assert!(gesture.get_shrink_ratio() < v2_shrink);

    gesture.set_style(M3BackStyle::Slide);
    assert_eq!(gesture.get_vertical_shift(), 0.0);
    assert_eq!(gesture.get_shrink_ratio(), 0.0);

    ui.invoke_cancel_back_gesture();
    assert!(!gesture.get_active());
    assert!((gesture.get_touch_y() - 0.5).abs() < 0.001);
}
