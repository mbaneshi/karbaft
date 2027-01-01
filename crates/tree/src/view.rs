//! Views: the dashboard's composable entries as Definitions of kind `view`,
//! and the reads they may show (UI primitives stage 6b-1, ADR 0047). A view
//! tree is a `Node` tree under a root of type `view`, checked by
//! [`check_view`] by who wrote it and edited by the page's operations
//! through [`rules`]. The kernel keeps descriptions only: a view's facts
//! reach the screen from a declared read at render time, as the signed-in
//! person, through a route that already exists. The assistant places only
//! the views it is offered ([`offer`]), under stricter rules (stage 6b-3).

use crate::definition::{Definition, Kind, VariantInfo, ensure_schema};
use crate::node::{Limits, Node, PAGE_LIMITS, check_limits_with};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::sync::{Arc, RwLock};

/// The type of a view tree's root.
pub const VIEW_ROOT: &str = "view";
/// A button that goes somewhere: all that a head or a table's rows hold.
const ACTION: &str = "view-action";

/// What a button may ask of the view that answers it (`asks`, instead of an
/// address). The view names what it answers in [`ViewDecl::answers`].
const ASKS: [&str; 2] = ["upload", "new"];

/// What a view holds: nothing (a leaf), other views (a layout view) or only
/// [`ACTION`]s (a head, a table's rows).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ViewAccepts {
    Nothing,
    Views,
    Actions,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ViewVariant {
    pub id: String,
    pub label: String,
    #[serde(default)]
    pub hint: String,
    #[serde(default)]
    pub description: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ViewFixture {
    pub id: String,
    pub label: String,
    pub node: Node,
}

/// One view Definition as data.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ViewDecl {
    /// Always holds a hyphen ([`register`]).
    #[serde(rename = "type")]
    pub type_: String,
    pub label: String,
    #[serde(default)]
    pub hint: String,
    pub description: String,
    pub group: String,
    /// The object schema of the props.
    pub schema: Value,
    /// At least one; the first is the default.
    pub variants: Vec<ViewVariant>,
    pub accepts: ViewAccepts,
    /// A declared read, [`ANY`] or [`RECORDS`]; `None`: literal props only.
    #[serde(default)]
    pub reads: Option<String>,
    /// What a head's button may ask of this view; each word is one of the asks.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub answers: Vec<String>,
    /// At least one; each passes [`check_view`] as a person.
    pub fixtures: Vec<ViewFixture>,
}

impl ViewDecl {
    /// The served form, in the one Definition format.
    pub fn definition(&self) -> Definition {
        let variants = self.variants.iter().map(|v| VariantInfo {
            id: v.id.clone(),
            label: v.label.clone(),
            hint: v.hint.clone(),
            description: v.description.clone(),
            body: None,
        });
        let fixtures = self.fixtures.iter().map(|f| {
            let node = serde_json::to_value(&f.node).expect("a node serializes");
            json!({"id": f.id, "label": f.label, "node": node})
        });
        Definition {
            kind: Kind::View,
            type_: self.type_.clone(),
            version: 1,
            label: self.label.clone(),
            hint: self.hint.clone(),
            description: self.description.clone(),
            icon: None,
            group: Some(self.group.clone()),
            region: Some("dashboard"),
            schema: self.schema.clone(),
            variants: variants.collect(),
            slots: vec![],
            fixtures: fixtures.collect(),
            reads: self.reads.as_ref().map(|r| json!({ "source": r })),
            acts: None,
            accepts: (self.accepts != ViewAccepts::Nothing).then(|| json!(self.accepts)),
            style: None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Shape {
    /// One item, whose fields a path may name.
    Scalar,
    /// Rows, consumed whole by the view.
    Records,
    /// One item and one list of rows: a path names the item's fields, and a
    /// view of rows takes the list.
    Listed,
}

/// A dashboard read: a name for a route that exists, read by the dashboard
/// as the signed-in person; the route keeps its own permission checks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct ReadDecl {
    /// `<owner>.<name>`, `[a-z0-9_.]`.
    pub name: &'static str,
    pub label: &'static str,
    pub shape: Shape,
    pub filters: &'static [&'static str],
    /// The item's fields `{{item.x}}` may name; empty: consumed whole.
    pub fields: &'static [&'static str],
    /// e.g. `GET /v1/<owner>/<name>`.
    pub route: &'static str,
    /// In words.
    pub permission: &'static str,
}

/// What the assistant may do with a view. A view without an offer is never
/// placed by the assistant (stage 6b-3).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Offer {
    /// For each `x-fact` prop, the fields of the view's read that fit it.
    #[serde(default)]
    pub facts: BTreeMap<String, Vec<String>>,
    /// The one read the assistant may bind where the view reads `"any"` or
    /// `"records"`; an offer of such a view without it stops the start.
    #[serde(default)]
    pub read: Option<String>,
    /// The only values the assistant may give an enum prop.
    #[serde(default)]
    pub only: BTreeMap<String, Vec<Value>>,
}

/// A view that takes whichever one-answer read a node binds.
const ANY: &str = "any";
/// A view that takes whichever read of rows a node binds.
const RECORDS: &str = "records";

/// The shape a view takes when it names no one read.
fn whichever(reads: &str) -> Option<Shape> {
    match reads {
        ANY => Some(Shape::Scalar),
        RECORDS => Some(Shape::Records),
        _ => None,
    }
}

#[derive(Clone)]
struct Loaded {
    owner: String,
    decl: Arc<ViewDecl>,
    validator: Arc<jsonschema::Validator>,
    signature: String,
    offer: Option<Arc<Offer>>,
}

struct ReadEntry {
    owner: String,
    decl: &'static ReadDecl,
}

static VIEWS: RwLock<Vec<Loaded>> = RwLock::new(Vec::new());
static READS: RwLock<Vec<ReadEntry>> = RwLock::new(Vec::new());

/// `^[a-z][a-z0-9]*(-[a-z0-9]+)+$`, at most 40 characters: no block, piece,
/// record, kernel node or style kind name holds a hyphen.
fn view_name(s: &str) -> bool {
    let mut parts = s.split('-');
    let first = parts.next().unwrap_or_default();
    let word = |p: &str| {
        !p.is_empty()
            && p.bytes()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
    };
    s.len() <= 40
        && first.bytes().next().is_some_and(|c| c.is_ascii_lowercase())
        && word(first)
        && s.contains('-')
        && parts.all(word)
}

fn ident(s: &str) -> bool {
    s.bytes().next().is_some_and(|c| c.is_ascii_lowercase())
        && s.bytes()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'_')
}

/// Adds a checked view for `owner`. The same declaration again is a no-op;
/// the same type declared differently is refused.
pub fn register(owner: &str, v: ViewDecl) -> anyhow::Result<()> {
    let t = v.type_.clone();
    anyhow::ensure!(
        view_name(&t),
        "view {t}: a view type is a-z and 0-9 words joined by hyphens, at least one hyphen, at most 40 characters"
    );
    let mut signature = serde_json::to_string(&v.definition().to_json()).expect("serializes");
    // Not in the served form, and still part of what was declared.
    if !v.answers.is_empty() {
        signature.push_str(&v.answers.join(","));
    }
    if let Some(old) = loaded(&t) {
        anyhow::ensure!(
            old.owner == owner && old.signature == signature,
            "view {t} is declared differently from before"
        );
        return Ok(());
    }
    anyhow::ensure!(!v.variants.is_empty(), "view {t}: no variant");
    for (i, x) in v.variants.iter().enumerate() {
        let once = v.variants[..i].iter().all(|o| o.id != x.id);
        anyhow::ensure!(!x.id.is_empty() && once, "view {t}: variant {:?}", x.id);
    }
    for a in &v.answers {
        anyhow::ensure!(
            ASKS.contains(&a.as_str()),
            "view {t}: {a} is not something a button asks"
        );
    }
    ensure_schema("view", &t, &v.schema)?;
    anyhow::ensure!(
        v.schema["type"] == "object",
        "view {t}: the schema is not an object schema"
    );
    let validator = jsonschema::validator_for(&v.schema)
        .map_err(|e| anyhow::anyhow!("view {t}: the schema does not compile: {e}"))?;
    if let Some(r) = v.reads.as_ref().filter(|r| whichever(r).is_none()) {
        anyhow::ensure!(read(r).is_some(), "view {t}: read {r} is not declared");
    }
    anyhow::ensure!(!v.fixtures.is_empty(), "view {t}: no fixture");
    let candidate = Loaded {
        owner: owner.to_owned(),
        decl: Arc::new(v),
        validator: Arc::new(validator),
        signature,
        offer: None,
    };
    let fixtures = &candidate.decl.fixtures;
    for (i, f) in fixtures.iter().enumerate() {
        let id = &f.id;
        anyhow::ensure!(
            fixtures[..i].iter().all(|o| &o.id != id),
            "view {t}: fixture {id} twice"
        );
        let root = under_root(f.node.clone());
        let errors = check_with(&root, Writer::Person, Some(&candidate));
        anyhow::ensure!(
            errors.is_empty(),
            "view {t}: fixture {id}: {}",
            errors
                .iter()
                .map(|(p, c)| format!("{c} at {p}"))
                .collect::<Vec<_>>()
                .join("; ")
        );
    }
    VIEWS.write().expect("view lock").push(candidate);
    Ok(())
}

fn under_root(child: Node) -> Node {
    Node {
        id: String::new(),
        type_: VIEW_ROOT.to_owned(),
        variant: None,
        props: json!({}),
        version: None,
        style: None,
        bind: None,
        on: None,
        children: vec![child],
    }
}

/// Takes every view of `owner` out; how many.
pub fn remove(owner: &str) -> usize {
    let mut table = VIEWS.write().expect("view lock");
    let before = table.len();
    table.retain(|e| e.owner != owner);
    before - table.len()
}

/// Offers a registered view of `owner` to the assistant. Each key is an
/// `x-fact` prop of its schema; each field is one its read declares. The
/// same offer again is a no-op. `remove(owner)` takes the offers with the views.
pub fn offer(owner: &str, type_: &str, o: Offer) -> anyhow::Result<()> {
    let mut table = VIEWS.write().expect("view lock");
    let mine = |e: &&mut Loaded| e.decl.type_ == type_ && e.owner == owner;
    let Some(e) = table.iter_mut().find(mine) else {
        anyhow::bail!("view {type_} is not a view of {owner}");
    };
    if let Some(old) = &e.offer {
        anyhow::ensure!(**old == o, "view {type_} was offered differently before");
        return Ok(());
    }
    let name = e.decl.reads.as_deref();
    let shape = o.read.as_deref().and_then(read).map(|r| r.shape);
    let fit = name.and_then(whichever) == shape && o.read.is_some() == shape.is_some();
    anyhow::ensure!(fit, "view {type_}: offer.read");
    let fields = o.read.as_deref().or(name).and_then(read).map(|r| r.fields);
    for (prop, fits) in &o.facts {
        anyhow::ensure!(
            e.decl.schema["properties"][prop]["x-fact"] == true,
            "view {type_}: {prop} is not a fact prop"
        );
        let Some(fields) = fields else {
            anyhow::bail!("view {type_} reads nothing, so no field fits {prop}");
        };
        for f in fits {
            let declared = fields.contains(&f.as_str());
            anyhow::ensure!(declared, "view {type_}: its read has no field {f}");
        }
    }
    for (prop, only) in &o.only {
        let all = e.decl.schema["properties"][prop]["enum"].as_array();
        let known = all.is_some_and(|a| only.iter().all(|v| a.contains(v)));
        anyhow::ensure!(known, "view {type_}: offer.only {prop}");
    }
    e.offer = Some(Arc::new(o));
    Ok(())
}

/// The offer of a view, if the assistant may place it.
pub fn offered(type_: &str) -> Option<Arc<Offer>> {
    loaded(type_).and_then(|l| l.offer)
}

/// Every offered view with its offer, by type.
pub fn offers() -> Vec<(Arc<ViewDecl>, Arc<Offer>)> {
    let table = VIEWS.read().expect("view lock");
    // The assistant sees the offer's read, never "any" or "records".
    let pair = |e: &Loaded| {
        let (mut d, o) = (e.decl.clone(), e.offer.clone()?);
        o.read
            .iter()
            .for_each(|r| Arc::make_mut(&mut d).reads = Some(r.clone()));
        for (prop, only) in &o.only {
            let f = &mut Arc::make_mut(&mut d).schema["properties"][prop];
            let was = f["enum"].as_array().cloned().unwrap_or_default();
            for key in ["enum", "x-labels"] {
                let mut keep = was.iter().map(|v| only.contains(v));
                let list = f.get_mut(key).and_then(Value::as_array_mut);
                list.into_iter()
                    .for_each(|a| a.retain(|_| keep.next() == Some(true)));
            }
        }
        Some((d, o))
    };
    let mut all: Vec<_> = table.iter().filter_map(pair).collect();
    all.sort_by(|a, b| a.0.type_.cmp(&b.0.type_));
    all
}

/// Adds a dashboard read for `owner`: named `<owner>.<name>`, not a public
/// source's name (one namespace). The same declaration again is a no-op.
pub fn register_read(owner: &str, r: ReadDecl) -> anyhow::Result<()> {
    let name = r.name;
    let rest = name.strip_prefix(&format!("{owner}."));
    anyhow::ensure!(
        rest.is_some_and(|r| r.split('.').all(ident)),
        "read {name}: the name must be {owner}.<name> in a-z, 0-9, _"
    );
    anyhow::ensure!(
        crate::source::source(name).is_none(),
        "read {name}: a public source has this name"
    );
    anyhow::ensure!(
        r.fields.iter().all(|f| ident(f)),
        "read {name}: a field is not a-z, 0-9, _"
    );
    let mut table = READS.write().expect("read lock");
    if let Some(old) = table.iter().find(|e| e.decl.name == name) {
        anyhow::ensure!(
            old.owner == owner && *old.decl == r,
            "read {name} is declared differently from before"
        );
        return Ok(());
    }
    table.push(ReadEntry {
        owner: owner.to_owned(),
        decl: Box::leak(Box::new(r)),
    });
    Ok(())
}

/// Takes every read of `owner` out; how many.
pub fn remove_reads(owner: &str) -> usize {
    let mut table = READS.write().expect("read lock");
    let before = table.len();
    table.retain(|e| e.owner != owner);
    before - table.len()
}

fn loaded(type_: &str) -> Option<Loaded> {
    let table = VIEWS.read().expect("view lock");
    table.iter().find(|e| e.decl.type_ == type_).cloned()
}

pub fn view(type_: &str) -> Option<Arc<ViewDecl>> {
    loaded(type_).map(|l| l.decl)
}

pub fn read(name: &str) -> Option<&'static ReadDecl> {
    let table = READS.read().expect("read lock");
    table.iter().find(|e| e.decl.name == name).map(|e| e.decl)
}

/// `Definition::to_json` of every view, by type.
pub fn views_json() -> Vec<Value> {
    let table = VIEWS.read().expect("view lock");
    let mut all: Vec<&Loaded> = table.iter().collect();
    all.sort_by(|a, b| a.decl.type_.cmp(&b.decl.type_));
    all.iter().map(|e| e.decl.definition().to_json()).collect()
}

/// Every read, by name.
pub fn reads_json() -> Vec<Value> {
    let table = READS.read().expect("read lock");
    let mut all: Vec<&ReadEntry> = table.iter().collect();
    all.sort_by_key(|e| e.decl.name);
    let json = |e: &&ReadEntry| serde_json::to_value(e.decl).expect("a read serializes");
    all.iter().map(json).collect()
}

/// Who wrote a view tree.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Writer {
    Person,
    Assistant,
}

/// A person: the page's bounds; the assistant: smaller ones.
pub fn limits(by: Writer) -> Limits {
    match by {
        Writer::Person => PAGE_LIMITS,
        Writer::Assistant => Limits {
            depth: 8,
            nodes: 60,
            children: 24,
        },
    }
}

/// Every problem of a view tree, with whole-tree pointers
/// ("/view/children/0/props/value"), at most one structural error per node.
/// The assistant's tree is also refused when it is empty (`view.empty`),
/// holds a view it is not offered (`view.not_offered`), a fact path to a
/// field that does not fit (`view.field`), a numeral in any text
/// (`view.fact`) or `<` or `>` in any text (`view.markup`).
pub fn check_view(root: &Node, by: Writer) -> Vec<(String, String)> {
    check_with(root, by, None)
}

/// Where a node sits: its pointer, its parent's type and the fields of the
/// repeat around it (`Some` inside a repeat).
struct Place<'a> {
    at: String,
    parent: String,
    repeat: Option<&'static [&'static str]>,
    node: &'a Node,
}

/// `{"press": {"command": …, "input": {…}}}` and nothing else. The input names
/// the row's id and, where the command takes it, its version: no constant.
fn is_press(on: &serde_json::Value) -> bool {
    let only = |v: &serde_json::Value, keys: &[&str]| {
        v.as_object()
            .filter(|o| o.len() == keys.len() && keys.iter().all(|k| o.contains_key(*k)))
            .is_some()
    };
    let press = &on["press"];
    only(on, &["press"])
        && only(press, &["command", "input"])
        && press["command"].as_str().is_some_and(|c| !c.is_empty())
        && press["input"].as_object().is_some_and(|i| {
            i.get("id").is_some_and(|v| v == "{{item.id}}")
                && i.iter().all(|(k, v)| {
                    matches!(k.as_str(), "id" | "version") && *v == format!("{{{{item.{k}}}}}")
                })
        })
}

fn check_with(root: &Node, by: Writer, extra: Option<&Loaded>) -> Vec<(String, String)> {
    let at = |p: &str, c: &str| vec![(p.to_owned(), c.to_owned())];
    let empty = root.props.as_object().is_some_and(|o| o.is_empty());
    let clean = root.bind.is_none()
        && root.style.is_none()
        && root.on.is_none()
        && root.variant.is_none()
        && root.version.is_none();
    if root.type_ != VIEW_ROOT || !root.id.is_empty() || !empty || !clean {
        return at("/view", "view.root");
    }
    let strict = by == Writer::Assistant;
    if strict && root.children.is_empty() {
        return at("/view", "view.empty");
    }
    let lookup = |t: &str| match extra {
        Some(e) if e.decl.type_ == t => Some(e.clone()),
        _ => loaded(t),
    };
    let mut out: Vec<(String, String)> = check_limits_with(root, &limits(by))
        .into_iter()
        .map(|(_, c)| ("/view".to_owned(), c))
        .collect();
    let mut seen = std::collections::HashSet::new();
    let mut stack: Vec<Place> = root
        .children
        .iter()
        .enumerate()
        .rev()
        .map(|(i, c)| Place {
            at: format!("/view/children/{i}"),
            parent: VIEW_ROOT.to_owned(),
            repeat: None,
            node: c,
        })
        .collect();
    let mut asking: Vec<(String, String)> = Vec::new();
    let mut answering: Vec<&str> = Vec::new();
    while let Some(p) = stack.pop() {
        let n = p.node;
        let fresh = seen.insert(n.id.clone());
        let Some(l) = lookup(&n.type_).filter(|_| n.type_ != VIEW_ROOT) else {
            let (ptr, code) = if n.type_ == VIEW_ROOT {
                (p.at.clone(), "node.parent")
            } else {
                (format!("{}/type", p.at), "block.unknown")
            };
            out.push((ptr, code.to_owned()));
            continue;
        };
        if strict && l.offer.is_none() {
            out.push((format!("{}/type", p.at), "view.not_offered".to_owned()));
            continue;
        }
        let d = &l.decl;
        let holds = |t: &str| {
            t == VIEW_ROOT || lookup(t).is_some_and(|x| holds_child(x.decl.accepts, &n.type_))
        };
        let lost_head = n.type_ == "view-head" && p.at != "/view/children/0";
        let href = n.props["href"].as_str().filter(|_| n.type_ == ACTION);
        // A row stands only under what holds buttons, the head apart.
        let no_row = p.parent == "view-head"
            || !lookup(&p.parent).is_some_and(|x| x.decl.accepts == ViewAccepts::Actions);
        // A button that runs a command: never the assistant's, never with an address.
        let press = !strict && n.type_ == ACTION && n.on.as_ref().is_some_and(is_press);
        // A head's button that asks a view of the screen, instead of going somewhere.
        let asks = n.props["asks"].as_str().filter(|_| n.type_ == ACTION);
        if let Some(word) = asks {
            asking.push((format!("{}/props/asks", p.at), word.to_owned()));
        }
        for word in ASKS {
            if d.answers.iter().any(|a| a == word) {
                answering.push(word);
            }
        }
        let structural = if !crate::change::id_ok(&n.id) {
            Some(("/id", "node.id"))
        } else if !fresh {
            Some(("/id", "node.taken"))
        } else if !holds(&p.parent) || lost_head {
            Some(("", "node.parent"))
        } else if href.is_some_and(|h| no_row && h.contains("{{")) {
            Some(("/props/href", "view.path"))
        } else if href.is_some_and(|h| h.ends_with("/new")) && n.props["may"].is_null() {
            Some(("/props/may", "required"))
        } else if asks.is_some() && p.parent != "view-head" {
            Some(("/props/asks", "view.path"))
        } else if asks.is_some() && href.is_some() {
            Some(("/props/asks", "invalid"))
        } else if asks.is_some() && n.props["may"].is_null() {
            Some(("/props/may", "required"))
        } else if n.style.is_some() {
            Some(("/style", "style.not_allowed"))
        } else if n.version.is_some() {
            Some(("/version", "composition.version"))
        } else if press && href.is_some() {
            Some(("/on", "node.on"))
        } else if press && no_row {
            Some(("/on", "view.path"))
        } else if n.type_ == ACTION
            && n.on.is_none()
            && href.is_none()
            && asks.is_none()
            && !d.schema["properties"]["href"].is_null()
        {
            Some(("/props/href", "required"))
        } else if n.on.is_some() && !press {
            Some(("/on", if strict { "view.on" } else { "node.on" }))
        } else if n
            .variant
            .as_ref()
            .is_some_and(|v| !d.variants.iter().any(|x| &x.id == v))
        {
            Some(("/variant", "view.variant"))
        } else {
            None
        };
        if let Some((ptr, code)) = structural {
            out.push((format!("{}{ptr}", p.at), code.to_owned()));
            continue;
        }
        let (bind_errors, item, repeat) = bind_check(n, &l, strict, p.repeat);
        if !bind_errors.is_empty() {
            out.extend(
                bind_errors
                    .into_iter()
                    .map(|(q, c)| (format!("{}{q}", p.at), c)),
            );
            continue;
        }
        if strict && n.bind.as_ref().is_some_and(|b| any_text(b, &markup)) {
            out.push((format!("{}/bind", p.at), "view.markup".to_owned()));
            continue;
        }
        out.extend(
            props_check(n, &l, by, item, p.repeat)
                .into_iter()
                .map(|(q, c)| (format!("{}{q}", p.at), c)),
        );
        for (i, c) in n.children.iter().enumerate().rev() {
            stack.push(Place {
                at: format!("{}/children/{i}", p.at),
                parent: n.type_.clone(),
                repeat: repeat.or(p.repeat),
                node: c,
            });
        }
    }
    // A button that asks is answered by exactly one view: never a dead button.
    for (at, word) in asking {
        if answering.iter().filter(|w| **w == word).count() != 1 {
            out.push((at, "view.unanswered".to_owned()));
        }
    }
    out
}

/// A literal a `where` may hold, as a page's binding.
fn literal(v: &Value) -> bool {
    match v {
        Value::String(s) => s.chars().count() <= 100 && !s.contains("{{"),
        Value::Number(_) | Value::Bool(_) | Value::Null => true,
        _ => false,
    }
}

type Fields = &'static [&'static str];

/// The errors of a node's `bind` (pointers under the node), the fields of
/// the scalar read it binds, and the fields of the repeat it opens.
fn bind_check(
    n: &Node,
    l: &Loaded,
    strict: bool,
    around: Option<Fields>,
) -> (Vec<(String, String)>, Option<Fields>, Option<Fields>) {
    use crate::source::{Bind, source};
    let d = &l.decl;
    let one = |p: &str, c: &str| (vec![(p.to_owned(), c.to_owned())], None, None);
    let Some(raw) = &n.bind else {
        return (vec![], None, None);
    };
    if around.is_some() {
        return one("/bind", "repeat.nested");
    }
    let layout = d.accepts == ViewAccepts::Views;
    if d.reads.is_none() && !layout {
        return one("", "node.bind");
    }
    let Ok(bind) = serde_json::from_value::<Bind>(raw.clone()) else {
        return one("/bind", "bind.shape");
    };
    let own = || l.offer.as_ref().filter(|_| strict)?.read.as_ref();
    let fits = |r: &ReadDecl, s: Shape| r.shape == s || r.shape == Shape::Listed;
    let of = |s: Shape| move |n: &&String| read(n).is_some_and(|r| fits(r, s));
    let named = d.reads.as_ref().and_then(|r| match whichever(r) {
        Some(s) => own().or(Some(&bind.from).filter(of(s))),
        None => Some(r),
    });
    let (filters, max, fields) = match (named, source(&bind.from)) {
        (Some(r), _) => match read(r).filter(|_| *r == bind.from) {
            Some(x) => (x.filters, crate::source::MAX_ITEMS, x.fields),
            None => return one("/bind/from", "bind.source"),
        },
        (None, Some((_, s))) if d.reads.is_none() => (s.filters, s.max_limit, s.fields),
        (None, _) => return one("/bind/from", "bind.source"),
    };
    let mut out = vec![];
    for (k, v) in &bind.where_ {
        if !filters.contains(&k.as_str()) || !literal(v) {
            out.push((format!("/bind/where/{k}"), "bind.where".to_owned()));
        }
    }
    if bind.limit.is_some_and(|l| l == 0 || l > max) {
        out.push(("/bind/limit".to_owned(), "bind.limit".to_owned()));
    }
    if !layout {
        // A view of rows names no field of the item beside them.
        let rows = d.reads.as_deref() == Some(RECORDS);
        let scalar = !rows && read(&bind.from).is_some_and(|r| fits(r, Shape::Scalar));
        return (out, scalar.then_some(fields), None);
    }
    if n.children.len() != 1 {
        out.push(("/children".to_owned(), "repeat.child".to_owned()));
    }
    (out, None, Some(fields))
}

/// A numeral of any script: Latin, Persian and Arabic-Indic digits, and
/// every other character Unicode calls numeric.
fn has_digit(s: &str) -> bool {
    s.chars().any(char::is_numeric)
}

fn markup(s: &str) -> bool {
    s.contains(['<', '>'])
}

/// True when `f` holds for a string anywhere in `v`: a value or a key, at
/// any depth.
fn any_text(v: &Value, f: &dyn Fn(&str) -> bool) -> bool {
    match v {
        Value::String(s) => f(s),
        Value::Array(a) => a.iter().any(|x| any_text(x, f)),
        Value::Object(o) => o.iter().any(|(k, x)| f(k) || any_text(x, f)),
        _ => false,
    }
}

/// Props: paths where a fact may come from a read, the rest against the
/// schema. For the assistant: no literal fact, no numeral and no markup in
/// any text, and a fact's path names a field its view's offer lists for it
/// (one error a prop, markup first).
fn props_check(
    n: &Node,
    l: &Loaded,
    by: Writer,
    item: Option<Fields>,
    repeat: Option<Fields>,
) -> Vec<(String, String)> {
    use crate::action::{ExprPath, Root};
    if n.props.is_null() {
        return schema_check(&json!({}), l, &[]);
    }
    let Some(props) = n.props.as_object() else {
        return vec![("/props".to_owned(), "type".to_owned())];
    };
    let schema = &l.decl.schema;
    let strict = by == Writer::Assistant;
    let mut out = vec![];
    // Props judged here and left out of the schema check: the paths, and for
    // the assistant the ones already refused.
    let mut paths = vec![];
    for (k, v) in props {
        let field = &schema["properties"][k];
        let fact = field["x-fact"] == true;
        let text = field["type"] == "string";
        let at = format!("/props/{k}");
        let whole = v
            .as_str()
            .filter(|s| s.starts_with("{{") && s.ends_with("}}"));
        let only = l.offer.as_ref().and_then(|o| o.only.get(k));
        let Some(s) = whole else {
            let code = match strict {
                true if any_text(v, &markup) => "view.markup",
                true if only.is_some_and(|o| !o.contains(v)) => "enum",
                true if fact || any_text(v, &has_digit) => "view.fact",
                _ => continue,
            };
            paths.push(k.as_str());
            out.push((at, code.to_owned()));
            continue;
        };
        paths.push(k.as_str());
        // `own`: the path reads the node's own read, so the offer's list applies.
        let (fields, own) = match (item, repeat) {
            (Some(f), _) if fact && !f.is_empty() => (f, strict),
            (_, Some(f)) if fact || text && !(strict && only.is_some()) => (f, false),
            _ => {
                out.push((at, "view.path".to_owned()));
                continue;
            }
        };
        let offer = l.offer.as_ref().and_then(|o| o.facts.get(k));
        let fits = |f: &String| !own || offer.is_some_and(|list| list.contains(f));
        let code = match ExprPath::parse(s) {
            Err(c) => c,
            Ok(p) if p.root != Root::Item => "expr.root",
            Ok(p) if p.segments.len() != 1 || !fields.contains(&p.segments[0].as_str()) => {
                "repeat.field"
            }
            Ok(p) if !fits(&p.segments[0]) => "view.field",
            Ok(_) => continue,
        };
        out.push((at, code.to_owned()));
    }
    let rest: serde_json::Map<String, Value> = props
        .iter()
        .filter(|(k, _)| !paths.contains(&k.as_str()))
        .map(|(k, v)| (k.clone(), v.clone()))
        .collect();
    out.extend(schema_check(&Value::Object(rest), l, &paths));
    out
}

/// Schema errors of `props`, with the path props' `required` entries left out.
fn schema_check(props: &Value, l: &Loaded, paths: &[&str]) -> Vec<(String, String)> {
    let errors = if paths.is_empty() {
        karb_base::validate::schema_errors(&l.validator, props)
    } else {
        let mut schema = l.decl.schema.clone();
        if let Some(req) = schema.get_mut("required").and_then(Value::as_array_mut) {
            req.retain(|r| r.as_str().is_none_or(|r| !paths.contains(&r)));
        }
        let Ok(v) = jsonschema::validator_for(&schema) else {
            return vec![("/props".to_owned(), "invalid".to_owned())];
        };
        karb_base::validate::schema_errors(&v, props)
    };
    errors
        .into_iter()
        .map(|(q, c, _)| (format!("/props{q}"), c))
        .collect()
}

fn holds_child(a: ViewAccepts, child: &str) -> bool {
    a == ViewAccepts::Views || (a == ViewAccepts::Actions && child == ACTION)
}

fn view_accepts(parent: &str, child: &str) -> bool {
    let holds = parent == VIEW_ROOT || view(parent).is_some_and(|v| holds_child(v.accepts, child));
    child != VIEW_ROOT && holds
}

fn view_style(_: &str, _: &str) -> bool {
    false
}

fn view_may_bind(t: &str) -> bool {
    view(t).is_some_and(|v| v.reads.is_some() || v.accepts == ViewAccepts::Views)
}

fn view_acts(_: &str) -> bool {
    false
}

fn view_is_container(t: &str) -> bool {
    view(t).is_some_and(|v| v.accepts != ViewAccepts::Nothing)
}

fn view_has_variant(t: &str) -> bool {
    t != VIEW_ROOT
}

/// The view tree's answers to the page's operations: no style, no `on`, no
/// pieces; nesting by [`ViewAccepts`] (an unknown type is left to
/// [`check_view`]); the writer's limits.
pub fn rules(by: Writer) -> crate::change::TreeRules<'static> {
    crate::change::TreeRules {
        accepts: &view_accepts,
        style_allowed: &view_style,
        may_bind: &view_may_bind,
        acts: &view_acts,
        is_container: &view_is_container,
        has_variant: &view_has_variant,
        pieces: false,
        limits: limits(by),
    }
}

/// The page's operations on a view tree, then [`check_view`].
pub fn apply(
    root: &Node,
    ops: &[crate::change::ChangeOp],
    by: Writer,
) -> Result<Node, karb_base::field_errors::FieldErrors> {
    let tree = crate::change::apply_tree_with(root, ops, &rules(by))?;
    let mut e = karb_base::field_errors::FieldErrors::default();
    for (ptr, code) in check_view(&tree, by) {
        e.insert(ptr, code.clone(), code);
    }
    if e.is_empty() { Ok(tree) } else { Err(e) }
}

/// The operations an assistant's view takes; it is offered no other kind.
pub const ASSISTANT_OPS: [&str; 6] = ["add", "remove", "move", "set", "variant", "bind"];

/// The streaming contract: of `ops` as they have arrived, how many leading
/// operations are shown and the tree they give. An operation counts only if
/// it is whole (it reads as a `ChangeOp`, so a node without its id or type
/// is held back), is one this writer's view takes, and applies after the
/// ones before it; the shown state is the longest such prefix whose tree
/// passes [`check_view`]. `(0, root)`: nothing yet.
pub fn view_prefix(root: &Node, ops: &[Value], by: Writer) -> (usize, Node) {
    let mut shown = (0, root.clone());
    let mut tree = root.clone();
    for (n, raw) in ops.iter().enumerate() {
        let taken = by == Writer::Person
            || (raw["op"].as_str()).is_some_and(|kind| ASSISTANT_OPS.contains(&kind));
        let Some(op) = serde_json::from_value(raw.clone()).ok().filter(|_| taken) else {
            break;
        };
        let Ok(next) = crate::change::apply_tree_with(&tree, &[op], &rules(by)) else {
            break;
        };
        tree = next;
        if check_view(&tree, by).is_empty() {
            shown = (n + 1, tree.clone());
        }
    }
    shown
}
