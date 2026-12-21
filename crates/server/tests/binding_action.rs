//! Binding (UI primitives stage 4a, #670): a public page reads business data
//! only through public sources declared in code, and the renderer reads them
//! one way. The security tests of the read path live here.
#![cfg(all(feature = "leads", feature = "appointments", feature = "shop"))]

use axum::{
    Router,
    body::Body,
    http::{Request, StatusCode, header},
};
use http_body_util::BodyExt;
use karb_core::{
    auth::create_user,
    capability::{AiResponse, Capabilities, FakeAi, FakeMessenger, ToolCall},
    config::Config,
    ctx::Ctx,
    module::Module,
    sdk::{
        BlockData, BlockDef, BlockRead, Entity, ModuleBlock, ModuleBuilder, PageError, PageFuture,
        Read, Slot, SourceDecl, SourceQuery, Variant,
    },
    site::SiteModule,
};
use karb_server::app::{AppState, build_app_with};
use serde_json::{Value, json};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};
use tower::ServiceExt;

// ---- a test module with sources that count, fail and sleep ----

static COUNTED: AtomicUsize = AtomicUsize::new(0);
static QUIET: AtomicUsize = AtomicUsize::new(0);

fn counted<'a>(_: &'a mut Read, _: &'a SourceQuery) -> PageFuture<'a> {
    COUNTED.fetch_add(1, Ordering::SeqCst);
    Box::pin(async { Ok(json!([{"n": 1}])) })
}

fn quiet<'a>(_: &'a mut Read, _: &'a SourceQuery) -> PageFuture<'a> {
    QUIET.fetch_add(1, Ordering::SeqCst);
    Box::pin(async { Ok(json!([{"n": 2}])) })
}

fn failing<'a>(_: &'a mut Read, _: &'a SourceQuery) -> PageFuture<'a> {
    Box::pin(async { Err(PageError::Failed(anyhow::anyhow!("boom"))) })
}

fn slow<'a>(_: &'a mut Read, _: &'a SourceQuery) -> PageFuture<'a> {
    Box::pin(async {
        tokio::time::sleep(Duration::from_secs(3)).await;
        Ok(json!([{"n": 3}]))
    })
}

#[derive(serde::Serialize, serde::Deserialize, schemars::JsonSchema)]
struct Fact {
    text: String,
}

impl Entity for Fact {
    const TYPE: &'static str = "bat_fact";
    const LABEL: &'static str = "نکته";
    const LABEL_PLURAL: &'static str = "نکته‌ها";
    const TITLE_FIELD: &'static str = "text";
}

const VARIANTS: &[Variant] = &[Variant {
    id: "plain",
    label: "ساده",
    hint: "h",
    description: "d",
    template: "bat/fact.html",
    deprecated: false,
}];

struct Bat;

/// A block of the test module that reads `source`; the template prints
/// `<type>:<n>`.
fn bat_block(type_: &'static str, source: &'static str) -> ModuleBlock {
    ModuleBlock {
        def: BlockDef {
            type_,
            label: "نکته",
            hint: "h",
            icon: "article",
            group: "bat",
            description: "d",
            schema: json!({"type": "object", "properties": {}, "additionalProperties": false}),
            variants: VARIANTS,
            slot: Slot::Page,
            version: 1,
            data: BlockData {
                reads: Some(BlockRead {
                    source,
                    limit_prop: None,
                    default_limit: 1,
                    where_props: &[],
                }),
                acts: None,
            },
        },
        group_label: "آزمون",
        fixture: json!({}),
    }
}

impl Module for Bat {
    fn manifest(&self) -> &'static str {
        "id = \"bat\"\nversion = \"0.1.0\"\nlabel = \"x\"\nkernel = \">=0.1\"\n"
    }
    fn register(&self, m: &mut ModuleBuilder) {
        m.entity::<Fact>();
        let decl = |name, read| SourceDecl {
            name,
            record: "bat_fact",
            label: "نکته",
            key: "facts",
            fields: &["n"],
            filters: &[],
            max_limit: 2,
            read,
        };
        m.source(decl("bat.counted", counted));
        m.source(decl("bat.quiet", quiet));
        m.source(decl("bat.failing", failing));
        m.source(decl("bat.slow", slow));
        for (t, s) in [
            ("bat_counted", "bat.counted"),
            ("bat_quiet", "bat.quiet"),
            ("bat_failing", "bat.failing"),
            ("bat_slow", "bat.slow"),
        ] {
            m.block(bat_block(t, s));
        }
        m.templates(&[(
            "bat/fact.html",
            "<p class=\"fact\" id=\"{{ block.id }}\">{{ block.type }}:{{ block.data.facts[0].n }}</p>",
        )]);
    }
}

// ---- the site ----

struct Site {
    app: Router,
    state: AppState,
    owner: Ctx,
    _dir: tempfile::TempDir,
}

/// A password made at run time from the process id and the clock.
fn password() -> String {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    format!("{}{nanos}", std::process::id())
}

async fn site() -> Site {
    site_with(Capabilities::default()).await
}

async fn site_with(caps: Capabilities) -> Site {
    let dir = tempfile::tempdir().unwrap();
    let mut modules: Vec<Box<dyn Module>> = vec![Box::new(SiteModule)];
    modules.extend(karb_modules::all());
    modules.push(Box::new(Bat));
    let caps = caps.with_messenger(Arc::new(FakeMessenger::default()));
    let (app, state) = build_app_with(Config::minimal(dir.path()), modules, caps)
        .await
        .unwrap();
    let owner = Ctx::system(
        create_user(&state.pool, "admin", &password(), "admin")
            .await
            .unwrap(),
    );
    Site {
        app,
        state,
        owner,
        _dir: dir,
    }
}

async fn run(s: &Site, command: &str, input: Value) -> Value {
    s.state
        .commands
        .run(&s.owner, command, input)
        .await
        .unwrap_or_else(|e| panic!("{command}: {e:?}"))
}

async fn create(s: &Site, type_: &str, data: Value) -> String {
    run(s, &format!("{type_}.create"), json!({ "data": data })).await["id"]
        .as_str()
        .unwrap()
        .to_owned()
}

/// A published page, one block per section.
async fn page(s: &Site, slug: &str, blocks: Value) -> String {
    let sections: Vec<Value> = blocks
        .as_array()
        .unwrap()
        .iter()
        .map(|b| json!({"blocks": [b]}))
        .collect();
    let data = json!({"slug": slug, "title": "داده", "published": true,
                      "doc": {"sections": sections}});
    create(s, "page", data).await
}

async fn get(s: &Site, uri: &str) -> (StatusCode, String) {
    let res = s
        .app
        .clone()
        .oneshot(Request::get(uri).body(Body::empty()).unwrap())
        .await
        .unwrap();
    let status = res.status();
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    (status, String::from_utf8(bytes.to_vec()).unwrap())
}

/// Category `phones` with three products, the last named `<i>x</i>`.
async fn shop(s: &Site) {
    let phones = create(
        s,
        "shop_category",
        json!({"name": "گوشی", "slug": "phones", "position": 1, "attributes": [], "published": true}),
    )
    .await;
    for (name, slug) in [
        ("گلکسی", "galaxy"),
        ("آیفون", "iphone"),
        ("<i>x</i>", "markup"),
    ] {
        create(
            s,
            "shop_product",
            json!({"name": name, "slug": slug, "code": slug, "category": phones,
                "price_rial": 1000, "in_stock": true, "photos": [], "description": "",
                "attributes": [], "published": true}),
        )
        .await;
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
}

fn block(id: &str, type_: &str, props: Value) -> Value {
    json!({"id": id, "type": type_, "props": props})
}

// ---- Task 5: one way to read ----

#[tokio::test]
async fn render_names_no_block_type_but_booking() {
    let public = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/src/public.rs"));
    assert!(
        !public.contains("\"posts\""),
        "public.rs names the posts block"
    );
    assert!(
        !public.contains("\"shop_products\""),
        "public.rs names the shop's block"
    );
    assert_eq!(public.matches("\"booking\"").count(), 1, "booking once");
    let start = public.find("pub(crate) async fn render_page_in").unwrap();
    let end = start + public[start..].find("\n}\n").unwrap();
    let at = public.find("\"booking\"").unwrap();
    assert!(
        (start..end).contains(&at),
        "booking is named in render_page_in only"
    );
}

#[tokio::test]
async fn identical_bindings_read_once() {
    let s = site().await;
    page(
        &s,
        "twice",
        json!([
            block("c1", "bat_counted", json!({})),
            block("c2", "bat_counted", json!({}))
        ]),
    )
    .await;
    let before = COUNTED.load(Ordering::SeqCst);
    let (status, body) = get(&s, "/twice").await;
    assert_eq!(status, StatusCode::OK);
    assert!(
        body.contains("id=\"c1\">bat_counted:1") && body.contains("id=\"c2\">bat_counted:1"),
        "{body}"
    );
    assert_eq!(
        COUNTED.load(Ordering::SeqCst) - before,
        1,
        "one read for two blocks"
    );
}

#[tokio::test]
async fn a_failing_source_skips_only_its_block() {
    let s = site().await;
    page(
        &s,
        "mixed",
        json!([
            block("f1", "bat_failing", json!({})),
            block("t1", "text", json!({"markdown": "پس از خطا"})),
        ]),
    )
    .await;
    let (status, body) = get(&s, "/mixed").await;
    assert_eq!(status, StatusCode::OK);
    assert!(
        !body.contains("id=\"f1\"") && body.contains("پس از خطا"),
        "{body}"
    );
}

#[tokio::test]
async fn a_slow_source_is_skipped() {
    let s = site().await;
    page(
        &s,
        "slow",
        json!([
            block("s1", "bat_slow", json!({})),
            block("t1", "text", json!({"markdown": "پس از کندی"})),
        ]),
    )
    .await;
    let started = Instant::now();
    let (status, body) = get(&s, "/slow").await;
    assert_eq!(status, StatusCode::OK);
    assert!(
        started.elapsed() < Duration::from_secs(3),
        "{:?}",
        started.elapsed()
    );
    assert!(
        !body.contains("id=\"s1\"") && body.contains("پس از کندی"),
        "{body}"
    );
}

#[tokio::test]
async fn a_disabled_module_reads_nothing() {
    let s = site().await;
    shop(&s).await;
    page(
        &s,
        "off",
        json!([
            block("g1", "shop_products", json!({})),
            block("q1", "bat_quiet", json!({})),
            block("t1", "text", json!({"markdown": "پایان"})),
        ]),
    )
    .await;
    let (_, body) = get(&s, "/off").await;
    assert!(
        body.contains("گلکسی") && body.contains("bat_quiet:2"),
        "{body}"
    );
    for module in ["shop", "bat"] {
        run(
            &s,
            "modules.set_enabled",
            json!({"module": module, "enabled": false}),
        )
        .await;
    }
    let before = QUIET.load(Ordering::SeqCst);
    let (status, body) = get(&s, "/off").await;
    assert_eq!(status, StatusCode::OK);
    assert!(
        !body.contains("گلکسی") && !body.contains("bat_quiet"),
        "{body}"
    );
    assert!(body.contains("پایان"), "{body}");
    assert_eq!(
        QUIET.load(Ordering::SeqCst),
        before,
        "no read while the module is off"
    );
}

#[tokio::test]
async fn an_own_bind_replaces_the_props() {
    let s = site().await;
    shop(&s).await;
    let mut grid = block("g1", "shop_products", json!({"limit": 6}));
    grid["bind"] = json!({"from": "shop.products", "limit": 2});
    page(&s, "own", json!([grid])).await;
    let (_, body) = get(&s, "/own").await;
    assert_eq!(
        body.matches("class=\"card product-card\"").count(),
        2,
        "{body}"
    );
}

#[tokio::test]
async fn bound_text_is_escaped() {
    let s = site().await;
    shop(&s).await;
    page(&s, "esc", json!([block("g1", "shop_products", json!({}))])).await;
    let (_, body) = get(&s, "/esc").await;
    assert!(body.contains("&lt;i&gt;x&lt;"), "{body}");
    assert!(!body.contains("<i>x</i>"), "{body}");
}

#[tokio::test]
async fn a_prop_that_looks_like_a_path_is_shown_as_text() {
    let s = site().await;
    page(
        &s,
        "path",
        json!([block(
            "t1",
            "text",
            json!({"markdown": "{{item.name}} {{ site.name }}"})
        )]),
    )
    .await;
    let (_, body) = get(&s, "/path").await;
    assert!(body.contains("{{item.name}} {{ site.name }}"), "{body}");
}

// ---- Task 6: a visitor reads nothing new ----

/// The owner's session cookie (an admin: every permission).
async fn owner_cookie(s: &Site) -> String {
    let pw = password();
    create_user(&s.state.pool, "owner2", &pw, "admin")
        .await
        .unwrap();
    let res = s
        .app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/v1/auth/login")
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(
                    json!({"username": "owner2", "password": pw}).to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    res.headers()[header::SET_COOKIE]
        .to_str()
        .unwrap()
        .split(';')
        .next()
        .unwrap()
        .to_owned()
}

/// Saves a page through the entity API: status and the error codes.
async fn save(s: &Site, cookie: &str, blocks: Value) -> (StatusCode, Value) {
    let sections: Vec<Value> = blocks
        .as_array()
        .unwrap()
        .iter()
        .map(|b| json!({"blocks": [b]}))
        .collect();
    let data = json!({"slug": "bound", "title": "t", "published": true,
                      "doc": {"sections": sections}});
    let res = s
        .app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/v1/entities/page")
                .header(header::COOKIE, cookie)
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(json!({"data": data}).to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
    let status = res.status();
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    let body: Value = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
    (status, body["error_codes"].clone())
}

/// What the owner might try to show a visitor: personal records, their
/// reads, and names that are no source at all.
const PERSONAL: [&str; 7] = [
    "lead.find",
    "lead",
    "crm_contact.find",
    "appointment.find",
    "shop_request.find",
    "end_user.find",
    "leads.list",
];

#[tokio::test]
async fn a_page_cannot_bind_to_personal_data() {
    let s = site().await;
    let cookie = owner_cookie(&s).await;
    let id = page(&s, "edit-me", json!([block("news", "posts", json!({}))])).await;
    for from in PERSONAL {
        for type_ in ["posts", "shop_products"] {
            let mut b = block("b1", type_, json!({}));
            b["bind"] = json!({"from": from});
            let (status, codes) = save(&s, &cookie, json!([b])).await;
            assert_eq!(
                status,
                StatusCode::UNPROCESSABLE_ENTITY,
                "{from} on {type_}"
            );
            assert_eq!(
                codes,
                json!({"/data/doc/sections/0/blocks/0/bind/from": "bind.source"}),
                "{from} on {type_}"
            );
        }
        let e = s
            .state
            .commands
            .run(
                &s.owner,
                "page.change",
                json!({"page_id": id, "version": 1,
                       "ops": [{"op": "bind", "id": "news", "bind": {"from": from}}]}),
            )
            .await
            .unwrap_err();
        let codes = match e {
            karb_core::command::CommandError::Invalid(f) => f.codes,
            e => panic!("{from}: {e:?}"),
        };
        assert_eq!(
            codes.into_iter().collect::<Vec<_>>(),
            vec![(
                "/doc/sections/0/blocks/0/bind/from".to_owned(),
                "bind.source".to_owned()
            )],
            "{from} through page.change"
        );
    }
}

#[tokio::test]
async fn no_public_source_reads_personal_records() {
    use karb_core::site::source::{source, sources_json};
    let s = site().await;
    let names: Vec<String> = sources_json()
        .iter()
        .map(|v| v["name"].as_str().unwrap().to_owned())
        .collect();
    assert!(names.contains(&"site.posts".to_owned()), "{names:?}");
    assert!(names.contains(&"shop.products".to_owned()), "{names:?}");
    for name in names {
        let (_, d) = source(&name).unwrap();
        let def = s
            .state
            .modules
            .entity(d.record)
            .unwrap_or_else(|| panic!("{name}: no record {}", d.record));
        assert_eq!(def.retention_days, None, "{name} reads personal records");
        assert!(!def.is_intake(), "{name} reads an intake record");
    }
}

#[tokio::test]
async fn a_bind_written_around_the_check_reads_nothing() {
    let s = site().await;
    shop(&s).await;
    run(
        &s,
        "lead.create",
        json!({"data": {"name": "رازِ شخصی", "phone": "09120000000", "message": "پیام محرمانه",
                        "consent": true, "page": "x", "status": "new"}}),
    )
    .await;
    create(
        &s,
        "post",
        json!({"slug": "one", "title": "نوشتهٔ یک", "body": "متن", "published": true,
               "published_at": "2026-12-01T08:00:00.000Z"}),
    )
    .await;
    let id = page(
        &s,
        "around",
        json!([block("t0", "text", json!({"markdown": "آغاز"}))]),
    )
    .await;
    // Written straight into the row, past every save check.
    let mut text = block("t1", "text", json!({"markdown": "متن"}));
    text["bind"] = json!({"from": "shop.products"});
    let mut lead = block("p1", "posts", json!({}));
    lead["bind"] = json!({"from": "lead.find"});
    let mut other = block("p2", "posts", json!({}));
    other["bind"] = json!({"from": "shop.products"});
    let mut wide = block("p3", "posts", json!({}));
    wide["bind"] = json!({"from": "site.posts", "limit": 999});
    let mut grid = block("g1", "shop_products", json!({}));
    grid["bind"] = json!({"from": "site.posts"});
    let sections: Vec<Value> = [text, lead, other, wide, grid]
        .into_iter()
        .map(|b| json!({"blocks": [b]}))
        .collect();
    let data = json!({"slug": "around", "title": "t", "published": true,
                      "doc": {"sections": sections}});
    sqlx::query("UPDATE site_page SET data = ? WHERE id = ?")
        .bind(data.to_string())
        .bind(&id)
        .execute(&s.state.pool)
        .await
        .unwrap();
    let (status, body) = get(&s, "/around").await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert!(
        body.contains("id=\"t1\""),
        "the text block still renders: {body}"
    );
    for hidden in [
        "رازِ شخصی",
        "پیام محرمانه",
        "09120000000",
        "گلکسی",
        "نوشتهٔ یک",
    ] {
        assert!(!body.contains(hidden), "{hidden} reached the page: {body}");
    }
    for skipped in ["p1", "p2", "p3"] {
        assert!(
            !body.contains(&format!("id=\"{skipped}\"")),
            "{skipped} rendered: {body}"
        );
    }
    // The shop's section carries no id: none of it is on the page.
    assert!(!body.contains("shop-block"), "g1 rendered: {body}");
}

#[tokio::test]
async fn a_ninth_reading_block_is_refused() {
    let s = site().await;
    let cookie = owner_cookie(&s).await;
    let many = |n: usize| -> Value {
        (0..n)
            .map(|i| {
                block(
                    &format!("n{i}"),
                    if i % 2 == 0 { "posts" } else { "shop_products" },
                    json!({}),
                )
            })
            .collect()
    };
    let (status, codes) = save(&s, &cookie, many(9)).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(codes, json!({"/data/doc": "bind.count"}));
    let (status, codes) = save(&s, &cookie, many(8)).await;
    assert_eq!(status, StatusCode::OK, "{codes}");
}

#[tokio::test]
async fn a_limit_over_the_source_maximum_is_refused() {
    let s = site().await;
    let cookie = owner_cookie(&s).await;
    for (type_, from, limit) in [
        ("posts", "site.posts", 13),
        ("shop_products", "shop.products", 25),
    ] {
        let mut b = block("b1", type_, json!({}));
        b["bind"] = json!({"from": from, "limit": limit});
        let (status, codes) = save(&s, &cookie, json!([b])).await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{type_}");
        assert_eq!(
            codes,
            json!({"/data/doc/sections/0/blocks/0/bind/limit": "bind.limit"})
        );
    }
}

// ---- Task 7: the assistant proposes a binding and never sees the data ----

/// Posts to the assistant as the owner: status and body.
async fn chat(s: &Site, cookie: &str, text: &str) -> (StatusCode, Value) {
    let res = s
        .app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/v1/agent/chat")
                .header(header::COOKIE, cookie)
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(json!({"text": text}).to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
    let status = res.status();
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    )
}

/// A site with the shop's products, a page holding a product grid `grid`,
/// and an assistant that binds the grid to `from`, then answers.
async fn assistant_binds(from: &str) -> (Site, Arc<FakeAi>, String, (StatusCode, Value)) {
    let f = Arc::new(FakeAi::default());
    let s = site_with(Capabilities::default().with_ai(f.clone())).await;
    shop(&s).await;
    let id = page(
        &s,
        "store",
        json!([block("grid", "shop_products", json!({}))]),
    )
    .await;
    f.script.lock().unwrap().extend([
        Ok(AiResponse {
            content: String::new(),
            tool_calls: vec![ToolCall {
                id: "c1".into(),
                name: "page__change".into(),
                arguments: json!({"page_id": id, "ops": [
                    {"op": "bind", "id": "grid", "bind": {"from": from, "limit": 2}}
                ]})
                .to_string(),
            }],
            usage: None,
        }),
        Ok(AiResponse {
            content: "انجام شد.".into(),
            tool_calls: vec![],
            usage: None,
        }),
    ]);
    let cookie = owner_cookie(&s).await;
    let answer = chat(&s, &cookie, "فقط دو کالا نشان بده").await;
    (s, f, id, answer)
}

#[tokio::test]
async fn the_assistant_can_bind_a_block_and_never_sees_the_data() {
    let (s, f, id, (status, body)) = assistant_binds("shop.products").await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let changeset = body["changeset_id"].as_str().expect("a changeset");
    let view = s.state.changesets.get(changeset).await.unwrap().unwrap();
    assert_eq!(view.status, "proposed");
    let after = &view.changes[0].after.doc.sections[0].blocks[0];
    assert_eq!(
        after.bind,
        Some(json!({"from": "shop.products", "limit": 2}))
    );
    // Proposed, not applied.
    let stored: String = sqlx::query_scalar("SELECT data FROM site_page WHERE id = ?")
        .bind(&id)
        .fetch_one(&s.state.pool)
        .await
        .unwrap();
    assert!(!stored.contains("\"bind\""), "{stored}");
    // Nothing the model received holds a product.
    let seen = format!("{:?}", f.seen.lock().unwrap());
    for name in ["گلکسی", "آیفون", "galaxy", "iphone"] {
        assert!(!seen.contains(name), "the model saw {name}");
    }
}

#[tokio::test]
async fn the_assistant_is_refused_a_personal_source() {
    let (_s, f, _id, (status, body)) = assistant_binds("lead.find").await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert!(body["changeset_id"].is_null(), "{body}");
    let seen = f.seen.lock().unwrap();
    let after_tool = format!("{:?}", seen.last().unwrap());
    assert!(after_tool.contains("bind.source"), "{after_tool}");
}
