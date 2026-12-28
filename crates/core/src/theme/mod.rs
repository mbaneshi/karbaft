//! Rangnameh derivation (FD-27, ADR 0021): the one function that turns a
//! site's theme choices into every semantic token, in light and dark, plus
//! the four band colour schemes. Three consumers read it: the public
//! renderer, the CI contrast gate (a cargo test over every preset) and the
//! dashboard's live verdict (`POST /v1/theme/derive`).
//!
//! The owner's exact colours are kept where they are brand fills (the
//! inverse surface in light mode, the brand band, the accent fill); every
//! shade the platform derives (text, tints, dark-mode variants, text on a
//! colour, edges, focus) is adjusted in OKLCH lightness until it passes
//! WCAG AA against every surface it sits on. A choice is refused only when
//! an exact colour cannot serve its role at all; the refusal names the
//! pair, the ratio and the nearest passing colour.
//!
//! Versioned: a site stores the `derivation_version` it was published with,
//! and [`derive`] keeps every released version reproducible.

pub mod color;
mod derive;
pub mod finding;
pub mod free;
pub mod palette;
mod presets;
pub mod readable;
pub mod scale;
pub mod see_through;

pub use color::{Oklch, Rgb, contrast, shown as shown_ratio};
pub use derive::{
    Band, Check, DeriveError, Derived, Mode, ModeTokens, PAIRS, Refusal, css_name, derive,
};
pub use presets::{PRESETS, Preset, preset};

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// The derivation every new or re-saved theme gets.
pub const CURRENT_DERIVATION: u32 = 1;

// Each choice below is a preset over the scales (ADR 0035): its serde id
// selects a row of `design/tokens/site-scales.json`. They carry no `///`
// comments, because schemars would then write a description, or a `oneOf`
// of `const` values instead of the `enum` the settings form reads; the
// labels (`x-labels`, in `enum` order) are the form's.

// The type pair: heading and body faces from the vendored set
// (`themes/default/static/FONTS.md`). A page loads only its pair's faces.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
#[schemars(inline, extend("x-labels" = [
    "وزیرمتن", "وزیرمتن با تیتر پررنگ", "وزیرمتن با فونت دستگاه", "مرکزی (نسخ، رسمی)",
    "استعداد (ساده و امروزی)", "تیتر لاله‌زار با متن وزیرمتن"
]))]
pub enum TypePair {
    // Vazirmatn for headings (800) and body.
    #[default]
    Vazirmatn,
    // Vazirmatn black (900) headings, Vazirmatn body.
    VazirmatnDisplay,
    // Vazirmatn bold (700) headings, the system face for body text.
    VazirmatnSystem,
    // Markazi Text, a naskh text face, for headings (700) and body.
    Markazi,
    // Estedad, a sans with another skeleton, for headings (800) and body.
    Estedad,
    // Lalezar display headings (its one weight), Vazirmatn body.
    LalezarVazirmatn,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
#[schemars(inline, extend("x-labels" = ["تیز", "نرم", "گرد"]))]
pub enum Roundness {
    Sharp,
    #[default]
    Soft,
    Round,
}

impl Roundness {
    /// The control radius in px, also the v1 → v2 migration's scale.
    pub const fn control_px(self) -> u32 {
        match self {
            Roundness::Sharp => 2,
            Roundness::Soft => 8,
            Roundness::Round => 24,
        }
    }

    /// The step nearest to a v1 `radius` in px (a tie goes to the less round step).
    pub fn nearest(px: f64) -> Roundness {
        [Roundness::Sharp, Roundness::Soft, Roundness::Round]
            .into_iter()
            .min_by(|a, b| {
                let da = (f64::from(a.control_px()) - px).abs();
                let db = (f64::from(b.control_px()) - px).abs();
                da.total_cmp(&db).then(a.control_px().cmp(&b.control_px()))
            })
            .unwrap_or_default()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
#[schemars(inline, extend("x-labels" = ["جمع‌وجور", "راحت"]))]
pub enum Density {
    Compact,
    #[default]
    Comfortable,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
#[schemars(inline, extend("x-labels" = ["بدون حرکت", "ملایم", "پرجنب‌وجوش"]))]
pub enum Motion {
    None,
    #[default]
    Subtle,
    Expressive,
}

/// Everything the derivation reads, colours already resolved from a preset
/// or the owner's custom pair.
#[derive(Debug, Clone, PartialEq)]
pub struct Input {
    pub primary: Rgb,
    pub accent: Rgb,
    pub type_pair: TypePair,
    pub roundness: Roundness,
    pub density: Density,
    pub motion: Motion,
    /// The site's own step values, applied over the choices' rows.
    pub scales: scale::ScaleValues,
    /// A face id that replaces the pair's heading face.
    pub heading_face: Option<String>,
    /// A face id that replaces the pair's body face.
    pub body_face: Option<String>,
    /// The site's own palette: its ground, tones and blends.
    pub palette: palette::Palette,
    pub version: u32,
}

impl Input {
    /// The default choices with these colours, at the current version.
    pub fn with_colors(primary: Rgb, accent: Rgb) -> Input {
        Input {
            primary,
            accent,
            type_pair: TypePair::default(),
            roundness: Roundness::default(),
            density: Density::default(),
            motion: Motion::default(),
            scales: scale::ScaleValues::default(),
            heading_face: None,
            body_face: None,
            palette: palette::Palette::default(),
            version: CURRENT_DERIVATION,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nearest_roundness() {
        assert_eq!(Roundness::nearest(0.0), Roundness::Sharp);
        assert_eq!(Roundness::nearest(5.0), Roundness::Sharp);
        assert_eq!(Roundness::nearest(6.0), Roundness::Soft);
        assert_eq!(Roundness::nearest(8.0), Roundness::Soft);
        assert_eq!(Roundness::nearest(16.0), Roundness::Soft);
        assert_eq!(Roundness::nearest(17.0), Roundness::Round);
        assert_eq!(Roundness::nearest(32.0), Roundness::Round);
    }
}
