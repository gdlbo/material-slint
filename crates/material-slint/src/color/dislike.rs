//! Dislike analyzer for dark yellow-green hues.
//!
//! Dark yellow-green hues (`90°..=111°`, chroma `> 16`, tone `< 65`) are
//! widely perceived as unpleasant. Lifting tone to `70` shifts them into a
//! lighter, balanced range.

use super::hct::Hct;

/// Returns `true` if `hct` falls in the disliked dark yellow-green region.
pub fn is_disliked(hct: Hct) -> bool {
    let hue_passes = hct.hue().round() >= 90.0 && hct.hue().round() <= 111.0;
    let chroma_passes = hct.chroma().round() > 16.0;
    let tone_passes = hct.tone().round() < 65.0;
    hue_passes && chroma_passes && tone_passes
}

/// If `hct` is disliked, lifts its tone to `70.0` while keeping hue and chroma.
pub fn fix_if_disliked(hct: Hct) -> Hct {
    if is_disliked(hct) {
        Hct::from(hct.hue(), hct.chroma(), 70.0)
    } else {
        hct
    }
}
