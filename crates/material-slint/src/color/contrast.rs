//! WCAG 2.1 contrast ratio math and Material 3 `ContrastCurve`.

use super::math::{lerp, lstar_from_y, y_from_lstar};

/// WCAG contrast ratio between two relative luminances `Y` (`0.0..=100.0`).
#[inline]
pub fn ratio_of_ys(y1: f64, y2: f64) -> f64 {
    let lighter = y1.max(y2);
    let darker = y1.min(y2);
    (lighter + 5.0) / (darker + 5.0)
}

/// WCAG contrast ratio between two CIE L* tones (`0.0..=100.0`).
#[inline]
pub fn ratio_of_tones(t1: f64, t2: f64) -> f64 {
    ratio_of_ys(y_from_lstar(t1), y_from_lstar(t2))
}

/// Returns a lighter tone meeting at least `ratio` against `tone`, or `None`
/// if no in-range tone (`<= 100`) satisfies the ratio.
pub fn lighter(tone: f64, ratio: f64) -> Option<f64> {
    if !(0.0..=100.0).contains(&tone) {
        return None;
    }
    let dark_y = y_from_lstar(tone);
    let light_y = ratio * (dark_y + 5.0) - 5.0;
    let real_contrast = ratio_of_ys(light_y, dark_y);
    let delta = (real_contrast - ratio).abs();
    if real_contrast < ratio && delta > 0.04 {
        return None;
    }
    let candidate = lstar_from_y(light_y) + 0.4;
    if !(0.0..=100.0).contains(&candidate) {
        return None;
    }
    Some(candidate)
}

/// Returns a lighter tone meeting `ratio`, clamping to `100.0` if impossible.
pub fn lighter_unsafe(tone: f64, ratio: f64) -> f64 {
    lighter(tone, ratio).unwrap_or(100.0)
}

/// Returns a darker tone meeting at least `ratio` against `tone`, or `None`
/// if no in-range tone (`>= 0`) satisfies the ratio.
pub fn darker(tone: f64, ratio: f64) -> Option<f64> {
    if !(0.0..=100.0).contains(&tone) {
        return None;
    }
    let light_y = y_from_lstar(tone);
    let dark_y = ((light_y + 5.0) / ratio) - 5.0;
    let real_contrast = ratio_of_ys(light_y, dark_y);
    let delta = (real_contrast - ratio).abs();
    if real_contrast < ratio && delta > 0.04 {
        return None;
    }
    let candidate = lstar_from_y(dark_y) - 0.4;
    if !(0.0..=100.0).contains(&candidate) {
        return None;
    }
    Some(candidate)
}

/// Returns a darker tone meeting `ratio`, clamping to `0.0` if impossible.
pub fn darker_unsafe(tone: f64, ratio: f64) -> f64 {
    darker(tone, ratio).unwrap_or(0.0)
}

/// Piece-wise linear curve mapping a Material 3 `contrast_level` (`-1.0..=1.0`)
/// to a target WCAG contrast ratio.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ContrastCurve {
    pub low: f64,
    pub normal: f64,
    pub medium: f64,
    pub high: f64,
}

impl ContrastCurve {
    pub const fn new(low: f64, normal: f64, medium: f64, high: f64) -> Self {
        Self {
            low,
            normal,
            medium,
            high,
        }
    }

    /// Interpolates the target contrast ratio for `contrast_level` in `[-1.0, 1.0]`.
    pub fn get(&self, contrast_level: f64) -> f64 {
        let level = contrast_level.clamp(-1.0, 1.0);
        if level <= -1.0 {
            self.low
        } else if level < 0.0 {
            lerp(self.low, self.normal, level + 1.0)
        } else if level < 0.5 {
            lerp(self.normal, self.medium, level / 0.5)
        } else if level < 1.0 {
            lerp(self.medium, self.high, (level - 0.5) / 0.5)
        } else {
            self.high
        }
    }
}
