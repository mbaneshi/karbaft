//! Whether text reads on the veil of a box with a picture, and the nearest
//! value that passes.

use crate::color::Rgb;
use crate::finding::Nearest;
use crate::free::Role;
use crate::see_through::{reads, worst_contrast};

/// The veil's steps and opacities, weakest first, as the server draws them.
pub const VEILS: [(&str, u8); 2] = [("soft", 140), ("strong", 191)];

/// WCAG AA for text.
pub const NEEDED: f64 = 4.5;

/// The lowest contrast of a text over any picture. `grounds` gives, for a
/// role, the (text, veil) colours of every scheme it is shown in.
fn lowest(text: Role, alpha: u8, grounds: &dyn Fn(Role) -> Vec<(Rgb, Rgb)>) -> f64 {
    let pairs = grounds(text);
    if pairs.is_empty() {
        return 1.0;
    }
    pairs
        .iter()
        .map(|&(fg, veil)| worst_contrast(fg, veil, alpha))
        .fold(f64::INFINITY, f64::min)
}

/// `text` on the veil step `veil`: `None` when it reads, else what was measured
/// and the nearest value that passes.
pub fn on_veil(
    text: Role,
    veil: &str,
    grounds: &dyn Fn(Role) -> Vec<(Rgb, Rgb)>,
) -> Option<(f64, Option<Nearest>)> {
    let at = VEILS.iter().position(|(name, _)| *name == veil)?;
    let measured = lowest(text, VEILS[at].1, grounds);
    if reads(measured, NEEDED) {
        return None;
    }
    let stronger = VEILS[at + 1..]
        .iter()
        .find(|(_, a)| reads(lowest(text, *a, grounds), NEEDED))
        .map(|(name, _)| Nearest::Veil(name));
    let colour = || {
        reads(
            lowest(Role::TextDefault, VEILS[at].1.max(VEILS[1].1), grounds),
            NEEDED,
        )
        .then_some(Nearest::Text(Role::TextDefault))
    };
    Some((measured, stronger.or_else(colour)))
}
