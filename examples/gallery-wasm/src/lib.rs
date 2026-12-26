#![cfg(target_arch = "wasm32")]

use std::cell::RefCell;

use material_slint_gallery::{apply_scheme_config, GalleryWindow, M3Density, M3Theme};
use slint::{ComponentHandle, LogicalSize, Weak};
use wasm_bindgen::prelude::*;

thread_local! {
    static GALLERY: RefCell<Option<Weak<GalleryWindow>>> = const { RefCell::new(None) };
}

fn with_gallery(f: impl FnOnce(GalleryWindow)) {
    GALLERY.with(|slot| {
        if let Some(ui) = slot.borrow().as_ref().and_then(Weak::upgrade) {
            f(ui);
        }
    });
}

#[wasm_bindgen]
pub fn start_gallery(
    initial_tab: i32,
    dark: bool,
    nav_mode: i32,
    width: f32,
    height: f32,
) -> Result<(), JsValue> {
    console_error_panic_hook::set_once();

    let ui = GalleryWindow::new().map_err(|e| JsValue::from_str(&e.to_string()))?;
    ui.window()
        .set_size(LogicalSize::new(width.max(320.0), height.max(360.0)));

    let theme = ui.global::<M3Theme>();
    theme.set_system_dark(dark);
    theme.invoke_apply_mode(if dark { 2 } else { 1 });

    ui.set_page(initial_tab.clamp(0, 4));
    ui.set_nav_mode(nav_mode.clamp(0, 3));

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

    GALLERY.with(|slot| {
        *slot.borrow_mut() = Some(ui.as_weak());
    });

    ui.run().map_err(|e| JsValue::from_str(&e.to_string()))
}

#[wasm_bindgen]
pub fn resize_gallery(width: f32, height: f32) {
    with_gallery(|ui| {
        ui.window()
            .set_size(LogicalSize::new(width.max(320.0), height.max(360.0)));
        ui.window().request_redraw();
    });
}

#[wasm_bindgen]
pub fn set_gallery_tab(tab: i32) {
    with_gallery(|ui| ui.set_page(tab.clamp(0, 4)));
}

#[wasm_bindgen]
pub fn set_gallery_dark(dark: bool) {
    with_gallery(|ui| ui.global::<M3Theme>().invoke_apply_mode(if dark { 2 } else { 1 }));
}

#[wasm_bindgen]
pub fn set_gallery_nav_mode(mode: i32) {
    with_gallery(|ui| ui.set_nav_mode(mode.clamp(0, 3)));
}

#[wasm_bindgen]
pub fn set_gallery_touch_mode(touch: bool) {
    with_gallery(|ui| ui.global::<M3Density>().set_touch_mode(touch));
}
