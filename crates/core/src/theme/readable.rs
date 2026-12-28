//! A page whose text does not read is not saved (the founder, 28 December
//! 2026, point 11 of `UI_ENGINE.md`): the refusal names the nearest value that
//! passes, and only what is added or changed is measured. Today the one stored
//! thing that can fail is the veil of a box with a picture.

use super::free::Role;
use super::see_through::worst_contrast;
use super::{Band, Derived, Mode};
use serde::Serialize;
use serde_json::Value;
use std::collections::HashSet;

/// The veil's steps and opacities, weakest first, as the server draws them.
pub const VEILS: [(&str, u8); 2] = [("soft", 140), ("strong", 191)];

/// WCAG AA for text.
const NEEDED: f64 = 4.5;

/// The nearest value that passes: a stronger veil, or else a text colour.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Offer {
    Veil(&'static str),
    Text(Role),
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Finding {
    /// A pointer into the record's data.
    pub at: String,
    pub measured: f64,
    pub needed: f64,
    pub offer: Option<Offer>,
}

/// The lowest contrast of `text` on a veil over any picture, in both modes of
/// the veil's band (the inverse one, which a box with a picture must have).
fn lowest(text: Role, alpha: u8, look: &Derived) -> f64 {
    let token = match serde_json::to_value(text) {
        Ok(Value::String(name)) => format!("color.{name}"),
        _ => return 1.0,
    };
    Mode::ALL
        .iter()
        .filter_map(|&mode| {
            let t = &look.bands.get(&(Band::Inverse, mode))?.colors;
            let (fg, veil) = (t.get(token.as_str())?, t.get("color.surface.page")?);
            Some(worst_contrast(*fg, *veil, alpha))
        })
        .fold(f64::INFINITY, f64::min)
}

/// `text` on the veil step `veil`: `None` when it reads, else what was measured
/// and the nearest value that passes.
pub fn on_veil(text: Role, veil: &str, look: &Derived) -> Option<(f64, Option<Offer>)> {
    let at = VEILS.iter().position(|(name, _)| *name == veil)?;
    let measured = lowest(text, VEILS[at].1, look);
    if measured >= NEEDED {
        return None;
    }
    let stronger = VEILS[at + 1..]
        .iter()
        .find(|(_, a)| lowest(text, *a, look) >= NEEDED)
        .map(|(name, _)| Offer::Veil(name));
    let colour = || {
        (lowest(Role::TextDefault, VEILS[at].1.max(VEILS[1].1), look) >= NEEDED)
            .then_some(Offer::Text(Role::TextDefault))
    };
    Some((measured, stronger.or_else(colour)))
}

/// Every box with a picture and a veil, as `(pointer, block id, veil)`.
fn veiled<'a>(v: &'a Value, at: &str, out: &mut Vec<(String, &'a str, &'a str)>) {
    match v {
        Value::Object(o) => {
            let picture = v["props"]["backdrop"]
                .as_str()
                .is_some_and(|p| !p.is_empty());
            if let Some(veil) = v["style"]["scrim"].as_str().filter(|_| picture) {
                let id = v["id"].as_str().unwrap_or("");
                out.push((format!("{at}/style/scrim"), id, veil));
            }
            for (key, x) in o {
                veiled(x, &format!("{at}/{key}"), out);
            }
        }
        Value::Array(a) => {
            for (i, x) in a.iter().enumerate() {
                veiled(x, &format!("{at}/{i}"), out);
            }
        }
        _ => {}
    }
}

/// What `after` adds or changes and may not be saved. Nothing an earlier
/// state of the page (`stored`) holds is measured again.
pub fn unreadable<'a>(
    after: &Value,
    stored: impl IntoIterator<Item = &'a Value>,
    look: &Derived,
) -> Vec<Finding> {
    let mut old = vec![];
    for page in stored {
        veiled(page, "", &mut old);
    }
    let old: HashSet<(&str, &str)> = old.iter().map(|(_, id, veil)| (*id, *veil)).collect();
    let mut now = vec![];
    veiled(after, "", &mut now);
    now.into_iter()
        .filter(|(_, id, veil)| !old.contains(&(*id, *veil)))
        .filter_map(|(at, _, veil)| {
            let (measured, offer) = on_veil(Role::TextDefault, veil, look)?;
            Some(Finding {
                at,
                measured,
                needed: NEEDED,
                offer,
            })
        })
        .collect()
}
