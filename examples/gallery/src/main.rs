use material_slint_gallery::{apply_scheme_config, GalleryWindow, M3Type};
use slint::ComponentHandle;

fn main() -> Result<(), slint::PlatformError> {
    slint::BackendSelector::new()
        .backend_name("winit".into())
        .renderer_name("skia".into())
        .select()?;

    let ui = GalleryWindow::new()?;
    ui.global::<M3Type>()
        .set_code_family(material_slint::desktop::default_code_font_family().into());

    let weak = ui.as_weak();
    ui.on_apply_palette(
        move |seed_index, variant_index, contrast_index, spec_index, chroma_percent, hue_shift_deg| {
            if let Some(ui) = weak.upgrade() {
                apply_scheme_config(
                    &ui,
                    seed_index,
                    variant_index,
                    contrast_index,
                    spec_index,
                    chroma_percent,
                    hue_shift_deg,
                );
            }
        },
    );

    ui.run()
}
