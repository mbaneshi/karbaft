//! The veil measure ([`karb_look::readable`]) asked of a site's page and look:
//! which boxes hold a veil and what is added or changed are the kernel's. The
//! page's save asks it (`site/readable.rs`) and refuses what does not read
//! (`UI_ENGINE.md` point 11).
use super::finding::{Finding, Level, Measure, Nearest};
use super::free::Role;
use super::{Band, Derived, Mode};
use karb_look::readable::{NEEDED, on_veil as measure};
use serde_json::Value;
use std::collections::HashSet;

pub use karb_look::readable::VEILS;

/// The text and veil colours of the inverse band, which a box with a picture
/// has, in both modes.
fn grounds(text: Role, look: &Derived) -> Vec<(super::Rgb, super::Rgb)> {
    let token = match serde_json::to_value(text) {
        Ok(Value::String(name)) => format!("color.{name}"),
        _ => return vec![],
    };
    Mode::ALL
        .iter()
        .filter_map(|&mode| {
            let t = &look.bands.get(&(Band::Inverse, mode))?.colors;
            Some((*t.get(token.as_str())?, *t.get("color.surface.page")?))
        })
        .collect()
}

/// [`karb_look::readable::on_veil`] in this look.
pub fn on_veil(text: Role, veil: &str, look: &Derived) -> Option<(f64, Option<Nearest>)> {
    measure(text, veil, &|role| grounds(role, look))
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
            let (found, nearest) = on_veil(Role::TextDefault, veil, look)?;
            Some(Finding {
                measure: Measure::Contrast,
                level: Level::Refuse,
                found,
                limit: NEEDED,
                at,
                nearest,
            })
        })
        .collect()
}

/// What a new page would be refused for in this look, as "pointer: code".
pub fn refused(page: &Value, look: &Derived) -> Vec<String> {
    let code = |f: Finding| match f.nearest {
        Some(Nearest::Veil(v)) => format!("{}: contrast.use.{v}", f.at),
        _ => format!("{}: contrast.use.remove", f.at),
    };
    unreadable(page, None, look).into_iter().map(code).collect()
}
