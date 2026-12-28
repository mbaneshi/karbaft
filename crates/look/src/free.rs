//! What a style key may hold beyond a named step. Here first: the theme's roles.

use serde::{Deserialize, Serialize};

/// A colour of the site's theme, which follows the look and the mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Role {
    #[serde(rename = "surface.page")]
    SurfacePage,
    #[serde(rename = "surface.raised")]
    SurfaceRaised,
    #[serde(rename = "surface.sunken")]
    SurfaceSunken,
    #[serde(rename = "surface.inverse")]
    SurfaceInverse,
    #[serde(rename = "text.default")]
    TextDefault,
    #[serde(rename = "text.muted")]
    TextMuted,
    #[serde(rename = "text.brand")]
    TextBrand,
    #[serde(rename = "accent.default")]
    AccentDefault,
}
