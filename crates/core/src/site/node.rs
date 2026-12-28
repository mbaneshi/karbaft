//! A Node is one envelope for anything visible: `{id, type, variant, props,
//! style, bind, on, children}`, nested to any depth and walked one way.
//! A page is still stored as sections holding blocks; the tree is how the
//! kernel reads and checks it (`docs/superpowers/plans/2026-12-20-ui-primitives.md`,
//! primitive 2).

use super::blocks::{Accepts, Slot, accepts_of, acts_of, builtin_blocks, module_block, style_of};
use super::composition::{self, Region};
use super::page::{Block, PageDoc, Section, Spacing};
use crate::command::FieldErrors;
use crate::theme::palette::Surface;
use crate::theme::scale::{
    Align, Blend, Columns, Connector, Direction, Enter, Flow, HeightStep, Hover, Justify,
    RadiusStep, Responsive, Screen, Scrim, Sequence, Shadow, SizeStep, SpaceStep, Span, SpanRows,
    Stay, Tracks, WidthStep,
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};
use std::collections::HashSet;

/// The id of a page's root node. No block or section id can be empty.
pub const ROOT_ID: &str = "";
pub const PAGE: &str = "page";
pub const SECTION: &str = "section";
/// A piece instance's child that fills one of its slots (stage 5c).
pub const SLOT: &str = "slot";
/// RFC §5.4 limits, checked by [`check_limits`].
pub const MAX_DEPTH: usize = 8;
pub const MAX_NODES: usize = 400;
pub const MAX_CHILDREN: usize = 48;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Node {
    pub id: String,
    #[serde(rename = "type")]
    #[schemars(rename = "type")]
    pub type_: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub variant: Option<String>,
    /// An object; `{}` for the root and a section without an anchor.
    #[serde(default)]
    pub props: Value,
    /// The piece version an instance is linked to (stage 5c).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub version: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub style: Option<Style>,
    /// What a block that reads shows (map stage 4); refused on any other
    /// node (`node.bind`). Its content is checked by `Page::check`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bind: Option<Value>,
    /// What a block that acts runs (map stage 4); refused on any other
    /// node (`node.on`). Its content is checked by `Page::check`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub on: Option<Value>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub children: Vec<Node>,
}

/// A node's look, as steps the site's scales size: never a raw value
/// (rungs 1 and 2 of value freedom, ADR 0035). [`style_allowed`] says
/// which key each node kind takes.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Style {
    /// A section's `band`; a box's ground: a band or a step of the site's palette.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub surface: Option<Surface>,
    /// A section's `spacing`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub space_block: Option<Spacing>,
    /// A section: room between its blocks.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gap: Option<SpaceStep>,
    /// A section: its content's measure, or `full`: from edge to edge.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub width: Option<WidthStep>,
    /// A page block: room after it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub space_after: Option<SpaceStep>,
    /// A section or a page block: hidden on screens narrower than this.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hide_below: Option<Screen>,
    /// A section or a page block: hidden on screens this wide and wider.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hide_from: Option<Screen>,
    /// A stack: its children under each other or side by side (stage 5b).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub direction: Option<Responsive<Direction>>,
    /// A grid: how many equal columns.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub columns: Option<Responsive<Columns>>,
    /// A grid: two unequal columns from the tablet screen up.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tracks: Option<Tracks>,
    /// A container: its children on the cross axis.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub align: Option<Responsive<Align>>,
    /// A stack: its children along its direction.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub justify: Option<Responsive<Justify>>,
    /// A grid: its children in the written order or in the reverse one, per screen.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub flow: Option<Responsive<Flow>>,
    /// A box: room inside it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pad: Option<Responsive<SpaceStep>>,
    /// A box: its corners.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub radius: Option<RadiusStep>,
    /// A box: its least height.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub height: Option<HeightStep>,
    /// A box with a backdrop: the veil that keeps its text readable.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scrim: Option<Scrim>,
    /// A box: the shadow it casts.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shadow: Option<Shadow>,
    /// A page block: how it comes into view (UI primitives stage 6a).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub enter: Option<Enter>,
    /// A page block: what it does under a pointer.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hover: Option<Hover>,
    /// A container: its entering blocks come in one after another.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sequence: Option<Sequence>,
    /// A stack or a grid: a line joining its blocks.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub connector: Option<Connector>,
    /// A heading, a paragraph or a button: how large its text is drawn.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub size: Option<SizeStep>,
    /// Kind `place`. A direct child of a grid: how many columns its cell covers, per screen.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub span: Option<Responsive<Span>>,
    /// Kind `place`. A direct child of a grid: how many rows its cell covers, per screen.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub span_rows: Option<Responsive<SpanRows>>,
    /// Kind `place`. Whether the block stays in view while its parent scrolls, per screen.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stay: Option<Responsive<Stay>>,
    /// A heading: its letters are filled with one of the site's blends (the
    /// solid text colour stays under it); only at size `xl` or larger.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text_fill: Option<Blend>,
}

/// The style keys a section takes, in form order.
pub const SECTION_STYLE: [&str; 6] = [
    "surface",
    "space_block",
    "gap",
    "width",
    "hide_below",
    "hide_from",
];
/// The style keys a page block takes, in form order.
pub const BLOCK_STYLE: [&str; 3] = ["space_after", "hide_below", "hide_from"];
/// The motion keys every page block takes, in form order (stage 6a); served
/// as their own kind so the section and block forms stay as they were.
pub const MOTION_STYLE: [&str; 2] = ["enter", "hover"];
/// The look keys a leaf block may declare on its entry (#670 package 1), in
/// form order.
pub const LEAF_STYLE: [&str; 3] = ["size", "surface", "text_fill"];
/// The keys of [`LEAF_STYLE`] a container may declare too. Every other key
/// of that list is a leaf's alone, and every key outside it a container's.
pub const SHARED_STYLE: [&str; 1] = ["surface"];
#[cfg(feature = "testkit")]
pub use crate::stored_shapes::write_look_in_tests;
pub use crate::stored_shapes::{
    LOOK_BLOCKS, LOOK_HOVERS, LOOK_PROPS, LOOK_STYLE, PLACE_HELP, PLACE_REFUSED, PLACE_STYLE,
    WRITES_LOOK, WRITES_PLACE_KEYS, refuse_unwritten, style_help, writes_look,
};

/// The style keys a stored block may hold that the editor keeps and can
/// remove, but offers no control for.
pub(crate) fn kept_keys() -> Vec<&'static str> {
    crate::stored_shapes::unwritten_keys()
}

/// The block types a stored page may hold that the editor keeps and can edit
/// or remove, but does not offer to add.
pub(crate) fn kept_blocks() -> &'static [&'static str] {
    if writes_look() { &[] } else { &LOOK_BLOCKS }
}

/// Every style key: a section's, then `space_after`, then a container's own,
/// then the motion keys.
/// then the motion keys, then a leaf's look keys.
pub const STYLE_KEYS: [&str; 27] = [
    "surface",
    "space_block",
    "gap",
    "width",
    "hide_below",
    "hide_from",
    "space_after",
    "direction",
    "columns",
    "tracks",
    "align",
    "justify",
    "flow",
    "pad",
    "radius",
    "height",
    "scrim",
    "shadow",
    "enter",
    "hover",
    "sequence",
    "connector",
    "size",
    "text_fill",
    "span",
    "span_rows",
    "stay",
];

impl Style {
    /// The keys set, by name.
    pub fn keys(&self) -> Vec<String> {
        let v = serde_json::to_value(self).expect("style serializes");
        v.as_object()
            .into_iter()
            .flatten()
            .map(|(k, _)| k.clone())
            .collect()
    }
}

/// A block's stored children, read leniently: a child that does not read is
/// skipped alone, with a warning; a `children` that is not a list reads as none.
pub(crate) fn lenient_children<'de, D>(d: D) -> Result<Vec<Block>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let v = Value::deserialize(d)?;
    let read = |c: &Value| match serde_json::from_value::<Block>(c.clone()) {
        Ok(b) => Some(b),
        Err(e) => {
            tracing::warn!(error = %e, "malformed child block; skipped");
            None
        }
    };
    Ok(v.as_array()
        .into_iter()
        .flatten()
        .filter_map(read)
        .collect())
}

/// A block's stored style, read leniently. A style that reads whole is read
/// as before; otherwise it is read key by key: each key that reads alone is
/// kept, each that does not is dropped alone, with a warning.
pub(crate) fn lenient_style<'de, D>(d: D) -> Result<Option<Style>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let v = Value::deserialize(d)?;
    Ok(read_style(&v))
}

/// [`lenient_style`] on a value.
pub fn read_style(v: &Value) -> Option<Style> {
    if let Ok(whole) = serde_json::from_value(v.clone()) {
        return whole;
    }
    let mut good = Map::new();
    for (k, x) in v.as_object()? {
        if serde_json::from_value::<Style>(json!({ k: x })).is_ok() {
            good.insert(k.clone(), x.clone());
        } else {
            tracing::warn!(key = %k, "a style key this version cannot read; dropped alone");
        }
    }
    let kept: Option<Style> = serde_json::from_value(Value::Object(good)).ok();
    kept.filter(|s| *s != Style::default())
}

/// Each style key of a stored or authored page that this version cannot
/// read, with whole-page pointers: `style.unknown` for a key that is no
/// style key, `style.value` for a value that does not read.
pub fn style_problems(doc: &Value) -> Vec<(String, String)> {
    let mut out = vec![];
    for (ptr, b) in doc_blocks(doc) {
        if !is_style_shaped(&b["style"]) {
            out.push((format!("/doc{ptr}/style"), "style.value".to_owned()));
        }
        for (k, code) in unread_keys(&b["style"]) {
            out.push((format!("/doc{ptr}/style/{k}"), code.to_owned()));
        }
    }
    out
}

/// A written style is a set of keys, or absent; a word or a list is neither.
pub fn is_style_shaped(style: &Value) -> bool {
    style.is_null() || style.is_object()
}

/// The keys of one written style this binary cannot read, each with its code.
pub fn unread_keys(style: &Value) -> Vec<(&String, &'static str)> {
    let keys = style.as_object().into_iter().flatten();
    keys.filter_map(|(k, x)| {
        if !STYLE_KEYS.contains(&k.as_str()) {
            Some((k, "style.unknown"))
        } else if serde_json::from_value::<Style>(json!({ k: x })).is_err() {
            Some((k, "style.value"))
        } else {
            None
        }
    })
    .collect()
}

/// Child indices from the root; the root's path is empty.
pub type Path = Vec<usize>;

impl Node {
    pub(crate) fn leaf(id: &str, type_: &str, variant: Option<String>, props: Value) -> Node {
        Node {
            id: id.to_owned(),
            type_: type_.to_owned(),
            variant,
            props,
            version: None,
            style: None,
            bind: None,
            on: None,
            children: vec![],
        }
    }

    /// Every node, root first, depth first, in document order.
    pub fn walk(&self) -> impl Iterator<Item = (Path, &Node)> {
        let mut out = vec![];
        let mut stack = vec![(Path::new(), self)];
        while let Some((path, n)) = stack.pop() {
            for (i, c) in n.children.iter().enumerate().rev() {
                let mut p = path.clone();
                p.push(i);
                stack.push((p, c));
            }
            out.push((path, n));
        }
        out.into_iter()
    }

    pub fn find(&self, id: &str) -> Option<(Path, &Node)> {
        self.walk().find(|(_, n)| n.id == id)
    }

    pub fn at(&self, path: &[usize]) -> Option<&Node> {
        path.iter().try_fold(self, |n, &i| n.children.get(i))
    }

    pub fn at_mut(&mut self, path: &[usize]) -> Option<&mut Node> {
        path.iter().try_fold(self, |n, &i| n.children.get_mut(i))
    }
}

/// Which child a parent accepts on a page: the root accepts a section; a
/// section, a slot fill and a block whose entry accepts page blocks (a
/// container, stage 5b) accept a page block (built in, `Slot::Page`, a
/// module block or a piece of region page, stage 5c); a piece holds only
/// its slot fills; a leaf holds nothing.
pub fn page_accepts(parent: &str, child: &str) -> bool {
    let region = |t: &str| composition::latest(t).map(|p| p.region);
    if parent != PAGE && region(parent).is_some() {
        return child == SLOT;
    }
    let page_block = || {
        builtin_blocks()
            .iter()
            .any(|b| b.type_ == child && b.slot == Slot::Page)
            || module_block(child).is_some()
            || region(child) == Some(Region::Page)
    };
    match parent {
        PAGE => child == SECTION,
        SECTION | SLOT => page_block(),
        p => accepts_of(p) == Some(Accepts::PageBlocks) && page_block(),
    }
}

/// Which style keys a node type may carry: a section [`SECTION_STYLE`], a
/// page block (built in or module) [`BLOCK_STYLE`], [`MOTION_STYLE`] and
/// its entry's own keys (a container's, stage 5b), the root none.
pub fn style_allowed(type_: &str, key: &str) -> bool {
    match type_ {
        PAGE => false,
        SECTION => SECTION_STYLE.contains(&key),
        t => {
            let own = || style_of(t).is_some_and(|s| s.contains(&key));
            let block = BLOCK_STYLE.contains(&key)
                || MOTION_STYLE.contains(&key)
                || PLACE_STYLE.contains(&key);
            page_accepts(SECTION, t) && (block || own())
        }
    }
}

/// Whether every key of `style` is allowed on a node of this type.
fn style_fits(type_: &str, style: &Option<Style>) -> bool {
    style.is_none_or(|s| s.keys().iter().all(|k| style_allowed(type_, k)))
}

/// The style keys per node kind with their steps, for the editor and the
/// assistant: `{"section": .., "block": .., "motion": .., "<container type>": ..}`;
/// "section" and "block" as before stage 5b, "motion" the keys every page
/// block takes besides (stage 6a, with a hint), then one entry per base type
/// with keys of its own ([`BLOCK_STYLE`] then its own). Every key optional,
/// `null` (labelled «پیش‌فرض») to clear it; a key that changes by screen is
/// `anyOf: [<its steps>, {base, tablet, desktop}]`.
pub fn style_schema() -> Value {
    let all = schemars::generate::SchemaSettings::default()
        .with(|s| s.inline_subschemas = true)
        .into_generator()
        .into_root_schema_for::<Style>();
    let all = serde_json::to_value(all).expect("schema");
    let steps = |p: &mut Value| {
        for (key, last) in [("enum", Value::Null), ("x-labels", json!("پیش‌فرض"))] {
            if let Some(a) = p.get_mut(key).and_then(Value::as_array_mut)
                && a.last() != Some(&last)
            {
                a.push(last);
            }
        }
        if p["type"] == "string" && p["enum"].is_array() {
            p["type"] = json!(["string", "null"]);
        }
        p.as_object_mut().map(|o| o.remove("description"));
    };
    let unwritten = crate::stored_shapes::unwritten_keys();
    let kind = |keys: &[&str]| {
        // A key that is not written has no control in the editor.
        let keys: Vec<&str> = keys
            .iter()
            .copied()
            .filter(|k| !unwritten.contains(k))
            .collect();
        let props: Map<String, Value> = keys
            .iter()
            .map(|k| {
                let mut p = all["properties"][*k].clone();
                let arms = p["anyOf"].as_array().map(|a| {
                    let a = a.iter().filter(|x| x["type"] != "null");
                    let one: Vec<Value> = a.cloned().collect();
                    match &one[..] {
                        [inner] if inner["anyOf"].is_array() => inner["anyOf"].clone(),
                        _ => Value::Array(one),
                    }
                });
                if let Some(mut arms) = arms {
                    arms.as_array_mut().into_iter().flatten().for_each(steps);
                    p = json!({"anyOf": arms});
                }
                steps(&mut p);
                if *k == "hover" {
                    crate::stored_shapes::drop_new_hovers(&mut p);
                }
                let label = STYLE_LABELS.iter().find(|(n, _)| n == k).map(|(_, l)| *l);
                p["x-label"] = json!(label);
                (k.to_string(), p)
            })
            .collect();
        json!({"type": "object", "additionalProperties": false, "x-order": keys, "properties": props})
    };
    let mut motion = kind(&MOTION_STYLE);
    for k in MOTION_STYLE {
        motion["properties"][k]["x-hint"] = json!(MOTION_HINT);
    }
    let mut out = json!({"section": kind(&SECTION_STYLE), "block": kind(&BLOCK_STYLE),
        "motion": motion});
    // No `place` form is no control in the editor and no key in a `style` op.
    if WRITES_PLACE_KEYS {
        out["place"] = kind(&PLACE_STYLE);
    }
    for b in builtin_blocks()
        .iter()
        .filter(|b| !b.layout.style.is_empty())
    {
        let keys: Vec<&str> = BLOCK_STYLE.iter().chain(b.layout.style).copied().collect();
        let mut form = kind(&keys);
        if form["properties"]["sequence"].is_object() {
            form["properties"]["sequence"]["x-hint"] = json!(MOTION_HINT);
        }
        out[b.type_] = form;
    }
    out
}

const MOTION_HINT: &str =
    "فقط وقتی دیده می‌شود که پویانمایی سایت روشن باشد و بازدیدکننده حرکت کمتر نخواسته باشد.";

const STYLE_LABELS: [(&str, &str); 27] = [
    ("surface", "رنگ زمینه"),
    ("space_block", "فاصلهٔ بالا و پایین"),
    ("gap", "فاصلهٔ میان بلوک‌ها"),
    ("width", "پهنای محتوا"),
    ("space_after", "فاصلهٔ پس از بلوک"),
    ("hide_below", "پنهان در صفحه‌های کوچک‌تر از"),
    ("hide_from", "پنهان از این اندازه به بالا"),
    ("direction", "جهت چیدن"),
    ("columns", "شمار ستون‌ها"),
    ("tracks", "پهنای ستون‌ها"),
    ("align", "تراز"),
    ("justify", "پخش در راستا"),
    ("flow", "ترتیب چیدن"),
    ("pad", "فاصلهٔ درون کادر"),
    ("radius", "گردی گوشه"),
    ("height", "کمترین بلندی"),
    ("scrim", "پردهٔ روی تصویر"),
    ("shadow", "سایه"),
    ("enter", "ورود به دید"),
    ("hover", "زیر نشانگر"),
    ("sequence", "یکی پس از دیگری"),
    ("connector", "خط پیوند"),
    ("size", "اندازهٔ نوشته"),
    ("text_fill", "پر کردن نوشته با آمیزه"),
    ("span", "چند ستون"),
    ("span_rows", "چند ردیف"),
    ("stay", "ماندن در دید"),
];

/// Style a stored page holds that no screen would show (`hide_from` at or
/// below `hide_below`: `style.value`) or a key its block does not take
/// (`style.not_allowed`), or a `text_fill` on a heading smaller than `xl`
/// (`style.value`), with whole-page pointers.
pub fn check_style(doc: &Value) -> Vec<(String, String)> {
    let screen = |v: &Value, k: &str| serde_json::from_value::<Screen>(v[k].clone()).ok();
    let nowhere = |v: &Value| matches!((screen(v, "hide_below"), screen(v, "hide_from")), (Some(b), Some(f)) if f <= b);
    let mut out = vec![];
    let sections = doc["sections"].as_array().into_iter().flatten();
    for (i, _) in sections.enumerate().filter(|(_, s)| nowhere(s)) {
        out.push((format!("/doc/sections/{i}/hide_from"), "style.value".into()));
    }
    for (ptr, b) in doc_blocks(doc) {
        let (style, type_) = (&b["style"], b["type"].as_str().unwrap_or(""));
        for k in style.as_object().into_iter().flatten().map(|(k, _)| k) {
            if !style_allowed(type_, k) {
                out.push((format!("/doc{ptr}/style/{k}"), "style.not_allowed".into()));
            }
        }
        if nowhere(style) {
            out.push((format!("/doc{ptr}/style/hide_from"), "style.value".into()));
        }
        // Letters filled with a blend are for large text only: a heading at
        // `xl` or larger (the contrast rule for large text is 3 to 1).
        if style["text_fill"].is_string()
            && !matches!(style["size"].as_str(), Some("xl" | "2xl" | "display"))
        {
            out.push((format!("/doc{ptr}/style/text_fill"), "style.value".into()));
        }
    }
    out
}

/// Bounds on a tree's depth, node count and children per node.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Limits {
    pub depth: usize,
    pub nodes: usize,
    pub children: usize,
}

/// A page's bounds (RFC §5.4).
pub const PAGE_LIMITS: Limits = Limits {
    depth: MAX_DEPTH,
    nodes: MAX_NODES,
    children: MAX_CHILDREN,
};

/// Depth, node count and children per node, as `("/doc", code)` with codes
/// `node.depth`, `node.count`, `node.children`, each at most once.
pub fn check_limits(root: &Node) -> Vec<(String, String)> {
    check_limits_with(root, &PAGE_LIMITS)
}

/// [`check_limits`] with the given bounds; the same pointer and codes.
pub fn check_limits_with(root: &Node, l: &Limits) -> Vec<(String, String)> {
    let (mut depth, mut count, mut wide) = (false, 0, false);
    for (path, n) in root.walk() {
        depth |= path.len() + 1 > l.depth;
        count += 1;
        wide |= n.children.len() > l.children;
    }
    [
        (depth, "node.depth"),
        (count > l.nodes, "node.count"),
        (wide, "node.children"),
    ]
    .into_iter()
    .filter(|(bad, _)| *bad)
    .map(|(_, code)| ("/doc".to_owned(), code.to_owned()))
    .collect()
}

/// `node.parent` for each child a block does not accept, with whole-page
/// pointers. The root's and the sections' children are checked as before
/// (`block.unknown`, the section's own checks); a piece's and a slot's by
/// `composition::check_instance`.
pub fn check_nesting(root: &Node) -> Vec<(String, String)> {
    let mut out = vec![];
    let own = |n: &Node| n.type_ == SLOT || composition::is_instance(&n.type_, n.version.is_some());
    for (path, n) in root.walk().filter(|(p, n)| p.len() >= 2 && !own(n)) {
        for (i, c) in n.children.iter().enumerate() {
            if !page_accepts(&n.type_, &c.type_) {
                let mut at = path.clone();
                at.push(i);
                out.push((format!("/doc{}", doc_pointer(&at)), "node.parent".into()));
            }
        }
    }
    out
}

/// The rule behind [`section_ids`], over each section's own id (if any)
/// and every block id on the page.
fn derive_ids<'a>(own: &[Option<&'a str>], blocks: impl Iterator<Item = &'a str>) -> Vec<String> {
    let mut taken: HashSet<String> = own
        .iter()
        .flatten()
        .copied()
        .chain(blocks)
        .map(str::to_owned)
        .collect();
    let mut out = vec![];
    for (i, id) in own.iter().enumerate() {
        let id = id.map(str::to_owned).unwrap_or_else(|| {
            let base = format!("section-{}", i + 1);
            let mut id = base.clone();
            let mut k = 2;
            while taken.contains(&id) {
                id = format!("{base}-{k}");
                k += 1;
            }
            id
        });
        taken.insert(id.clone());
        out.push(id);
    }
    out
}

/// Each section's id, in order: its own, or derived. Derived:
/// "section-<1-based position>"; when that is taken by any explicit section
/// id or any block id on the page, "section-<position>-<k>" with the
/// smallest k from 2 not taken. Explicit ids are reserved before any id is
/// derived.
pub fn section_ids(doc: &PageDoc) -> Vec<String> {
    let own: Vec<Option<&str>> = doc.sections.iter().map(|s| s.id.as_deref()).collect();
    derive_ids(&own, doc.blocks().map(|b| b.id.as_str()))
}

fn refused(code: &str, id: &str, what: &str) -> FieldErrors {
    let mut e = FieldErrors::default();
    e.insert("/doc".into(), code.into(), format!("node \"{id}\": {what}"));
    e
}

/// `bind`, `on` and children a parent does not accept, for any node.
fn refuse_common(parent: &str, n: &Node) -> Result<(), FieldErrors> {
    if !page_accepts(parent, &n.type_) {
        return Err(refused("node.parent", &n.id, "not accepted by its parent"));
    }
    if n.bind.is_some() && !super::source::may_bind(&n.type_) {
        return Err(refused(
            "node.bind",
            &n.id,
            "only a block that reads may bind",
        ));
    }
    if n.on.is_some() && acts_of(&n.type_).is_none() {
        return Err(refused(
            "node.on",
            &n.id,
            "only a block that acts may carry on",
        ));
    }
    if !style_fits(&n.type_, &n.style) {
        return Err(refused(
            "style.not_allowed",
            &n.id,
            "a style key this node does not take",
        ));
    }
    Ok(())
}

/// A stored block and its children as nodes.
pub(crate) fn block_node(b: &Block) -> Node {
    let mut n = Node::leaf(&b.id, &b.type_, b.variant.clone(), b.props.clone());
    n.version = b.version;
    n.style = b.style.filter(|s| *s != Style::default());
    n.bind = b.bind.clone();
    n.on = b.on.clone();
    n.children = b.children.iter().map(block_node).collect();
    n
}

/// A node under a parent of type `parent` as a stored block, with its
/// children; each must be accepted by its parent (`node.parent`).
fn node_block(parent: &str, b: &Node) -> Result<Block, FieldErrors> {
    refuse_common(parent, b)?;
    let children = b.children.iter().map(|c| node_block(&b.type_, c));
    Ok(Block {
        id: b.id.clone(),
        type_: b.type_.clone(),
        variant: b.variant.clone(),
        props: b.props.clone(),
        version: b.version,
        style: b.style.filter(|s| *s != Style::default()),
        bind: b.bind.clone(),
        on: b.on.clone(),
        children: children.collect::<Result<_, _>>()?,
    })
}

impl PageDoc {
    /// The tree: a root ([`ROOT_ID`], [`PAGE`]) holding one [`SECTION`] node
    /// per section (id from [`section_ids`], props `{}` or `{"anchor": ..}`,
    /// style from band and spacing), each holding its blocks.
    pub fn to_node(&self) -> Node {
        let mut root = Node::leaf(ROOT_ID, PAGE, None, json!({}));
        for (s, id) in self.sections.iter().zip(section_ids(self)) {
            let mut props = Map::new();
            if let Some(a) = &s.anchor {
                props.insert("anchor".into(), json!(a));
            }
            let mut n = Node::leaf(&id, SECTION, None, Value::Object(props));
            let style = Style {
                surface: s.band,
                space_block: s.spacing,
                gap: s.gap,
                width: s.width,
                hide_below: s.hide_below,
                hide_from: s.hide_from,
                ..Style::default()
            };
            n.style = (style != Style::default()).then_some(style);
            n.children = s.blocks.iter().map(block_node).collect();
            root.children.push(n);
        }
        root
    }

    /// The inverse of [`PageDoc::to_node`]. A section's id is written only
    /// when it differs from the id [`section_ids`] would derive for it at
    /// its position in the result. Errors (pointer "/doc"): `node.parent`,
    /// `style.not_allowed`, `node.props`, `node.variant`, `node.bind`, `node.on`.
    pub fn from_node(root: &Node) -> Result<PageDoc, FieldErrors> {
        if root.type_ != PAGE || root.bind.is_some() || root.on.is_some() || root.style.is_some() {
            return Err(refused(
                "node.parent",
                &root.id,
                "the root must be a plain page",
            ));
        }
        let mut sections = vec![];
        for s in &root.children {
            refuse_common(PAGE, s)?;
            if s.variant.is_some() {
                return Err(refused("node.variant", &s.id, "a section has no variant"));
            }
            let anchor = match &s.props {
                Value::Null => None,
                Value::Object(p) if p.iter().all(|(k, v)| k == "anchor" && v.is_string()) => {
                    p.get("anchor").and_then(Value::as_str).map(str::to_owned)
                }
                _ => {
                    return Err(refused(
                        "node.props",
                        &s.id,
                        "a section's only prop is anchor",
                    ));
                }
            };
            let blocks = s.children.iter().map(|b| node_block(SECTION, b));
            let blocks = blocks.collect::<Result<Vec<_>, _>>()?;
            let style = s.style.unwrap_or_default();
            sections.push(Section {
                id: Some(s.id.clone()),
                band: style.surface,
                spacing: style.space_block,
                anchor,
                gap: style.gap,
                width: style.width,
                hide_below: style.hide_below,
                hide_from: style.hide_from,
                blocks,
            });
        }
        let mut doc = PageDoc { sections };
        let want = section_ids(&doc);
        for i in 0..doc.sections.len() {
            let own = doc.sections[i].id.take();
            if section_ids(&doc) != want {
                doc.sections[i].id = own;
            }
        }
        Ok(doc)
    }
}

/// A node's pointer under a stored page's `doc`: a section, then a block,
/// then (map stage 5) children.
pub fn doc_pointer(path: &[usize]) -> String {
    let step = |(depth, i): (usize, &usize)| match depth {
        0 => format!("/sections/{i}"),
        1 => format!("/blocks/{i}"),
        _ => format!("/children/{i}"),
    };
    path.iter().enumerate().map(step).collect()
}

/// Every block of a stored page's `doc` value at any depth, in document
/// order (parents before children), with its pointer under the doc
/// ("/sections/{i}/blocks/{j}", then "/children/{k}"). A section that is not
/// an object, or blocks or children that are not a list, are skipped.
pub fn doc_blocks(doc: &Value) -> Vec<(String, &Value)> {
    fn tree<'a>(at: String, b: &'a Value, out: &mut Vec<(String, &'a Value)>) {
        let kids = b["children"].as_array().into_iter().flatten().enumerate();
        out.push((at.clone(), b));
        for (k, c) in kids {
            tree(format!("{at}/children/{k}"), c, out);
        }
    }
    let mut out = vec![];
    for (i, s) in doc["sections"].as_array().into_iter().flatten().enumerate() {
        for (j, b) in s["blocks"].as_array().into_iter().flatten().enumerate() {
            tree(format!("/sections/{i}/blocks/{j}"), b, &mut out);
        }
    }
    out
}

/// Visits every block of a stored doc, depth first, parents before children.
pub fn for_each_block_mut(doc: &mut Value, f: &mut dyn FnMut(&mut Value)) {
    let at: Vec<String> = doc_blocks(doc).into_iter().map(|(p, _)| p).collect();
    for p in at {
        if let Some(b) = doc.pointer_mut(&p) {
            f(b);
        }
    }
}

/// Writes every derived section id into a `doc` value (for readers that
/// need ids). Leaves a malformed doc as it is.
pub fn fill_section_ids(doc: &mut Value) {
    let ids = {
        let sections = doc["sections"].as_array().into_iter().flatten();
        let own: Vec<Option<&str>> = sections.map(|s| s["id"].as_str()).collect();
        let blocks = doc_blocks(doc);
        derive_ids(&own, blocks.iter().filter_map(|(_, b)| b["id"].as_str()))
    };
    let sections = doc.get_mut("sections").and_then(Value::as_array_mut);
    for (s, id) in sections.into_iter().flatten().zip(ids) {
        if let Some(o) = s.as_object_mut()
            && !o.get("id").is_some_and(Value::is_string)
        {
            o.insert("id".into(), Value::String(id));
        }
    }
}
