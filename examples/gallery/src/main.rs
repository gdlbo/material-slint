use material_slint::DynamicPalette;
use slint::{ModelRc, VecModel};

slint::include_modules!();

fn build_palette(primary_light: u32, primary_dark: u32, container_light: u32, container_dark: u32) -> DynamicPalette {
    let mut colors = [0xFF00_0000u32; DynamicPalette::PALETTE_LEN];
    // Accent pairs
    colors[0] = primary_light;
    colors[1] = primary_dark;
    colors[2] = 0xFFFF_FFFF;
    colors[3] = 0xFF1A_1C1E;
    colors[4] = container_light;
    colors[5] = container_dark;
    colors[6] = 0xFF11_1318;
    colors[7] = 0xFFFA_FAFC;
    colors[8] = container_light;
    colors[9] = container_dark;
    colors[10] = 0xFF1A_1C1E;
    colors[11] = 0xFFE6_E8EE;
    colors[12] = 0xFF5A_6270;
    colors[13] = 0xFFBA_C3D4;

    // neutral1 ramp (100 down to 0)
    let neutral1 = [
        0xFFFF_FFFF, 0xFFFC_FCFF, 0xFFF2_F3F7, 0xFFE3_E5EA, 0xFFC7_CAD1, 0xFFAB_AFB7, 0xFF8F_949D,
        0xFF75_7A83, 0xFF5C_616A, 0xFF44_4952, 0xFF2E_323A, 0xFF19_1C22, 0xFF0A_0C10,
    ];
    colors[14..27].copy_from_slice(&neutral1);

    // neutral2 ramp (100 down to 0)
    let neutral2 = [
        0xFFFF_FFFF, 0xFFFA_FBFE, 0xFFF0_F2F7, 0xFFE1_E4EC, 0xFFC5_CAD5, 0xFFA9_AFB9, 0xFF8E_949F,
        0xFF74_7A85, 0xFF5B_616C, 0xFF43_4852, 0xFF2D_323B, 0xFF18_1C23, 0xFF08_0A0E,
    ];
    colors[27..40].copy_from_slice(&neutral2);

    DynamicPalette::from_argb_array(colors)
}

fn main() -> Result<(), slint::PlatformError> {
    slint::BackendSelector::new()
        .backend_name("winit".into())
        .renderer_name("skia".into())
        .select()?;

    let ui = GalleryWindow::new()?;
    ui.global::<M3Type>()
        .set_code_family(material_slint::desktop::default_code_font_family().into());

    let weak = ui.as_weak();
    ui.on_apply_palette(move |index| {
        let Some(ui) = weak.upgrade() else { return };
        let theme = ui.global::<M3Theme>();
        if index == 0 {
            theme.set_use_system_colors(false);
            theme.set_dynamic_low_chroma(false);
            theme.set_system_accents(ModelRc::default());
            return;
        }
        let palette = match index {
            1 => build_palette(0xFFB5_3B22, 0xFFFF_B4A2, 0xFFFF_DBD2, 0xFF70_2717), // Terracotta
            2 => build_palette(0xFF2E_6B4F, 0xFF93_D5B2, 0xFFB5_F1CE, 0xFF1D_4C37), // Sage
            _ => build_palette(0xFF5E_6063, 0xFFC6_C7CA, 0xFFE2_E3E5, 0xFF46_474A), // Monochrome
        };
        theme.set_dynamic_low_chroma(palette.is_low_chroma());
        theme.set_system_accents(ModelRc::new(VecModel::from(palette.to_slint_colors())));
        theme.set_use_system_colors(true);
    });

    ui.run()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn init_testing_backend() {
        i_slint_backend_testing::init_no_event_loop();
    }

    #[test]
    fn theme_mode_updates_is_dark() {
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
    }

    #[test]
    fn predictive_back_gesture_lifecycle() {
        init_testing_backend();
        let ui = GalleryWindow::new().expect("gallery window builds");
        ui.global::<M3Motion>().set_reduced_motion(true);
        let gesture = ui.global::<M3BackGesture>();

        ui.invoke_navigate_tab(2);
        assert_eq!(ui.get_page(), 2);
        assert!(ui.get_can_go_back());

        ui.invoke_start_back_gesture(0);
        assert!(gesture.get_active());
        assert_eq!(gesture.get_dir(), 1.0);

        ui.invoke_update_back_gesture(0.5, 1);
        assert_eq!(gesture.get_progress(), 0.5);
        assert_eq!(gesture.get_dir(), -1.0);
        assert!((gesture.get_eased() - 0.75).abs() < 0.001);

        ui.invoke_cancel_back_gesture();
        assert!(!gesture.get_active());
        assert_eq!(ui.get_page(), 2);
        assert_eq!(ui.get_back_commit_count(), 0);

        ui.invoke_start_back_gesture(0);
        ui.invoke_update_back_gesture(0.8, 0);
        ui.invoke_commit_back();
        assert!(!gesture.get_active());
        assert_eq!(ui.get_page(), 0);
        assert_eq!(ui.get_back_commit_count(), 1);
    }
}
