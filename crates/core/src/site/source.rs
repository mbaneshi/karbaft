//! Sources: the named public reads a page block may show (map primitive 5,
//! Binding). Every source is public by declaration and declared in code by a
//! module or by the server; a binding names one. The kernel keeps only the
//! declared fields and never returns more than the limit, whatever the
//! source's read returns. No value from a visitor reaches a source: a
//! binding's filters and limit are what the owner saved.

use super::blocks::reads_of;
use super::node::{Node, doc_pointer};
use crate::entity::EntityDef;
use crate::module_db::Read;
use crate::public_page::{PageError, PageFuture};
use crate::text::Lang;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};
use std::collections::BTreeMap;
use std::sync::RwLock;

/// What a read gets: the binding's filters (declared names only, literal
/// values that filter), the limit (already clamped to 1..=max_limit) and
/// the page's language: `None` for the site's base language, else the
/// second language the page is shown in.
#[derive(Debug, Clone)]
pub struct SourceQuery {
    pub filters: BTreeMap<String, Value>,
    pub limit: u32,
    pub lang: Option<Lang>,
}

/// Returns a JSON array of objects (records).
pub type SourceRead = for<'a> fn(&'a mut Read, &'a SourceQuery) -> PageFuture<'a>;

pub struct SourceDecl {
    /// `<owner>.<name>`, `[a-z0-9_.]`, e.g. `shop.products`, `site.posts`.
    pub name: &'static str,
    /// The entity type it reads; must exist, have no retention rule and not
    /// be an intake record (checked at boot).
    pub record: &'static str,
    /// Persian label for the editor.
    pub label: &'static str,
    /// The name the items take: `block.data.<key>` and the template name `<key>`.
    pub key: &'static str,
    /// The only fields an item keeps.
    pub fields: &'static [&'static str],
    /// The names `where` may use (equality).
    pub filters: &'static [&'static str],
    /// 1..=[`MAX_ITEMS`].
    pub max_limit: u32,
    pub read: SourceRead,
}

/// The most items any source may promise.
pub const MAX_ITEMS: u32 = 48;
/// The most reading blocks on one page.
pub const MAX_BOUND: usize = 8;
/// Names a block's template context already uses; a key may not be one.
pub const TAKEN_KEYS: [&str; 7] = [
    "block", "page", "site", "booking", "sent", "errors", "values",
];
/// The longest text a `where` value may hold.
const WHERE_TEXT: usize = 100;

struct Entry {
    owner: String,
    decl: &'static SourceDecl,
    signature: String,
}

/// Process-wide, like the module blocks: page validation is a static
/// function of the entity, so it cannot reach a registry.
static SOURCES: RwLock<Vec<Entry>> = RwLock::new(Vec::new());

fn ident(s: &str) -> bool {
    s.bytes().next().is_some_and(|c| c.is_ascii_lowercase())
        && s.bytes()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'_')
}

fn signature(d: &SourceDecl) -> String {
    format!(
        "{}|{}|{}|{}|{:?}|{:?}|{}",
        d.name, d.record, d.label, d.key, d.fields, d.filters, d.max_limit
    )
}

/// Adds a checked source for `owner` (a module id, or "site" for the
/// kernel's records). The same declaration again is a no-op (a process may
/// boot several sites); the same name declared differently is refused.
pub fn register(owner: &str, d: SourceDecl) -> anyhow::Result<()> {
    let name = d.name;
    let rest = name.strip_prefix(&format!("{owner}."));
    anyhow::ensure!(
        rest.is_some_and(|r| r.split('.').all(ident)),
        "source {name}: the name must be {owner}.<name> in a-z, 0-9, _"
    );
    anyhow::ensure!(
        ident(d.key) && !TAKEN_KEYS.contains(&d.key),
        "source {name}: key {:?} is not a free name",
        d.key
    );
    anyhow::ensure!(!d.fields.is_empty(), "source {name}: no fields");
    anyhow::ensure!(
        (1..=MAX_ITEMS).contains(&d.max_limit),
        "source {name}: max_limit must be 1 to {MAX_ITEMS}"
    );
    anyhow::ensure!(
        crate::view::read(name).is_none(),
        "source {name}: a dashboard read has this name"
    );
    let signature = signature(&d);
    let mut table = SOURCES.write().expect("source lock");
    if let Some(old) = table.iter().find(|e| e.decl.name == name) {
        anyhow::ensure!(
            old.owner == owner && old.signature == signature,
            "source {name} is declared differently from before"
        );
        return Ok(());
    }
    table.push(Entry {
        owner: owner.to_owned(),
        decl: Box::leak(Box::new(d)),
        signature,
    });
    Ok(())
}

/// Takes every source of `owner` out.
pub fn remove(owner: &str) {
    SOURCES
        .write()
        .expect("source lock")
        .retain(|e| e.owner != owner);
}

/// The source, with its owner.
pub fn source(name: &str) -> Option<(String, &'static SourceDecl)> {
    let table = SOURCES.read().expect("source lock");
    let e = table.iter().find(|e| e.decl.name == name)?;
    Some((e.owner.clone(), e.decl))
}

/// `{name, label, filters, max_limit}` of every source, by name: the
/// editor's `x-sources`.
pub fn sources_json() -> Vec<Value> {
    let table = SOURCES.read().expect("source lock");
    let mut all: Vec<&Entry> = table.iter().collect();
    all.sort_by_key(|e| e.decl.name);
    all.iter()
        .map(|e| {
            let d = e.decl;
            json!({"name": d.name, "label": d.label, "filters": d.filters, "max_limit": d.max_limit})
        })
        .collect()
}

/// Boot: every source owned by one of `owners` names a record in `defs`
/// that is not an intake record and has no retention rule (the kernel's
/// marks of personal data). The error names the source and the record.
pub(crate) fn check_records(owners: &[&str], defs: &[&EntityDef]) -> anyhow::Result<()> {
    let table = SOURCES.read().expect("source lock");
    for e in table.iter().filter(|e| owners.contains(&e.owner.as_str())) {
        let (name, record) = (e.decl.name, e.decl.record);
        let Some(def) = defs.iter().find(|d| d.type_ == record) else {
            anyhow::bail!("source {name}: record {record} does not exist");
        };
        anyhow::ensure!(
            !def.is_intake(),
            "source {name}: record {record} is an intake record (personal data); a page may not read it"
        );
        anyhow::ensure!(
            def.retention_days.is_none(),
            "source {name}: record {record} has a retention rule (personal data); a page may not read it"
        );
    }
    Ok(())
}

/// A binding: what a block reads. Stored as JSON on the block, parsed here.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Bind {
    pub from: String,
    #[serde(default, rename = "where", skip_serializing_if = "BTreeMap::is_empty")]
    pub where_: BTreeMap<String, Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
}

/// How a block's props make its binding when the node has none (decision B2).
#[derive(Debug, Clone, Copy)]
pub struct BlockRead {
    pub source: &'static str,
    /// The prop that holds the limit, if any; else `default_limit`.
    pub limit_prop: Option<&'static str>,
    pub default_limit: u32,
    /// `(filter, prop)`: the filter takes the prop's value; absent, null or
    /// "" adds no filter.
    pub where_props: &'static [(&'static str, &'static str)],
}

/// A literal a `where` may hold: text of at most 100 characters without
/// "{{", a number, a boolean, or null (no filter).
fn literal(v: &Value) -> bool {
    match v {
        Value::String(s) => s.chars().count() <= WHERE_TEXT && !s.contains("{{"),
        Value::Number(_) | Value::Bool(_) | Value::Null => true,
        _ => false,
    }
}

/// Whether a filter value filters at all.
fn filters(v: &Value) -> bool {
    !(v.is_null() || v.as_str() == Some(""))
}

/// Errors of a stored block's `bind`, pointers under the block
/// ("/bind/where/colour"): `bind.shape`, `bind.source` (unknown, or not the
/// source the block's Definition reads), `bind.where` (a name the source
/// does not filter on, or not a literal), `bind.limit` (0 or over the
/// source's maximum). No `bind`, or null, is no error.
pub fn bind_errors(block: &Value, reads: &BlockRead) -> Vec<(String, String)> {
    source_errors(&block["bind"], Some(reads.source))
}

/// [`bind_errors`] of a raw `bind`; `only`: the one source it may name.
fn source_errors(raw: &Value, only: Option<&str>) -> Vec<(String, String)> {
    if raw.is_null() {
        return vec![];
    }
    let one = |p: &str, c: &str| vec![(p.to_owned(), c.to_owned())];
    let Ok(bind) = serde_json::from_value::<Bind>(raw.clone()) else {
        return one("/bind", "bind.shape");
    };
    let decl = match source(&bind.from) {
        Some((_, d)) if only.is_none_or(|o| o == bind.from) => d,
        _ => return one("/bind/from", "bind.source"),
    };
    let mut out = vec![];
    for (k, v) in &bind.where_ {
        if !decl.filters.contains(&k.as_str()) || !literal(v) {
            out.push((format!("/bind/where/{k}"), "bind.where".to_owned()));
        }
    }
    if bind.limit.is_some_and(|l| l == 0 || l > decl.max_limit) {
        out.push(("/bind/limit".to_owned(), "bind.limit".to_owned()));
    }
    out
}

/// The containers that may repeat their one child (UI primitives stage 5c).
pub const REPEATS: [&str; 2] = ["stack", "grid"];

/// What a repeat's `bind` holds: a list prop of the piece (`{"each":
/// "{{props.<list>}}"}`, only in a piece's body) or a public source.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(untagged)]
pub enum BindSpec {
    Each(Each),
    Source(Bind),
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Each {
    pub each: String,
}

/// Whether a node of this type may carry `bind`.
pub fn may_bind(type_: &str) -> bool {
    reads_of(type_).is_some() || REPEATS.contains(&type_)
}

/// The source a repeat reads, if its `bind` names one.
pub fn repeat_source(type_: &str, bind: Option<&Value>) -> Option<Bind> {
    let b = bind.filter(|_| REPEATS.contains(&type_))?;
    serde_json::from_value(b.clone()).ok()
}

/// Errors of a repeat's `bind` (pointers under the block): `bind.shape`;
/// `repeat.each` (an `each` outside a piece's body, or not one
/// `{{props.<name>}}`); a source's `bind.*` codes; `repeat.child` (not
/// exactly one child); `repeat.nested` (a repeat inside); `repeat.inside`
/// (a form, a booking, a block that reads or a piece inside); for a source,
/// `repeat.field` (an item path that is not one declared field), `expr.*`.
pub fn repeat_errors(block: &Node, in_body: bool) -> Vec<(String, String)> {
    use super::action::{ExprPath, Root};
    let raw = block.bind.clone().unwrap_or_default();
    let mut out = match serde_json::from_value::<BindSpec>(raw.clone()) {
        Err(_) => vec![("/bind".to_owned(), "bind.shape".to_owned())],
        Ok(BindSpec::Each(e)) => {
            let p = ExprPath::parse(&e.each);
            let one = p.is_ok_and(|p| p.root == Root::Props && p.segments.len() == 1);
            let bad = !in_body || !one;
            bad.then(|| ("/bind/each".to_owned(), "repeat.each".to_owned()))
                .into_iter()
                .collect()
        }
        Ok(BindSpec::Source(_)) => source_errors(&raw, None),
    };
    if block.children.len() != 1 {
        out.push(("/children".to_owned(), "repeat.child".to_owned()));
    }
    let fields = repeat_source(&block.type_, block.bind.as_ref())
        .and_then(|b| source(&b.from))
        .map(|(_, d)| d.fields);
    for (path, n) in block.walk().filter(|(p, _)| !p.is_empty()) {
        let at = format!(
            "/children/{}",
            path.iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join("/children/")
        );
        let inside = n.type_ == "booking"
            || super::blocks::acts_of(&n.type_).is_some()
            || reads_of(&n.type_).is_some()
            || super::composition::is_instance(&n.type_, n.version.is_some());
        if n.bind.is_some() && !inside {
            out.push((format!("{at}/bind"), "repeat.nested".to_owned()));
        } else if inside {
            out.push((at.clone(), "repeat.inside".to_owned()));
        }
        let Some(fields) = fields else { continue };
        for (k, v) in n.props.as_object().into_iter().flatten() {
            let Some(s) = v.as_str().filter(|s| s.contains("{{")) else {
                continue;
            };
            let code = match ExprPath::parse(s) {
                Err(c) => c,
                Ok(p) if p.root == Root::Item && p.segments.len() == 1 => {
                    if fields.contains(&p.segments[0].as_str()) {
                        continue;
                    }
                    "repeat.field"
                }
                Ok(p) if p.root == Root::Props && in_body => continue,
                Ok(_) => "expr.root",
            };
            out.push((format!("{at}/props/{k}"), code.to_owned()));
        }
    }
    out
}

/// The binding a node reads with, from its props and its own `bind`: the
/// own `bind` when it passes [`bind_errors`] (without a limit it takes the
/// default's), else the Definition's default from props. `None` when the
/// Definition reads nothing, an own `bind` is invalid or a prop that feeds
/// a filter holds a value that is not a literal (the block is then skipped:
/// a filter that cannot be used never widens a read).
pub fn binding_of(props: &Value, own: Option<&Value>, reads: Option<&BlockRead>) -> Option<Bind> {
    let reads = reads?;
    let limit = reads
        .limit_prop
        .and_then(|p| props[p].as_u64())
        .map_or(reads.default_limit, |n| {
            u32::try_from(n).unwrap_or(u32::MAX)
        });
    if let Some(own) = own.filter(|v| !v.is_null()) {
        let block = json!({ "bind": own });
        if !bind_errors(&block, reads).is_empty() {
            return None;
        }
        let mut bind: Bind = serde_json::from_value(own.clone()).ok()?;
        bind.limit = bind.limit.or(Some(limit));
        return Some(bind);
    }
    let used = reads
        .where_props
        .iter()
        .filter(|(_, p)| filters(&props[*p]));
    if used.clone().any(|(_, p)| !literal(&props[*p])) {
        return None;
    }
    let where_ = used
        .map(|(f, p)| ((*f).to_owned(), props[*p].clone()))
        .collect();
    Some(Bind {
        from: reads.source.to_owned(),
        where_,
        limit: Some(limit),
    })
}

/// Runs a binding: the source's read with the clamped limit and the
/// declared filters, then every item reduced to the declared fields (an
/// item that is not an object is dropped) and the list cut to the limit.
/// Returns `{ <key>: [items] }`. An unknown source, or a declared filter
/// whose value is not a literal, is `NotFound`; a read that returns
/// anything but a list is `Failed`.
pub async fn read(r: &mut Read, bind: &Bind, lang: Option<Lang>) -> Result<Value, PageError> {
    let (_, decl) = source(&bind.from).ok_or(PageError::NotFound)?;
    let limit = bind
        .limit
        .unwrap_or(decl.max_limit)
        .clamp(1, decl.max_limit);
    let declared = |k: &String| decl.filters.contains(&k.as_str());
    if bind.where_.iter().any(|(k, v)| declared(k) && !literal(v)) {
        return Err(PageError::NotFound);
    }
    let filters = bind
        .where_
        .iter()
        .filter(|(k, v)| declared(k) && filters(v))
        .map(|(k, v)| (k.clone(), v.clone()))
        .collect();
    let query = SourceQuery {
        filters,
        limit,
        lang,
    };
    let Value::Array(items) = (decl.read)(r, &query).await? else {
        return Err(PageError::Failed(anyhow::anyhow!(
            "source {} did not return a list",
            decl.name
        )));
    };
    let items: Vec<Value> = items
        .into_iter()
        .filter_map(|item| match item {
            Value::Object(o) => Some(Value::Object(
                o.into_iter()
                    .filter(|(k, _)| decl.fields.contains(&k.as_str()))
                    .collect::<Map<String, Value>>(),
            )),
            _ => None,
        })
        .take(limit as usize)
        .collect();
    Ok(json!({ decl.key: items }))
}

/// The bindings of a page tree, at every depth, with whole-page pointers:
/// each reading block's own `bind` ([`bind_errors`]) or, without one, its
/// Definition's source must be registered (`bind.source`); a repeat's
/// ([`repeat_errors`], stage 5c); any other node carries no `bind`
/// (`node.bind`); at most [`MAX_BOUND`] blocks read, a source repeat
/// counting as one (`("/doc", "bind.count")`).
pub fn check_binds(root: &Node) -> Vec<(String, String)> {
    let mut out = vec![];
    let mut reading = 0;
    for (path, n) in root.walk() {
        let at = format!("/doc{}", doc_pointer(&path));
        let Some(reads) = reads_of(&n.type_) else {
            if n.bind.is_some() && REPEATS.contains(&n.type_.as_str()) {
                reading += usize::from(repeat_source(&n.type_, n.bind.as_ref()).is_some());
                let errors = repeat_errors(n, false);
                out.extend(errors.into_iter().map(|(p, c)| (format!("{at}{p}"), c)));
            } else if n.bind.is_some() {
                out.push((format!("{at}/bind"), "node.bind".to_owned()));
            }
            continue;
        };
        reading += 1;
        let errors = match &n.bind {
            Some(b) => bind_errors(&json!({ "bind": b }), &reads),
            None if source(reads.source).is_none() => vec![(String::new(), "bind.source".into())],
            None => vec![],
        };
        out.extend(errors.into_iter().map(|(p, c)| (format!("{at}{p}"), c)));
    }
    if reading > MAX_BOUND {
        out.push(("/doc".to_owned(), "bind.count".to_owned()));
    }
    out
}
