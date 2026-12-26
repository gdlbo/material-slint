//! Built-in pure-Rust HCT/CAM16 dynamic color engine.
//!
//! Provides CAM16, HCT (with exact constant-luminance sRGB gamut clamping),
//! WCAG contrast curves, dislike fixing, and semantic harmonization.

pub mod blend;
pub mod cam16;
pub mod contrast;
pub mod dislike;
pub mod hct;
pub mod math;

pub use cam16::{Cam16, ViewingConditions};
pub use contrast::ContrastCurve;
pub use hct::{Hct, TonalPalette};
