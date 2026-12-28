//! See-through surfaces (glass, layers): whether text reads on one over the
//! worst ground, from the colours alone. A browser paints `a·surface +
//! (1−a)·ground` per channel, so every ground (a photo, a gradient, a video,
//! blurred or not) lands between the surface over black and over white.
//! This measures; what a failed measure does is not decided here.

use super::color::{Rgb, contrast};

/// The lowest contrast `text` can have on `surface` at `alpha` (0 clear, 255
/// opaque), whatever lies behind. 1 when some ground can match the text.
pub fn worst_contrast(text: Rgb, surface: Rgb, alpha: u8) -> f64 {
    let a = u32::from(alpha);
    let part = |s: u8| u32::from(s) * a;
    // Rounded outwards, so a browser's rounding cannot be worse.
    let low = |s: u8| (part(s) / 255) as u8;
    let high = |s: u8| (part(s) + (255 - a) * 255).div_ceil(255) as u8;
    let darkest = Rgb(low(surface.0), low(surface.1), low(surface.2));
    let lightest = Rgb(high(surface.0), high(surface.1), high(surface.2));
    if (darkest.luminance()..=lightest.luminance()).contains(&text.luminance()) && alpha < 255 {
        return 1.0;
    }
    contrast(text, darkest).min(contrast(text, lightest))
}

/// The most see-through `surface` may be and still give `min`, or `None` when
/// the pair fails even opaque.
pub fn least_alpha(text: Rgb, surface: Rgb, min: f64) -> Option<u8> {
    // The grounds reachable at a higher alpha are among those of a lower one,
    // so the first alpha that passes is the least.
    (0..=255).find(|&a| worst_contrast(text, surface, a) >= min)
}
