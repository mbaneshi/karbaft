//! Views: the dashboard's composable entries as Definitions of kind `view`,
//! their reads, and the check of a view tree (UI primitives stage 6b-1,
//! #670; `docs/superpowers/plans/2026-12-21-ui-primitives-stage6b1-views.md`).

use karb_core::sdk::{PageFuture, Read};
use karb_core::site::node::Node;
use karb_core::site::source::{self, SourceDecl, SourceQuery};
use karb_core::view::{
    self, Offer, ReadDecl, Shape, ViewAccepts, ViewDecl, ViewFixture, ViewVariant, Writer,
    check_view,
};
use serde_json::{Value, json};

/// The tests that offer a view or remove one hold this lock: the view
/// registry is process-wide (stage 6b-3).
static ONE: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn one() -> std::sync::MutexGuard<'static, ()> {
    ONE.lock().unwrap_or_else(|e| e.into_inner())
}

fn leak(s: String) -> &'static str {
    Box::leak(s.into_boxed_str())
}

fn totals_named(name: &str) -> ReadDecl {
    ReadDecl {
        name: leak(name.to_owned()),
        label: "شمار",
        shape: Shape::Scalar,
        filters: &["days"],
        fields: &["count", "count_previous"],
        route: "GET /v1/test/totals",
        permission: "signed in",
    }
}

fn totals() -> ReadDecl {
    totals_named("test.totals")
}

fn rows() -> ReadDecl {
    ReadDecl {
        name: "test.rows",
        label: "ردیف‌ها",
        shape: Shape::Records,
        filters: &["table"],
        fields: &[],
        route: "GET /v1/test/rows",
        permission: "signed in",
    }
}

fn node(v: Value) -> Node {
    serde_json::from_value(v).unwrap()
}

fn variant(id: &str) -> ViewVariant {
    ViewVariant {
        id: id.into(),
        label: id.into(),
        hint: String::new(),
        description: String::new(),
    }
}

fn card_named(type_: &str, reads: Option<&str>) -> ViewDecl {
    ViewDecl {
        type_: type_.into(),
        label: "کارت".into(),
        hint: String::new(),
        description: "یک عدد با عنوانش".into(),
        group: "data".into(),
        schema: json!({
            "type": "object",
            "x-order": ["label", "value"],
            "required": ["label"],
            "additionalProperties": false,
            "properties": {
                "label": {"type": "string", "x-label": "عنوان"},
                "value": {"type": "number", "x-fact": true, "x-label": "مقدار"}
            }
        }),
        variants: vec![variant("plain")],
        accepts: ViewAccepts::Nothing,
        answers: Vec::new(),
        reads: reads.map(str::to_owned),
        fixtures: vec![ViewFixture {
            id: "one".into(),
            label: "یک".into(),
            node: node(json!({"id": "c", "type": type_, "props": {"label": "الف", "value": 3}})),
        }],
    }
}

fn card() -> ViewDecl {
    card_named("test-card", Some("test.totals"))
}

fn pile() -> ViewDecl {
    ViewDecl {
        type_: "test-pile".into(),
        label: "پشته".into(),
        hint: String::new(),
        description: "نماها زیر هم".into(),
        group: "layout".into(),
        schema: json!({
            "type": "object",
            "properties": {"gap": {"type": "string", "enum": ["s", "m", "l"]}}
        }),
        variants: vec![variant("stack")],
        accepts: ViewAccepts::Views,
        answers: Vec::new(),
        reads: None,
        fixtures: vec![ViewFixture {
            id: "two".into(),
            label: "دو".into(),
            node: node(
                json!({"id": "p", "type": "test-pile", "props": {"gap": "m"}, "children": [
                    {"id": "a", "type": "test-card", "props": {"label": "الف"}},
                    {"id": "b", "type": "test-card", "props": {"label": "ب"}}
                ]}),
            ),
        }],
    }
}

/// A view whose one prop is a list of words.
fn list() -> ViewDecl {
    ViewDecl {
        type_: "test-list".into(),
        label: "فهرست".into(),
        hint: String::new(),
        description: "چند واژه زیر هم".into(),
        group: "data".into(),
        schema: json!({
            "type": "object",
            "additionalProperties": false,
            "properties": {"items": {"type": "array", "items": {"type": "string"}}}
        }),
        variants: vec![variant("plain")],
        accepts: ViewAccepts::Nothing,
        answers: Vec::new(),
        reads: None,
        fixtures: vec![ViewFixture {
            id: "one".into(),
            label: "یک".into(),
            node: node(json!({"id": "l", "type": "test-list", "props": {"items": ["الف"]}})),
        }],
    }
}

/// An offer of one fact prop with the one field that fits it.
fn fits(prop: &str, field: &str) -> Offer {
    Offer {
        facts: [(prop.to_owned(), vec![field.to_owned()])].into(),
        read: None,
        ..Offer::default()
    }
}

/// A stand-in for the server's `site.posts`.
fn stand_in_posts() {
    fn nothing<'a>(_: &'a mut Read, _: &'a SourceQuery) -> PageFuture<'a> {
        Box::pin(async { Ok(json!([])) })
    }
    source::register(
        "site",
        SourceDecl {
            name: "site.posts",
            record: "post",
            label: "نوشته‌های وبلاگ",
            key: "posts",
            fields: &["slug", "title", "body", "published_at"],
            filters: &[],
            max_limit: 12,
            read: nothing,
        },
    )
    .unwrap();
}

/// The test views of owner "t", and the stand-in source. The assistant is
/// offered every one of them but `test-closed`.
fn setup() {
    stand_in_posts();
    view::register_read("test", totals()).unwrap();
    view::register_read("test", rows()).unwrap();
    view::register("t", card()).unwrap();
    view::register("t", pile()).unwrap();
    view::register("t", card_named("test-plain", None)).unwrap();
    view::register("t", card_named("test-closed", Some("test.totals"))).unwrap();
    view::register("t", list()).unwrap();
    view::offer("t", "test-card", fits("value", "count")).unwrap();
    for plain in ["test-pile", "test-plain", "test-list"] {
        view::offer("t", plain, Offer::default()).unwrap();
    }
}

fn tree(children: Vec<Value>) -> Node {
    node(json!({"id": "", "type": "view", "props": {}, "children": children}))
}

fn codes(v: Vec<(String, String)>) -> Vec<String> {
    v.into_iter().map(|(_, c)| c).collect()
}

fn check(children: Vec<Value>, by: Writer) -> Vec<(String, String)> {
    setup();
    check_view(&tree(children), by)
}

fn person(children: Vec<Value>) -> Vec<(String, String)> {
    check(children, Writer::Person)
}

fn at(p: &str, c: &str) -> Vec<(String, String)> {
    vec![(p.to_owned(), c.to_owned())]
}

fn card_node(id: &str, props: Value) -> Value {
    json!({"id": id, "type": "test-card", "props": props})
}

#[test]
fn install_and_remove_at_run_time() {
    view::register_read("rm", totals_named("rm.totals")).unwrap();
    view::register("rm", card_named("rm-card", Some("rm.totals"))).unwrap();
    assert!(view::view("rm-card").is_some());
    let all = view::views_json();
    let def = all.iter().find(|d| d["type"] == "rm-card").unwrap();
    assert_eq!(def["kind"], "view");
    assert_eq!(def["region"], "dashboard");
    assert_eq!(def["reads"], json!({"source": "rm.totals"}));
    assert!(
        view::reads_json()
            .iter()
            .any(|r| r["name"] == "rm.totals" && r["shape"] == "scalar")
    );
    assert_eq!(view::remove("rm"), 1);
    assert!(view::view("rm-card").is_none());
    assert_eq!(view::remove_reads("rm"), 1);
    assert!(view::read("rm.totals").is_none());
}

#[test]
fn the_same_declaration_again_is_a_no_op() {
    setup();
    view::register("t", card()).unwrap();
    let mut other = card();
    other.label = "دیگر".into();
    let e = view::register("t", other).unwrap_err().to_string();
    assert!(e.contains("test-card"), "{e}");
}

#[test]
fn a_view_type_needs_a_hyphen() {
    setup();
    let long = format!("a-{}", "b".repeat(39));
    for bad in [
        "card", "motion", "section", "block", "view", "button", "Card-x", "-card", "card-", "a--b",
        "card_x", &long,
    ] {
        let mut c = card_named(bad, Some("test.totals"));
        c.fixtures.clear();
        assert!(view::register("names", c).is_err(), "{bad}");
    }
    for good in ["stat-card", "view-grid2"] {
        let mut c = card_named(good, Some("test.totals"));
        c.fixtures[0].node.type_ = good.into();
        view::register("names", c).unwrap();
    }
    view::remove("names");
}

#[test]
fn a_view_definition_serializes_like_a_block() {
    karb_module_blocks::install();
    let hero = karb_core::site::blocks::block_def("hero").unwrap();
    let block = hero.definition(&json!({})).to_json();
    let view = card().definition().to_json();
    let optional = ["reads", "acts", "accepts", "style"];
    let keys = |v: &Value| {
        let mut k: Vec<String> = v
            .as_object()
            .unwrap()
            .keys()
            .filter(|k| !optional.contains(&k.as_str()))
            .cloned()
            .collect();
        k.sort();
        k
    };
    assert_eq!(keys(&block), keys(&view));
    assert_eq!(view["kind"], "view");
    assert_eq!(view["version"], 1);
    assert_eq!(view["fixtures"][0]["id"], "one");
    assert_eq!(pile().definition().to_json()["accepts"], "views");
}

#[test]
fn every_view_definition_passes_the_vocabulary() {
    setup();
    let mut bad = card_named("voc-card", Some("test.totals"));
    bad.schema["properties"]["value"]["x-fact"] = json!("yes");
    let e = view::register("voc", bad).unwrap_err().to_string();
    assert!(e.contains("keyword.value"), "{e}");
    let mut broken = card_named("voc-card", Some("test.totals"));
    broken.schema["properties"]["value"]["type"] = json!("nope");
    assert!(view::register("voc", broken).is_err());
    let mut invalid = card_named("voc-card", Some("test.totals"));
    invalid.fixtures[0].id = "wrong".into();
    invalid.fixtures[0].node.props = json!({"label": 3});
    let e = view::register("voc", invalid).unwrap_err().to_string();
    assert!(e.contains("fixture wrong"), "{e}");
    assert!(view::view("voc-card").is_none());
}

#[test]
fn a_view_names_a_declared_read() {
    let e = view::register("t", card_named("test-nope", Some("test.nope")))
        .unwrap_err()
        .to_string();
    assert_eq!(e, "view test-nope: read test.nope is not declared");
}

#[test]
fn a_read_name_is_not_a_source_name() {
    stand_in_posts();
    assert!(view::register_read("site", totals_named("site.posts")).is_err());
    assert!(view::register_read("t", totals_named("t.Bad")).is_err());
    assert!(view::register_read("t", totals_named("other.x")).is_err());
    // And the other way: a source may not take a read's name.
    view::register_read("clash", totals_named("clash.totals")).unwrap();
    fn nothing<'a>(_: &'a mut Read, _: &'a SourceQuery) -> PageFuture<'a> {
        Box::pin(async { Ok(json!([])) })
    }
    let taken = SourceDecl {
        name: "clash.totals",
        record: "post",
        label: "x",
        key: "items",
        fields: &["title"],
        filters: &[],
        max_limit: 3,
        read: nothing,
    };
    assert!(source::register("clash", taken).is_err());
    view::remove_reads("clash");
}

#[test]
fn a_view_tree_is_checked_like_a_page() {
    let label = json!({"label": "x"});
    assert_eq!(
        person(vec![card_node("A", label.clone())]),
        at("/view/children/0/id", "node.id")
    );
    assert_eq!(
        person(vec![
            card_node("a", label.clone()),
            card_node("a", label.clone())
        ]),
        at("/view/children/1/id", "node.taken")
    );
    // 401 nodes: eight piles of 49 cards would be too wide, so nine piles
    // of 44 cards (9 + 396 + the root).
    let piles: Vec<Value> = (0..9)
        .map(|i| {
            let cards: Vec<Value> = (0..44)
                .map(|j| card_node(&format!("c{i}-{j}"), label.clone()))
                .collect();
            json!({"id": format!("p{i}"), "type": "test-pile", "children": cards})
        })
        .collect();
    assert!(codes(person(piles)).contains(&"node.count".to_owned()));
    let wide: Vec<Value> = (0..49)
        .map(|j| card_node(&format!("c{j}"), label.clone()))
        .collect();
    assert_eq!(codes(person(wide)), ["node.children"]);
    let mut deep = card_node("leaf", label.clone());
    for d in 0..8 {
        deep = json!({"id": format!("d{d}"), "type": "test-pile", "children": [deep]});
    }
    assert_eq!(codes(person(vec![deep])), ["node.depth"]);
    for root in [
        json!({"id": "", "type": "page", "props": {}}),
        json!({"id": "x", "type": "view", "props": {}}),
        json!({"id": "", "type": "view", "props": {"a": 1}}),
        json!({"id": "", "type": "view", "props": null}),
    ] {
        assert_eq!(
            check_view(&node(root), Writer::Person),
            at("/view", "view.root")
        );
    }
}

#[test]
fn a_block_type_is_not_a_view() {
    karb_module_blocks::install();
    let text = json!({"id": "t", "type": "text", "props": {"markdown": "x"}});
    assert_eq!(
        person(vec![text]),
        at("/view/children/0/type", "block.unknown")
    );
    let inner = json!({"id": "v", "type": "view", "props": {}});
    assert_eq!(person(vec![inner]), at("/view/children/0", "node.parent"));
    let holding = json!({"id": "a", "type": "test-card", "props": {"label": "x"},
        "children": [card_node("b", json!({"label": "y"}))]});
    assert_eq!(
        person(vec![holding]),
        at("/view/children/0/children/0", "node.parent")
    );
    let pile = json!({"id": "p", "type": "test-pile", "children": [card_node("b", json!({"label": "y"}))]});
    assert!(person(vec![pile]).is_empty());
    assert!(!karb_core::site::node::page_accepts("section", "test-card"));
}

#[test]
fn style_is_refused_on_a_view() {
    let n = json!({"id": "a", "type": "test-card", "props": {"label": "x"}, "style": {"gap": "m"}});
    assert_eq!(
        person(vec![n]),
        at("/view/children/0/style", "style.not_allowed")
    );
}

#[test]
fn a_version_is_refused_on_a_view() {
    let n = json!({"id": "a", "type": "test-card", "props": {"label": "x"}, "version": 2});
    assert_eq!(
        person(vec![n]),
        at("/view/children/0/version", "composition.version")
    );
}

#[test]
fn props_are_checked_against_the_schema() {
    let p = "/view/children/0/props";
    let one = |props: Value| person(vec![card_node("a", props)]);
    assert_eq!(one(json!({})), at(&format!("{p}/label"), "required"));
    assert_eq!(
        one(json!({"label": "x", "value": "x"})),
        at(&format!("{p}/value"), "type")
    );
    assert_eq!(one(json!({"label": 3})), at(&format!("{p}/label"), "type"));
    assert_eq!(
        codes(one(json!({"label": "x", "colour": "red"}))),
        ["additionalProperties"]
    );
}

#[test]
fn a_variant_is_one_the_definition_offers() {
    let n = json!({"id": "a", "type": "test-card", "variant": "nope", "props": {"label": "x"}});
    assert_eq!(
        person(vec![n]),
        at("/view/children/0/variant", "view.variant")
    );
    let n = json!({"id": "a", "type": "test-card", "variant": "plain", "props": {"label": "x"}});
    assert!(person(vec![n]).is_empty());
}

fn bound(bind: Value, props: Value) -> Value {
    json!({"id": "a", "type": "test-card", "props": props, "bind": bind})
}

#[test]
fn a_bind_names_the_definition_s_read() {
    let p = "/view/children/0";
    let l = json!({"label": "x"});
    let one = |b: Value| person(vec![bound(b, l.clone())]);
    assert!(one(json!({"from": "test.totals", "where": {"days": 7}})).is_empty());
    assert_eq!(
        one(json!({"from": "test.rows"})),
        at(&format!("{p}/bind/from"), "bind.source")
    );
    assert_eq!(
        one(json!({"from": "test.totals", "where": {"days": "{{item.x}}"}})),
        at(&format!("{p}/bind/where/days"), "bind.where")
    );
    assert_eq!(
        one(json!({"from": "test.totals", "where": {"colour": 1}})),
        at(&format!("{p}/bind/where/colour"), "bind.where")
    );
    assert_eq!(
        one(json!({"from": "test.totals", "limit": 0})),
        at(&format!("{p}/bind/limit"), "bind.limit")
    );
    assert_eq!(
        one(json!({"from": 3})),
        at(&format!("{p}/bind"), "bind.shape")
    );
    let plain = json!({"id": "a", "type": "test-plain", "props": {"label": "x"},
        "bind": {"from": "test.totals"}});
    assert_eq!(person(vec![plain]), at(p, "node.bind"));
}

/// A read with one item and one list: a card names its fields, a table takes
/// its rows and names none.
#[test]
fn a_listed_read_fits_a_card_and_a_table() {
    let _one = one();
    setup();
    let both = ReadDecl {
        shape: Shape::Listed,
        ..totals_named("both.month")
    };
    view::register_read("both", both).unwrap();
    view::register("both", card_named("both-card", Some("any"))).unwrap();
    view::register("both", card_named("both-table", Some("records"))).unwrap();
    let on = |type_: &str, from: &str, value: Value| {
        let props = json!({"label": "الف", "value": value});
        codes(person(vec![
            json!({"id": "a", "type": type_, "props": props, "bind": {"from": from}}),
        ]))
    };
    let count = json!("{{item.count}}");
    assert!(on("both-card", "both.month", count.clone()).is_empty());
    assert!(on("both-table", "both.month", json!(3)).is_empty());
    assert_eq!(on("both-table", "both.month", count), ["view.path"]);
    // A read of one shape stays with the views of that shape.
    assert_eq!(on("both-card", "test.rows", json!(3)), ["bind.source"]);
    assert_eq!(on("both-table", "test.totals", json!(3)), ["bind.source"]);
    assert_eq!((view::remove("both"), view::remove_reads("both")), (2, 1));
}

#[test]
fn a_path_names_a_declared_field() {
    let p = "/view/children/0/props";
    let b = json!({"from": "test.totals"});
    let one = |props: Value| person(vec![bound(b.clone(), props)]);
    assert!(one(json!({"label": "x", "value": "{{item.count}}"})).is_empty());
    assert_eq!(
        one(json!({"label": "x", "value": "{{item.nope}}"})),
        at(&format!("{p}/value"), "repeat.field")
    );
    assert_eq!(
        one(json!({"label": "x", "value": "{{props.count}}"})),
        at(&format!("{p}/value"), "expr.root")
    );
    assert_eq!(
        one(json!({"label": "x", "value": "{{item.count}} نفر"})),
        at(&format!("{p}/value"), "type")
    );
    assert_eq!(
        one(json!({"label": "{{item.count}}"})),
        at(&format!("{p}/label"), "view.path")
    );
    let unbound = card_node("a", json!({"label": "x", "value": "{{item.count}}"}));
    assert_eq!(
        person(vec![unbound]),
        at(&format!("{p}/value"), "view.path")
    );
}

fn repeat(bind: Value, children: Vec<Value>) -> Value {
    json!({"id": "p", "type": "test-pile", "bind": bind, "children": children})
}

#[test]
fn a_repeat_binds_a_public_source_with_literal_where() {
    let posts = json!({"from": "site.posts", "limit": 3});
    let titled = |id: &str, path: &str| card_node(id, json!({"label": path}));
    assert!(
        person(vec![repeat(
            posts.clone(),
            vec![titled("c", "{{item.title}}")]
        )])
        .is_empty()
    );
    assert_eq!(
        person(vec![repeat(
            posts.clone(),
            vec![titled("c", "{{item.title}}"), titled("d", "x")]
        )]),
        at("/view/children/0/children", "repeat.child")
    );
    assert_eq!(
        person(vec![repeat(
            posts.clone(),
            vec![titled("c", "{{item.nope}}")]
        )]),
        at("/view/children/0/children/0/props/label", "repeat.field")
    );
    assert_eq!(
        person(vec![repeat(
            json!({"from": "test.rows"}),
            vec![titled("c", "x")]
        )]),
        at("/view/children/0/bind/from", "bind.source")
    );
    assert_eq!(
        person(vec![repeat(
            json!({"from": "site.posts", "limit": 13}),
            vec![titled("c", "x")]
        )]),
        at("/view/children/0/bind/limit", "bind.limit")
    );
}

#[test]
fn a_repeat_inside_a_repeat_is_refused() {
    let posts = json!({"from": "site.posts"});
    let inner = json!({"id": "q", "type": "test-pile", "bind": posts,
        "children": [card_node("c", json!({"label": "x"}))]});
    assert_eq!(
        person(vec![repeat(posts.clone(), vec![inner])]),
        at("/view/children/0/children/0/bind", "repeat.nested")
    );
}

#[test]
fn an_assistant_view_has_no_on() {
    let n =
        || json!({"id": "a", "type": "test-card", "props": {"label": "x"}, "on": {"submit": {}}});
    assert_eq!(person(vec![n()]), at("/view/children/0/on", "node.on"));
    assert_eq!(
        check(vec![n()], Writer::Assistant),
        at("/view/children/0/on", "view.on")
    );
}

#[test]
fn an_assistant_fact_is_a_path() {
    let b = json!({"from": "test.totals"});
    let literal = bound(b.clone(), json!({"label": "x", "value": 12}));
    assert!(person(vec![literal.clone()]).is_empty());
    assert_eq!(
        check(vec![literal], Writer::Assistant),
        at("/view/children/0/props/value", "view.fact")
    );
    let path = bound(b, json!({"label": "x", "value": "{{item.count}}"}));
    assert!(person(vec![path.clone()]).is_empty());
    assert!(check(vec![path], Writer::Assistant).is_empty());
}

#[test]
fn digits_in_a_repeat_are_refused_for_the_assistant() {
    let posts = json!({"from": "site.posts"});
    for label in ["۱۲ نوشته", "12 posts", "٣ مقاله"] {
        let r = repeat(posts.clone(), vec![card_node("c", json!({"label": label}))]);
        assert!(person(vec![r.clone()]).is_empty(), "{label}");
        assert_eq!(
            check(vec![r], Writer::Assistant),
            at("/view/children/0/children/0/props/label", "view.fact"),
            "{label}"
        );
    }
    let r = repeat(posts, vec![card_node("c", json!({"label": "نوشته‌ها"}))]);
    assert!(check(vec![r], Writer::Assistant).is_empty());
    // Outside a repeat too (stage 6b-3): no figure is written by the assistant.
    let outside = card_node("c", json!({"label": "۱۲"}));
    assert_eq!(
        check(vec![outside], Writer::Assistant),
        at("/view/children/0/props/label", "view.fact")
    );
}

#[test]
fn the_assistant_s_limits_are_smaller() {
    let label = json!({"label": "x"});
    let piles: Vec<Value> = (0..3)
        .map(|i| {
            let cards: Vec<Value> = (0..20)
                .map(|j| card_node(&format!("c{i}-{j}"), label.clone()))
                .collect();
            json!({"id": format!("p{i}"), "type": "test-pile", "children": cards})
        })
        .collect();
    assert!(person(piles.clone()).is_empty());
    assert_eq!(codes(check(piles, Writer::Assistant)), ["node.count"]);
    let wide: Vec<Value> = (0..25)
        .map(|j| card_node(&format!("c{j}"), label.clone()))
        .collect();
    assert!(person(wide.clone()).is_empty());
    assert_eq!(codes(check(wide, Writer::Assistant)), ["node.children"]);
}

#[test]
fn a_view_is_offered_to_the_assistant_only_by_name() {
    let _one = one();
    let closed = json!({"id": "a", "type": "test-closed", "props": {"label": "x"}});
    assert!(person(vec![closed.clone()]).is_empty());
    assert_eq!(
        check(vec![closed], Writer::Assistant),
        at("/view/children/0/type", "view.not_offered")
    );
    assert!(view::offered("test-card").is_some());
    assert!(view::offered("test-closed").is_none());
    assert!(view::offered("test-nowhere").is_none());
    // Exactly the offered views, each once, by type. Other tests add and
    // remove views of their own owners meanwhile, so only "t"'s are compared.
    let all = view::offers();
    let types: Vec<&str> = all.iter().map(|(d, _)| d.type_.as_str()).collect();
    let mut sorted = types.clone();
    sorted.sort_unstable();
    sorted.dedup();
    assert_eq!(types, sorted);
    let ours: Vec<&str> = types
        .iter()
        .copied()
        .filter(|t| t.starts_with("test-"))
        .collect();
    assert_eq!(ours, ["test-card", "test-list", "test-pile", "test-plain"]);
    let (_, card) = all.iter().find(|(d, _)| d.type_ == "test-card").unwrap();
    assert_eq!(**card, fits("value", "count"));
}

#[test]
fn an_offer_names_fact_props_and_declared_fields() {
    let _one = one();
    setup();
    view::register("t", card_named("test-bare", None)).unwrap();
    let refused = |owner: &str, type_: &str, o: Offer| {
        assert!(view::offer(owner, type_, o).is_err(), "{owner} {type_}");
    };
    // Not registered; another owner's.
    refused("t", "test-nowhere", Offer::default());
    refused("other", "test-closed", Offer::default());
    // Not a prop; a prop that is not a fact; a field the read does not declare.
    refused("t", "test-closed", fits("colour", "count"));
    refused("t", "test-closed", fits("label", "count"));
    refused("t", "test-closed", fits("value", "nope"));
    // A fact on a view that reads nothing, with a field or with none.
    refused("t", "test-bare", fits("value", "count"));
    let none = Offer {
        facts: [("value".to_owned(), vec![])].into(),
        read: None,
        ..Offer::default()
    };
    refused("t", "test-bare", none);
    assert!(view::offered("test-closed").is_none());
    assert!(view::offered("test-bare").is_none());
    // The same offer again is a no-op; a different one is refused.
    view::offer("t", "test-card", fits("value", "count")).unwrap();
    refused("t", "test-card", fits("value", "count_previous"));
    refused("t", "test-card", Offer::default());
    assert_eq!(*view::offered("test-card").unwrap(), fits("value", "count"));
    // An offer is read from data, and an unknown key in it is refused.
    let read: Offer = serde_json::from_value(json!({"facts": {"value": ["count"]}})).unwrap();
    assert_eq!(read, fits("value", "count"));
    assert_eq!(
        serde_json::from_value::<Offer>(json!({})).unwrap(),
        Offer::default()
    );
    assert!(serde_json::from_value::<Offer>(json!({"fact": {}})).is_err());
}

#[test]
fn removing_an_owner_takes_its_offers() {
    let _one = one();
    view::register_read("rm2", totals_named("rm2.totals")).unwrap();
    let card = || card_named("rm2-card", Some("rm2.totals"));
    view::register("rm2", card()).unwrap();
    view::offer("rm2", "rm2-card", fits("value", "count")).unwrap();
    assert!(view::offered("rm2-card").is_some());
    assert_eq!(view::remove("rm2"), 1);
    assert!(view::offered("rm2-card").is_none());
    view::register("rm2", card()).unwrap();
    assert!(view::offered("rm2-card").is_none());
    assert_eq!(view::remove("rm2"), 1);
    assert_eq!(view::remove_reads("rm2"), 1);
}

#[test]
fn an_assistant_fact_names_a_field_that_fits() {
    let _one = one();
    let b = json!({"from": "test.totals"});
    let fitting = bound(b.clone(), json!({"label": "x", "value": "{{item.count}}"}));
    assert!(check(vec![fitting], Writer::Assistant).is_empty());
    // Declared by the read, and not listed for this prop.
    let other = bound(
        b.clone(),
        json!({"label": "x", "value": "{{item.count_previous}}"}),
    );
    assert!(person(vec![other.clone()]).is_empty());
    assert_eq!(
        check(vec![other], Writer::Assistant),
        at("/view/children/0/props/value", "view.field")
    );
    // A field the read does not declare keeps its own code.
    let unknown = bound(b, json!({"label": "x", "value": "{{item.nope}}"}));
    assert_eq!(
        check(vec![unknown], Writer::Assistant),
        at("/view/children/0/props/value", "repeat.field")
    );
    // Inside a repeat a fact takes any field the source declares, as before.
    let posts = json!({"from": "site.posts"});
    let each = card_node("c", json!({"label": "x", "value": "{{item.title}}"}));
    let r = repeat(posts, vec![each]);
    assert!(person(vec![r.clone()]).is_empty());
    assert!(check(vec![r], Writer::Assistant).is_empty());
}

#[test]
fn the_assistant_writes_no_digit_anywhere() {
    let _one = one();
    let p = "/view/children/0/props";
    for label in ["۱۲ سفارش", "12 orders", "٣ مورد", "１２ سفارش", "نیمهٔ ½"]
    {
        let n = card_node("c", json!({"label": label}));
        assert!(person(vec![n.clone()]).is_empty(), "{label}");
        assert_eq!(
            check(vec![n], Writer::Assistant),
            at(&format!("{p}/label"), "view.fact"),
            "{label}"
        );
    }
    let words = card_node("c", json!({"label": "سفارش‌ها"}));
    assert!(check(vec![words], Writer::Assistant).is_empty());
    // At any depth: a word inside a list.
    let list = |items: Value| json!({"id": "l", "type": "test-list", "props": {"items": items}});
    assert!(check(vec![list(json!(["الف", "ب"]))], Writer::Assistant).is_empty());
    let deep = list(json!(["الف", "ب ۲"]));
    assert!(person(vec![deep.clone()]).is_empty());
    assert_eq!(
        check(vec![deep], Writer::Assistant),
        at(&format!("{p}/items"), "view.fact")
    );
}

#[test]
fn the_assistant_writes_no_markup() {
    let _one = one();
    let p = "/view/children/0";
    for label in ["<b>x</b>", "a > b", "<img src=x>"] {
        let n = card_node("c", json!({"label": label}));
        assert!(person(vec![n.clone()]).is_empty(), "{label}");
        assert_eq!(
            check(vec![n], Writer::Assistant),
            at(&format!("{p}/props/label"), "view.markup"),
            "{label}"
        );
    }
    // Markup first, and one error for the prop: a figure in markup is markup.
    let both = card_node("c", json!({"label": "<b>۱۲</b>"}));
    assert_eq!(
        check(vec![both], Writer::Assistant),
        at(&format!("{p}/props/label"), "view.markup")
    );
    let inside = json!({"id": "l", "type": "test-list", "props": {"items": ["الف", "<i>ب</i>"]}});
    assert_eq!(
        check(vec![inside], Writer::Assistant),
        at(&format!("{p}/props/items"), "view.markup")
    );
    // A filter's value is plain text too.
    let filter = |v: &str| {
        bound(
            json!({"from": "test.totals", "where": {"days": v}}),
            json!({"label": "x", "value": "{{item.count}}"}),
        )
    };
    assert!(person(vec![filter("<b>")]).is_empty());
    assert_eq!(
        check(vec![filter("<b>")], Writer::Assistant),
        at(&format!("{p}/bind"), "view.markup")
    );
    assert!(check(vec![filter("هفته")], Writer::Assistant).is_empty());
}

#[test]
fn an_empty_view_is_refused_for_the_assistant() {
    let _one = one();
    setup();
    let root = tree(vec![]);
    assert!(check_view(&root, Writer::Person).is_empty());
    assert_eq!(
        check_view(&root, Writer::Assistant),
        at("/view", "view.empty")
    );
}

#[test]
fn a_prefix_is_shown_only_when_every_op_in_it_applies() {
    let _one = one();
    setup();
    let root = tree(vec![]);
    let by = Writer::Assistant;
    let add = |parent: &str, after: Option<&str>, node: Value| json!({"op": "add", "parent": parent, "after": after, "node": node});
    let applied = |ops: &[Value], by: Writer| {
        let ops: Vec<karb_core::site::change::ChangeOp> = ops
            .iter()
            .cloned()
            .map(|o| serde_json::from_value(o).unwrap())
            .collect();
        view::apply(&root, &ops, by).unwrap()
    };
    let pile = add(
        "",
        None,
        json!({"id": "p", "type": "test-pile", "props": {"gap": "m"}}),
    );
    let a = add("p", None, card_node("a", json!({"label": "الف"})));
    let b = add("p", Some("a"), card_node("b", json!({"label": "ب"})));
    let three = [pile.clone(), a.clone(), b.clone()];
    let whole = applied(&three, by);

    // Nothing yet; then every operation that is whole and applies.
    assert_eq!(view::view_prefix(&root, &[], by), (0, root.clone()));
    assert_eq!(view::view_prefix(&root, &three, by), (3, whole.clone()));
    assert_eq!(
        view::view_prefix(&root, &three[..2], by),
        (2, applied(&three[..2], by))
    );

    // An operation that names a node that is not there is not shown.
    let missing = json!({"op": "remove", "id": "nowhere"});
    let four = [pile.clone(), a.clone(), b.clone(), missing.clone()];
    assert_eq!(view::view_prefix(&root, &four, by), (3, whole.clone()));

    // An operation that is not whole yet is held back.
    for partial in [
        json!({"op": "add", "parent": ""}),
        json!({"op": "add", "parent": "p", "node": {"props": {"label": "ج"}}}),
        json!({"op": "add", "parent": "p", "node": {"id": "c"}}),
        json!({"op": "ad"}),
        json!("add"),
    ] {
        let ops = [pile.clone(), a.clone(), b.clone(), partial.clone()];
        assert_eq!(
            view::view_prefix(&root, &ops, by),
            (3, whole.clone()),
            "{partial}"
        );
    }

    // A state between two operations that does not pass the check is skipped:
    // a card whose fact is a path, before its `bind` arrives.
    let card = add(
        "",
        None,
        card_node("c", json!({"label": "x", "value": "{{item.count}}"})),
    );
    let bind = json!({"op": "bind", "id": "c", "bind": {"from": "test.totals"}});
    assert_eq!(
        view::view_prefix(&root, std::slice::from_ref(&card), by),
        (0, root.clone())
    );
    let both = [card, bind];
    let bound_card = applied(&both, by);
    assert_eq!(
        bound_card.children[0].bind,
        Some(json!({"from": "test.totals"}))
    );
    assert_eq!(view::view_prefix(&root, &both, by), (2, bound_card));

    // Nothing after an operation that failed is applied.
    let after_a_failure = [pile.clone(), a.clone(), missing, b.clone()];
    assert_eq!(
        view::view_prefix(&root, &after_a_failure, by),
        (2, applied(&three[..2], by))
    );

    // An operation the assistant's view does not take stops the prefix
    // there; a person's view takes it where the view rules do.
    let style = json!({"op": "style", "id": "p", "style": {"gap": "m"}});
    assert_eq!(
        view::view_prefix(&root, &[pile.clone(), style, a.clone()], by),
        (1, applied(&three[..1], by))
    );
    let unwrap = json!({"op": "unwrap", "id": "p"});
    let unwrapped = [pile.clone(), a.clone(), unwrap];
    assert_eq!(
        view::view_prefix(&root, &unwrapped, by),
        (2, applied(&three[..2], by))
    );
    let (n, flat) = view::view_prefix(&root, &unwrapped, Writer::Person);
    assert_eq!((n, flat.children[0].id.as_str()), (3, "a"));
    for kind in ["on", "wrap", "pin", "detach", "style", "unwrap"] {
        assert!(!view::ASSISTANT_OPS.contains(&kind), "{kind}");
    }
}

#[test]
fn a_view_that_reads_any_takes_one_answer_reads_and_the_assistant_only_its_offered_one() {
    let _one = one();
    view::register_read("any", totals_named("any.totals")).unwrap();
    view::register_read("any", totals_named("any.other")).unwrap();
    let rows = ReadDecl {
        name: "any.rows",
        ..rows()
    };
    view::register_read("any", rows).unwrap();
    let card = card_named("any-card", Some("any"));
    view::register("any", card.clone()).unwrap();
    let bound = |from: &str| {
        json!({"id": "a", "type": "any-card", "props": {"label": "x", "value": "{{item.count}}"},
            "bind": {"from": from}})
    };
    let refused = at("/view/children/0/bind/from", "bind.source");
    assert!(person(vec![bound("any.totals")]).is_empty());
    assert!(person(vec![bound("any.other")]).is_empty());
    for from in ["any.rows", "any.nothing", "site.posts"] {
        assert_eq!(person(vec![bound(from)]), refused, "{from}");
    }
    let offer = |read: Option<&str>| Offer {
        read: read.map(str::to_owned),
        ..fits("value", "count")
    };
    assert!(view::offer("any", "any-card", offer(None)).is_err());
    view::offer("any", "any-card", offer(Some("any.totals"))).unwrap();
    assert!(check(vec![bound("any.totals")], Writer::Assistant).is_empty());
    assert_eq!(check(vec![bound("any.other")], Writer::Assistant), refused);
    let shown = view::offers()
        .into_iter()
        .find(|(d, _)| d.type_ == "any-card");
    assert_eq!(shown.unwrap().0.reads.as_deref(), Some("any.totals"));
    view::remove("any");
}

/// The same for a view of rows: any read of rows for a person, one named read
/// for the assistant, and an offer that forgets it stops the start.
#[test]
fn a_view_that_reads_records_takes_reads_of_rows_and_the_assistant_only_its_offered_one() {
    let _one = one();
    for name in ["recs.masked", "recs.stored"] {
        view::register_read("recs", ReadDecl { name, ..rows() }).unwrap();
    }
    view::register_read("recs", totals_named("recs.totals")).unwrap();
    for t in ["recs-table", "recs-form"] {
        view::register("recs", card_named(t, Some("records"))).unwrap();
    }
    let bound = |t: &str, from: &str| {
        let props = json!({"label": "x"});
        json!({"id": "a", "type": t, "props": props, "bind": {"from": from}})
    };
    let refused = at("/view/children/0/bind/from", "bind.source");
    for t in ["recs-table", "recs-form"] {
        assert!(person(vec![bound(t, "recs.masked")]).is_empty());
        assert!(person(vec![bound(t, "recs.stored")]).is_empty());
        for from in ["recs.totals", "recs.nothing", "site.posts"] {
            assert_eq!(person(vec![bound(t, from)]), refused, "{from}");
        }
    }
    let offer = |read: Option<&str>| Offer {
        read: read.map(str::to_owned),
        ..Offer::default()
    };
    for forgotten in [None, Some("recs.totals"), Some("recs.nothing")] {
        assert!(view::offer("recs", "recs-table", offer(forgotten)).is_err());
    }
    view::offer("recs", "recs-table", offer(Some("recs.masked"))).unwrap();
    let assistant = |t: &str, from: &str| check(vec![bound(t, from)], Writer::Assistant);
    assert!(assistant("recs-table", "recs.masked").is_empty());
    assert_eq!(assistant("recs-table", "recs.stored"), refused);
    // One that is not offered is not the assistant's at all.
    assert!(!assistant("recs-form", "recs.stored").is_empty());
    assert!(!assistant("recs-form", "recs.masked").is_empty());
    view::remove("recs");
}

#[test]
fn a_head_is_first_and_holds_only_actions() {
    let _g = one();
    setup();
    let leaf = |t: &str| {
        let mut d = card_named(t, None);
        d.fixtures[0].node = node(json!({"id": "c", "type": t, "props": {"label": "الف"}}));
        d
    };
    view::register("test", leaf("view-action")).expect("registers");
    let mut head = pile();
    head.type_ = "view-head".into();
    head.accepts = ViewAccepts::Actions;
    head.fixtures[0].node = node(json!({"id": "h", "type": "view-head", "props": {"gap": "m"}}));
    view::register("test", head).expect("registers");

    let action = json!({"id": "a", "type": "view-action", "props": {"label": "تازه"}});
    let head =
        |child: Value| json!({"id": "h", "type": "view-head", "props": {}, "children": [child]});
    let card = card_node("c", json!({"label": "الف"}));
    assert!(person(vec![head(action.clone()), card.clone()]).is_empty());
    assert_eq!(
        person(vec![head(card.clone())]),
        at("/view/children/0/children/0", "node.parent")
    );
    let goes = |href: &str| json!({"id": "a", "type": "view-action", "props": {"label": "x", "href": href}});
    assert_eq!(
        person(vec![head(goes("/a/{{item.id}}"))]),
        at("/view/children/0/children/0/props/href", "view.path")
    );
    let stack =
        json!({"id": "s", "type": "test-pile", "props": {}, "children": [goes("/a/{{item.id}}")]});
    assert_eq!(
        person(vec![stack]),
        at("/view/children/0/children/0/props/href", "view.path")
    );
    assert_eq!(
        person(vec![head(goes("/a/new"))]),
        at("/view/children/0/children/0/props/may", "required")
    );
    assert_eq!(
        person(vec![card, head(action)]),
        at("/view/children/1", "node.parent")
    );
}

#[test]
fn the_offer_may_hold_the_assistant_to_some_values_of_a_prop() {
    let decl = json!({
        "type": "narrow-grid", "label": "g", "hint": "", "description": "g",
        "group": "layout", "accepts": "nothing",
        "fixtures": [{"id": "g", "label": "g", "node": {"id": "g", "type": "narrow-grid", "props": {}}}],
        "variants": [{"id": "g", "label": "g", "hint": "", "description": ""}],
        "schema": {"type": "object", "additionalProperties": false, "properties": {
            "min": {"type": "string", "enum": ["card", "figure", "wide"], "x-labels": ["a", "b", "c"]}
        }}
    });
    view::register("narrow", serde_json::from_value(decl).unwrap()).unwrap();
    let only = |values: Value| -> Offer {
        serde_json::from_value(json!({"only": {"min": values}})).unwrap()
    };
    assert!(view::offer("narrow", "narrow-grid", only(json!(["huge"]))).is_err());
    view::offer("narrow", "narrow-grid", only(json!(["card", "wide"]))).unwrap();

    let shown = view::offers()
        .into_iter()
        .find(|(d, _)| d.type_ == "narrow-grid")
        .unwrap()
        .0;
    assert_eq!(
        shown.schema["properties"]["min"]["enum"],
        json!(["card", "wide"])
    );
    assert_eq!(
        shown.schema["properties"]["min"]["x-labels"],
        json!(["a", "c"])
    );

    let tree = |min: &str| -> Node {
        serde_json::from_value(json!({"id": "", "type": "view", "props": {}, "children": [
            {"id": "g", "type": "narrow-grid", "props": {"min": min}}
        ]}))
        .unwrap()
    };
    assert_eq!(view::check_view(&tree("figure"), Writer::Person), vec![]);
    assert_eq!(
        view::check_view(&tree("figure"), Writer::Assistant),
        vec![("/view/children/0/props/min".to_owned(), "enum".to_owned())]
    );
    assert_eq!(view::check_view(&tree("wide"), Writer::Assistant), vec![]);
    // Chosen, not met by chance: a tree in which a person took a value the
    // assistant is not offered stays refused to the assistant as a whole, at
    // that prop, whatever else it changed. Not for good: the day a person's
    // document reaches the assistant, the rule becomes "don't make worse what
    // was there".
}

/// A view says what it answers with the asks a head's button has, or it is
/// not registered.
#[test]
fn a_view_that_answers_no_such_ask_is_not_registered() {
    let mut v = card_named("test-answers", None);
    v.answers = vec!["print".into()];
    let e = view::register("t", v).unwrap_err().to_string();
    assert!(e.contains("is not something a button asks"), "{e}");
}
