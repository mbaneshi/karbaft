//! Sources: the named public reads a page block may show (UI primitives
//! stage 4, Binding). A source is declared in code, over a record that holds
//! no personal data, with its fields, its filters and a maximum; the kernel
//! keeps only the declared fields and never returns more than the limit.

use karb_core::command::Commands;
use karb_core::db;
use karb_core::entity::Entity;
use karb_core::module::{Capabilities, Module, ModuleRegistry};
use karb_core::policy::RolePolicy;
use karb_core::sdk::{ModuleBuilder, PageFuture, Read, json};
use karb_core::settings::Registry;
use karb_core::site::Page;
use karb_core::site::source::{
    self, Bind, BlockRead, MAX_ITEMS, SourceDecl, SourceQuery, bind_errors, binding_of,
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;
use std::sync::Arc;

fn nothing<'a>(_: &'a mut Read, _: &'a SourceQuery) -> PageFuture<'a> {
    Box::pin(async { Ok(json!([])) })
}

/// Returns `[{"a": 1, "secret": "x"}, 3]`: a field nobody declared and an
/// item that is not an object.
fn leaky<'a>(_: &'a mut Read, _: &'a SourceQuery) -> PageFuture<'a> {
    Box::pin(async { Ok(json!([{"a": 1, "secret": "x"}, 3])) })
}

/// Ignores the limit: always ten items.
fn ten<'a>(_: &'a mut Read, _: &'a SourceQuery) -> PageFuture<'a> {
    Box::pin(async { Ok(Value::Array((0..10).map(|i| json!({"a": i})).collect())) })
}

/// Echoes the query it got.
fn echo<'a>(_: &'a mut Read, q: &'a SourceQuery) -> PageFuture<'a> {
    Box::pin(async move { Ok(json!([{"filters": q.filters, "limit": q.limit}])) })
}

fn decl(name: &'static str, record: &'static str) -> SourceDecl {
    SourceDecl {
        name,
        record,
        label: "نمونه",
        key: "items",
        fields: &["a"],
        filters: &["category"],
        max_limit: 5,
        read: nothing,
    }
}

#[test]
fn a_source_is_registered_once_and_refused_when_declared_differently() {
    source::register("t1", decl("t1.once", "post")).unwrap();
    source::register("t1", decl("t1.once", "post")).unwrap();
    let other = SourceDecl {
        max_limit: 4,
        ..decl("t1.once", "post")
    };
    let e = source::register("t1", other).unwrap_err().to_string();
    assert!(e.contains("t1.once"), "{e}");
    let (owner, d) = source::source("t1.once").unwrap();
    assert_eq!((owner.as_str(), d.max_limit), ("t1", 5));
}

#[test]
fn a_source_name_must_start_with_its_owner() {
    let e = source::register("t1", decl("other.x", "post"))
        .unwrap_err()
        .to_string();
    assert!(e.contains("other.x"), "{e}");
    assert!(source::register("t1", decl("t1.Bad", "post")).is_err());
    assert!(source::source("other.x").is_none());
}

#[test]
fn a_source_may_not_promise_more_than_48_items() {
    assert_eq!(MAX_ITEMS, 48);
    for max_limit in [49, 0] {
        let d = SourceDecl {
            max_limit,
            ..decl("t2.many", "post")
        };
        assert!(source::register("t2", d).is_err(), "{max_limit}");
    }
    let d = SourceDecl {
        max_limit: 48,
        ..decl("t2.many", "post")
    };
    source::register("t2", d).unwrap();
    let none = SourceDecl {
        fields: &[],
        ..decl("t2.none", "post")
    };
    assert!(source::register("t2", none).is_err(), "no fields");
}

#[test]
fn a_key_the_block_context_uses_is_refused() {
    for key in ["page", "site", "block", "errors", "Posts", "a-b", ""] {
        let d = SourceDecl {
            key,
            ..decl("t3.key", "post")
        };
        assert!(source::register("t3", d).is_err(), "{key}");
    }
    let d = SourceDecl {
        key: "posts",
        ..decl("t3.key", "post")
    };
    source::register("t3", d).unwrap();
}

// ---- boot ----

#[derive(Serialize, Deserialize, JsonSchema)]
struct Person {
    name: String,
}

impl Entity for Person {
    const TYPE: &'static str = "src_person";
    const LABEL: &'static str = "شخص";
    const LABEL_PLURAL: &'static str = "اشخاص";
    const TITLE_FIELD: &'static str = "name";
    const RETENTION_DAYS: Option<u32> = Some(30);
}

#[derive(Serialize, Deserialize, JsonSchema)]
struct Request {
    name: String,
    phone: String,
}

impl Entity for Request {
    const TYPE: &'static str = "src_request";
    const LABEL: &'static str = "درخواست";
    const LABEL_PLURAL: &'static str = "درخواست‌ها";
    const TITLE_FIELD: &'static str = "name";
    const INTAKE_FIELDS: &'static [&'static str] = &["name", "phone"];
    const RETENTION_DAYS: Option<u32> = Some(30);
}

#[derive(Serialize, Deserialize, JsonSchema)]
struct Article {
    title: String,
}

impl Entity for Article {
    const TYPE: &'static str = "src_article";
    const LABEL: &'static str = "مقاله";
    const LABEL_PLURAL: &'static str = "مقاله‌ها";
    const TITLE_FIELD: &'static str = "title";
}

struct M {
    id: &'static str,
    f: fn(&mut ModuleBuilder),
}

impl Module for M {
    fn manifest(&self) -> &'static str {
        Box::leak(
            format!(
                "id = \"{}\"\nversion = \"0.1.0\"\nlabel = \"x\"\nkernel = \">=0.1\"\n",
                self.id
            )
            .into_boxed_str(),
        )
    }
    fn register(&self, m: &mut ModuleBuilder) {
        (self.f)(m)
    }
}

async fn boot(modules: Vec<Box<dyn Module>>) -> anyhow::Result<ModuleRegistry> {
    karb_module_blocks::install();
    let dir = tempfile::tempdir().unwrap();
    let pool = db::open(dir.path()).await.unwrap();
    let mut commands = Commands::new(Arc::new(RolePolicy));
    ModuleRegistry::build(
        vec![],
        modules,
        pool,
        &mut Registry::new(),
        &mut commands,
        &Capabilities::default(),
        Arc::new(karb_core::clock::SystemClock),
        Arc::new(karb_core::ids::UuidV7),
        karb_core::events::Bus::new(),
    )
    .await
}

fn module(id: &'static str, f: fn(&mut ModuleBuilder)) -> Box<dyn Module> {
    Box::new(M { id, f })
}

#[tokio::test]
async fn a_source_over_personal_records_does_not_boot() {
    let e = boot(vec![module("srcp", |m| {
        m.entity::<Person>();
        m.source(decl("srcp.people", "src_person"));
    })])
    .await
    .err()
    .expect("a source over personal records boots")
    .to_string();
    assert!(e.contains("srcp.people") && e.contains("src_person"), "{e}");
    assert!(e.contains("personal"), "{e}");
}

#[tokio::test]
async fn a_source_over_an_intake_record_does_not_boot() {
    let e = boot(vec![module("srci", |m| {
        m.entity::<Request>();
        m.source(decl("srci.requests", "src_request"));
    })])
    .await
    .err()
    .expect("a source over an intake record boots")
    .to_string();
    assert!(
        e.contains("srci.requests") && e.contains("src_request"),
        "{e}"
    );
    assert!(e.contains("intake"), "{e}");
}

#[tokio::test]
async fn a_source_over_an_unknown_record_does_not_boot() {
    let e = boot(vec![module("srcu", |m| {
        m.source(decl("srcu.ghosts", "src_ghost"));
    })])
    .await
    .err()
    .expect("a source over an unknown record boots")
    .to_string();
    assert!(e.contains("srcu.ghosts") && e.contains("src_ghost"), "{e}");
}

#[tokio::test]
async fn a_source_over_a_public_record_boots() {
    boot(vec![module("srca", |m| {
        m.entity::<Article>();
        m.source(decl("srca.articles", "src_article"));
    })])
    .await
    .unwrap();
    assert_eq!(source::source("srca.articles").unwrap().0, "srca");
}

// ---- the read ----

async fn read_with(bind: &Bind) -> Result<Value, karb_core::sdk::PageError> {
    let dir = tempfile::tempdir().unwrap();
    let pool = db::open(dir.path()).await.unwrap();
    let mut r = Read::begin(&pool).await.unwrap();
    source::read(&mut r, bind, None).await
}

fn bind(from: &str, limit: Option<u32>) -> Bind {
    Bind {
        from: from.to_owned(),
        where_: BTreeMap::new(),
        limit,
    }
}

#[tokio::test]
async fn the_read_keeps_only_declared_fields() {
    let d = SourceDecl {
        read: leaky,
        ..decl("t4.leaky", "post")
    };
    source::register("t4", d).unwrap();
    let v = read_with(&bind("t4.leaky", Some(5))).await.unwrap();
    assert_eq!(v, json!({"items": [{"a": 1}]}));
}

#[tokio::test]
async fn the_read_never_returns_more_than_the_limit() {
    let d = SourceDecl {
        read: ten,
        ..decl("t5.ten", "post")
    };
    source::register("t5", d).unwrap();
    let v = read_with(&bind("t5.ten", Some(2))).await.unwrap();
    assert_eq!(v["items"].as_array().unwrap().len(), 2);
    let v = read_with(&bind("t5.ten", Some(99))).await.unwrap();
    assert_eq!(v["items"].as_array().unwrap().len(), 5, "max_limit");
    let v = read_with(&bind("t5.ten", None)).await.unwrap();
    assert_eq!(v["items"].as_array().unwrap().len(), 5, "max_limit");
}

#[tokio::test]
async fn only_declared_filters_reach_the_read() {
    let d = SourceDecl {
        read: echo,
        fields: &["filters", "limit"],
        ..decl("t6.echo", "post")
    };
    source::register("t6", d).unwrap();
    let mut b = bind("t6.echo", Some(99));
    b.where_.insert("category".into(), json!("a"));
    b.where_.insert("colour".into(), json!("red"));
    let v = read_with(&b).await.unwrap();
    assert_eq!(
        v["items"][0],
        json!({"filters": {"category": "a"}, "limit": 5})
    );
    // An empty or null filter does not filter.
    for empty in [json!(""), Value::Null] {
        b.where_.insert("category".into(), empty);
        let v = read_with(&b).await.unwrap();
        assert_eq!(v["items"][0]["filters"], json!({}));
    }
}

#[tokio::test]
async fn an_unknown_source_reads_nothing() {
    assert!(matches!(
        read_with(&bind("nobody.x", Some(1))).await,
        Err(karb_core::sdk::PageError::NotFound)
    ));
}

// ---- the binding of a block ----

const READS: BlockRead = BlockRead {
    source: "t7.list",
    limit_prop: Some("count"),
    default_limit: 3,
    where_props: &[("category", "category")],
};

/// `binding_of` over a node's props and its own `bind`.
fn of(props: Value, own: Option<Value>, reads: Option<&BlockRead>) -> Option<Bind> {
    binding_of(&props, own.as_ref(), reads)
}

fn register_list() {
    source::register("t7", decl("t7.list", "post")).unwrap();
}

#[test]
fn binding_of_uses_the_props_when_the_node_has_none() {
    register_list();
    let b = of(json!({"count": 5, "category": ""}), None, Some(&READS)).unwrap();
    assert_eq!(b, bind("t7.list", Some(5)));
    let b = of(json!({}), None, Some(&READS)).unwrap();
    assert_eq!(b, bind("t7.list", Some(3)));
    let b = of(json!({"category": "x"}), None, Some(&READS)).unwrap();
    assert_eq!(b.where_, BTreeMap::from([("category".into(), json!("x"))]));
    assert_eq!(of(json!({}), None, None), None);
}

#[test]
fn an_own_bind_replaces_the_default() {
    register_list();
    let own = json!({"from": "t7.list", "limit": 2});
    let b = of(json!({"count": 5}), Some(own), Some(&READS)).unwrap();
    assert_eq!(b, bind("t7.list", Some(2)));
    // Without a limit, the default's limit.
    let own = json!({"from": "t7.list"});
    let b = of(json!({"count": 4}), Some(own), Some(&READS)).unwrap();
    assert_eq!(b, bind("t7.list", Some(4)));
}

#[test]
fn an_invalid_own_bind_reads_nothing() {
    register_list();
    source::register("t7", decl("t7.other", "post")).unwrap();
    for own in [
        json!({"from": "t7.other"}),
        json!({"from": "x"}),
        json!({"from": "t7.list", "limit": 0}),
        json!({"from": "t7.list", "where": {"colour": "red"}}),
        json!("t7.list"),
    ] {
        let b = of(json!({}), Some(own.clone()), Some(&READS));
        assert_eq!(b, None, "{own}");
    }
}

#[test]
fn bind_errors_name_the_field() {
    register_list();
    let errors = |bind: Value| bind_errors(&json!({"bind": bind}), &READS);
    let one = |p: &str, c: &str| vec![(p.to_owned(), c.to_owned())];
    assert_eq!(errors(json!({"from": 3})), one("/bind", "bind.shape"));
    assert_eq!(
        errors(json!({"from": "t7.list", "x": 1})),
        one("/bind", "bind.shape")
    );
    assert_eq!(errors(json!({"limit": "many"})), one("/bind", "bind.shape"));
    assert_eq!(
        errors(json!({"from": "nope"})),
        one("/bind/from", "bind.source")
    );
    assert_eq!(
        errors(json!({"from": "t7.list", "where": {"colour": "x"}})),
        one("/bind/where/colour", "bind.where")
    );
    for bad in [
        json!("{{form.x}}"),
        json!([1]),
        json!({"a": 1}),
        json!("x".repeat(101)),
    ] {
        assert_eq!(
            errors(json!({"from": "t7.list", "where": {"category": bad}})),
            one("/bind/where/category", "bind.where")
        );
    }
    for ok in [
        json!("phones"),
        json!(3),
        json!(true),
        Value::Null,
        json!(""),
    ] {
        assert_eq!(
            errors(json!({"from": "t7.list", "where": {"category": ok}})),
            vec![]
        );
    }
    for limit in [0, 6] {
        assert_eq!(
            errors(json!({"from": "t7.list", "limit": limit})),
            one("/bind/limit", "bind.limit")
        );
    }
    assert_eq!(errors(json!({"from": "t7.list", "limit": 5})), vec![]);
    assert_eq!(bind_errors(&json!({}), &READS), vec![]);
    assert_eq!(bind_errors(&json!({"bind": null}), &READS), vec![]);
}

// ---- the check at save ----

fn stand_in_posts() {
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

fn page_with(blocks: Vec<Value>) -> Value {
    let sections: Vec<Value> = blocks.into_iter().map(|b| json!({"blocks": [b]})).collect();
    json!({"slug": "p", "title": "t", "published": true, "doc": {"sections": sections}})
}

fn posts(id: &str, bind: Option<Value>) -> Value {
    let mut b = json!({"id": id, "type": "posts", "props": {}});
    if let Some(bind) = bind {
        b["bind"] = bind;
    }
    b
}

#[test]
fn limits_are_checked_at_save() {
    karb_module_blocks::install();
    stand_in_posts();
    let one = |p: &str, c: &str| vec![(p.to_owned(), c.to_owned())];
    let bound = posts("n0", Some(json!({"from": "site.posts", "limit": 13})));
    assert_eq!(
        Page::check(&page_with(vec![bound])),
        one("/doc/sections/0/blocks/0/bind/limit", "bind.limit")
    );
    let bound = posts("n0", Some(json!({"from": "site.posts", "limit": 12})));
    assert_eq!(Page::check(&page_with(vec![bound])), vec![]);
    let many = |n: usize| (0..n).map(|i| posts(&format!("n{i}"), None)).collect();
    assert_eq!(Page::check(&page_with(many(9))), one("/doc", "bind.count"));
    assert_eq!(Page::check(&page_with(many(8))), vec![]);
}

#[test]
fn a_block_that_does_not_read_cannot_bind() {
    karb_module_blocks::install();
    stand_in_posts();
    let text = json!({"id": "t1", "type": "text", "props": {"markdown": "x"},
                      "bind": {"from": "site.posts"}});
    assert_eq!(
        Page::check(&page_with(vec![text])),
        vec![(
            "/doc/sections/0/blocks/0/bind".to_owned(),
            "node.bind".to_owned()
        )]
    );
    // A posts block may read only the source its Definition names.
    source::register("t8", decl("t8.other", "post")).unwrap();
    let other = posts("n0", Some(json!({"from": "t8.other"})));
    assert_eq!(
        Page::check(&page_with(vec![other])),
        vec![(
            "/doc/sections/0/blocks/0/bind/from".to_owned(),
            "bind.source".to_owned()
        )]
    );
}

// ---- a filter that cannot be used never widens a read ----

#[test]
fn an_unusable_filter_from_the_props_skips_the_block() {
    register_list();
    let long = "x".repeat(101);
    for bad in [
        json!([1]),
        json!({"a": 1}),
        json!("{{form.x}}"),
        json!(long),
    ] {
        assert_eq!(
            of(json!({"category": bad}), None, Some(&READS)),
            None,
            "{bad}"
        );
    }
    // A usable one still filters, and an empty one still does not.
    assert!(of(json!({"category": 3}), None, Some(&READS)).is_some());
    assert!(of(json!({"category": ""}), None, Some(&READS)).is_some());
}

#[tokio::test]
async fn the_read_never_widens_for_an_unusable_filter() {
    let d = SourceDecl {
        read: echo,
        fields: &["filters", "limit"],
        ..decl("t8.echo", "post")
    };
    source::register("t8", d).unwrap();
    for bad in [json!([1]), json!("{{form.x}}"), json!("x".repeat(101))] {
        let mut b = bind("t8.echo", Some(2));
        b.where_.insert("category".into(), bad.clone());
        assert!(
            matches!(
                read_with(&b).await,
                Err(karb_core::sdk::PageError::NotFound)
            ),
            "{bad}"
        );
    }
}
