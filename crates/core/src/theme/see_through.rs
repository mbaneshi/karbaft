//! See-through surfaces (glass, layers): whether text reads on one over the
//! worst ground, from the colours alone. A browser paints `a·surface +
//! (1−a)·ground` per channel, so every ground (a photo, a gradient, a video,
//! blurred or not) lands between the surface over black and over white.
//! This measures; what a failed measure does is not decided here.

use super::color::{Oklch, Rgb, contrast};
use super::free::{Colour, Lch};
use super::{Mode, ModeTokens};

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

/// A free colour as it is painted in `mode`: the hex Rust writes and its
/// opacity. `None` for a role the scheme does not define.
pub fn seen(colour: Colour, mode: Mode, tokens: &ModeTokens) -> Option<(Rgb, u8)> {
    match colour {
        Colour::Paint(paint) => {
            let Lch { l, c, h, a } = match mode {
                Mode::Light => paint.light,
                Mode::Dark => paint.dark,
            };
            let rgb = Oklch::new(l.get(), c.get(), h.get()).to_rgb();
            Some((rgb, (a.get() * 255.0).round() as u8))
        }
        Colour::Role { role } => {
            let name = serde_json::to_value(role).ok()?;
            let token = format!("color.{}", name.as_str()?);
            tokens.colors.get(token.as_str()).map(|&rgb| (rgb, 255))
        }
    }
}

/// The lowest contrast `text` can have along a gradient, `stops` in their
/// order as `(colour, alpha)`, over any ground. A browser mixes in sRGB, each
/// end weighted by its opacity, so the CSS must give the stops as hex: given
/// as `oklch()` they would mix through other colours. Where a stop stands
/// changes which colour is where, not which colours there are.
pub fn gradient_contrast(text: Rgb, stops: &[(Rgb, u8)]) -> f64 {
    let mut worst = f64::INFINITY;
    for pair in stops.windows(2) {
        let ((from, a), (to, b)) = (pair[0], pair[1]);
        for k in 0..=255u32 {
            let (near, far) = (u32::from(a) * (255 - k), u32::from(b) * k);
            let weight = near + far;
            let mix = |x: u8, y: u8| {
                let sum = u32::from(x) * near + u32::from(y) * far;
                (sum + weight / 2).checked_div(weight).unwrap_or(0) as u8
            };
            let colour = Rgb(mix(from.0, to.0), mix(from.1, to.1), mix(from.2, to.2));
            let alpha = ((weight + 127) / 255) as u8;
            worst = worst.min(worst_contrast(text, colour, alpha));
        }
    }
    worst
}
