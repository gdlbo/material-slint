//! CAM16 color appearance model and viewing conditions.

use std::f64::consts::PI;

use super::math::{
    argb_from_xyz, lerp, matrix_multiply, sanitize_degrees, xyz_from_argb, y_from_lstar,
    WHITE_POINT_D65, XYZ_TO_SRGB,
};

const XYZ_TO_CAM16RGB: [[f64; 3]; 3] = [
    [0.401288, 0.650173, -0.051461],
    [-0.250268, 1.204414, 0.045854],
    [-0.002079, 0.048952, 0.953127],
];

const CAM16RGB_TO_XYZ: [[f64; 3]; 3] = [
    [1.86206786, -1.01125463, 0.14918677],
    [0.38752654, 0.62144744, -0.00897398],
    [-0.01584150, -0.03412294, 1.04996444],
];

/// Viewing conditions used by CAM16 forward and inverse transforms.
#[derive(Clone, Copy, Debug)]
pub struct ViewingConditions {
    pub n: f64,
    pub aw: f64,
    pub nbb: f64,
    pub ncb: f64,
    pub c: f64,
    pub n_c: f64,
    pub rgb_d: [f64; 3],
    pub fl: f64,
    pub f_l_root: f64,
    pub z: f64,
}

impl ViewingConditions {
    /// Standard sRGB viewing conditions (D65 white point, L* 50 background,
    /// average surround, partial chromatic adaptation).
    pub fn default_srgb() -> Self {
        Self::make(
            WHITE_POINT_D65,
            (200.0 / PI) * y_from_lstar(50.0) / 100.0,
            50.0,
            2.0,
            false,
        )
    }

    /// Constructs custom CAM16 viewing conditions.
    pub fn make(
        white_point: [f64; 3],
        adapting_luminance: f64,
        background_lstar: f64,
        surround: f64,
        discounting_illuminant: bool,
    ) -> Self {
        let background_lstar = background_lstar.max(0.1);
        let r_w = white_point[0] * XYZ_TO_CAM16RGB[0][0]
            + white_point[1] * XYZ_TO_CAM16RGB[0][1]
            + white_point[2] * XYZ_TO_CAM16RGB[0][2];
        let g_w = white_point[0] * XYZ_TO_CAM16RGB[1][0]
            + white_point[1] * XYZ_TO_CAM16RGB[1][1]
            + white_point[2] * XYZ_TO_CAM16RGB[1][2];
        let b_w = white_point[0] * XYZ_TO_CAM16RGB[2][0]
            + white_point[1] * XYZ_TO_CAM16RGB[2][1]
            + white_point[2] * XYZ_TO_CAM16RGB[2][2];

        let f = 0.8 + (surround / 10.0);
        let c = if f >= 0.9 {
            lerp(0.59, 0.69, (f - 0.9) * 10.0)
        } else {
            lerp(0.525, 0.59, (f - 0.8) * 10.0)
        };

        let mut d = if discounting_illuminant {
            1.0
        } else {
            f * (1.0 - (1.0 / 3.6) * ((-adapting_luminance - 42.0) / 92.0).exp())
        };
        d = d.clamp(0.0, 1.0);

        let n_c = f;
        let rgb_d = [
            d * (100.0 / r_w) + 1.0 - d,
            d * (100.0 / g_w) + 1.0 - d,
            d * (100.0 / b_w) + 1.0 - d,
        ];

        let k = 1.0 / (5.0 * adapting_luminance + 1.0);
        let k4 = k * k * k * k;
        let k4f = 1.0 - k4;
        let fl = (k4 * adapting_luminance)
            + (0.1 * k4f * k4f * (5.0 * adapting_luminance).cbrt());
        let n = y_from_lstar(background_lstar) / white_point[1];
        let z = 1.48 + n.sqrt();
        let nbb = 0.725 / n.powf(0.2);
        let ncb = nbb;

        let r_af = (fl * rgb_d[0] * r_w / 100.0).powf(0.42);
        let g_af = (fl * rgb_d[1] * g_w / 100.0).powf(0.42);
        let b_af = (fl * rgb_d[2] * b_w / 100.0).powf(0.42);

        let r_a = (400.0 * r_af) / (r_af + 27.13);
        let g_a = (400.0 * g_af) / (g_af + 27.13);
        let b_a = (400.0 * b_af) / (b_af + 27.13);

        let aw = ((2.0 * r_a) + g_a + (0.05 * b_a)) * nbb;

        Self {
            n,
            aw,
            nbb,
            ncb,
            c,
            n_c,
            rgb_d,
            fl,
            f_l_root: fl.powf(0.25),
            z,
        }
    }
}

impl Default for ViewingConditions {
    fn default() -> Self {
        Self::default_srgb()
    }
}

/// CAM16 perceptual color coordinates and CAM16-UCS (`jstar`, `astar`, `bstar`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cam16 {
    pub hue: f64,
    pub chroma: f64,
    pub j: f64,
    pub q: f64,
    pub m: f64,
    pub s: f64,
    pub jstar: f64,
    pub astar: f64,
    pub bstar: f64,
}

impl Cam16 {
    /// Computes CAM16 coordinates for a packed ARGB color under default sRGB
    /// viewing conditions.
    pub fn from_argb(argb: u32) -> Self {
        let [x, y, z] = xyz_from_argb(argb);
        Self::from_xyz_in_viewing_conditions(x, y, z, &ViewingConditions::default_srgb())
    }

    /// Computes CAM16 coordinates from linear sRGB (`0.0..=100.0`) under
    /// default sRGB viewing conditions.
    pub fn from_linrgb(linrgb: [f64; 3]) -> Self {
        let [x, y, z] = matrix_multiply(linrgb, super::math::SRGB_TO_XYZ);
        Self::from_xyz_in_viewing_conditions(x, y, z, &ViewingConditions::default_srgb())
    }

    /// Computes CAM16 coordinates from CIE XYZ under custom viewing conditions.
    pub fn from_xyz_in_viewing_conditions(
        x: f64,
        y: f64,
        z: f64,
        vc: &ViewingConditions,
    ) -> Self {
        let r_t = x * XYZ_TO_CAM16RGB[0][0]
            + y * XYZ_TO_CAM16RGB[0][1]
            + z * XYZ_TO_CAM16RGB[0][2];
        let g_t = x * XYZ_TO_CAM16RGB[1][0]
            + y * XYZ_TO_CAM16RGB[1][1]
            + z * XYZ_TO_CAM16RGB[1][2];
        let b_t = x * XYZ_TO_CAM16RGB[2][0]
            + y * XYZ_TO_CAM16RGB[2][1]
            + z * XYZ_TO_CAM16RGB[2][2];

        let r_d = vc.rgb_d[0] * r_t;
        let g_d = vc.rgb_d[1] * g_t;
        let b_d = vc.rgb_d[2] * b_t;

        let r_af = (vc.fl * r_d.abs() / 100.0).powf(0.42);
        let g_af = (vc.fl * g_d.abs() / 100.0).powf(0.42);
        let b_af = (vc.fl * b_d.abs() / 100.0).powf(0.42);

        let r_a = r_d.signum() * 400.0 * r_af / (r_af + 27.13);
        let g_a = g_d.signum() * 400.0 * g_af / (g_af + 27.13);
        let b_a = b_d.signum() * 400.0 * b_af / (b_af + 27.13);

        let a = (11.0 * r_a - 12.0 * g_a + b_a) / 11.0;
        let b = (r_a + g_a - 2.0 * b_a) / 9.0;
        let u = (20.0 * r_a + 20.0 * g_a + 21.0 * b_a) / 20.0;
        let p2 = (40.0 * r_a + 20.0 * g_a + b_a) / 20.0;

        let atan_degrees = b.atan2(a).to_degrees();
        let hue = sanitize_degrees(atan_degrees);
        let hue_radians = hue.to_radians();

        let ac = p2 * vc.nbb;
        let j = if vc.aw > 0.0 && ac > 0.0 {
            100.0 * (ac / vc.aw).powf(vc.c * vc.z)
        } else {
            0.0
        };
        let q = (4.0 / vc.c) * (j / 100.0).sqrt() * (vc.aw + 4.0) * vc.f_l_root;

        let hue_prime = if hue < 20.14 { hue + 360.0 } else { hue };
        let e_hue = 0.25 * ((hue_prime.to_radians() + 2.0).cos() + 3.8);
        let p1 = (50000.0 / 13.0) * e_hue * vc.n_c * vc.ncb;
        let t = p1 * a.hypot(b) / (u + 0.305);
        let alpha = t.powf(0.9) * (1.64 - 0.29_f64.powf(vc.n)).powf(0.73);

        let c = alpha * (j / 100.0).sqrt();
        let m = c * vc.f_l_root;
        let s = 50.0 * ((alpha * vc.c) / (vc.aw + 4.0)).sqrt();

        let jstar = (1.0 + 100.0 * 0.007) * j / (1.0 + 0.007 * j);
        let mstar = (1.0 + 0.0228 * m).ln() / 0.0228;
        let astar = mstar * hue_radians.cos();
        let bstar = mstar * hue_radians.sin();

        Self {
            hue,
            chroma: c,
            j,
            q,
            m,
            s,
            jstar,
            astar,
            bstar,
        }
    }

    /// Creates a `Cam16` from CAM16-UCS coordinates under default viewing
    /// conditions.
    pub fn from_ucs(jstar: f64, astar: f64, bstar: f64) -> Self {
        let vc = ViewingConditions::default_srgb();
        let m = astar.hypot(bstar);
        let m_unscaled = (m * 0.0228).exp_m1() / 0.0228;
        let c = m_unscaled / vc.f_l_root;
        let h = sanitize_degrees(bstar.atan2(astar).to_degrees());
        let j = jstar / (1.0 - (jstar - 100.0) * 0.007);
        let [x, y, z] = Self::jch_to_xyz(j, c, h, &vc);
        Self::from_xyz_in_viewing_conditions(x, y, z, &vc)
    }

    /// Inverse CAM16 transform from `(J, C, h)` to CIE XYZ (D65).
    pub fn jch_to_xyz(j: f64, c: f64, h: f64, vc: &ViewingConditions) -> [f64; 3] {
        if j <= 0.0 {
            return [0.0, 0.0, 0.0];
        }
        let alpha = if c == 0.0 {
            0.0
        } else {
            c / (j / 100.0).sqrt()
        };
        let t = (alpha / (1.64 - 0.29_f64.powf(vc.n)).powf(0.73)).powf(1.0 / 0.9);
        let h_rad = h.to_radians();
        let e_hue = 0.25 * ((h_rad + 2.0).cos() + 3.8);
        let ac = vc.aw * (j / 100.0).powf(1.0 / (vc.c * vc.z));
        let p1 = e_hue * (50000.0 / 13.0) * vc.n_c * vc.ncb;
        let p2 = ac / vc.nbb;

        let h_sin = h_rad.sin();
        let h_cos = h_rad.cos();

        let gamma = 23.0 * (p2 + 0.305) * t / (23.0 * p1 + 11.0 * t * h_cos + 108.0 * t * h_sin);
        let a = gamma * h_cos;
        let b = gamma * h_sin;

        let r_a = (460.0 * p2 + 451.0 * a + 288.0 * b) / 1403.0;
        let g_a = (460.0 * p2 - 891.0 * a - 261.0 * b) / 1403.0;
        let b_a = (460.0 * p2 - 220.0 * a - 6300.0 * b) / 1403.0;

        let inv_adapt = |v_a: f64, d: f64| {
            let abs_v = v_a.abs();
            let base = (27.13 * abs_v / (400.0 - abs_v).max(1e-9)).max(0.0);
            let v_c = v_a.signum() * (100.0 / vc.fl) * base.powf(1.0 / 0.42);
            v_c / d
        };

        let r_f = inv_adapt(r_a, vc.rgb_d[0]);
        let g_f = inv_adapt(g_a, vc.rgb_d[1]);
        let b_f = inv_adapt(b_a, vc.rgb_d[2]);

        matrix_multiply([r_f, g_f, b_f], CAM16RGB_TO_XYZ)
    }

    /// Inverse CAM16 transform from `(J, C, h)` to linear sRGB (`0.0..=100.0`)
    /// under default sRGB viewing conditions.
    pub fn jch_to_linrgb(j: f64, c: f64, h: f64) -> [f64; 3] {
        let vc = ViewingConditions::default_srgb();
        let xyz = Self::jch_to_xyz(j, c, h, &vc);
        matrix_multiply(xyz, XYZ_TO_SRGB)
    }

    /// Converts this color back to packed ARGB under default viewing conditions.
    pub fn to_argb(&self) -> u32 {
        let vc = ViewingConditions::default_srgb();
        let [x, y, z] = Self::jch_to_xyz(self.j, self.chroma, self.hue, &vc);
        argb_from_xyz(x, y, z)
    }

    /// Perceptual Euclidean distance in CAM16-UCS space.
    pub fn distance(&self, other: &Self) -> f64 {
        let d_j = self.jstar - other.jstar;
        let d_a = self.astar - other.astar;
        let d_b = self.bstar - other.bstar;
        let d_e_prime = (d_j * d_j + d_a * d_a + d_b * d_b).sqrt();
        1.41 * d_e_prime.powf(0.63)
    }
}
