//! What the assistant may place in an answer's view (UI primitives stage
//! 6b-3, #670): the offers `crates/server/src/views_assistant.json` installs
//! on the real view Definitions, and the proof answer the dashboard's
//! browser test draws (`web/dashboard/e2e/fixtures/answer.json`), checked
//! here by the kernel as the assistant's. The answer is read from disk at
//! test time: nothing is embedded, no site boots, and no feature is needed.

use karb_core::site::node::Node;
use karb_core::view::{self, Offer, Writer, check_view};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::path::Path;
use std::sync::{Mutex, MutexGuard, Once};

/// The view registry is process-wide: the tests of this file run one at a time.
static ONE: Mutex<()> = Mutex::new(());

fn one() -> MutexGuard<'static, ()> {
    ONE.lock().unwrap_or_else(|e| e.into_inner())
}

/// The reads, the view Definitions and the offers, once for the test binary.
fn setup() {
    static INSTALL: Once = Once::new();
    INSTALL.call_once(|| karb_server::views::install().unwrap());
}

/// The proof answer: a whole chat reply, as `POST /v1/agent/chat` answers.
fn answer() -> Value {
    let path =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../web/dashboard/e2e/fixtures/answer.json");
    let text = std::fs::read_to_string(&path).unwrap();
    serde_json::from_str(&text).unwrap_or_else(|e| panic!("{}: not JSON: {e}", path.display()))
}

fn node(v: &Value) -> Node {
    serde_json::from_value(v.clone()).expect("reads as a node")
}

fn under_root(children: Vec<Value>) -> Node {
    node(&json!({"id": "", "type": "view", "props": {}, "children": children}))
}

fn assistant(root: &Value) -> Vec<(String, String)> {
    setup();
    check_view(&node(root), Writer::Assistant)
}

fn at(pointer: &str, code: &str) -> Vec<(String, String)> {
    vec![(pointer.to_owned(), code.to_owned())]
}

/// The node with this id, anywhere under `root`.
fn find_mut<'a>(root: &'a mut Value, id: &str) -> &'a mut Value {
    fn walk<'a>(n: &'a mut Value, id: &str) -> Option<&'a mut Value> {
        if n["id"] == id {
            return Some(n);
        }
        n.get_mut("children")?
            .as_array_mut()?
            .iter_mut()
            .find_map(|c| walk(c, id))
    }
    walk(root, id).unwrap_or_else(|| panic!("no node {id}"))
}

/// The props of a schema marked `x-fact`, with their schemas.
fn facts(schema: &Value) -> Vec<(&String, &Value)> {
    let props = schema["properties"].as_object().unwrap();
    props.iter().filter(|(_, p)| p["x-fact"] == true).collect()
}

#[test]
fn the_assistant_is_offered_five_views() {
    let _one = one();
    setup();
    let offers = view::offers();
    let types: Vec<&str> = offers.iter().map(|(d, _)| d.type_.as_str()).collect();
    assert_eq!(
        types,
        [
            "data-table",
            "report-panel",
            "stat-card",
            "view-grid",
            "view-stack"
        ]
    );
    // The file is the offers, and nothing else is offered.
    let file: BTreeMap<String, Offer> =
        serde_json::from_str(karb_server::views::ASSISTANT).unwrap();
    assert_eq!(file.keys().map(String::as_str).collect::<Vec<_>>(), types);
    for (decl, offer) in &offers {
        let t = &decl.type_;
        assert_eq!(**offer, file[t], "{t}");
        assert_eq!(view::offered(t).as_deref(), Some(&**offer), "{t}");
        // Each key is a fact prop of the view, each field one its read declares.
        let fact_props: Vec<&String> = facts(&decl.schema).into_iter().map(|(k, _)| k).collect();
        for (prop, fields) in &offer.facts {
            assert!(fact_props.contains(&prop), "{t}: {prop} is not a fact");
            let read = view::read(decl.reads.as_deref().expect("a view with facts reads")).unwrap();
            assert!(!fields.is_empty(), "{t}.{prop}: no field");
            for f in fields {
                assert!(read.fields.contains(&f.as_str()), "{t}.{prop}: {f}");
            }
        }
    }
    // Every fact of a card and of a panel has a field that fits it.
    for t in ["stat-card", "report-panel"] {
        let decl = view::view(t).unwrap();
        let listed: Vec<&String> = file[t].facts.keys().collect();
        let all: Vec<&String> = facts(&decl.schema).into_iter().map(|(k, _)| k).collect();
        assert_eq!(listed, all, "{t}");
    }
    // Installing again changes nothing.
    karb_server::views::install().unwrap();
    assert_eq!(view::offers().len(), 5);
}

/// A view's first fixture passes for a person and is refused for the
/// assistant as a view it is not offered.
fn registered_and_not_offered(type_: &str) {
    setup();
    let decl = view::view(type_).unwrap_or_else(|| panic!("{type_} is not registered"));
    assert!(view::offered(type_).is_none(), "{type_}");
    let fixture = serde_json::to_value(&decl.fixtures[0].node).unwrap();
    let root = under_root(vec![fixture]);
    assert_eq!(check_view(&root, Writer::Person), vec![], "{type_}");
    assert_eq!(
        check_view(&root, Writer::Assistant),
        at("/view/children/0/type", "view.not_offered"),
        "{type_}"
    );
}

#[test]
fn a_view_that_runs_a_record_s_commands_is_not_offered() {
    let _one = one();
    for type_ in ["list-detail", "entity-form"] {
        registered_and_not_offered(type_);
    }
}

#[test]
fn a_chart_with_no_read_that_fits_is_not_offered() {
    let _one = one();
    for type_ in ["line-chart", "bar-chart", "donut-chart"] {
        registered_and_not_offered(type_);
    }
}

#[test]
fn the_proof_answer_passes_the_assistant_s_check() {
    let _one = one();
    let answer = answer();
    let keys: Vec<&str> = answer
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();
    assert_eq!(
        keys,
        [
            "changeset_id",
            "conversation_id",
            "proposal_ids",
            "reply",
            "view"
        ]
    );
    // Written as the kernel reads and stores it: no key is dropped.
    let view = &answer["view"];
    assert_eq!(&serde_json::to_value(node(view)).unwrap(), view);
    assert_eq!(assistant(view), vec![]);
    // The reply names the period in words: no numeral of any script.
    let reply = answer["reply"].as_str().unwrap();
    assert!(
        !reply.is_empty() && !reply.chars().any(char::is_numeric),
        "{reply}"
    );
    // It shows what the founder asked for: cards, a panel and a table.
    let text = view.to_string();
    for type_ in ["view-grid", "stat-card", "report-panel", "data-table"] {
        assert!(text.contains(type_), "{type_}");
    }
}

/// A literal a prop of this schema would take from a person.
fn literal(schema: &Value) -> Value {
    if schema.get("anyOf").is_some() {
        return json!({"shape": "scalar", "label": "الف", "value": 3});
    }
    let types: Vec<&str> = match &schema["type"] {
        Value::String(t) => vec![t.as_str()],
        Value::Array(ts) => ts.iter().filter_map(Value::as_str).collect(),
        _ => vec![],
    };
    if types.contains(&"number") || types.contains(&"integer") {
        json!(3)
    } else if types.contains(&"array") && schema["items"]["type"] == "string" {
        json!(["الف", "ب"])
    } else if types.contains(&"array") {
        json!([1, 2])
    } else {
        json!("الف")
    }
}

#[test]
fn a_literal_is_refused_on_every_fact_of_every_offered_view() {
    let _one = one();
    setup();
    let mut seen = 0;
    for (decl, _) in view::offers() {
        for (prop, schema) in facts(&decl.schema) {
            seen += 1;
            let read = decl.reads.as_deref().expect("a view with facts reads");
            let mut props = serde_json::Map::new();
            props.insert(prop.clone(), literal(schema));
            let n = json!({"id": "a", "type": decl.type_, "props": props, "bind": {"from": read}});
            let errors = check_view(&under_root(vec![n.clone()]), Writer::Assistant);
            let here = format!("/view/children/0/props/{prop}");
            let codes: Vec<&str> = errors
                .iter()
                .filter(|(p, _)| *p == here)
                .map(|(_, c)| c.as_str())
                .collect();
            assert_eq!(codes, ["view.fact"], "{}.{prop}: {errors:?}", decl.type_);
            // The same literal is a person's to write.
            let person = check_view(&under_root(vec![n]), Writer::Person);
            assert!(
                person.iter().all(|(p, _)| *p != here),
                "{}.{prop}: {person:?}",
                decl.type_
            );
        }
    }
    assert_eq!(seen, 5, "the four facts of a card and the data of a panel");
}

#[test]
fn the_proof_answer_is_refused_once_a_figure_is_written() {
    let _one = one();
    let proof = answer()["view"].clone();
    let changed = |id: &str, change: &dyn Fn(&mut Value)| {
        let mut view = proof.clone();
        change(find_mut(&mut view, id));
        assistant(&view)
    };
    let card = "/view/children/0/children/0";
    assert_eq!(
        changed("visitors", &|n| n["props"]["value"] = json!(2086)),
        at(&format!("{card}/props/value"), "view.fact")
    );
    assert_eq!(
        changed("trend", &|n| n["props"]["title"] = json!("روند ۳۰ روز")),
        at("/view/children/1/props/title", "view.fact")
    );
    assert_eq!(
        changed("posts", &|n| n["props"]["label"] = json!("<b>نوشته‌ها</b>")),
        at("/view/children/2/props/label", "view.markup")
    );
    assert_eq!(
        changed("visitors", &|n| n["on"] =
            json!({"press": {"command": "page.delete"}})),
        at(&format!("{card}/on"), "view.on")
    );
    assert_eq!(
        changed("trend", &|n| n["props"]["data"] =
            json!("{{item.visitors}}")),
        at("/view/children/1/props/data", "view.field")
    );
    // A key the node format does not know is not kept.
    let extra = changed("visitors", &|n| n["html"] = json!("<b>x</b>"));
    assert_eq!(extra, vec![]);
    let mut with_html = proof.clone();
    find_mut(&mut with_html, "visitors")["html"] = json!("<b>x</b>");
    assert_eq!(serde_json::to_value(node(&with_html)).unwrap(), proof);
}
