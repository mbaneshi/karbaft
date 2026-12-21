//! Layout on the public page (UI primitives stage 5b, #670): one recursive
//! renderer draws containers around their children; a form, a booking and a
//! bound block keep working inside them; layout CSS is written only for
//! what a page uses, from the site's scales.
#![cfg(all(feature = "leads", feature = "appointments"))]

mod booking_common;

use axum::{
    Router,
    body::Body,
    extract::ConnectInfo,
    http::{Request, StatusCode, header},
};
use http_body_util::BodyExt;
use karb_core::{
    auth::create_user,
    capability::{Capabilities, FakeMessenger},
    config::Config,
    ctx::Ctx,
    module::Module,
    site::SiteModule,
};
use karb_server::app::{AppState, build_app_with};
use serde_json::{Value, json};
use std::net::SocketAddr;
use std::sync::Arc;
use tower::ServiceExt;

/// A throwaway password made at run time from the process id and the clock.
fn test_password() -> String {
    format!(
        "p{}-{:x}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    )
}

struct T {
    app: Router,
    state: AppState,
    admin: Ctx,
    theme_version: std::sync::atomic::AtomicI64,
    _dir: tempfile::TempDir,
}

/// A site with every module and a published page `a` holding `doc`.
async fn setup(doc: Value) -> T {
    let dir = tempfile::tempdir().unwrap();
    let mut modules: Vec<Box<dyn Module>> = vec![Box::new(SiteModule)];
    modules.extend(karb_modules::all());
    let caps = Capabilities::default().with_messenger(Arc::new(FakeMessenger::default()));
    let (app, state) = build_app_with(Config::minimal(dir.path()), modules, caps)
        .await
        .unwrap();
    let admin = Ctx::system(
        create_user(&state.pool, "admin", &test_password(), "admin")
            .await
            .unwrap(),
    );
    let t = T {
        app,
        state,
        admin,
        theme_version: 0.into(),
        _dir: dir,
    };
    t.page("a", doc).await;
    t
}

impl T {
    async fn run(&self, command: &str, input: Value) -> Value {
        self.state
            .commands
            .run(&self.admin, command, input)
            .await
            .unwrap_or_else(|e| panic!("{command}: {e:?}"))
    }

    async fn page(&self, slug: &str, doc: Value) -> String {
        let page = json!({"slug": slug, "title": "t", "published": true, "doc": doc});
        let out = self.run("page.create", json!({"data": page})).await;
        out["id"].as_str().unwrap().to_owned()
    }

    async fn get(&self, uri: &str) -> (StatusCode, String) {
        let mut req = Request::builder().uri(uri).body(Body::empty()).unwrap();
        req.extensions_mut()
            .insert(ConnectInfo("127.0.0.1:1".parse::<SocketAddr>().unwrap()));
        let res = self.app.clone().oneshot(req).await.unwrap();
        let status = res.status();
        let body = res.into_body().collect().await.unwrap().to_bytes();
        (status, String::from_utf8(body.to_vec()).unwrap())
    }

    async fn html(&self, uri: &str) -> String {
        let (status, body) = self.get(uri).await;
        assert_eq!(status, StatusCode::OK, "{uri}: {body}");
        body
    }

    async fn set_theme(&self, extra: Value) {
        let version = self
            .theme_version
            .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        let mut theme = json!({"preset": "orosi", "primary": "#16235A", "accent": "#C8553D",
            "type_pair": "vazirmatn", "roundness": "soft", "density": "comfortable",
            "motion": "subtle", "derivation_version": 1});
        for (k, v) in extra.as_object().unwrap() {
            theme[k] = v.clone();
        }
        let input = json!({"group": "theme", "value": theme, "version": version});
        self.run("settings.update", input).await;
    }
}

fn section(blocks: Vec<Value>) -> Value {
    json!({"sections": [{"blocks": blocks}]})
}

fn leaf(id: &str, type_: &str, props: Value) -> Value {
    json!({"id": id, "type": type_, "props": props})
}

fn text(id: &str) -> Value {
    leaf(id, "text", json!({"markdown": format!("متن {id}")}))
}

fn holder(id: &str, type_: &str, style: Value, children: Vec<Value>) -> Value {
    let mut n = json!({"id": id, "type": type_, "props": {}, "children": children});
    if !style.is_null() {
        n["style"] = style;
    }
    n
}

/// Each needle is found after the one before it.
fn in_order(body: &str, needles: &[&str]) {
    let mut at = 0;
    for n in needles {
        match body[at..].find(n) {
            Some(i) => at += i + n.len(),
            None => panic!("{n} not found after byte {at}: {body}"),
        }
    }
}

/// The `<main>` of a page, where the blocks are.
fn main_of(html: &str) -> &str {
    let start = html.find("<main").expect("a main");
    let end = html.rfind("</main>").expect("a main end");
    &html[start..end]
}

// ---- Task 5: one recursive renderer ----

#[tokio::test]
async fn containers_render_their_children_in_order() {
    let grid = holder(
        "g1",
        "grid",
        json!({"columns": "2"}),
        vec![
            text("t1"),
            leaf("b1", "button", json!({"label": "دیدن", "href": "/work"})),
        ],
    );
    let stack = holder(
        "s1",
        "stack",
        Value::Null,
        vec![
            leaf("h1", "heading", json!({"text": "تیتر"})),
            grid,
            leaf("d1", "divider", json!({})),
        ],
    );
    let t = setup(section(vec![stack])).await;
    let body = t.html("/a").await;
    in_order(
        main_of(&body),
        &[
            r#"<div id="s1" class="block l l-stack">"#,
            r#"<h2 id="h1" class="block l-heading">تیتر</h2>"#,
            r#"<div id="g1" class="block l l-grid" data-columns="2">"#,
            r#"<div id="t1" class="block prose">"#,
            r#"<bdi dir="ltr">t1</bdi>"#,
            r#"<a id="b1" class="block btn l-button" href="/work">دیدن</a>"#,
            "</div>",
            r#"<hr id="d1" class="block l-divider">"#,
            "</div>",
        ],
    );
}

#[tokio::test]
async fn an_empty_container_renders_nothing() {
    let shop = leaf("p1", "shop_products", json!({"limit": 6}));
    let t = setup(section(vec![
        holder("e1", "box", Value::Null, vec![]),
        holder("e2", "box", Value::Null, vec![shop]),
        holder(
            "e3",
            "stack",
            Value::Null,
            vec![holder("e4", "grid", Value::Null, vec![])],
        ),
        text("t1"),
    ]))
    .await;
    // The shop's block reads only while its module is on (`bound_data`).
    t.run(
        "modules.set_enabled",
        json!({"module": "shop", "enabled": false}),
    )
    .await;
    let body = t.html("/a").await;
    for id in ["e1", "e2", "e3", "e4", "p1"] {
        assert!(!body.contains(&format!("id=\"{id}\"")), "{id}: {body}");
    }
    assert!(body.contains(r#"id="t1""#));
}

async fn post_form(t: &T, uri: &str, fields: &[(&str, &str)]) -> (StatusCode, String) {
    let enc = |s: &str| -> String {
        s.bytes()
            .map(|b| match b {
                b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' => {
                    (b as char).to_string()
                }
                _ => format!("%{b:02X}"),
            })
            .collect()
    };
    let form: Vec<String> = fields
        .iter()
        .map(|(k, v)| format!("{k}={}", enc(v)))
        .collect();
    let peer: SocketAddr = "203.0.113.7:40000".parse().unwrap();
    let res = t
        .app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri(uri)
                .header(header::CONTENT_TYPE, "application/x-www-form-urlencoded")
                .extension(ConnectInfo(peer))
                .body(Body::from(form.join("&")))
                .unwrap(),
        )
        .await
        .unwrap();
    let status = res.status();
    let body = res.into_body().collect().await.unwrap().to_bytes();
    (status, String::from_utf8(body.to_vec()).unwrap())
}

#[tokio::test]
async fn a_form_inside_a_grid_posts_and_shows_its_errors() {
    let form = leaf(
        "contact",
        "form",
        json!({"title": "درخواست مشاوره", "target": "lead"}),
    );
    let grid = holder(
        "g1",
        "grid",
        json!({"columns": "2"}),
        vec![form, text("t1")],
    );
    let t = setup(section(vec![holder("x1", "box", Value::Null, vec![grid])])).await;
    let bad = [
        ("name", "مریم"),
        ("phone", "02112345678"),
        ("message", "سلام"),
    ];
    let (status, body) = post_form(&t, "/f/a/contact", &bad).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    in_order(
        &body,
        &[
            r#"id="g1""#,
            r#"action="/f/a/contact""#,
            "شمارهٔ موبایل درست نیست.",
        ],
    );
    let good = [
        ("name", "مریم"),
        ("phone", "۰۹۱۲ ۳۴۵ ۶۷۸۹"),
        ("message", "سلام"),
        ("website", ""),
    ];
    let (status, _) = post_form(&t, "/f/a/contact", &good).await;
    assert_eq!(status, StatusCode::SEE_OTHER);
    let leads: Vec<String> = sqlx::query_scalar("SELECT data FROM leads_lead")
        .fetch_all(&t.state.pool)
        .await
        .unwrap();
    assert_eq!(leads.len(), 1);
    let lead: Value = serde_json::from_str(&leads[0]).unwrap();
    assert_eq!(lead["page"], "a");
    assert_eq!(lead["phone"], "09123456789");
}

#[tokio::test]
async fn a_booking_inside_a_stack_still_works() {
    use booking_common::{Setup, create, get, main_of, setup};
    let t = setup(Setup::default()).await;
    let booking = leaf("bk2", "booking", json!({"title": "نوبت بگیرید"}));
    let doc = section(vec![holder("s1", "stack", Value::Null, vec![booking])]);
    create(
        &t.state,
        "page",
        json!({"slug": "stacked", "title": "نوبت", "published": true, "doc": doc}),
    )
    .await;
    let (s, _, html) = get(&t, "/stacked").await;
    assert_eq!(s, StatusCode::OK);
    let main = main_of(&html);
    in_order(
        main,
        &[
            r#"<div id="s1" class="block l l-stack">"#,
            r#"id="bk2""#,
            r#"action="/stacked#bk2""#,
            &format!(r#"<button name="s" value="{}">ویزیت دندان</button>"#, t.svc),
        ],
    );
    // The visitor's choice is carried to the next step inside the stack.
    let (s, _, html) = get(&t, &format!("/stacked?s={}", t.svc)).await;
    assert_eq!(s, StatusCode::OK);
    assert!(main_of(&html).contains("دکتر الف"), "{html}");
}

#[tokio::test]
async fn a_bound_posts_block_inside_a_box_reads_its_source() {
    let t = setup(section(vec![text("t0")])).await;
    for (slug, title, at) in [
        ("one", "نوشتهٔ یک", "2026-12-01T08:00:00.000Z"),
        ("two", "نوشتهٔ دو", "2026-12-02T08:00:00.000Z"),
    ] {
        let post = json!({"slug": slug, "title": title, "body": "متن", "published": true,
                          "published_at": at});
        t.run("post.create", json!({"data": post})).await;
    }
    let mut posts = leaf("p1", "posts", json!({"title": "نوشته‌ها"}));
    posts["bind"] = json!({"from": "site.posts", "limit": 1});
    let boxed = holder("x1", "box", json!({"surface": "muted"}), vec![posts]);
    t.page("b", section(vec![boxed])).await;
    let body = t.html("/b").await;
    let shown = ["نوشتهٔ یک", "نوشتهٔ دو"]
        .iter()
        .filter(|p| main_of(&body).contains(*p))
        .count();
    assert_eq!(shown, 1, "{body}");
    in_order(
        main_of(&body),
        &[
            r#"<div id="x1" class="block l l-box" data-band="muted">"#,
            r#"id="p1""#,
        ],
    );
}

/// 400 nodes, depth 8: a chain of five stacks whose last holds 40 texts,
/// beside eight grids of 43 or 44 texts.
fn deep_page() -> (Value, Vec<String>) {
    let mut ids = vec![];
    let inner: Vec<Value> = (0..40)
        .map(|i| {
            ids.push(format!("c{i}"));
            text(&format!("c{i}"))
        })
        .collect();
    let mut chain = holder("s5", "stack", Value::Null, inner);
    for k in (1..5).rev() {
        chain = holder(&format!("s{k}"), "stack", Value::Null, vec![chain]);
    }
    let mut blocks = vec![chain];
    for g in 0..8 {
        let n = if g == 0 { 44 } else { 43 };
        let kids = (0..n)
            .map(|i| {
                ids.push(format!("t{g}-{i}"));
                text(&format!("t{g}-{i}"))
            })
            .collect();
        blocks.push(holder(&format!("g{g}"), "grid", Value::Null, kids));
    }
    (section(blocks), ids)
}

#[tokio::test]
async fn deep_pages_stay_under_fuel() {
    let (doc, ids) = deep_page();
    let page = karb_core::site::PageDoc::to_node(&serde_json::from_value(doc.clone()).unwrap());
    assert_eq!(page.walk().count(), 400);
    assert_eq!(page.walk().map(|(p, _)| p.len() + 1).max(), Some(8));
    let t = setup(doc).await;
    let body = t.html("/a").await;
    for id in ids {
        assert!(body.contains(&format!("id=\"{id}\"")), "{id}");
    }
}

#[test]
fn no_layout_template_has_a_script() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../themes/default/blocks");
    for t in ["stack", "grid", "box", "heading", "button", "divider"] {
        let src = std::fs::read_to_string(root.join(format!("{t}.html"))).unwrap();
        assert!(!src.contains("<script"), "{t}");
        let lower = src.to_ascii_lowercase();
        let on = lower.match_indices(" on").any(|(i, _)| {
            let rest = &lower[i + 3..];
            let name: String = rest
                .chars()
                .take_while(|c| c.is_ascii_lowercase())
                .collect();
            !name.is_empty() && rest[name.len()..].starts_with('=')
        });
        assert!(!on, "{t} has an event handler");
        let styles = src.matches("style=").count();
        let allowed = if t == "box" {
            src.matches("style=\"background-image:url('").count()
        } else {
            0
        };
        assert_eq!(styles, allowed, "{t}: style= only for the box's backdrop");
    }
}
