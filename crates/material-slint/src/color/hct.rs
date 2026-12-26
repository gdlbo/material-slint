//! HCT (Hue, Chroma, Tone) color space with an exact constant-luminance
//! gamut-clamped solver and `TonalPalette`.

use super::cam16::Cam16;
use super::math::{
    argb_from_linrgb, argb_from_lstar, lstar_from_argb, sanitize_degrees, y_from_linrgb,
    y_from_lstar, SRGB_TO_XYZ,
};

/// HCT color (CAM16 hue & chroma paired with CIE L* tone).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hct {
    hue: f64,
    chroma: f64,
    tone: f64,
    argb: u32,
}

impl Hct {
    /// Creates an HCT color from a packed ARGB value.
    pub fn from_argb(argb: u32) -> Self {
        let cam = Cam16::from_argb(argb);
        let tone = lstar_from_argb(argb);
        Self {
            hue: cam.hue,
            chroma: cam.chroma,
            tone,
            argb,
        }
    }

    /// Creates an HCT color from `(hue, chroma, tone)`. When `(hue, chroma,
    /// tone)` lies outside the sRGB gamut, chroma is reduced to the maximum
    /// achievable value at the exact requested hue and tone.
    pub fn from(hue: f64, chroma: f64, tone: f64) -> Self {
        let argb = solve_to_argb(hue, chroma, tone);
        Self::from_argb(argb)
    }

    #[inline]
    pub const fn hue(&self) -> f64 {
        self.hue
    }

    #[inline]
    pub const fn chroma(&self) -> f64 {
        self.chroma
    }

    #[inline]
    pub const fn tone(&self) -> f64 {
        self.tone
    }

    #[inline]
    pub const fn to_argb(&self) -> u32 {
        self.argb
    }

    /// Returns a new `Hct` with the given hue (`0..360`).
    pub fn with_hue(&self, hue: f64) -> Self {
        Self::from(hue, self.chroma, self.tone)
    }

    /// Returns a new `Hct` with the given chroma.
    pub fn with_chroma(&self, chroma: f64) -> Self {
        Self::from(self.hue, chroma, self.tone)
    }

    /// Returns a new `Hct` with the given tone (`0..=100`).
    pub fn with_tone(&self, tone: f64) -> Self {
        Self::from(self.hue, self.chroma, tone)
    }
}

/// Solves `(hue, chroma, tone)` into the closest in-gamut packed sRGB ARGB.
///
/// Uses exact intersection of the constant-luminance plane with the linear sRGB
/// cube `[0, 100]^3` to bracket the maximum achievable chroma at the target
/// CAM16 hue, and binary-searches CAM16 lightness `J` when the requested chroma
/// fits inside the gamut.
pub fn solve_to_argb(hue_degrees: f64, chroma: f64, lstar: f64) -> u32 {
    if chroma < 0.0001 || lstar < 0.0001 || lstar > 99.9999 {
        return argb_from_lstar(lstar.clamp(0.0, 100.0));
    }

    let target_hue = sanitize_degrees(hue_degrees);
    let target_y = y_from_lstar(lstar);
    let boundary = intersect_constant_y_cube(target_y);

    if boundary.len() < 3 {
        return argb_from_lstar(lstar.clamp(0.0, 100.0));
    }

    // Find the boundary edge whose CAM16 hue arc brackets `target_hue`, then
    // binary-search along it for the exact maximum-chroma in-gamut point.
    let mut best_edge = (boundary[0], boundary[1]);
    let mut found = false;
    for i in 0..boundary.len() {
        let a = boundary[i];
        let b = boundary[(i + 1) % boundary.len()];
        let ha = Cam16::from_linrgb(a).hue;
        let hb = Cam16::from_linrgb(b).hue;
        let span = sanitize_degrees(hb - ha);
        if span > 1e-6 && sanitize_degrees(target_hue - ha) <= span + 1e-6 {
            best_edge = (a, b);
            found = true;
            break;
        }
    }

    let p_max = if found {
        let (a, b) = best_edge;
        let ha = Cam16::from_linrgb(a).hue;
        let mut lo = 0.0_f64;
        let mut hi = 1.0_f64;
        for _ in 0..28 {
            let mid = 0.5 * (lo + hi);
            let p = [
                a[0] + (b[0] - a[0]) * mid,
                a[1] + (b[1] - a[1]) * mid,
                a[2] + (b[2] - a[2]) * mid,
            ];
            let hm = Cam16::from_linrgb(p).hue;
            let delta_m = (hm - ha + 540.0).rem_euclid(360.0) - 180.0;
            let delta_t = sanitize_degrees(target_hue - ha);
            if delta_m < delta_t {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        let t = 0.5 * (lo + hi);
        [
            a[0] + (b[0] - a[0]) * t,
            a[1] + (b[1] - a[1]) * t,
            a[2] + (b[2] - a[2]) * t,
        ]
    } else {
        // Fallback: pick vertex with smallest angular distance to target hue.
        let mut closest = boundary[0];
        let mut closest_diff = f64::MAX;
        for &v in &boundary {
            let hv = Cam16::from_linrgb(v).hue;
            let diff = super::math::difference_degrees(hv, target_hue);
            if diff < closest_diff {
                closest_diff = diff;
                closest = v;
            }
        }
        closest
    };

    let max_chroma = Cam16::from_linrgb(p_max).chroma;
    if chroma >= max_chroma - 1e-4 {
        return argb_from_linrgb(p_max);
    }

    // Requested chroma is inside the gamut boundary: solve for `J` such that
    // `y_from_linrgb(Cam16::jch_to_linrgb(J, chroma, target_hue)) == target_y`.
    let mut lo_j = 0.0_f64;
    let mut hi_j = 100.0_f64;
    let mut best_lin = p_max;
    for _ in 0..28 {
        let mid_j = 0.5 * (lo_j + hi_j);
        let lin = Cam16::jch_to_linrgb(mid_j, chroma, target_hue);
        let y = y_from_linrgb(lin);
        best_lin = lin;
        if y < target_y {
            lo_j = mid_j;
        } else {
            hi_j = mid_j;
        }
    }

    let in_gamut = best_lin
        .iter()
        .all(|&c| (-1e-3..=100.001).contains(&c));
    if in_gamut {
        argb_from_linrgb([
            best_lin[0].clamp(0.0, 100.0),
            best_lin[1].clamp(0.0, 100.0),
            best_lin[2].clamp(0.0, 100.0),
        ])
    } else {
        argb_from_linrgb(p_max)
    }
}

/// Intersects the constant-Y plane `w·lin = target_y` with the 12 edges of the
/// linear sRGB cube `[0, 100]^3`, returning deduplicated boundary vertices
/// sorted counterclockwise by CAM16 hue.
fn intersect_constant_y_cube(target_y: f64) -> Vec<[f64; 3]> {
    let w = SRGB_TO_XYZ[1];
    let mut pts: Vec<[f64; 3]> = Vec::with_capacity(6);

    // Helper: push point if it isn't a near-duplicate of an existing vertex.
    let mut push_unique = |p: [f64; 3]| {
        let dup = pts.iter().any(|q| {
            (p[0] - q[0]).abs() < 1e-5
                && (p[1] - q[1]).abs() < 1e-5
                && (p[2] - q[2]).abs() < 1e-5
        });
        if !dup {
            pts.push(p);
        }
    };

    // Vary each axis `0, 1, 2` while fixing the other two at `0.0` or `100.0`.
    for axis in 0..3 {
        let other1 = (axis + 1) % 3;
        let other2 = (axis + 2) % 3;
        for &v1 in &[0.0_f64, 100.0] {
            for &v2 in &[0.0_f64, 100.0] {
                let rem = target_y - w[other1] * v1 - w[other2] * v2;
                let val = rem / w[axis];
                if (-1e-6..=100.0 + 1e-6).contains(&val) {
                    let mut p = [0.0; 3];
                    p[axis] = val.clamp(0.0, 100.0);
                    p[other1] = v1;
                    p[other2] = v2;
                    push_unique(p);
                }
            }
        }
    }

    pts.sort_by(|&a, &b| {
        let ha = Cam16::from_linrgb(a).hue;
        let hb = Cam16::from_linrgb(b).hue;
        ha.partial_cmp(&hb).unwrap_or(std::cmp::Ordering::Equal)
    });

    pts
}

/// A tonal palette mapping any CIE L* tone (`0..=100`) to a color sharing a
/// consistent CAM16 hue and target chroma.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TonalPalette {
    hue: f64,
    chroma: f64,
    key_color: Hct,
}

impl TonalPalette {
    /// Creates a tonal palette from a CAM16 hue and chroma.
    pub fn from_hue_and_chroma(hue: f64, chroma: f64) -> Self {
        let hue = sanitize_degrees(hue);
        let chroma = chroma.max(0.0);
        let key_color = Hct::from(hue, chroma, 50.0);
        Self {
            hue,
            chroma,
            key_color,
        }
    }

    /// Creates a tonal palette anchored to the hue and chroma of `argb`.
    pub fn from_argb(argb: u32) -> Self {
        let hct = Hct::from_argb(argb);
        Self {
            hue: hct.hue,
            chroma: hct.chroma,
            key_color: hct,
        }
    }

    /// Creates a tonal palette anchored to an existing `Hct`.
    pub fn from_hct(hct: Hct) -> Self {
        Self {
            hue: hct.hue,
            chroma: hct.chroma,
            key_color: hct,
        }
    }

    #[inline]
    pub const fn hue(&self) -> f64 {
        self.hue
    }

    #[inline]
    pub const fn chroma(&self) -> f64 {
        self.chroma
    }

    #[inline]
    pub const fn key_color(&self) -> Hct {
        self.key_color
    }

    /// Returns the packed ARGB color at the requested integer tone (`0..=100`).
    #[inline]
    pub fn tone(&self, tone: i32) -> u32 {
        self.tone_f64(f64::from(tone))
    }

    /// Returns the packed ARGB color at the requested floating-point tone.
    #[inline]
    pub fn tone_f64(&self, tone: f64) -> u32 {
        solve_to_argb(self.hue, self.chroma, tone.clamp(0.0, 100.0))
    }

    /// Returns the `Hct` color at the requested tone.
    #[inline]
    pub fn get_hct(&self, tone: f64) -> Hct {
        Hct::from_argb(self.tone_f64(tone))
    }
}
