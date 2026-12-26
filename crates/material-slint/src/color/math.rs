//! Color space conversion and angular math primitives.

/// D65 reference white point (CIE XYZ).
pub const WHITE_POINT_D65: [f64; 3] = [95.047, 100.0, 108.883];

/// Linear sRGB (`0..=100`) to CIE XYZ (D65) matrix.
pub const SRGB_TO_XYZ: [[f64; 3]; 3] = [
    [0.41233895, 0.35762064, 0.18051042],
    [0.2126, 0.7152, 0.0722],
    [0.01932141, 0.11916382, 0.95034478],
];

/// CIE XYZ (D65) to linear sRGB (`0..=100`) matrix.
pub const XYZ_TO_SRGB: [[f64; 3]; 3] = [
    [3.2413774792388685, -1.5376652402851851, -0.49885366846268053],
    [-0.9691452513005321, 1.8758853451067872, 0.04156585616912061],
    [0.05562093689691305, -0.20395524564742123, 1.0571799111220335],
];

/// Packs opaque 8-bit RGB channels into `0xFFRRGGBB`.
#[inline]
pub const fn argb_from_rgb(red: u8, green: u8, blue: u8) -> u32 {
    0xFF00_0000 | ((red as u32) << 16) | ((green as u32) << 8) | (blue as u32)
}

#[inline]
pub const fn red_from_argb(argb: u32) -> u8 {
    ((argb >> 16) & 0xFF) as u8
}

#[inline]
pub const fn green_from_argb(argb: u32) -> u8 {
    ((argb >> 8) & 0xFF) as u8
}

#[inline]
pub const fn blue_from_argb(argb: u32) -> u8 {
    (argb & 0xFF) as u8
}

/// Converts an 8-bit sRGB channel (`0..=255`) to linear light (`0.0..=100.0`).
#[inline]
pub fn linearized(rgb_component: u8) -> f64 {
    let normalized = f64::from(rgb_component) / 255.0;
    if normalized <= 0.040449936 {
        normalized / 12.92 * 100.0
    } else {
        ((normalized + 0.055) / 1.055).powf(2.4) * 100.0
    }
}

/// Converts a linear light component (`0.0..=100.0`) to an 8-bit sRGB channel.
#[inline]
pub fn delinearized(rgb_component: f64) -> u8 {
    let normalized = rgb_component / 100.0;
    let delinearized = if normalized <= 0.0031308 {
        normalized * 12.92
    } else {
        1.055 * normalized.powf(1.0 / 2.4) - 0.055
    };
    (delinearized * 255.0).round().clamp(0.0, 255.0) as u8
}

/// Converts linear sRGB (`0.0..=100.0` per channel) to packed ARGB.
#[inline]
pub fn argb_from_linrgb(linrgb: [f64; 3]) -> u32 {
    argb_from_rgb(
        delinearized(linrgb[0]),
        delinearized(linrgb[1]),
        delinearized(linrgb[2]),
    )
}

/// Converts packed ARGB to linear sRGB (`0.0..=100.0` per channel).
#[inline]
pub fn linrgb_from_argb(argb: u32) -> [f64; 3] {
    [
        linearized(red_from_argb(argb)),
        linearized(green_from_argb(argb)),
        linearized(blue_from_argb(argb)),
    ]
}

/// Relative luminance `Y` (`0.0..=100.0`) from linear sRGB (`0.0..=100.0`).
#[inline]
pub fn y_from_linrgb(linrgb: [f64; 3]) -> f64 {
    SRGB_TO_XYZ[1][0] * linrgb[0]
        + SRGB_TO_XYZ[1][1] * linrgb[1]
        + SRGB_TO_XYZ[1][2] * linrgb[2]
}

/// Converts packed ARGB to CIE XYZ (D65).
#[inline]
pub fn xyz_from_argb(argb: u32) -> [f64; 3] {
    matrix_multiply(linrgb_from_argb(argb), SRGB_TO_XYZ)
}

/// Converts CIE XYZ (D65) to packed ARGB (clamped to sRGB gamut).
#[inline]
pub fn argb_from_xyz(x: f64, y: f64, z: f64) -> u32 {
    argb_from_linrgb(matrix_multiply([x, y, z], XYZ_TO_SRGB))
}

/// Converts CIE `L*` (`0.0..=100.0`) to relative luminance `Y` (`0.0..=100.0`).
#[inline]
pub fn y_from_lstar(lstar: f64) -> f64 {
    100.0 * lab_invf((lstar + 16.0) / 116.0)
}

/// Converts relative luminance `Y` (`0.0..=100.0`) to CIE `L*` (`0.0..=100.0`).
#[inline]
pub fn lstar_from_y(y: f64) -> f64 {
    116.0 * lab_f(y / 100.0) - 16.0
}

/// Converts packed ARGB to CIE `L*` (`0.0..=100.0`).
#[inline]
pub fn lstar_from_argb(argb: u32) -> f64 {
    lstar_from_y(xyz_from_argb(argb)[1])
}

/// Converts a grayscale CIE `L*` tone (`0.0..=100.0`) to packed ARGB.
#[inline]
pub fn argb_from_lstar(lstar: f64) -> u32 {
    let y = y_from_lstar(lstar);
    let component = delinearized(y);
    argb_from_rgb(component, component, component)
}

#[inline]
fn lab_f(t: f64) -> f64 {
    const E: f64 = 216.0 / 24389.0;
    const KAPPA: f64 = 24389.0 / 27.0;
    if t > E {
        t.cbrt()
    } else {
        (KAPPA * t + 16.0) / 116.0
    }
}

#[inline]
fn lab_invf(ft: f64) -> f64 {
    const E: f64 = 216.0 / 24389.0;
    const KAPPA: f64 = 24389.0 / 27.0;
    let ft3 = ft * ft * ft;
    if ft3 > E {
        ft3
    } else {
        (116.0 * ft - 16.0) / KAPPA
    }
}

/// Normalizes an angle in degrees to `[0.0, 360.0)`.
#[inline]
pub fn sanitize_degrees(degrees: f64) -> f64 {
    let d = degrees.rem_euclid(360.0);
    if d >= 360.0 {
        0.0
    } else {
        d
    }
}

/// Shortest angular distance between two degree angles (`0.0..=180.0`).
#[inline]
pub fn difference_degrees(a: f64, b: f64) -> f64 {
    180.0 - ((a - b).abs() - 180.0).abs()
}

/// Sign (`1.0` or `-1.0`) indicating the shortest rotation from `from` to `to`.
#[inline]
pub fn rotation_direction(from: f64, to: f64) -> f64 {
    let increasing_difference = sanitize_degrees(to - from);
    if increasing_difference <= 180.0 {
        1.0
    } else {
        -1.0
    }
}

/// Linear interpolation between `start` and `stop`.
#[inline]
pub fn lerp(start: f64, stop: f64, amount: f64) -> f64 {
    (1.0 - amount) * start + amount * stop
}

/// Multiplies a 3-element row vector by a 3×3 matrix.
#[inline]
pub fn matrix_multiply(row: [f64; 3], matrix: [[f64; 3]; 3]) -> [f64; 3] {
    [
        row[0] * matrix[0][0] + row[1] * matrix[0][1] + row[2] * matrix[0][2],
        row[0] * matrix[1][0] + row[1] * matrix[1][1] + row[2] * matrix[1][2],
        row[0] * matrix[2][0] + row[1] * matrix[2][1] + row[2] * matrix[2][2],
    ]
}
