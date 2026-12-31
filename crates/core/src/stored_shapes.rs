//! What this release reads and does not write, so that the release a site
//! can go back to still reads everything (`docs/architecture/STORED_SHAPES.md`):
//! the switches, the save gate and the schema filter for the block style keys
//! of place and for the keys, steps and block of the look. An area of its own, naming no other: the record save paths, the
//! command list, the assistant and the page builder all ask it.

use serde_json::Value;
use std::collections::HashSet;

/// Where a block stands in its parent (kind `place`); served as its own kind
/// so the section, block and motion forms stay as they were. Every page block
/// takes them; a key its parent does not use is kept and draws nothing, so
/// `move`, `unwrap` and `flatten` never fail on it.
pub const PLACE_STYLE: [&str; 3] = ["span", "span_rows", "stay"];

/// Whether this release writes [`PLACE_STYLE`]. `false`: the keys are read,
/// drawn and kept when a record is saved again, and nothing adds or changes
/// one, so that the release a site can go back to still reads everything
/// (`docs/architecture/STORED_SHAPES.md`). This is the only switch: the save
/// gate ([`refuse_unwritten`]), the editor's form, the command schemas and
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

/// The style keys of the look: a box's shadow, a container's sequence and
/// connector, a heading's fill, a badge's fill. [`WRITES_LOOK`] says whether they are written.
pub const LOOK_STYLE: [&str; 5] = ["shadow", "sequence", "connector", "text_fill", "fill"];
/// The steps of `hover` that came with them; the key itself is written.
pub const LOOK_HOVERS: [&str; 3] = ["grow", "underline", "bar"];
/// The block types that declare themselves read, not yet written: the page
/// builder fills it, so no block is named here.
static READ_ONLY_BLOCKS: std::sync::RwLock<Vec<&str>> = std::sync::RwLock::new(Vec::new());

pub(crate) fn read_only_block(type_: &'static str) {
    READ_ONLY_BLOCKS.write().expect("block lock").push(type_);
}

/// Those of them this release does not write: kept and edited, never added.
pub(crate) fn kept_blocks() -> Vec<&'static str> {
    if writes_look() {
        return vec![];
    }
    READ_ONLY_BLOCKS.read().expect("block lock").clone()
}

/// Whether this release writes the look. `false`: read, drawn, kept and
/// removable, never added or changed, as for [`WRITES_PLACE_KEYS`].
pub const WRITES_LOOK: bool = false;

#[cfg(feature = "testkit")]
thread_local! {
    static LOOK_IN_TESTS: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Lets the test of what the look does write it, on its own thread, so that no
/// other test in the same process sees it. `only_read.rs` never calls it.
#[cfg(feature = "testkit")]
pub fn write_look_in_tests() {
    LOOK_IN_TESTS.set(true);
}

/// [`WRITES_LOOK`], or a test that asked to write it.
pub fn writes_look() -> bool {
    #[cfg(feature = "testkit")]
    if LOOK_IN_TESTS.get() {
        return true;
    }
    WRITES_LOOK
}

/// The motion key that follows the look: a block that lags the page.
pub const SCROLL_STYLE: [&str; 1] = ["scroll"];

/// Whether this release writes [`SCROLL_STYLE`]. `false`, as for
/// [`WRITES_LOOK`]: read and drawn now, written once a release that reads it
/// is the one a site can go back to.
pub const WRITES_SCROLL: bool = false;

#[cfg(feature = "testkit")]
thread_local! {
    static SCROLL_IN_TESTS: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Lets a test of what `scroll` does write it, on its own thread.
#[cfg(feature = "testkit")]
pub fn write_scroll_in_tests() {
    SCROLL_IN_TESTS.set(true);
}

/// [`WRITES_SCROLL`], or a test that asked to write it.
pub fn writes_scroll() -> bool {
    #[cfg(feature = "testkit")]
    if SCROLL_IN_TESTS.get() {
        return true;
    }
    WRITES_SCROLL
}

/// The style keys this release does not write.
pub(crate) fn unwritten_keys() -> Vec<&'static str> {
    let mut out = vec![];
    if !writes_look() {
        out.extend(LOOK_STYLE);
    }
    if !WRITES_PLACE_KEYS {
        out.extend(PLACE_STYLE);
    }
    if !writes_scroll() {
        out.extend(SCROLL_STYLE);
    }
    out
}

/// What the assistant is told about the look.
fn look_help() -> &'static str {
    if writes_look() {
        "A box may take a shadow (soft, deep, hard, none): a card's depth; never write a shadow value. A badge is a small label: variant default (a pill), number (a circle) or sticker; it may take size, surface and fill (solid, or outline: only its edge). hover may also be grow; underline or bar marks the link under a pointer or the keyboard. A stack, a grid or a box may take sequence (quick, calm): its blocks that carry enter come in one after another. A stack or a grid may take connector (line, dashed): a line that joins its blocks. A heading of size xl or larger may take text_fill (blend-1 to blend-3): its letters filled with one of the site's blends."
    } else {
        "A block may already hold shadow, sequence, connector, text_fill or fill, or hover grow, underline or bar, and a page may hold a badge block. Leave them exactly as they are when you save: adding or changing one is refused in this release; only removing one, when the owner asks, is accepted."
    }
}

/// What the assistant is told after its instructions about the style this
/// release reads and writes.
pub fn style_help() -> String {
    let scroll = if writes_scroll() {
        "A block may take scroll drift in place of enter, never both: it moves a little slower than the page. Add it only when the owner asks for motion."
    } else {
        "A block may already hold scroll: leave it as it is; adding it is refused in this release."
    };
    format!("{PLACE_HELP} {} {scroll}", look_help())
}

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

/// Every `(block id, key, value)` of a place or look key, of a new hover step
/// and of a new block, in a record's data, at any depth: a page's blocks and a
/// saved piece's bodies.
fn unwritten_uses<'a>(
    v: &'a Value,
    at: String,
    keys: &[&'static str],
    out: &mut Vec<(String, &'a str, &'static str, &'a Value)>,
) {
    match v {
        Value::Object(o) => {
            let id = o.get("id").and_then(Value::as_str).unwrap_or("");
            if let Some(style) = o.get("style").and_then(Value::as_object) {
                for &key in keys {
                    if let Some(x) = style.get(key).filter(|x| !x.is_null()) {
                        out.push((format!("{at}/style/{key}"), id, key, x));
                    }
                }
                if let Some(x) = style.get("hover")
                    && !writes_look()
                    && x.as_str().is_some_and(|h| LOOK_HOVERS.contains(&h))
                {
                    out.push((format!("{at}/style/hover"), id, "hover", x));
                }
            }
            if let Some(x) = o.get("type")
                && !writes_look()
                && x.as_str().is_some_and(|t| kept_blocks().contains(&t))
            {
                out.push((format!("{at}/type"), id, "type", x));
            }
            for (k, x) in o {
                unwritten_uses(x, format!("{at}/{k}"), keys, out);
            }
        }
        Value::Array(a) => {
            for (i, x) in a.iter().enumerate() {
                unwritten_uses(x, format!("{at}/{i}"), keys, out);
            }
        }
        _ => {}
    }
}

/// Each place key, look key, new hover step and new block of `after`, while it
/// is not written, that no record of `before` holds on the same block with the
/// same value, as `(pointer in after, code)`. Keeping and removing pass;
/// adding, changing, and copying to a block with another id do not. A new
/// record has no `before`.
pub fn refuse_unwritten(after: &Value, before: &[Value]) -> Vec<(String, &'static str)> {
    let keys = unwritten_keys();
    let mut had = vec![];
    for b in before {
        unwritten_uses(b, String::new(), &keys, &mut had);
    }
    let had: HashSet<(&str, &str, String)> = had
        .iter()
        .map(|(_, id, k, x)| (*id, *k, x.to_string()))
        .collect();
    let mut now = vec![];
    unwritten_uses(after, String::new(), &keys, &mut now);
    now.into_iter()
        .filter(|(_, id, k, x)| !had.contains(&(*id, *k, x.to_string())))
        .map(|(at, ..)| (at, PLACE_REFUSED))
        .collect()
}

/// Takes what is not written out of a command's input schema, wherever a
/// block style is described, so that no schema served to the assistant, a
/// connected tool or the API offers it.
pub(crate) fn hide_unwritten(schema: &mut Value) {
    let keys = unwritten_keys();
    match schema {
        Value::Object(o) => {
            // The steps of `hover`, wherever the schema keeps them (`$defs`).
            if o.get("enum")
                .and_then(Value::as_array)
                .is_some_and(|a| a.iter().any(|s| s == "lift") && a.iter().any(|s| s == "glow"))
            {
                drop_hover_steps(o);
            }
            if let Some(props) = o.get_mut("properties").and_then(Value::as_object_mut)
                && (props.contains_key("surface") && props.contains_key("space_after")
                    || props.contains_key("enter") && props.contains_key("hover"))
            {
                for key in &keys {
                    props.remove(*key);
                }
            }
            if let Some(order) = o.get_mut("x-order").and_then(Value::as_array_mut) {
                order.retain(|k| !k.as_str().is_some_and(|k| keys.contains(&k)));
            }
            o.values_mut().for_each(hide_unwritten);
        }
        Value::Array(a) => a.iter_mut().for_each(hide_unwritten),
        _ => {}
    }
}

/// Takes the new steps, with their labels, out of one list of `hover` steps.
fn drop_hover_steps(o: &mut serde_json::Map<String, Value>) {
    if writes_look() {
        return;
    }
    let Some(steps) = o.get("enum").and_then(Value::as_array) else {
        return;
    };
    let keep: Vec<bool> = steps
        .iter()
        .map(|s| !s.as_str().is_some_and(|s| LOOK_HOVERS.contains(&s)))
        .collect();
    for list in ["enum", "x-labels"] {
        if let Some(a) = o.get_mut(list).and_then(Value::as_array_mut) {
            let mut at = keep.iter();
            a.retain(|_| at.next().copied().unwrap_or(true));
        }
    }
}

/// [`drop_hover_steps`] for every list in the schema of the `hover` key.
pub(crate) fn drop_new_hovers(schema: &mut Value) {
    match schema {
        Value::Object(o) => {
            drop_hover_steps(o);
            o.values_mut().for_each(drop_new_hovers);
        }
        Value::Array(a) => a.iter_mut().for_each(drop_new_hovers),
        _ => {}
    }
}
