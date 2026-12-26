//! Color blending and semantic harmonization.

use super::cam16::Cam16;
use super::hct::Hct;
use super::math::{difference_degrees, lerp, lstar_from_argb, rotation_direction, sanitize_degrees};

/// Shifts `design_argb`'s hue toward `source_argb`'s hue by up to `15°` so
/// semantic colors (success, warning, error, info) sit harmoniously alongside
/// a dynamic seed palette without losing their identity.
pub fn harmonize(design_argb: u32, source_argb: u32) -> u32 {
    let from = Hct::from_argb(design_argb);
    let to = Hct::from_argb(source_argb);
    let diff = difference_degrees(from.hue(), to.hue());
    let rotation = (diff * 0.5).min(15.0);
    let output_hue = sanitize_degrees(from.hue() + rotation * rotation_direction(from.hue(), to.hue()));
    Hct::from(output_hue, from.chroma(), from.tone()).to_argb()
}

/// Blends the hue of `from` toward `to` by `amount` (`0.0..=1.0`) while
/// keeping `from`'s chroma and tone.
pub fn hct_hue(from: u32, to: u32, amount: f64) -> u32 {
    let ucs = cam16_ucs(from, to, amount);
    let ucs_cam = Cam16::from_argb(ucs);
    let from_cam = Cam16::from_argb(from);
    Hct::from(ucs_cam.hue, from_cam.chroma, lstar_from_argb(from)).to_argb()
}

/// Linearly interpolates between two colors in CAM16-UCS perceptual space.
pub fn cam16_ucs(from: u32, to: u32, amount: f64) -> u32 {
    let from_cam = Cam16::from_argb(from);
    let to_cam = Cam16::from_argb(to);
    let jstar = lerp(from_cam.jstar, to_cam.jstar, amount);
    let astar = lerp(from_cam.astar, to_cam.astar, amount);
    let bstar = lerp(from_cam.bstar, to_cam.bstar, amount);
    Cam16::from_ucs(jstar, astar, bstar).to_argb()
}
