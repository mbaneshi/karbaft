//! Action: what a page block runs when a visitor submits it (UI primitives
//! stage 4, part b). Only a form, only `<target>.intake` of a registered
//! intake record, the input only as paths into the posted form; `page` and
//! `consent` are the server's.

use karb_core::command::Commands;
use karb_core::db;
use karb_core::entity::Entity;
use karb_core::module::{Capabilities, Module, ModuleRegistry};
use karb_core::policy::RolePolicy;
use karb_core::sdk::ModuleBuilder;
use karb_core::settings::Registry;
use karb_core::site::action::{self, ExprPath, Root, action_of};
use karb_core::site::{Page, PageDoc, acts_of};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::sync::Arc;

#[derive(Serialize, Deserialize, JsonSchema)]
struct TLead {
    name: String,
    phone: String,
    message: Option<String>,
    consent: Option<bool>,
    page: Option<String>,
}

impl Entity for TLead {
    const TYPE: &'static str = "t_lead";
    const LABEL: &'static str = "سرنخ آزمایشی";
    const LABEL_PLURAL: &'static str = "سرنخ‌های آزمایشی";
    const TITLE_FIELD: &'static str = "name";
    const INTAKE_FIELDS: &'static [&'static str] = &["name", "phone", "message", "consent", "page"];
}

#[derive(Serialize, Deserialize, JsonSchema)]
struct TReq {
    name: String,
    phone: String,
    page: Option<String>,
}

impl Entity for TReq {
    const TYPE: &'static str = "t_req";
    const LABEL: &'static str = "درخواست آزمایشی";
    const LABEL_PLURAL: &'static str = "درخواست‌های آزمایشی";
    const TITLE_FIELD: &'static str = "name";
    const INTAKE_FIELDS: &'static [&'static str] = &["name", "phone", "page"];
}

#[derive(Serialize, Deserialize, JsonSchema)]
struct TNote {
    title: String,
}

impl Entity for TNote {
    const TYPE: &'static str = "t_note";
    const LABEL: &'static str = "یادداشت";
    const LABEL_PLURAL: &'static str = "یادداشت‌ها";
    const TITLE_FIELD: &'static str = "title";
}

struct M;

impl Module for M {
    fn manifest(&self) -> &'static str {
        "id = \"tact\"\nversion = \"0.1.0\"\nlabel = \"x\"\nkernel = \">=0.1\"\n"
    }
    fn register(&self, m: &mut ModuleBuilder) {
        m.entity::<TLead>();
        m.entity::<TReq>();
        m.entity::<TNote>();
    }
}

/// Boots the test module, which registers its two intake records.
async fn boot() {
    karb_module_blocks::install();
    let dir = tempfile::tempdir().unwrap();
    let pool = db::open(dir.path()).await.unwrap();
    let mut commands = Commands::new(Arc::new(RolePolicy));
    ModuleRegistry::build(
        vec![],
        vec![Box::new(M)],
        pool,
        &mut Registry::new(),
        &mut commands,
        &Capabilities::default(),
        Arc::new(karb_core::clock::SystemClock),
        Arc::new(karb_core::ids::UuidV7),
        karb_core::events::Bus::new(),
    )
    .await
    .unwrap();
}

const AT: &str = "/doc/sections/0/blocks/0";

/// The errors of a page holding one block.
fn check(block: Value) -> Vec<(String, String)> {
    Page::check(&json!({"slug": "p", "title": "x", "published": true,
        "doc": {"sections": [{"blocks": [block]}]}}))
}

fn form(on: Value) -> Value {
    json!({"id": "f", "type": "form", "props": {"target": "t_lead"}, "on": on})
}

fn submit(command: &str, input: Value) -> Value {
    json!({"submit": {"command": command, "input": input}})
}

fn one(ptr: &str, code: &str) -> Vec<(String, String)> {
    vec![(format!("{AT}{ptr}"), code.to_owned())]
}

#[test]
fn an_expression_that_is_not_a_path_is_refused() {
    let cases = [
        ("{{form.name|upper}}", "expr.path"),
        ("{{form.name()}}", "expr.path"),
        ("{{form.a + 1}}", "expr.path"),
        ("{{ form.name }}", "expr.path"),
        ("{{form.name}}{{form.phone}}", "expr.path"),
        ("x{{form.name}}", "expr.path"),
        ("{{form}}", "expr.path"),
        ("{{form.}}", "expr.path"),
        ("{{form..a}}", "expr.path"),
        ("{{form.a[0]}}", "expr.path"),
        ("{{form.a.b.c.d.e}}", "expr.path"),
        ("{{site.name}}", "expr.root"),
        ("{{form.Name}}", "expr.path"),
    ];
    for (s, code) in cases {
        assert_eq!(ExprPath::parse(s), Err(code), "{s}");
    }
    let long = format!("{{{{form.{}}}}}", "a".repeat(41));
    assert_eq!(ExprPath::parse(&long), Err("expr.path"));
}

#[test]
fn a_path_is_parsed() {
    let p = ExprPath::parse("{{form.name}}").unwrap();
    assert_eq!((p.root, p.segments), (Root::Form, vec!["name".to_owned()]));
    let p = ExprPath::parse("{{item.photo.url}}").unwrap();
    assert_eq!(
        (p.root, p.segments),
        (Root::Item, vec!["photo".to_owned(), "url".to_owned()])
    );
    let p = ExprPath::parse("{{form.a.b.c.d}}").unwrap();
    assert_eq!(p.segments.len(), 4);
    let p = ExprPath::parse("{{props.title}}").unwrap();
    assert_eq!(
        (p.root, p.segments),
        (Root::Props, vec!["title".to_owned()])
    );
}

#[tokio::test]
async fn an_item_path_waits_for_repeated_children() {
    boot().await;
    let on = submit("t_lead.intake", json!({"name": "{{item.name}}"}));
    assert_eq!(check(form(on)), one("/on/submit/input/name", "expr.root"));
}

#[tokio::test]
async fn an_action_names_only_an_intake_command() {
    boot().await;
    for command in [
        "t_lead.create",
        "t_note.intake",
        "t_lead.delete",
        "page.change",
        "t_lead",
        "lead.intake.x",
        "",
    ] {
        assert_eq!(
            check(form(submit(command, json!({})))),
            one("/on/submit/command", "on.command"),
            "{command}"
        );
    }
    assert_eq!(check(form(submit("t_lead.intake", json!({})))), vec![]);
    // What does not read as an action at all.
    for on in [
        json!({"submit": {"command": "t_lead.intake", "run": "x"}}),
        json!({"press": {"command": "t_lead.intake"}}),
        json!({"submit": {"command": 3}}),
        json!("t_lead.intake"),
    ] {
        assert_eq!(check(form(on.clone())), one("/on", "on.shape"), "{on}");
    }
}

#[tokio::test]
async fn an_action_must_agree_with_the_forms_target() {
    boot().await;
    assert_eq!(
        check(form(submit("t_req.intake", json!({})))),
        one("/on/submit/command", "on.target")
    );
    let other = json!({"id": "f", "type": "form", "props": {"target": "t_req"},
        "on": submit("t_req.intake", json!({}))});
    assert_eq!(check(other), vec![]);
}

#[tokio::test]
async fn page_and_consent_cannot_be_mapped() {
    boot().await;
    for key in ["page", "consent"] {
        let on = submit("t_lead.intake", json!({key: "{{form.name}}"}));
        assert_eq!(
            check(form(on)),
            one(&format!("/on/submit/input/{key}"), "on.input"),
            "{key}"
        );
    }
    // A field the record does not take in, or a name that is not one.
    for key in ["email", "Name", "a/b"] {
        let on = submit("t_lead.intake", json!({key: "{{form.name}}"}));
        let ptr = key.replace('/', "~1");
        assert_eq!(
            check(form(on)),
            one(&format!("/on/submit/input/{ptr}"), "on.input"),
            "{key}"
        );
    }
}

#[tokio::test]
async fn a_mapped_field_must_be_posted() {
    boot().await;
    for path in ["{{form.email}}", "{{form.website}}", "{{form.name.first}}"] {
        let on = submit("t_lead.intake", json!({"name": path}));
        assert_eq!(
            check(form(on)),
            one("/on/submit/input/name", "expr.field"),
            "{path}"
        );
    }
    let on = submit(
        "t_lead.intake",
        json!({"name": "{{form.name}}", "message": "{{form.phone}}"}),
    );
    assert_eq!(check(form(on)), vec![]);
}

#[tokio::test]
async fn action_of_falls_back_to_the_target() {
    boot().await;
    let acts = acts_of("form").expect("the form acts");
    let props = json!({"target": "t_lead"});
    let identity = |names: &[&str]| -> BTreeMap<String, String> {
        names
            .iter()
            .map(|n| ((*n).to_owned(), (*n).to_owned()))
            .collect()
    };
    let all = Some(("t_lead".to_owned(), identity(&["message", "name", "phone"])));
    assert_eq!(action_of(&props, None, Some(&acts)), all);
    // An action without input runs every intake field, as before.
    let own = submit("t_lead.intake", json!({}));
    assert_eq!(action_of(&props, Some(&own), Some(&acts)), all);
    // A declared input maps intake fields to posted fields.
    let own = submit("t_lead.intake", json!({"message": "{{form.name}}"}));
    let narrowed = BTreeMap::from([("message".to_owned(), "name".to_owned())]);
    assert_eq!(
        action_of(&props, Some(&own), Some(&acts)),
        Some(("t_lead".to_owned(), narrowed))
    );
    // Nothing runs from an invalid action, a block that does not act or an
    // unknown target.
    let bad = submit("t_lead.delete", json!({}));
    assert_eq!(action_of(&props, Some(&bad), Some(&acts)), None);
    assert_eq!(action_of(&props, None, None), None);
    assert_eq!(
        action_of(&json!({"target": "t_note"}), None, Some(&acts)),
        None
    );
    assert_eq!(action::intake_target("t_lead.intake"), Some("t_lead"));
    assert_eq!(action::intake_target("t_lead.create"), None);
}

#[test]
fn only_a_block_that_acts_may_carry_on() {
    karb_module_blocks::install();
    let text = json!({"id": "t", "type": "text", "props": {"markdown": "x"}, "on": {}});
    assert_eq!(check(text), one("/on", "node.on"));
    let page = Page::lenient(&json!({"slug": "p", "doc": {"sections": [{"blocks": [
        {"id": "f", "type": "form", "props": {"target": "lead"}}]}]}}))
    .unwrap();
    let mut tree = page.doc.to_node();
    tree.children[0].on = Some(json!({}));
    let e = PageDoc::from_node(&tree).unwrap_err();
    assert_eq!(e.codes.values().collect::<Vec<_>>(), ["node.on"]);
    let mut tree = page.doc.to_node();
    tree.children[0].children[0].on = Some(json!({"submit": {"command": "lead.intake"}}));
    let doc = PageDoc::from_node(&tree).unwrap();
    assert_eq!(
        doc.sections[0].blocks[0].on,
        Some(json!({"submit": {"command": "lead.intake"}}))
    );
}

#[test]
fn the_catalogue_lists_the_intake_commands() {
    action::register_intake("t_cat", "فهرست", &["name".to_owned(), "page".to_owned()]);
    let all = action::actions_json();
    let entry = all.iter().find(|a| a["command"] == "t_cat.intake").unwrap();
    assert_eq!(entry["label"], "فهرست");
    assert_eq!(
        action::intake("t_cat"),
        Some((
            "فهرست".to_owned(),
            vec!["name".to_owned(), "page".to_owned()]
        ))
    );
}

/// A piece's props path is never a posted field (UI primitives stage 5c):
/// `on_errors` refuses every root but `form`.
#[tokio::test]
async fn a_props_path_is_never_a_form_field() {
    boot().await;
    let on = submit("t_lead.intake", json!({"name": "{{props.name}}"}));
    assert_eq!(check(form(on)), one("/on/submit/input/name", "expr.root"));
    let on = submit("t_lead.intake", json!({"name": "{{item.name}}"}));
    assert_eq!(check(form(on)), one("/on/submit/input/name", "expr.root"));
    let props = json!({"target": "t_lead"});
    let on = submit("t_lead.intake", json!({"name": "{{props.name}}"}));
    let acts = acts_of("form").unwrap();
    assert_eq!(action_of(&props, Some(&on), Some(&acts)), None);
}
