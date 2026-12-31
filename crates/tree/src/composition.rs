//! Pieces (compositions, UI primitives stage 5c, ADR 0039): a piece is a
//! Definition version whose variants carry a body, a node tree with paths
//! into the piece's props, named slots and repeats. A version is stored once
//! and never edited; a page places it linked to a version or detaches it.
//! A piece is never a way around a rule: it is checked by expansion with the
//! page's own checks.

use super::action::{ExprPath, Root};
use super::node::{self, Node, SECTION, SLOT, doc_blocks};
use super::page::Page;
use super::source::{self, BindSpec, REPEATS};
use crate::definition::{Definition, Kind, SlotDecl, VariantInfo};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::cell::RefCell;
use std::sync::{Arc, RwLock};

/// The longest list prop a piece may declare.
pub const MAX_LIST: u64 = 48;
/// The prefix of a site's or a pack's piece types.
pub const LIB_PREFIX: &str = "lib_";

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PieceVariant {
    pub id: String,
    pub label: String,
    #[serde(default)]
    pub hint: String,
    #[serde(default)]
    pub description: String,
    /// One node: a page block for region `page`, the `page` root for `page_template`.
    pub body: Node,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Region {
    Page,
    PageTemplate,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PieceDef {
    /// A site's or a pack's: `lib_<name>`.
    #[serde(rename = "type")]
    #[schemars(rename = "type")]
    pub type_: String,
    /// 1.., never edited once saved.
    pub version: u32,
    pub label: String,
    #[serde(default)]
    pub hint: String,
    /// What it is and when to use it (read by the assistant).
    #[serde(default)]
    pub description: String,
    pub region: Region,
    /// The props' JSON Schema: an object of text, link, image, number,
    /// boolean, choice and list fields.
    pub schema: Value,
    /// At least one; the first is the default.
    pub variants: Vec<PieceVariant>,
    #[serde(default)]
    pub slots: Vec<SlotDecl>,
    /// At least one, each valid against `schema`.
    pub fixtures: Vec<Value>,
}

impl PieceDef {
    pub fn definition(&self) -> Definition {
        let region = match self.region {
            Region::Page => "page",
            Region::PageTemplate => "page_template",
        };
        let variants = self.variants.iter().map(|v| VariantInfo {
            id: v.id.clone(),
            label: v.label.clone(),
            hint: v.hint.clone(),
            description: v.description.clone(),
            body: Some(serde_json::to_value(&v.body).expect("a node serializes")),
        });
        Definition {
            kind: Kind::Composition,
            type_: self.type_.clone(),
            version: self.version,
            label: self.label.clone(),
            hint: self.hint.clone(),
            description: self.description.clone(),
            icon: None,
            group: None,
            region: Some(region),
            schema: self.schema.clone(),
            variants: variants.collect(),
            slots: self.slots.clone(),
            fixtures: self.fixtures.clone(),
            reads: None,
            acts: None,
            accepts: None,
            style: None,
        }
    }

    /// The variant `id` names, or the first for `None`.
    pub fn variant(&self, id: Option<&str>) -> Option<&PieceVariant> {
        match id {
            None => self.variants.first(),
            Some(id) => self.variants.iter().find(|v| v.id == id),
        }
    }
}

/// Who installed a piece: the site's library (its rows), or later (5d) a
/// module or the base catalogue.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PieceOwner {
    Library,
    Module(String),
    Base,
}

/// Process-wide like the block table: page validation is a static function
/// of the entity and cannot reach a registry.
static PIECES: RwLock<Vec<(PieceOwner, Arc<PieceDef>)>> = RwLock::new(Vec::new());

thread_local! {
    static DRAFTS: RefCell<Vec<Arc<PieceDef>>> = const { RefCell::new(Vec::new()) };
}

/// Adds a piece version. The same (type, version) again is a no-op when it
/// is equal and refused when it is not.
pub fn install(owner: PieceOwner, p: PieceDef) -> anyhow::Result<()> {
    let mut t = PIECES.write().expect("piece lock");
    let same = |(_, e): &&(PieceOwner, Arc<PieceDef>)| e.type_ == p.type_ && e.version == p.version;
    if let Some((_, old)) = t.iter().find(same) {
        anyhow::ensure!(
            **old == p,
            "piece {}@{} is declared differently from before",
            p.type_,
            p.version
        );
        return Ok(());
    }
    t.push((owner, Arc::new(p)));
    Ok(())
}

/// Takes one version out; whether it was there.
pub fn remove(type_: &str, version: u32) -> bool {
    let mut t = PIECES.write().expect("piece lock");
    let before = t.len();
    t.retain(|(_, p)| !(p.type_ == type_ && p.version == version));
    before != t.len()
}

/// Takes out every piece of the base catalogue (its twins).
pub fn remove_base() {
    let mut t = PIECES.write().expect("piece lock");
    t.retain(|(o, _)| *o != PieceOwner::Base);
}

/// Installs the base catalogue's twins (stage 5d, ADR 0040): version 2 or
/// later of a base block, built from it (label, hint, description, schema,
/// variant labels, the block's fixture first) with the file's bodies and
/// fixtures, checked (`check_cycles`, `check_body`) and installed as
/// [`PieceOwner::Base`]. Any error fails the whole install, named
/// "twin <type>@<v>: <pointer> <code>".
pub fn install_twins(twins: Vec<Value>) -> anyhow::Result<()> {
    use super::blocks::{Slot, block_def};
    let mut batch: Vec<PieceDef> = vec![];
    for t in twins {
        let (ty, v) = (t["type"].as_str().unwrap_or(""), t["version"].as_u64());
        let name = format!("twin {ty}@{}", v.unwrap_or(0));
        let def = block_def(ty).filter(|d| d.slot == Slot::Page && v.unwrap_or(0) >= 2);
        let def = def.ok_or_else(|| anyhow::anyhow!("{name}: not a base block, or version < 2"))?;
        let shown = def.variants.iter().filter(|x| !x.deprecated);
        let bodies = t["variants"].as_array().cloned().unwrap_or_default();
        let ids = bodies.iter().map(|b| b["id"].as_str().unwrap_or(""));
        let same = ids.eq(shown.clone().map(|x| x.id));
        anyhow::ensure!(same, "{name}: not the block's variants");
        let mut variants = vec![];
        for (i, (x, b)) in shown.zip(&bodies).enumerate() {
            let v = json!({"id": x.id, "label": x.label, "hint": x.hint,
                           "description": x.description, "body": b["body"]});
            let v = serde_json::from_value::<PieceVariant>(v);
            variants.push(v.map_err(|e| anyhow::anyhow!("{name}: /variants/{i}/body {e}"))?);
        }
        let extra = t["fixtures"].as_array().into_iter().flatten();
        let fixtures: Vec<&Value> = std::iter::once(def.fixture()).chain(extra).collect();
        let built = "is built from layout primitives, with the same props.";
        let description = format!("{} Version {} {built}", def.description, v.unwrap_or(0));
        let p = json!({"type": ty, "version": v, "label": def.label, "hint": def.hint,
                       "description": description, "region": "page", "schema": def.schema,
                       "variants": variants, "fixtures": fixtures});
        batch.push(serde_json::from_value(p)?);
    }
    batch.retain(|p| piece(&p.type_, p.version).is_none_or(|o| *o != *p));
    for p in &batch {
        let mut errors = check_cycles(p, &batch);
        errors.extend(check_body(p));
        let all: Vec<String> = errors.iter().map(|(at, c)| format!("{at} {c}")).collect();
        let all = all.join(", ");
        anyhow::ensure!(errors.is_empty(), "twin {}@{}: {all}", p.type_, p.version);
    }
    batch
        .into_iter()
        .try_for_each(|p| install(PieceOwner::Base, p))
}

/// The library's entries become exactly `all` (`library::sync`).
pub fn replace_library(all: Vec<PieceDef>) {
    let mut t = PIECES.write().expect("piece lock");
    t.retain(|(o, _)| *o != PieceOwner::Library);
    t.extend(all.into_iter().map(|p| (PieceOwner::Library, Arc::new(p))));
}

/// Every known version of every type: the overlay first, then the registry.
fn all() -> Vec<Arc<PieceDef>> {
    let mut out = DRAFTS.with(|d| d.borrow().clone());
    let t = PIECES.read().expect("piece lock");
    out.extend(t.iter().map(|(_, p)| p.clone()));
    out
}

pub fn piece(type_: &str, version: u32) -> Option<Arc<PieceDef>> {
    all()
        .into_iter()
        .find(|p| p.type_ == type_ && p.version == version)
}

pub fn latest(type_: &str) -> Option<Arc<PieceDef>> {
    all()
        .into_iter()
        .filter(|p| p.type_ == type_)
        .max_by_key(|p| p.version)
}

pub fn versions(type_: &str) -> Vec<u32> {
    let mut v: Vec<u32> = all()
        .iter()
        .filter(|p| p.type_ == type_)
        .map(|p| p.version)
        .collect();
    v.sort_unstable();
    v.dedup();
    v
}

/// The latest version of each piece type, by type.
pub fn latest_each() -> Vec<Arc<PieceDef>> {
    let mut out: Vec<Arc<PieceDef>> = vec![];
    for p in all() {
        match out.iter_mut().find(|o| o.type_ == p.type_) {
            Some(o) if o.version < p.version => *o = p,
            Some(_) => {}
            None => out.push(p),
        }
    }
    out.sort_by(|a, b| a.type_.cmp(&b.type_));
    out
}

/// Whether any version of `type_` is known.
pub fn is_piece(type_: &str) -> bool {
    all().iter().any(|p| p.type_ == type_)
}

/// Whether a node is a piece instance (stage 5d): a piece type that
/// carries a version, or a piece type with no template block. A templated
/// type (a twin's block) without a version is its template.
pub fn is_instance(type_: &str, versioned: bool) -> bool {
    is_piece(type_) && (versioned || !has_template(type_))
}

/// Whether `type_` has a template block, so a node of it may carry no version.
pub fn has_template(type_: &str) -> bool {
    super::blocks::block_def(type_).is_some()
}

/// Runs `f` with `drafts` visible to every lookup above; the list before is
/// restored after, also on panic.
pub fn with_drafts<R>(drafts: &[PieceDef], f: impl FnOnce() -> R) -> R {
    struct Restore(Vec<Arc<PieceDef>>);
    impl Drop for Restore {
        fn drop(&mut self) {
            DRAFTS.with(|d| *d.borrow_mut() = std::mem::take(&mut self.0));
        }
    }
    let old = DRAFTS.with(|d| d.borrow().clone());
    let mut new: Vec<Arc<PieceDef>> = drafts.iter().cloned().map(Arc::new).collect();
    new.extend(old.iter().cloned());
    DRAFTS.with(|d| *d.borrow_mut() = new);
    let _restore = Restore(old);
    f()
}

/// The translatable props of an instance's piece version; `None` when none
/// is marked or the version is unknown.
pub fn translatable_of(block: &Value) -> Option<crate::definition::Translatable> {
    let t = block["type"].as_str()?;
    let p = piece(t, u32::try_from(block["version"].as_u64()?).ok()?)?;
    let spec = crate::definition::translatable(&p.schema);
    (spec != Default::default()).then_some(spec)
}

/// An image a piece's prop may name: on this site or https.
const IMG: &str = "^(/|https://)";

fn err(at: impl Into<String>, code: &str) -> (String, String) {
    (at.into(), code.to_owned())
}

fn ident(s: &str) -> bool {
    (1..=40).contains(&s.len())
        && s.bytes().next().is_some_and(|c| c.is_ascii_lowercase())
        && s.bytes()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'_')
}

/// The pointer of a node under a body root from its path.
fn under(path: &[usize]) -> String {
    path.iter().map(|i| format!("/children/{i}")).collect()
}

/// P7: each prop is text (at most 2,000 characters), markdown, a link, an
/// image with its alt, a number, a boolean, a choice, or (at the top) a list
/// of at most [`MAX_LIST`] objects of those kinds. `composition.prop`.
fn check_props_schema(s: &Value) -> Vec<(String, String)> {
    fn fields(obj: &Value, at: &str, top: bool, out: &mut Vec<(String, String)>) {
        let props = obj["properties"].as_object().into_iter().flatten();
        for (name, f) in props {
            let here = format!("{at}/properties/{name}");
            let alt = name.strip_suffix("_src").map(|s| format!("{s}_alt"));
            let ok = match f["type"].as_str() {
                Some("string") if alt.is_some() => {
                    f["pattern"] == IMG && alt.is_some_and(|a| obj["properties"].get(a).is_some())
                }
                Some("string") => {
                    f["enum"].is_array()
                        || f["pattern"] == super::blocks::HREF
                        || f["x-widget"] == "markdown"
                        || f["maxLength"].as_u64().is_some_and(|m| m <= 2000)
                }
                Some("number" | "integer" | "boolean") => true,
                Some("array") if top => {
                    let n = out.len();
                    let items = &f["items"];
                    let max = f["maxItems"].as_u64().is_some_and(|m| m <= MAX_LIST);
                    if items["type"] == "object" {
                        fields(items, &format!("{here}/items"), false, out);
                    }
                    max && items["properties"].is_object() && out.len() == n
                }
                _ => false,
            };
            if !ok {
                out.push(err(here, "composition.prop"));
            }
        }
    }
    let compiles = jsonschema::validator_for(s).is_ok();
    let vocabulary = crate::definition::check_schema(s).is_empty();
    if s["type"] != "object" || !s["properties"].is_object() || !compiles || !vocabulary {
        return vec![err("/schema", "composition.prop")];
    }
    let mut out = vec![];
    fields(s, "/schema", true, &mut out);
    out
}

/// The nearest repeat above `path` in `body`: `Ok(list prop)` or `Err(source)`.
fn repeat_above(body: &Node, path: &[usize]) -> Option<Result<String, ()>> {
    (0..path.len()).rev().find_map(|k| {
        let n = body.at(&path[..k])?;
        let spec = n
            .bind
            .clone()
            .filter(|_| REPEATS.contains(&n.type_.as_str()))?;
        Some(match serde_json::from_value::<BindSpec>(spec) {
            Ok(BindSpec::Each(e)) => Ok(ExprPath::parse(&e.each).ok()?.segments.join(".")),
            _ => Err(()),
        })
    })
}

/// Every string in `v` that holds "{{", with its pointer under `at`.
fn paths<'a>(v: &'a Value, at: String, out: &mut Vec<(String, &'a str)>) {
    match v {
        Value::String(s) if s.contains("{{") => out.push((at, s)),
        Value::Array(a) => a
            .iter()
            .enumerate()
            .for_each(|(i, x)| paths(x, format!("{at}/{i}"), out)),
        Value::Object(o) => o
            .iter()
            .for_each(|(k, x)| paths(x, format!("{at}/{k}"), out)),
        _ => {}
    }
}

/// The checks on a body as written: ids, slots, paths and list repeats.
fn body_errors(p: &PieceDef, body: &Node, at: &str) -> Vec<(String, String)> {
    let mut out = vec![];
    let mut ids = std::collections::HashSet::new();
    let mut slots = vec![];
    let prop = |n: &str| &p.schema["properties"][n];
    for (path, n) in body.walk() {
        let here = format!("{at}{}", under(&path));
        let ok = (1..=40).contains(&n.id.len())
            && n.id
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-');
        if !ok {
            out.push(err(format!("{here}/id"), "block.id"));
        } else if !ids.insert(n.id.as_str()) {
            out.push(err(format!("{here}/id"), "block.duplicate_id"));
        }
        let parent = path.split_last().and_then(|(_, up)| body.at(up));
        let fill = parent.is_some_and(|u| u.version.is_some());
        if n.type_ == SLOT && !fill {
            let name = n.props["name"].as_str().unwrap_or("");
            let declared = p.slots.iter().any(|s| s.name == name);
            let in_repeat = repeat_above(body, &path).is_some();
            if !declared
                || slots.contains(&name)
                || !n.children.is_empty()
                || in_repeat
                || path.is_empty()
            {
                out.push(err(here.clone(), "composition.slot"));
            }
            slots.push(name);
        }
        let each = n.bind.as_ref().is_some_and(|b| b.get("each").is_some());
        if each && REPEATS.contains(&n.type_.as_str()) {
            let errors = source::repeat_errors(n, true);
            out.extend(errors.into_iter().map(|(q, c)| (format!("{here}{q}"), c)));
            let list = ExprPath::parse(n.bind.as_ref().unwrap()["each"].as_str().unwrap_or(""));
            if list.is_ok_and(|l| prop(&l.segments[0])["type"] != "array") {
                out.push(err(format!("{here}/bind/each"), "repeat.each"));
            }
        }
        let mut found = vec![];
        paths(&n.props, format!("{here}/props"), &mut found);
        for (ptr, s) in found {
            let code = match ExprPath::parse(s) {
                Err(c) => c,
                Ok(x) if x.segments.len() != 1 => "expr.path",
                Ok(x) if x.root == Root::Props => {
                    if prop(&x.segments[0]).is_object() {
                        continue;
                    }
                    "composition.prop"
                }
                Ok(x) if x.root == Root::Item => match repeat_above(body, &path) {
                    None => "expr.root",
                    Some(Err(())) => continue,
                    Some(Ok(list)) => {
                        let items = &prop(&list)["items"];
                        let at = items["$ref"].as_str().and_then(|r| r.strip_prefix('#'));
                        let items = at.and_then(|r| p.schema.pointer(r)).unwrap_or(items);
                        let fields = &items["properties"];
                        if fields.get(&x.segments[0]).is_some() {
                            continue;
                        }
                        "repeat.field"
                    }
                },
                Ok(_) => "expr.root",
            };
            out.push(err(ptr, code));
        }
    }
    let missing = p.slots.iter().filter(|s| !slots.contains(&s.name.as_str()));
    out.extend(missing.map(|_| err(at, "composition.slot")));
    out
}

/// What a subtree costs at its worst: nodes, depth, a node with too many
/// children, blocks that read (a source repeat counts as one).
#[derive(Default)]
struct Worst {
    nodes: usize,
    depth: usize,
    wide: bool,
    reads: usize,
}

/// Each repeat at its worst case: a list prop at its `maxItems` (`schema`
/// is the props schema of the body it sits in), a source at the binding's
/// limit, else the source's maximum; a piece inside at its largest variant.
fn worst(n: &Node, schema: &Value, depth: usize) -> Worst {
    let instance = n
        .version
        .and_then(|v| piece(&n.type_, v))
        .filter(|_| depth < 8);
    if n.type_ == SLOT && n.version.is_none() && !n.children.is_empty() {
        // A fill: its blocks.
        return sum(n.children.iter().map(|c| worst(c, schema, depth)), 0, false);
    }
    if let Some(p) = instance {
        let body = p
            .variants
            .iter()
            .map(|v| worst(&v.body, &p.schema, depth + 1));
        let body = body.max_by_key(|w| w.nodes).unwrap_or_default();
        let fills = sum(n.children.iter().map(|c| worst(c, schema, depth)), 0, false);
        return Worst {
            nodes: body.nodes + fills.nodes,
            depth: body.depth.max(fills.depth + 1),
            wide: body.wide || fills.wide,
            reads: body.reads + fills.reads,
        };
    }
    if n.type_ == SLOT {
        return Worst::default();
    }
    let spec = n
        .bind
        .clone()
        .filter(|_| REPEATS.contains(&n.type_.as_str()));
    let spec = spec.and_then(|b| serde_json::from_value::<BindSpec>(b).ok());
    let (k, reads) = match &spec {
        Some(BindSpec::Each(e)) => {
            let list = ExprPath::parse(&e.each)
                .map(|x| x.segments.join("."))
                .unwrap_or_default();
            (
                schema["properties"][list]["maxItems"]
                    .as_u64()
                    .unwrap_or(MAX_LIST) as usize,
                0,
            )
        }
        Some(BindSpec::Source(b)) => {
            let max = source::source(&b.from).map_or(source::MAX_ITEMS, |(_, d)| d.max_limit);
            (b.limit.unwrap_or(max).min(max) as usize, 1)
        }
        None => (1, usize::from(super::blocks::reads_of(&n.type_).is_some())),
    };
    let kids = n.children.iter().map(|c| worst(c, schema, depth));
    let mut w = sum(kids, 1, n.children.len() * k > node::MAX_CHILDREN);
    if spec.is_some() {
        w.nodes = 1 + (w.nodes - 1) * k;
        w.reads *= k;
    }
    w.reads += reads;
    w
}

fn sum(all: impl Iterator<Item = Worst>, own: usize, wide: bool) -> Worst {
    let mut w = Worst {
        nodes: own,
        wide,
        ..Worst::default()
    };
    for c in all {
        w.nodes += c.nodes;
        w.depth = w.depth.max(c.depth);
        w.wide |= c.wide;
        w.reads += c.reads;
    }
    w.depth += own;
    w
}

/// The limit codes of a worst case, at `at`; `above`: nodes over the subtree.
fn limits(w: &Worst, above: usize, at: &str) -> Vec<(String, String)> {
    [
        (w.depth + above > node::MAX_DEPTH, "node.depth"),
        (w.nodes + above > node::MAX_NODES, "node.count"),
        (w.wide, "node.children"),
        (w.reads > source::MAX_BOUND, "bind.count"),
    ]
    .into_iter()
    .filter(|(bad, _)| *bad)
    .map(|(_, c)| err(at, c))
    .collect()
}

/// Whether a props error points at an item path a source fills at render
/// (the item's value is checked there).
fn item_literal(doc: &Value, ptr: &str, code: &str) -> bool {
    let path_code = code.starts_with("repeat.") || code.starts_with("expr.");
    let v = doc
        .pointer(ptr)
        .and_then(Value::as_str)
        .filter(|_| !path_code);
    v.is_some_and(|s| s.starts_with("{{item."))
}

/// The block of `doc` an error pointer falls in: the longest block pointer
/// that starts it, with the block.
fn block_at<'a>(doc: &'a Value, ptr: &str) -> Option<(String, &'a Value)> {
    let rest = ptr.strip_prefix("/doc")?;
    let all = doc_blocks(&doc["doc"]);
    let hit = all.into_iter().filter(|(b, _)| {
        rest.strip_prefix(b.as_str())
            .is_some_and(|r| r.is_empty() || r.starts_with('/'))
    });
    hit.max_by_key(|(b, _)| b.len())
        .map(|(b, v)| (format!("/doc{b}"), v))
}

/// `Page::check` of a one-section page holding a variant's expansion with
/// `props`, its pointers rewritten under the body at `at`.
fn expansion_errors(p: &PieceDef, body: &Node, props: &Value, at: &str) -> Vec<(String, String)> {
    let (nodes, origins) = super::expand::for_check(p, body, props);
    let template = p.region == Region::PageTemplate;
    let doc = match (template, nodes.first()) {
        (true, Some(root)) => match super::page::PageDoc::from_node(root) {
            Ok(d) => serde_json::to_value(d).expect("doc"),
            Err(_) => return vec![err(format!("{at}/type"), "composition.region")],
        },
        _ => {
            let blocks: Vec<_> = nodes.iter().map(super::expand::plain_block).collect();
            serde_json::json!({"sections": [{"blocks": blocks}]})
        }
    };
    let page =
        serde_json::json!({"slug": "piece-check", "title": "-", "published": false, "doc": doc});
    let mut out = vec![];
    for (ptr, code) in super::page::check_doc(&page, true) {
        if item_literal(&page, &ptr, &code) {
            continue;
        }
        let mapped = block_at(&page, &ptr).and_then(|(b, v)| {
            let k: usize = v["id"]
                .as_str()?
                .strip_prefix('n')?
                .split('-')
                .next()?
                .parse()
                .ok()?;
            Some(format!("{at}{}{}", origins.get(k)?, &ptr[b.len()..]))
        });
        out.push((mapped.unwrap_or_else(|| at.to_owned()), code));
    }
    out
}

/// `(pointer under the piece, code)`: the props schema (P7), the version,
/// the slots, the region, every body as written (ids, slots, paths, list
/// repeats), then each variant expanded with each fixture and checked as a
/// page, and the limits with every repeat at its worst case. A piece inside
/// is looked up through the overlay and the registry.
pub fn check_body(p: &PieceDef) -> Vec<(String, String)> {
    // A twin's props are its block's, checked when the catalogue installs.
    let twin = super::blocks::block_def(&p.type_).is_some_and(|d| d.schema == p.schema);
    let mut out = check_props_schema(&p.schema);
    out.retain(|_| !twin);
    if p.version == 0 {
        out.push(err("/version", "composition.version"));
    }
    if p.variants.is_empty() {
        out.push(err("/variants", "block.variant"));
    }
    if p.fixtures.is_empty() {
        out.push(err("/fixtures", "composition.prop"));
    }
    if let Ok(v) = jsonschema::validator_for(&p.schema) {
        for (i, f) in p.fixtures.iter().enumerate() {
            let errors = karb_base::validate::schema_errors(&v, f).into_iter();
            out.extend(errors.map(|(q, c, _)| (format!("/fixtures/{i}{q}"), c)));
        }
    }
    for (i, s) in p.slots.iter().enumerate() {
        let known = |t: &String| t == "page" || node::page_accepts(SECTION, t);
        let once = p.slots[..i].iter().all(|o| o.name != s.name);
        let fits =
            (1..=48).contains(&s.max) && !s.accepts.is_empty() && s.accepts.iter().all(known);
        if !ident(&s.name) || !once || !fits {
            out.push(err(format!("/slots/{i}"), "composition.slot"));
        }
    }
    let template = p.region == Region::PageTemplate;
    for (i, v) in p.variants.iter().enumerate() {
        let at = format!("/variants/{i}/body");
        if template != (v.body.type_ == node::PAGE) {
            out.push(err(format!("{at}/type"), "composition.region"));
            continue;
        }
        out.extend(body_errors(p, &v.body, &at));
        for f in &p.fixtures {
            out.extend(expansion_errors(p, &v.body, f, &at));
        }
        let w = worst(&v.body, &p.schema, 0);
        out.extend(limits(&w, if template { 0 } else { 2 }, &at));
    }
    let mut seen = std::collections::HashSet::new();
    out.retain(|e| seen.insert(e.clone()));
    out
}

/// `composition.cycle` at each node of `p`'s bodies that places, directly
/// or through other pieces (`batch` first, then the overlay and the
/// registry), `p`'s own type and version.
pub fn check_cycles(p: &PieceDef, batch: &[PieceDef]) -> Vec<(String, String)> {
    fn back(
        t: &str,
        v: u32,
        p: &PieceDef,
        batch: &[PieceDef],
        seen: &mut Vec<(String, u32)>,
    ) -> bool {
        if t == p.type_ && v == p.version {
            return true;
        }
        if seen.contains(&(t.to_owned(), v)) {
            return false;
        }
        seen.push((t.to_owned(), v));
        let q = batch
            .iter()
            .find(|q| q.type_ == t && q.version == v)
            .cloned();
        let Some(q) = q.or_else(|| piece(t, v).map(|a| (*a).clone())) else {
            return false;
        };
        let mut all = q
            .variants
            .iter()
            .flat_map(|x| x.body.walk().map(|(_, n)| n.clone()).collect::<Vec<_>>());
        all.any(|n| n.version.is_some_and(|w| back(&n.type_, w, p, batch, seen)))
    }
    let mut out = vec![];
    for (i, var) in p.variants.iter().enumerate() {
        for (path, n) in var.body.walk() {
            if n.version
                .is_some_and(|v| back(&n.type_, v, p, batch, &mut vec![]))
            {
                out.push(err(
                    format!("/variants/{i}/body{}", under(&path)),
                    "composition.cycle",
                ));
            }
        }
    }
    out
}

/// One stored instance (pointers under the block): its version known
/// (`composition.version`), a piece of region page (`composition.region`),
/// its variant (`block.variant`), its props against the version's schema
/// and with their alt texts, its slot fills (`composition.slot`: a declared
/// name at most once, fills of accepted types, at most `max`).
pub fn check_instance(b: &Value) -> Vec<(String, String)> {
    let t = b["type"].as_str().unwrap_or("");
    let found = b["version"]
        .as_u64()
        .and_then(|v| piece(t, u32::try_from(v).ok()?));
    let Some(p) = found else {
        return vec![err("/version", "composition.version")];
    };
    let mut out = vec![];
    if p.region != Region::Page {
        out.push(err("/type", "composition.region"));
    }
    if p.variant(b["variant"].as_str()).is_none() {
        out.push(err("/variant", "block.variant"));
    }
    let mut props = vec![];
    if let Ok(v) = jsonschema::validator_for(&p.schema) {
        let errors = karb_base::validate::schema_errors(&v, &b["props"]).into_iter();
        props.extend(errors.map(|(q, c, _)| (q, c)));
    }
    super::blocks::missing_alt(&b["props"], "", &mut props);
    out.extend(props.into_iter().map(|(q, c)| (format!("/props{q}"), c)));
    let mut seen = vec![];
    for (i, f) in b["children"].as_array().into_iter().flatten().enumerate() {
        let name = f["props"]["name"].as_str().unwrap_or("");
        let kids = f["children"].as_array().map_or(&[][..], Vec::as_slice);
        let decl = p.slots.iter().find(|s| s.name == name);
        match decl {
            Some(d)
                if f["type"] == SLOT
                    && !seen.contains(&name)
                    && kids.len() <= usize::from(d.max) =>
            {
                seen.push(name);
                for (j, c) in kids.iter().enumerate() {
                    let ct = c["type"].as_str().unwrap_or("");
                    let page = |a: &String| a == "page" && node::page_accepts(SECTION, ct);
                    if !d.accepts.iter().any(|a| a == ct || page(a)) {
                        out.push(err(
                            format!("/children/{i}/children/{j}"),
                            "composition.slot",
                        ));
                    }
                }
            }
            _ => out.push(err(format!("/children/{i}"), "composition.slot")),
        }
    }
    out
}

/// The whole page after expansion, every repeat at its worst case:
/// `node.depth`, `node.count`, `node.children` and `bind.count` at "/doc";
/// an expanded id that is taken (`block.duplicate_id` at the instance's
/// `/id`); every expanded node through the checks a stored node gets, its
/// errors at the instance.
pub fn check_page(page: &Page) -> Vec<(String, String)> {
    let raw = serde_json::to_value(page).expect("page");
    let stored: Vec<(String, String)> = doc_blocks(&raw["doc"])
        .into_iter()
        .filter(|(_, b)| is_instance(b["type"].as_str().unwrap_or(""), b.get("version").is_some()))
        .map(|(p, b)| {
            (
                format!("/doc{p}"),
                b["id"].as_str().unwrap_or("").to_owned(),
            )
        })
        .collect();
    let owner = |id: &str| {
        let mine = stored
            .iter()
            .filter(|(_, s)| id.starts_with(&format!("{s}-")));
        mine.max_by_key(|(_, s)| s.len()).map(|(p, _)| p.clone())
    };
    let ex = super::expand::expanded(page);
    let tree = ex.doc.to_node();
    let mut out = limits(&worst(&tree, &Value::Null, 0), 0, "/doc");
    let mut count = std::collections::HashMap::<String, (usize, usize)>::new();
    for (_, n) in tree.walk().filter(|(p, _)| p.len() >= 2) {
        count.entry(n.id.clone()).or_default().0 += 1;
    }
    let raw_blocks = doc_blocks(&raw["doc"]);
    for id in raw_blocks.iter().filter_map(|(_, b)| b["id"].as_str()) {
        count.entry(id.to_owned()).or_default().1 += 1;
    }
    for (id, _) in count.iter().filter(|(_, (all, own))| *all > 1 && all > own) {
        if let Some(at) = owner(id) {
            out.push(err(format!("{at}/id"), "block.duplicate_id"));
        }
    }
    let ex = serde_json::to_value(&ex).expect("page");
    for (ptr, code) in super::page::check_doc(&ex, false) {
        let Some((_, b)) = block_at(&ex, &ptr) else {
            continue;
        };
        let id = b["id"].as_str().unwrap_or("");
        if count.get(id).is_some_and(|(_, own)| *own > 0) || item_literal(&ex, &ptr, &code) {
            continue;
        }
        if let Some(at) = owner(id) {
            out.push(err(at, &code));
        }
    }
    out.sort();
    out.dedup();
    out
}
