//! Material 3 Expressive runtime helpers for Slint desktop and Android apps.
//!
//! Register the `@material` Slint UI library via `material-slint-build` in your
//! `build.rs`, then use the types in this crate for theme modes, semantic
//! haptics, Android 12+ Material You dynamic palettes, and predictive back
//! gesture wiring.

#[cfg(feature = "android")]
pub mod android;

#[cfg(feature = "scheme")]
pub mod color;

#[cfg(feature = "scheme")]
pub mod scheme;

#[cfg(feature = "scheme")]
pub use color::{Cam16, ContrastCurve, Hct, TonalPalette};

#[cfg(feature = "scheme")]
pub use scheme::{
    ColorSpecVersion, ContrastLevel, DynamicScheme, MaterialColorScheme, SchemeConfig,
    SchemeVariant,
};

/// Material 3 Adaptive window width classes (dp / logical px).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum WindowWidthClass {
    /// `< 600`
    Compact,
    /// `600..840`
    Medium,
    /// `840..1200`
    Expanded,
    /// `1200..1600`
    Large,
    /// `>= 1600`
    ExtraLarge,
}

impl WindowWidthClass {
    pub fn from_width(width: f32) -> Self {
        if width < 600.0 {
            Self::Compact
        } else if width < 840.0 {
            Self::Medium
        } else if width < 1200.0 {
            Self::Expanded
        } else if width < 1600.0 {
            Self::Large
        } else {
            Self::ExtraLarge
        }
    }
}

/// Material 3 Adaptive window height classes (dp / logical px).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum WindowHeightClass {
    /// `< 480`
    Compact,
    /// `480..900`
    Medium,
    /// `>= 900`
    Expanded,
}

impl WindowHeightClass {
    pub fn from_height(height: f32) -> Self {
        if height < 480.0 {
            Self::Compact
        } else if height < 900.0 {
            Self::Medium
        } else {
            Self::Expanded
        }
    }
}

/// Theme mode matching `M3Theme.mode` in `@material`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
#[repr(i32)]
pub enum ThemeMode {
    #[default]
    System = 0,
    Light = 1,
    Dark = 2,
}

impl ThemeMode {
    pub fn from_i32(value: i32) -> Self {
        match value {
            1 => Self::Light,
            2 => Self::Dark,
            _ => Self::System,
        }
    }

    pub const fn as_i32(self) -> i32 {
        self as i32
    }

    pub const fn is_dark(self, system_dark: bool) -> bool {
        match self {
            Self::System => system_dark,
            Self::Light => false,
            Self::Dark => true,
        }
    }
}

/// Semantic haptic feedback kinds matching `M3Haptics.perform(int)`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum HapticKind {
    Tick = 0,
    Confirm = 1,
    Segment = 2,
    ToggleOn = 3,
    ToggleOff = 4,
    Reject = 5,
    GestureThreshold = 6,
}

impl HapticKind {
    pub fn from_i32(value: i32) -> Option<Self> {
        match value {
            0 => Some(Self::Tick),
            1 => Some(Self::Confirm),
            2 => Some(Self::Segment),
            3 => Some(Self::ToggleOn),
            4 => Some(Self::ToggleOff),
            5 => Some(Self::Reject),
            6 => Some(Self::GestureThreshold),
            _ => None,
        }
    }

    pub const fn as_i32(self) -> i32 {
        self as i32
    }
}

/// Screen edge where a predictive back swipe began, matching `M3BackGesture.edge`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum BackEdge {
    Left = 0,
    Right = 1,
}

impl BackEdge {
    pub fn from_i32(value: i32) -> Self {
        match value {
            1 => Self::Right,
            _ => Self::Left,
        }
    }

    pub const fn as_i32(self) -> i32 {
        self as i32
    }
}

/// Android 12+ Material You tonal palette encoded as 40 ARGB colors in the
/// order consumed by `M3Theme.system-accents`:
///
/// - `0..14`: light/dark accent pairs (primary, on-primary, primary-container,
///   on-primary-container, secondary-container, on-secondary-container,
///   secondary)
/// - `14..27`: `neutral1` ramp, HCT tone 100 down to 0
/// - `27..40`: `neutral2` (neutral-variant) ramp, HCT tone 100 down to 0
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DynamicPalette([u32; Self::PALETTE_LEN]);

impl DynamicPalette {
    pub const PALETTE_LEN: usize = 40;
    /// Channel-spread threshold below which a primary accent is considered
    /// monochrome / low-chroma so apps can preserve brand contrast.
    pub const LOW_CHROMA_SPREAD: i32 = 28;

    pub fn from_argb_slice(colors: &[u32]) -> Option<Self> {
        let array: [u32; Self::PALETTE_LEN] = colors.try_into().ok()?;
        Some(Self(array))
    }

    pub fn from_argb_array(colors: [u32; Self::PALETTE_LEN]) -> Self {
        Self(colors)
    }

    pub fn as_argb(&self) -> &[u32; Self::PALETTE_LEN] {
        &self.0
    }

    /// Returns `true` when the light primary accent (index 0) has low chroma,
    /// typical of monochrome wallpapers.
    pub fn is_low_chroma(&self) -> bool {
        let argb = self.0[0];
        let r = ((argb >> 16) & 0xFF) as i32;
        let g = ((argb >> 8) & 0xFF) as i32;
        let b = (argb & 0xFF) as i32;
        r.max(g).max(b) - r.min(g).min(b) < Self::LOW_CHROMA_SPREAD
    }

    /// Converts all 40 ARGB entries to `slint::Color`.
    #[cfg(feature = "slint-runtime")]
    pub fn to_slint_colors(&self) -> Vec<slint::Color> {
        self.0
            .iter()
            .map(|&argb| slint::Color::from_argb_encoded(argb))
            .collect()
    }
}

/// Desktop platform defaults.
pub mod desktop {
    /// Returns the preferred monospace font family for `M3Type.code-family`.
    pub const fn default_code_font_family() -> &'static str {
        if cfg!(windows) {
            "Consolas"
        } else {
            "monospace"
        }
    }
}
