//! What this release reads and does not write, so that the release a site
//! can go back to still reads everything (`docs/architecture/STORED_SHAPES.md`):
//! the switch, the save gate and the schema filter for the block style keys of
//! place. An area of its own, naming no other: the record save paths, the
//! command list, the assistant and the page builder all ask it.

use serde_json::Value;
use std::collections::HashSet;

/// Every key the stored look (settings group `theme`) may hold, at any depth,
/// each read by the release before this one. A new key goes: v0.18.40 live (the
/// first that keeps the owner's look beside a top-level key it does not know);
/// then a release that reads it; only then one that stores it and names it here,
/// and whose note says the way back ends at the reading release. A top-level key
/// waits in `site::theme::LATER_KEYS`; inside `palette` or `scales` nothing
/// tolerates one yet. `tests/look_keys.rs` holds the type to this list.
pub const LOOK_KEYS: &str = "accent body_face density derivation_version heading_face look motion \
    preset primary roundness type_pair palette palette.ground palette.blends palette.blends.blend-1 \
    palette.blends.blend-1.from palette.blends.blend-1.to palette.blends.blend-2 \
    palette.blends.blend-2.from palette.blends.blend-2.to palette.blends.blend-3 \
    palette.blends.blend-3.from palette.blends.blend-3.to palette.tones palette.tones.tone-1 \
    palette.tones.tone-2 palette.tones.tone-3 palette.tones.tone-4 palette.tones.tone-5 \
    palette.tones.tone-6 scales scales.motion scales.motion.base scales.motion.distance \
    scales.motion.fast scales.radius scales.radius.card scales.radius.control scales.screen \
    scales.screen.desktop scales.screen.small scales.screen.tablet scales.space scales.space.2xl \
    scales.space.2xs scales.space.3xl scales.space.l scales.space.m scales.space.s scales.space.xl \
    scales.space.xs scales.type scales.type.2xl scales.type.display scales.type.heading_weight \
    scales.type.lg scales.type.sm scales.type.xl scales.width scales.width.narrow scales.width.page";

/// Where a block stands in its parent (kind `place`); served as its own kind
/// so the section, block and motion forms stay as they were. Every page block
/// takes them; a key its parent does not use is kept and draws nothing, so
/// `move`, `unwrap` and `flatten` never fail on it.
pub const PLACE_STYLE: [&str; 3] = ["span", "span_rows", "stay"];

/// Whether this release writes [`PLACE_STYLE`]. `false`: the keys are read,
/// drawn and kept when a record is saved again, and nothing adds or changes
/// one, so that the release a site can go back to still reads everything
/// (`docs/architecture/STORED_SHAPES.md`). This is the only switch: the save
/// gate ([`refuse_place_writes`]), the editor's form, the command schemas and
/// the assistant's instructions follow it.
pub const WRITES_PLACE_KEYS: bool = false;

/// The field error code of a refused place key.
pub const PLACE_REFUSED: &str = "style.not_yet";

/// What the assistant is told about the place keys.
pub const PLACE_HELP: &str = if WRITES_PLACE_KEYS {
    "Any block may take place keys, each one value or by screen like columns: span (1, 2, 3, 4, full: how many columns its cell covers) and span_rows (1, 2) for a direct child of a grid, stay (off, on) to stay in view while its parent scrolls. A cell takes at most the columns the grid has on that screen; span and span_rows draw nothing outside a grid, stay works anywhere; the data order stays the reading order, so write the cards in the order a person should read them."
} else {
    "A block's style may already hold span, span_rows or stay. Leave them exactly as they are when you save: adding or changing one is refused in this release; only removing one, when the owner asks, is accepted."
};

/// A block type names the place keys in the last sentences of its description.
/// While they are only read, those sentences are cut, so that nobody is told
/// to write them.
pub(crate) fn written_help(description: &'static str) -> &'static str {
    if WRITES_PLACE_KEYS {
        return description;
    }
    let named = description.find("span_rows");
    let end = named.and_then(|at| description[..at].rfind(". "));
    end.map_or(description, |end| &description[..=end])
}

/// Every `(block id, key, value)` of a place key in a record's data, at any
/// depth: a page's blocks and a saved piece's bodies.
fn place_uses<'a>(
    v: &'a Value,
    at: String,
    out: &mut Vec<(String, &'a str, &'static str, &'a Value)>,
) {
    match v {
        Value::Object(o) => {
            if let Some(style) = o.get("style").and_then(Value::as_object) {
                let id = o.get("id").and_then(Value::as_str).unwrap_or("");
                for key in PLACE_STYLE {
                    if let Some(x) = style.get(key).filter(|x| !x.is_null()) {
                        out.push((format!("{at}/style/{key}"), id, key, x));
                    }
                }
            }
            for (k, x) in o {
                place_uses(x, format!("{at}/{k}"), out);
            }
        }
        Value::Array(a) => {
            for (i, x) in a.iter().enumerate() {
                place_uses(x, format!("{at}/{i}"), out);
            }
        }
        _ => {}
    }
}

/// While [`WRITES_PLACE_KEYS`] is off: each place key of `after` that no
/// record of `before` holds on the same block with the same value, as
/// `(pointer in after, code)`. Keeping and removing pass; adding, changing,
/// and copying to a block with another id do not. A new record has no
/// `before`.
pub fn refuse_place_writes(after: &Value, before: &[Value]) -> Vec<(String, &'static str)> {
    if WRITES_PLACE_KEYS {
        return vec![];
    }
    let mut had = vec![];
    for b in before {
        place_uses(b, String::new(), &mut had);
    }
    let had: HashSet<(&str, &str, String)> = had
        .iter()
        .map(|(_, id, k, x)| (*id, *k, x.to_string()))
        .collect();
    let mut now = vec![];
    place_uses(after, String::new(), &mut now);
    now.into_iter()
        .filter(|(_, id, k, x)| !had.contains(&(*id, *k, x.to_string())))
        .map(|(at, ..)| (at, PLACE_REFUSED))
        .collect()
}

/// While [`WRITES_PLACE_KEYS`] is off: takes the place keys out of a command's
/// input schema, wherever a block style is described, so that no schema
/// served to the assistant, a connected tool or the API offers them.
pub(crate) fn hide_place_keys(schema: &mut Value) {
    if WRITES_PLACE_KEYS {
        return;
    }
    match schema {
        Value::Object(o) => {
            if let Some(props) = o.get_mut("properties").and_then(Value::as_object_mut)
                && props.contains_key("surface")
                && props.contains_key("space_after")
            {
                for key in PLACE_STYLE {
                    props.remove(key);
                }
            }
            if let Some(order) = o.get_mut("x-order").and_then(Value::as_array_mut) {
                order.retain(|k| !k.as_str().is_some_and(|k| PLACE_STYLE.contains(&k)));
            }
            o.values_mut().for_each(hide_place_keys);
        }
        Value::Array(a) => a.iter_mut().for_each(hide_place_keys),
        _ => {}
    }
}
