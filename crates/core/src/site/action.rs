//! Action: what a page block runs when a visitor submits it (map primitive
//! 6). In this stage only `submit`, only `<type>.intake` of a registered
//! intake record that agrees with the block's own target, and the input only
//! as paths into the posted form. `page` and `consent` are the server's.

use super::blocks::acts_of;
use super::node::{Node, doc_pointer};
use crate::entity::EntityDef;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::sync::RwLock;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct On {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub submit: Option<Act>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Act {
    /// `<type>.intake` of a registered intake record.
    pub command: String,
    /// Intake field -> "{{form.<posted field>}}". Empty: every intake field
    /// the post holds (the behaviour of a form without an action).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub input: BTreeMap<String, String>,
}

/// Where a path starts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Root {
    /// A field the block posts.
    Form,
    /// An item of the nearest repeat (stage 5c); never a posted field.
    Item,
    /// A prop of the piece instance (stage 5c); never a posted field.
    Props,
}

/// Every root a path may name, in one list.
pub const ROOTS: [(&str, Root); 3] = [
    ("form", Root::Form),
    ("item", Root::Item),
    ("props", Root::Props),
];

/// Intake fields the server always sets itself.
pub const SERVER_FIELDS: [&str; 3] = ["page", "consent", "answers"];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExprPath {
    pub root: Root,
    pub segments: Vec<String>,
}

/// `[a-z][a-z0-9_]{0,39}`.
fn segment(s: &str) -> bool {
    s.len() <= 40
        && s.bytes().next().is_some_and(|c| c.is_ascii_lowercase())
        && s.bytes()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'_')
}

impl ExprPath {
    /// The whole string is one path: `{{`, a root, one to four segments
    /// each `.` and `[a-z][a-z0-9_]{0,39}`, `}}`; nothing else. Codes:
    /// `expr.path` (not one path), `expr.root` (an unknown root).
    pub fn parse(s: &str) -> Result<ExprPath, &'static str> {
        let inner = s.strip_prefix("{{").and_then(|r| r.strip_suffix("}}"));
        let inner = inner.ok_or("expr.path")?;
        let mut parts = inner.split('.');
        let root = parts.next().filter(|r| segment(r)).ok_or("expr.path")?;
        let segments: Vec<String> = parts.map(str::to_owned).collect();
        if !(1..=4).contains(&segments.len()) || !segments.iter().all(|p| segment(p)) {
            return Err("expr.path");
        }
        let (_, root) = ROOTS.iter().find(|(n, _)| *n == root).ok_or("expr.root")?;
        Ok(ExprPath {
            root: *root,
            segments,
        })
    }
}

/// How a block's props make its action when the node has none, and what
/// its template posts.
#[derive(Debug, Clone, Copy)]
pub struct BlockAct {
    /// The prop naming the intake record (`target` on the form).
    pub target_prop: &'static str,
    /// The fields the block's template posts.
    pub posts: &'static [&'static str],
    /// Variants that ask for consent.
    pub consent_variants: &'static [&'static str],
}

/// `(type, label, intake fields)`, process-wide and append-only like the
/// module blocks: page validation is a static function of the entity.
static INTAKE: RwLock<Vec<(String, String, Vec<String>)>> = RwLock::new(Vec::new());

/// Registers an intake record (at boot, for every module's, enabled or not).
/// A type already registered keeps its first declaration.
pub fn register_intake(type_: &str, label: &str, fields: &[String]) {
    let mut table = INTAKE.write().expect("intake lock");
    if !table.iter().any(|(t, _, _)| t == type_) {
        table.push((type_.to_owned(), label.to_owned(), fields.to_vec()));
    }
}

/// The intake record's label and fields.
pub fn intake(type_: &str) -> Option<(String, Vec<String>)> {
    let table = INTAKE.read().expect("intake lock");
    let (_, label, fields) = table.iter().find(|(t, _, _)| t == type_)?;
    Some((label.clone(), fields.clone()))
}

/// `{command, label}` per intake record, by command: the editor's `x-actions`.
pub fn actions_json() -> Vec<Value> {
    let table = INTAKE.read().expect("intake lock");
    let mut all: Vec<Value> = table
        .iter()
        .map(|(t, label, _)| json!({"command": format!("{t}.intake"), "label": label}))
        .collect();
    all.sort_by(|a, b| a["command"].as_str().cmp(&b["command"].as_str()));
    all
}

/// "lead.intake" -> Some("lead"); anything else None.
pub fn intake_target(command: &str) -> Option<&str> {
    command.strip_suffix(".intake").filter(|t| segment(t))
}

/// The input of a record's intake without an action: every intake field
/// but the server's, each fed by the posted field of the same name.
pub fn default_input(target: &str) -> Option<BTreeMap<String, String>> {
    let (_, fields) = intake(target)?;
    let own = fields
        .into_iter()
        .filter(|f| !SERVER_FIELDS.contains(&f.as_str()));
    Some(own.map(|f| (f.clone(), f)).collect())
}

/// Errors of a stored block's `on` (pointers under the block): `on.shape`;
/// `on.command` (not `<type>.intake` of a registered intake record);
/// `on.target` (not the record of the block's target prop); `on.input` (a
/// key that is `page`, `consent` or not an intake field of the record);
/// `expr.path`, `expr.root` (any root but `form`), `expr.field`
/// (not exactly one field the block posts). Null is no error.
pub fn on_errors(block: &Value, acts: &BlockAct) -> Vec<(String, String)> {
    let raw = &block["on"];
    if raw.is_null() {
        return vec![];
    }
    let one = |p: &str, c: &str| vec![(p.to_owned(), c.to_owned())];
    let Ok(on) = serde_json::from_value::<On>(raw.clone()) else {
        return one("/on", "on.shape");
    };
    let Some(act) = on.submit else { return vec![] };
    let Some((target, (_, fields))) =
        intake_target(&act.command).and_then(|t| Some((t, intake(t)?)))
    else {
        return one("/on/submit/command", "on.command");
    };
    if block["props"][acts.target_prop].as_str() != Some(target) {
        return one("/on/submit/command", "on.target");
    }
    let mut out = vec![];
    for (key, path) in &act.input {
        let at = format!(
            "/on/submit/input/{}",
            key.replace('~', "~0").replace('/', "~1")
        );
        let code = if SERVER_FIELDS.contains(&key.as_str()) || !fields.contains(key) {
            "on.input"
        } else {
            match ExprPath::parse(path) {
                Err(code) => code,
                Ok(p) if p.root != Root::Form => "expr.root",
                Ok(p) if p.segments.len() == 1 && acts.posts.contains(&p.segments[0].as_str()) => {
                    continue;
                }
                Ok(_) => "expr.field",
            }
        };
        out.push((at, code.to_owned()));
    }
    out
}

/// What a block runs: (intake record, intake field -> posted field). Its own
/// `on.submit` when it passes [`on_errors`] (without input: every intake
/// field), else the Definition's default from the target prop. `None` when
/// the block does not act, its own `on` is invalid or the record is not a
/// registered intake record.
pub fn action_of(
    props: &Value,
    own: Option<&Value>,
    acts: Option<&BlockAct>,
) -> Option<(String, BTreeMap<String, String>)> {
    let acts = acts?;
    // A valid action agrees with the target prop, so the record is the prop's.
    let target = props[acts.target_prop].as_str()?;
    let mut input = BTreeMap::new();
    if let Some(on) = own.filter(|v| !v.is_null()) {
        if !on_errors(&json!({"on": on, "props": props}), acts).is_empty() {
            return None;
        }
        let act = serde_json::from_value::<On>(on.clone()).ok()?.submit;
        for (k, p) in act.map(|a| a.input).unwrap_or_default() {
            input.insert(k, ExprPath::parse(&p).ok()?.segments.swap_remove(0));
        }
    }
    let default = default_input(target)?;
    Some((
        target.to_owned(),
        if input.is_empty() { default } else { input },
    ))
}

/// The actions of a page tree, at every depth, with whole-page pointers:
/// each acting block's own `on` ([`on_errors`]); a node that does not act
/// carries no `on` (`node.on`).
pub fn check_ons(root: &Node) -> Vec<(String, String)> {
    let mut out = vec![];
    for (path, n) in root.walk() {
        let Some(on) = &n.on else { continue };
        let at = format!("/doc{}", doc_pointer(&path));
        let Some(acts) = acts_of(&n.type_) else {
            out.push((format!("{at}/on"), "node.on".to_owned()));
            continue;
        };
        let block = json!({"on": on, "props": n.props});
        out.extend(
            on_errors(&block, &acts)
                .into_iter()
                .map(|(p, c)| (format!("{at}{p}"), c)),
        );
    }
    out
}

/// Boot: a module page's `intake` names an intake record of the same module.
pub(crate) fn check_page_intake(
    module: &str,
    path: &str,
    intake: Option<&str>,
    own: &[EntityDef],
) -> anyhow::Result<()> {
    let is = |t: &str| own.iter().any(|d| d.type_ == t && d.is_intake());
    anyhow::ensure!(
        intake.is_none_or(is),
        "module {module}: page {path}: bad intake {intake:?}"
    );
    Ok(())
}
