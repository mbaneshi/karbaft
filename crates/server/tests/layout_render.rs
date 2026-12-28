//! Layout on the public page (UI primitives stage 5b, #670): one recursive
//! renderer draws containers around their children; a form, a booking and a
//! bound block keep working inside them; layout CSS is written only for
//! what a page uses, from the site's scales.
#![cfg(all(feature = "leads", feature = "appointments"))]

mod booking_common;
#[path = "common/content.rs"]
mod content;
#[path = "common/motion.rs"]
mod motion_check;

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
    for t in [
        "stack", "grid", "box", "rail", "heading", "button", "divider",
    ] {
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

// ---- Task 6: layout CSS from the site's scales ----

fn page_style(html: &str) -> Option<&str> {
    let start = html.find("<style data-page-style>")? + "<style data-page-style>".len();
    Some(&html[start..start + html[start..].find("</style>")?])
}

#[tokio::test]
async fn a_page_without_layout_has_no_layout_rule() {
    let mut t1 = text("t1");
    t1["style"] = json!({"hide_below": "tablet"});
    let doc = json!({"sections": [{"gap": "m", "blocks": [t1, text("t2")]}]});
    let t = setup(doc).await;
    let body = t.html("/a").await;
    let css = page_style(&body).expect("the section's and the block's rules");
    for no in [".l>", ".l-", ".l[", "data-columns"] {
        assert!(!css.contains(no), "{no} in {css}");
    }
    assert!(!body.contains(" l-"), "{body}");
    assert!(!body.contains("class=\"block l "), "{body}");
}

#[tokio::test]
async fn layout_css_is_shared_not_per_node() {
    let grids = (0..5)
        .map(|i| {
            let style = json!({"columns": "3"});
            holder(
                &format!("g{i}"),
                "grid",
                style,
                vec![text(&format!("t{i}"))],
            )
        })
        .collect();
    let t = setup(section(grids)).await;
    let body = t.html("/a").await;
    let css = page_style(&body).unwrap();
    for once in [
        r#".l-grid[data-columns="3"]{grid-template-columns:repeat(3,minmax(0,1fr))}"#,
        ".l-grid{",
        ".l>.block{margin-block:0}",
    ] {
        assert_eq!(css.matches(once).count(), 1, "{once} in {css}");
    }
    assert_eq!(
        body.matches(r#"class="block l l-grid" data-columns="3""#)
            .count(),
        5
    );
}

#[test]
fn layout_css_uses_logical_properties_only() {
    use karb_core::site::theme::ThemeSettings;
    use karb_server::style::{StyleUse, node_css};
    let scales = ThemeSettings::default().scales();
    let mut uses = vec![];
    let space = karb_core::theme::scale::SPACE_STEPS;
    let keys: [(&str, &str, &[&str]); 11] = [
        ("stack", "direction", &["column", "row"]),
        ("grid", "columns", &["1", "2", "3", "4", "5", "6"]),
        ("grid", "tracks", &["equal", "start_wide", "end_wide"]),
        ("box", "align", &["start", "center", "end", "stretch"]),
        ("stack", "justify", &["start", "center", "end", "between"]),
        ("box", "pad", &space),
        ("box", "radius", &["none", "control", "card", "pill"]),
        ("box", "height", &["auto", "half", "tall", "screen"]),
        ("box", "scrim", &["soft", "strong"]),
        ("stack", "gap", &space),
        ("box", "surface", &["light", "muted", "brand", "inverse"]),
    ];
    for (type_, key, steps) in keys {
        for step in steps {
            for screen in ["", "tablet", "desktop"] {
                uses.push(StyleUse::Layout {
                    type_,
                    key,
                    screen,
                    step,
                });
            }
        }
    }
    for type_ in ["stack", "grid", "box", "heading", "button", "divider"] {
        uses.push(StyleUse::Primitive { type_ });
    }
    for step in space {
        uses.push(StyleUse::Nested {
            id: "t1",
            key: "space_after",
            step,
        });
    }
    for step in ["small", "tablet", "desktop"] {
        for key in ["hide_below", "hide_from"] {
            uses.push(StyleUse::Nested {
                id: "t1",
                key,
                step,
            });
        }
    }
    let css = node_css(&scales, &uses);
    assert!(
        css.contains(".l-grid{") && css.contains(".l-box[data-scrim"),
        "{css}"
    );
    // Physical sides and sizes, as node_style.rs refuses them, except that
    // `height` is refused as a property (`height:`): `data-height` is the
    // name of a box's key. `inset:0` (all four sides alike) is allowed.
    for bad in [
        "left", "right", "-top", "top:", "bottom", "margin:", "{width:", ";width:", "height:",
    ] {
        assert!(!css.contains(bad), "{bad} in {css}");
    }
    assert!(!css.contains('<'), "{css}");
}

#[tokio::test]
async fn responsive_rules_use_the_sites_screens() {
    let grid = holder(
        "g1",
        "grid",
        json!({"columns": {"base": "1", "tablet": "2", "desktop": "4"}}),
        vec![text("t1"), text("t2")],
    );
    let t = setup(section(vec![grid])).await;
    t.set_theme(json!({"scales": {"screen": {"tablet": 44}}}))
        .await;
    let body = t.html("/a").await;
    assert!(body.contains(
        r#"<div id="g1" class="block l l-grid" data-columns="1" data-columns-tablet="2" data-columns-desktop="4">"#
    ), "{body}");
    let css = page_style(&body).unwrap();
    in_order(
        css,
        &[
            r#".l-grid[data-columns="1"]{grid-template-columns:repeat(1,minmax(0,1fr))}"#,
            r#"@media (min-width:44rem){.l-grid[data-columns-tablet="2"]{grid-template-columns:repeat(2,minmax(0,1fr))}}"#,
            r#"@media (min-width:48rem){.l-grid[data-columns-desktop="4"]{grid-template-columns:repeat(4,minmax(0,1fr))}}"#,
        ],
    );
}

#[tokio::test]
async fn nested_block_style_reaches_the_nested_block() {
    let mut t1 = text("t1");
    t1["style"] = json!({"space_after": "l", "hide_below": "tablet"});
    let t = setup(section(vec![holder(
        "s1",
        "stack",
        Value::Null,
        vec![t1, text("t2")],
    )]))
    .await;
    let css = page_style(&t.html("/a").await).unwrap().to_owned();
    assert!(
        css.contains(r#".l>.block[id="t1"]{margin-block-end:1.25rem}"#),
        "{css}"
    );
    assert!(
        css.contains(r#"@media not all and (min-width:40rem){.l>.block[id="t1"]{display:none}}"#),
        "{css}"
    );
    // The nested rule comes after the shared `.l>.block` reset, so it wins.
    in_order(
        &css,
        &[".l>.block{margin-block:0}", r#".l>.block[id="t1"]"#],
    );
    assert!(!css.contains(r#"section>.block[id="t1"]"#), "{css}");
}

/// The words of a page's `<main>`, tags left out.
fn words(html: &str) -> Vec<String> {
    let main = main_of(html);
    let mut out = String::new();
    let mut tag = false;
    for c in main.chars() {
        match c {
            '<' => tag = true,
            '>' => {
                tag = false;
                out.push(' ');
            }
            c if !tag => out.push(c),
            _ => {}
        }
    }
    out.split_whitespace().map(str::to_owned).collect()
}

#[tokio::test]
async fn two_sites_with_the_same_content_and_different_layouts_differ() {
    use karb_server::pack::{self, PackVars};
    // Today's pack files, frozen before the packs moved to version 2 (stage
    // 5d-2): the stored pages this test means.
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/packs-before-stage5/professional");
    let p = pack::from_path(&dir).unwrap();
    let vars = PackVars {
        business_name: Some("نمونهٔ کاربافت".into()),
        city: Some("شیراز".into()),
        ..Default::default()
    };
    let (a, b) = (setup(section(vec![])).await, setup(section(vec![])).await);
    for s in [&a, &b] {
        pack::apply(&s.state, &p, &vars, false).await.unwrap();
    }
    let (id, version): (String, i64) = sqlx::query_as(
        "SELECT id, version FROM site_page WHERE json_extract(data, '$.slug') = 'home'",
    )
    .fetch_one(&b.state.pool)
    .await
    .unwrap();
    // The page builder's switch (5b-2): containers are offered only when it is on.
    b.run(
        "settings.update",
        json!({"group": "layout", "value": {"enabled": true}, "version": 0}),
    )
    .await;
    let ops = json!([
        {"op": "add", "parent": "section-1", "after": "hero", "node": {"id": "x1", "type": "box",
            "props": {"backdrop": "/static/samples/room.svg"},
            "style": {"surface": "inverse", "scrim": "strong", "height": "screen"}}},
        {"op": "move", "id": "hero", "parent": "x1"},
        {"op": "add", "parent": "section-2", "after": "services", "node": {"id": "g1", "type": "grid",
            "props": {}, "style": {"columns": {"base": "1", "tablet": "3"}}}},
        {"op": "move", "id": "services", "parent": "g1"},
    ]);
    b.run(
        "page.change",
        json!({"page_id": id, "version": version, "ops": ops}),
    )
    .await;
    let (ha, hb) = (a.html("/").await, b.html("/").await);
    assert_ne!(main_of(&ha), main_of(&hb));
    assert!(
        hb.contains(r#"<div id="x1" class="block l l-box" data-band="inverse""#),
        "{hb}"
    );
    // HTML-escaped inside the attribute; the browser reads the site path.
    assert!(hb.contains(
        "data-backdrop style=\"background-image:url('&#x2f;static&#x2f;samples&#x2f;room.svg')\""
    ));
    assert!(hb.contains(
        r#"<div id="g1" class="block l l-grid" data-columns="1" data-columns-tablet="3">"#
    ));
    let wb = words(&hb);
    for w in words(&ha) {
        assert!(wb.contains(&w), "{w} is on the first site's home only");
    }
    for s in [&a, &b] {
        let theme: Option<String> =
            sqlx::query_scalar(r#"SELECT value FROM settings WHERE "group" = 'theme'"#)
                .fetch_optional(&s.state.pool)
                .await
                .unwrap();
        let theme: karb_core::site::theme::ThemeSettings = theme
            .map(|v| serde_json::from_str(&v).unwrap())
            .unwrap_or_default();
        assert!(theme.derive().unwrap().all_pass());
    }
}

// ---- UI primitives stage 5d, Task 1: the leaf and the variants twins need ----

#[tokio::test]
async fn a_paragraph_renders_plain_text_never_markdown() {
    let p = |id: &str, variant: Option<&str>, props: Value| {
        let mut n = leaf(id, "paragraph", props);
        if let Some(v) = variant {
            n["variant"] = json!(v);
        }
        n
    };
    let raw = "1. نوبت *فوری* <b>x</b>";
    let blocks = vec![
        p("p0", None, json!({"text": raw})),
        p("p1", Some("muted"), json!({"text": "کم"})),
        p("p2", Some("lead"), json!({"text": "درشت"})),
        p("p3", Some("strong"), json!({"text": "پررنگ"})),
        p("p4", Some("price"), json!({"text": "۲ میلیون"})),
        p("p5", Some("marker"), json!({"text": "۰۱"})),
        p("p6", None, json!({"text": "برو", "href": "/work"})),
    ];
    let t = setup(section(blocks)).await;
    let body = t.html("/a").await;
    let main = main_of(&body);
    assert!(
        main.contains(
            r#"<p id="p0" class="block l-paragraph">1. نوبت *فوری* &lt;b&gt;x&lt;&#x2f;b&gt;</p>"#
        ),
        "{main}"
    );
    for no in ["<ol", "<em>", "<b>"] {
        assert!(!main.contains(no), "{no} in {main}");
    }
    for want in [
        r#"<p id="p1" class="block l-paragraph muted">کم</p>"#,
        r#"<p id="p2" class="block l-paragraph tagline">درشت</p>"#,
        r#"<p id="p3" class="block l-paragraph"><strong>پررنگ</strong></p>"#,
        r#"<p id="p4" class="block l-paragraph price">۲ میلیون</p>"#,
        r#"<p id="p5" class="block l-paragraph card-marker">۰۱</p>"#,
        r#"<p id="p6" class="block l-paragraph"><a href="/work">برو</a></p>"#,
    ] {
        assert!(main.contains(want), "{want} in {main}");
    }
    assert_eq!(main.matches("<a ").count(), 1, "{main}");
    let css = page_style(&body).unwrap();
    assert_eq!(css.matches(".l-paragraph{margin:0}").count(), 1, "{css}");
}

#[tokio::test]
async fn box_variants_carry_the_looks_classes() {
    let boxed = |id: &str, variant: Option<&str>| {
        let mut n = holder(id, "box", Value::Null, vec![text(&format!("t-{id}"))]);
        if let Some(v) = variant {
            n["variant"] = json!(v);
        }
        n
    };
    let t = setup(section(vec![
        boxed("x0", None),
        boxed("x1", Some("card")),
        boxed("x2", Some("banner")),
        boxed("x3", Some("default")),
    ]))
    .await;
    t.set_theme(json!({"look": "soft"})).await;
    let body = t.html("/a").await;
    let main = main_of(&body);
    for want in [
        r#"<div id="x0" class="block l l-box">"#,
        r#"<div id="x1" class="block l l-box card">"#,
        r#"<div id="x2" class="block l l-box hero">"#,
        r#"<div id="x3" class="block l l-box">"#,
    ] {
        assert!(main.contains(want), "{want} in {main}");
    }
    assert!(
        body.contains(".card,form.lead,.notice,.thanks{border-color:transparent"),
        "the soft look's card rule is on the page"
    );
}

#[tokio::test]
async fn a_heading_with_href_links_its_text() {
    let t = setup(section(vec![
        leaf("h0", "heading", json!({"text": "تیتر"})),
        leaf(
            "h1",
            "heading",
            json!({"text": "پیوند", "level": 3, "href": "/work"}),
        ),
    ]))
    .await;
    let main = t.html("/a").await;
    let main = main_of(&main);
    // Without href: exactly the 5b output (as in containers_render_their_children_in_order).
    assert!(
        main.contains(r#"<h2 id="h0" class="block l-heading">تیتر</h2>"#),
        "{main}"
    );
    assert!(
        main.contains(r#"<h3 id="h1" class="block l-heading"><a href="/work">پیوند</a></h3>"#),
        "{main}"
    );
}

// ---- UI primitives stage 5e: a box places its content on the block axis ----

#[tokio::test]
async fn a_box_justifies_its_content() {
    let plain = holder("b1", "box", json!({"height": "tall"}), vec![text("t1")]);
    let placed = holder(
        "b2",
        "box",
        json!({"height": "tall", "justify": "end"}),
        vec![text("t2")],
    );
    let t = setup(section(vec![plain.clone()])).await;
    let before = t.html("/a").await;
    t.page("b", section(vec![plain, placed])).await;
    let body = t.html("/b").await;
    let main = main_of(&body);
    assert!(
        main.contains(r#"id="b2" class="block l l-box" data-height="tall" data-justify="end""#)
            || main
                .contains(r#"id="b2" class="block l l-box" data-justify="end" data-height="tall""#),
        "{main}"
    );
    let css = page_style(&body).unwrap();
    assert_eq!(
        css.matches(r#".l[data-justify="end"]{justify-content:end}"#)
            .count(),
        1,
        "{css}"
    );
    // A box without justify renders exactly as before.
    let b1 = |html: &str| content::fragment(html, "b1").to_owned();
    assert_eq!(b1(&body), b1(&before));
    assert!(!b1(&body).contains("data-justify"));
}

// ---- The brand button and the facts block ----

#[tokio::test]
async fn a_brand_button_takes_the_brand_pair_and_swaps_it_on_a_brand_band() {
    let button = |id: &str| {
        leaf(
            id,
            "button",
            json!({"label": "دیدن", "href": "/work", "kind": "brand"}),
        )
    };
    let doc = json!({"sections": [
        {"blocks": [button("plain")]},
        {"band": "brand", "blocks": [button("on-brand")]}
    ]});
    let t = setup(doc).await;
    let body = t.html("/a").await;
    assert_eq!(
        body.matches(r#"<span class="btn-brand-face" data-band="brand">"#)
            .count(),
        2,
        "{body}"
    );
    let css = page_style(&body).unwrap();
    for rule in [
        // Elsewhere: the brand band's own page and text colours.
        "background:var(--brand-button-fill,var(--color-surface-page));color:var(--brand-button-text,var(--color-text-default))",
        // On a brand band: the same pair, swapped.
        "[data-band='brand']:not(.btn-brand-face){--brand-button-fill:var(--color-text-default);--brand-button-text:var(--color-surface-page)}",
        "[data-band]:not([data-band='brand']){--brand-button-fill:initial;--brand-button-text:initial}",
    ] {
        assert_eq!(css.matches(rule).count(), 1, "{rule} in {css}");
    }
    // A swap keeps the ratio, so one check holds both ways.
    for p in karb_core::theme::PRESETS {
        let i = karb_core::theme::Input::with_colors(p.primary, p.accent);
        let d = karb_core::theme::derive(&i).unwrap();
        for mode in karb_core::theme::Mode::ALL {
            let band = &d.bands[&(karb_core::site::Band::Brand, mode)].colors;
            assert_eq!(band["color.surface.page"], p.primary);
            let ratio =
                karb_core::theme::contrast(band["color.surface.page"], band["color.text.default"]);
            assert!(ratio >= 4.5, "{mode:?}: {ratio}");
        }
    }
    // A page without a brand button gets none of these rules.
    t.page(
        "b",
        section(vec![leaf(
            "q",
            "button",
            json!({"label": "x", "href": "/x"}),
        )]),
    )
    .await;
    assert!(!t.html("/b").await.contains("btn-brand"));
}

#[tokio::test]
async fn facts_are_a_definition_list_with_checked_links() {
    let facts = |id: &str| {
        leaf(
            id,
            "facts",
            json!({"items": [
                {"term": "تلفن", "value": "<b>۰۲۱</b>", "href": "tel:02100000000"},
                {"term": "نشانی", "value": "تهران"}
            ]}),
        )
    };
    let t = setup(section(vec![facts("f1"), facts("f2")])).await;
    let body = t.html("/a").await;
    assert!(
        body.contains(r#"<dl class="facts-list facts-rows"><div><dt>تلفن</dt><dd><a href="tel:02100000000"><bdi>&lt;b&gt;"#),
        "{body}"
    );
    assert!(body.contains("<dd><bdi>تهران</bdi></dd>"), "{body}");
    let css = page_style(&body).unwrap();
    assert_eq!(css.matches(".facts-list{").count(), 1, "once a page: {css}");
    let rules: usize = css
        .split('}')
        .filter(|r| r.contains(".facts-"))
        .map(|r| r.len() + 1)
        .sum();
    assert!(rules < 600, "{rules} bytes");

    let errors = |v: Value| karb_core::site::block_errors("facts", &v).unwrap();
    let one = |item: Value| errors(json!({"items": [item]}));
    let ok = json!({"term": "a", "value": "b"});
    assert!(one(ok.clone()).is_empty());
    assert!(!errors(json!({"items": []})).is_empty());
    assert!(!errors(json!({"items": vec![ok; 25]})).is_empty());
    for bad in [
        json!({"term": "", "value": "b"}),
        json!({"term": "a", "value": ""}),
        json!({"term": "a".repeat(61), "value": "b"}),
        json!({"term": "a", "value": "b".repeat(301)}),
        json!({"term": "a", "value": "b", "href": "javascript:alert(1)"}),
    ] {
        assert!(!one(bad.clone()).is_empty(), "{bad}");
    }
}

#[tokio::test]
async fn a_compact_form_in_a_column_keeps_its_inputs_inside() {
    let form = |variant: &str| {
        let mut f = leaf(
            "contact",
            "form",
            json!({"title": "درخواست مشاوره", "target": "lead"}),
        );
        f["variant"] = json!(variant);
        f
    };
    let rule = ".l .lead-compact{grid-template-columns:repeat(2,minmax(0,1fr))}";
    let in_grid = |f: Value| {
        section(vec![holder(
            "g1",
            "grid",
            json!({"columns": "3"}),
            vec![f, text("t1")],
        )])
    };
    let body = setup(in_grid(form("compact"))).await.html("/a").await;
    let css = page_style(&body).expect("the page's own style");
    in_order(css, &["@media (min-width:", rule]);
    assert_eq!(css.matches(rule).count(), 1, "{css}");
    // Not for the full form in a column, nor for a compact form that stands alone.
    for doc in [in_grid(form("default")), section(vec![form("compact")])] {
        let body = setup(doc).await.html("/a").await;
        assert!(!body.contains(rule), "{body}");
    }
}

// ---- The drawing leaf: a picture that draws itself once ----

#[tokio::test]
async fn a_drawing_is_written_into_the_page_in_the_sites_colours() {
    let blocks = vec![
        leaf(
            "d0",
            "drawing",
            json!({"name": "tooth", "start": "load", "pace": "brisk"}),
        ),
        leaf(
            "d1",
            "drawing",
            json!({"name": "route", "label": "راه <ما>"}),
        ),
        leaf("d2", "drawing", json!({"name": "thread"})),
    ];
    let t = setup(section(blocks)).await;
    let body = t.html("/a").await;
    let main = main_of(&body);
    for want in [
        r#"data-start="load" data-pace="brisk" aria-hidden="true""#,
        r#"data-start="auto" data-pace="calm" role="img" aria-label="راه &lt;ما&gt;""#,
        r#"class="dr-accent dr-soft""#,
    ] {
        assert!(main.contains(want), "{want} in {main}");
    }
    assert!(body.contains(".drawing .dr-line{stroke:var(--color-border-strong)}"));
    assert_eq!(body.matches("@keyframes karb-do-draw{").count(), 1);
    // An unfilled line stays unfilled: the rule comes after the colour roles.
    let none = body.find(r#".drawing [fill="none"]{fill:none}"#).unwrap();
    assert!(none > body.find(".drawing .dr-accent{").unwrap());
    assert_eq!(
        motion_check::motion_breaches(&motion_check::all_styles(&body)),
        Vec::<String>::new()
    );
    for bad in [
        json!({"name": "no-such-drawing"}),
        json!({"name": "tooth", "start": "always"}),
        json!({}),
    ] {
        let page = json!({
            "slug": "b", "title": "ب", "published": true,
            "doc": {"sections": [{"blocks": [leaf("x", "drawing", bad.clone())]}]}
        });
        let errors = <karb_core::site::Page as karb_core::entity::Entity>::check(&page);
        assert!(!errors.is_empty(), "{bad} was accepted");
    }
}

/// The drawing's movement is inside the motion gate: a site with motion off
/// draws the whole picture still, and a visitor who asks for less motion too
/// (no drawing animation outside that query).
#[tokio::test]
async fn a_drawing_stands_still_with_motion_off_or_reduced() {
    let blocks = vec![leaf("d0", "drawing", json!({"name": "tooth"}))];
    let t = setup(section(blocks)).await;
    let moving = t.html("/a").await;
    let css = motion_check::all_styles(&moving);
    assert!(css.contains(".drawing{--beat:400ms}.drawing[data-pace=\"brisk\"]{--beat:200ms}"));
    let gate = css
        .find(".drawing [data-do]{")
        .expect("the drawing's animation");
    let media = css[..gate].rfind("@media").unwrap();
    assert!(css[media..gate].starts_with("@media (prefers-reduced-motion:no-preference){"));
    t.set_theme(json!({"motion": "none"})).await;
    let still = t.html("/a").await;
    let css = motion_check::all_styles(&still);
    assert!(css.contains(".drawing .dr-line{"), "still drawn");
    assert!(
        !css.contains("karb-do-") && !css.contains("--beat:"),
        "{css}"
    );
    assert!(still.contains("class=\"drawing\""));
}

/// Below the first screen a drawing that waits for view stands whole where
/// the browser has no view timeline, and one with no `start` behaves as
/// `load` in the first section and as `view` in the others.
#[tokio::test]
async fn a_drawing_waits_for_view_only_where_the_browser_can() {
    let blocks = vec![leaf("d0", "drawing", json!({"name": "tooth"}))];
    let t = setup(section(blocks)).await;
    let html = t.html("/a").await;
    assert!(html.contains("data-start=\"auto\""), "{html}");
    let css = motion_check::all_styles(&html);
    let waits = ".drawing[data-start=\"view\"] [data-do],main>section~section .drawing[data-start=\"auto\"] [data-do]";
    for want in [
        format!("@supports (animation-timeline:view()){{{waits}{{animation-timeline:view()"),
        format!("@supports not (animation-timeline:view()){{{waits}{{animation:none}}}}"),
    ] {
        assert!(css.contains(&want), "{want} in {css}");
    }
    // `load` is in neither rule: it plays once, in every browser.
    assert!(!css.contains(".drawing[data-start=\"load\"]"), "{css}");
}

// ---- Package 4-4: the rail ----

fn rail(id: &str, edge: Option<&str>, style: Value) -> Value {
    let mut n = holder(id, "rail", style, vec![text("t1"), text("t2")]);
    n["props"] = json!({"label": "نمونه‌کارها"});
    if let Some(e) = edge {
        n["props"]["edge"] = e.into();
    }
    n
}

#[tokio::test]
async fn a_rail_is_one_named_region_that_scrolls_inside_itself() {
    let t = setup(section(vec![rail(
        "r1",
        None,
        json!({"columns": {"base": "1", "tablet": "3"}}),
    )]))
    .await;
    let body = t.html("/a").await;
    in_order(
        main_of(&body),
        &[
            r#"<div id="r1" class="block l l-rail" role="region" tabindex="0" aria-label="نمونه‌کارها" data-columns="1" data-columns-tablet="3">"#,
            r#"<div id="t1""#,
            r#"<div id="t2""#,
        ],
    );
    assert!(body.contains("overflow-x:auto") && body.contains("::scroll-button(inline-end)"));
    assert!(body.contains(
        ".l-rail[data-columns=\"1\"]{grid-auto-columns:calc((100% + var(--peek,0px) - 1 * var(--space-gap-stack)) / 1.2)}"
    ));
    // Tiles that all fit have no arrows: one, or no more than the columns.
    assert!(body.contains(".l-rail:not(:has(>:nth-child(2)))::scroll-button(*){content:none}"));
    assert!(body.contains(
        ".l-rail[data-columns-tablet=\"3\"]:not([data-bleed]):not(:has(>:nth-child(4)))::scroll-button(*){content:none}"
    ));
    // Contained: the page's measure stays on `main`.
    assert!(!body.contains(" data-bleed>") && !body.contains("container-type:inline-size"));
}

#[tokio::test]
async fn a_bleeding_rail_reaches_the_screen_edge_without_a_full_section() {
    let t = setup(section(vec![rail("r1", Some("bleed"), Value::Null)])).await;
    let body = t.html("/a").await;
    assert!(body.contains(" data-bleed>"), "{body}");
    assert!(body.contains("--page-gutter:"), "{body}");
    assert!(body.contains("main{container-type:inline-size}"), "{body}");
    assert!(
        body.contains("main>section>.l-rail[data-bleed]{--bleed:max("),
        "{body}"
    );
    assert!(
        body.contains("scroll-padding-inline:var(--bleed)"),
        "{body}"
    );
    // Logical properties only.
    for physical in [
        "margin-left",
        "margin-right",
        "padding-left",
        "padding-right",
    ] {
        assert!(!body.contains(physical), "{physical}");
    }
}

#[tokio::test]
async fn a_rail_inside_another_container_has_no_arrows() {
    let grid = holder(
        "g1",
        "grid",
        json!({"columns": "2"}),
        vec![rail("r1", None, Value::Null), text("t9")],
    );
    let t = setup(section(vec![grid])).await;
    let body = t.html("/a").await;
    assert!(
        body.contains(".l>.block.l-rail::scroll-button(*){content:none}"),
        "{body}"
    );
    // The arrows carry a name for a screen reader.
    assert!(body.contains("content:\"‹\" / \"بعدی\""), "{body}");
}

// ---- The icon leaf: one drawing of the shared set, by name ----

#[tokio::test]
async fn an_icon_draws_one_of_the_shared_set_and_nothing_else() {
    let blocks = vec![
        leaf("i0", "icon", json!({"name": "check"})),
        leaf("i1", "icon", json!({"name": "phone", "label": "تلفن <ما>"})),
    ];
    let t = setup(section(blocks)).await;
    let body = t.html("/a").await;
    let main = main_of(&body);
    for want in [
        r##"<span id="i0" class="block l-icon"><svg class="icon" width="1.25em" height="1.25em" aria-hidden="true" focusable="false"><use href="/static/icons.svg#check"></use></svg></span>"##,
        r##"role="img" aria-label="تلفن &lt;ما&gt;" focusable="false"><use href="/static/icons.svg#phone">"##,
    ] {
        assert!(main.contains(want), "{want} in {main}");
    }
    assert!(body.contains(".l-icon{display:inline-flex;line-height:1}"));

    // A name outside the set, a path or markup is refused when the page is saved.
    for bad in [
        json!({"name": "no-such-icon"}),
        json!({"name": "/media/abc"}),
        json!({"name": "<svg onload=x>"}),
        json!({"name": "check", "src": "/media/abc"}),
        json!({}),
        json!({"name": "check", "label": ""}),
    ] {
        let page = json!({
            "slug": "b", "title": "ب", "published": true,
            "doc": {"sections": [{"blocks": [leaf("x", "icon", bad.clone())]}]}
        });
        let errors = <karb_core::site::Page as karb_core::entity::Entity>::check(&page);
        assert!(!errors.is_empty(), "{bad} was accepted");
    }
}

// ---- The frame container: a device drawn around a picture of a site ----

fn frame(id: &str, variant: &str, props: Value, children: Vec<Value>) -> Value {
    json!({"id": id, "type": "frame", "variant": variant, "props": props, "children": children})
}

#[tokio::test]
async fn a_frame_is_one_named_picture_and_its_content_is_inert() {
    let shot = leaf(
        "shot",
        "image",
        json!({"image_src": "/static/samples/room.svg", "image_alt": "نمای سایت"}),
    );
    let tree = json!({"id": "inner", "type": "box", "props": {}, "children": [
        leaf("in-h", "heading", json!({"text": "مطب دکتر نمونه", "level": 3})),
        leaf("in-b", "button", json!({"label": "نوبت بگیرید", "href": "/contact"})),
    ]});
    let blocks = vec![
        frame(
            "f1",
            "browser",
            json!({"label": "نمونهٔ سایت <مطب>", "address": "shoma.karbaft.ir/<x>"}),
            vec![shot],
        ),
        frame(
            "f2",
            "phone",
            json!({"label": "همان سایت روی گوشی", "address": "x.ir"}),
            vec![tree],
        ),
    ];
    let t = setup(section(blocks)).await;
    let body = t.html("/a").await;
    let main = main_of(&body);

    // One image, named by its label; the device and all it holds are hidden
    // from a screen reader, so nothing is read twice.
    for want in [
        r#"<div id="f1" class="block l l-frame" data-variant="browser" role="img" aria-label="نمونهٔ سایت &lt;مطب&gt;"><div class="frame-device" aria-hidden="true">"#,
        r#"<div id="f2" class="block l l-frame" data-variant="phone" role="img" aria-label="همان سایت روی گوشی"><div class="frame-device" aria-hidden="true"><span class="frame-notch"></span><div class="frame-screen" inert>"#,
        // The address is escaped and stays left to right on a right-to-left page.
        r#"<bdi class="frame-address" dir="ltr">shoma.karbaft.ir&#x2f;&lt;x&gt;</bdi></div><div class="frame-screen" inert>"#,
    ] {
        assert!(main.contains(want), "{want} in {main}");
    }
    // Every child sits inside an inert screen: not focusable, not clickable.
    for (i, child) in ["id=\"shot\"", "id=\"in-b\""].iter().enumerate() {
        let at = main
            .find(child)
            .unwrap_or_else(|| panic!("child {i} is missing"));
        let open = main[..at].rfind(r#"<div class="frame-screen" inert>"#);
        assert!(open.is_some(), "child {i} is outside the screen");
    }
    // A phone has no address line; the chrome is markup and CSS only.
    let phone = &main[main.find(r#"id="f2""#).unwrap()..];
    assert!(!phone.contains("frame-address"), "{phone}");
    for no in [
        "<iframe", "<script", "<object", "<embed", "http://", "https://",
    ] {
        assert!(!main.contains(no), "{no} in {main}");
    }
}

#[tokio::test]
async fn a_frame_takes_only_its_two_props_and_align() {
    let child = || vec![leaf("c", "heading", json!({"text": "الف", "level": 3}))];
    // Booting a site installs the block catalogue the check reads.
    let _site = setup(section(child())).await;
    let check = |node: Value| {
        let page = json!({
            "slug": "b", "title": "ب", "published": true,
            "doc": {"sections": [{"blocks": [node]}]}
        });
        <karb_core::site::Page as karb_core::entity::Entity>::check(&page)
    };
    let ok = frame("f", "phone", json!({"label": "یک سایت"}), child());
    assert!(check(ok.clone()).is_empty(), "{:?}", check(ok));
    let mut aligned = frame("f", "browser", json!({"label": "یک سایت"}), child());
    aligned["style"] = json!({"align": "center"});
    assert!(check(aligned.clone()).is_empty(), "{:?}", check(aligned));

    let long = "ا".repeat(161);
    let bad_props = [
        json!({}),
        json!({"label": ""}),
        json!({"label": long}),
        json!({"label": "x", "address": "a".repeat(61)}),
        json!({"label": "x", "src": "https://example.com"}),
        json!({"label": "x", "width": "400px"}),
    ];
    for (i, props) in bad_props.into_iter().enumerate() {
        let node = frame("f", "browser", props, child());
        assert!(!check(node).is_empty(), "props case {i} was accepted");
    }
    for (i, style) in [
        json!({"pad": "l"}),
        json!({"surface": "inverse"}),
        json!({"columns": "2"}),
    ]
    .into_iter()
    .enumerate()
    {
        let mut node = frame("f", "browser", json!({"label": "x"}), child());
        node["style"] = style;
        assert!(!check(node).is_empty(), "style case {i} was accepted");
    }
    let mut tablet = frame("f", "browser", json!({"label": "x"}), child());
    tablet["variant"] = json!("tablet");
    assert!(!check(tablet).is_empty(), "an unknown device was accepted");
}

/// An icon that points a way is turned over only in a right-to-left page: the
/// mark is on the drawing in both, and the one rule that mirrors it asks for
/// `dir="rtl"`. A drawing that points nowhere carries no mark.
#[tokio::test]
async fn a_mirrored_icon_turns_in_right_to_left_pages_only() {
    let blocks = vec![
        leaf("i0", "icon", json!({"name": "arrow-forward"})),
        leaf("i1", "icon", json!({"name": "chevron-end"})),
        leaf("i2", "icon", json!({"name": "check"})),
    ];
    let t = setup(section(blocks)).await;
    let languages = json!({"base": "fa", "enabled": ["en"]});
    t.run(
        "settings.update",
        json!({"group": "languages", "version": 0, "value": languages}),
    )
    .await;
    let site = json!({"name": "کلینیک", "tagline": "", "primary_color": "#16235A",
                      "show_tagline": true});
    t.run(
        "settings.update",
        json!({"group": "site", "version": 0, "value": site}),
    )
    .await;
    for (target, fields) in [
        ("site", json!({"name": "The Clinic"})),
        ("chrome", json!({})),
    ] {
        t.run(
            "translation.set",
            json!({"target_type": "settings", "target_id": target, "lang": "en",
                   "fields": fields, "published": true}),
        )
        .await;
    }
    // A second language goes live once the home page is translated too.
    let words = json!([{"id": "t1", "type": "text", "props": {"markdown": "سلام"}}]);
    let home = t
        .page("home", json!({"sections": [{"blocks": words}]}))
        .await;
    t.run(
        "translation.set",
        json!({"target_type": "page", "target_id": home, "lang": "en",
               "fields": {"title": "Home", "block:t1/markdown": "Hello"}, "published": true}),
    )
    .await;
    let id: String =
        sqlx::query_scalar("SELECT id FROM site_page WHERE json_extract(data, '$.slug') = 'a'")
            .fetch_one(&t.state.pool)
            .await
            .unwrap();
    t.run(
        "translation.set",
        json!({"target_type": "page", "target_id": id, "lang": "en",
               "fields": {"title": "Icons"}, "published": true}),
    )
    .await;
    for (uri, dir) in [("/a", "rtl"), ("/en/a", "ltr")] {
        let html = t.html(uri).await;
        assert!(html.contains(&format!("dir=\"{dir}\"")), "{uri}");
        assert!(html.contains("[dir=\"rtl\"] .icon-flip { transform: scaleX(-1); }"));
        assert!(!html.contains("[dir=\"ltr\"] .icon-flip"));
        let main = main_of(&html);
        // `chevron-end` is drawn already pointing the right-to-left way and
        // carries no mark: in a left-to-right page it points to the start.
        for (name, class) in [
            ("arrow-forward", "icon icon-flip"),
            ("chevron-end", "icon"),
            ("check", "icon"),
        ] {
            let use_ = format!("<use href=\"/static/icons.svg#{name}\">");
            let at = main
                .find(&use_)
                .unwrap_or_else(|| panic!("{uri} {name}: {main}"));
            let svg = &main[main[..at].rfind("<svg").unwrap()..at];
            assert!(
                svg.starts_with(&format!("<svg class=\"{class}\" ")),
                "{uri} {svg}"
            );
        }
    }
}

/// Every name the icon block offers must be a symbol of the sprite the site
/// serves, or a saved page would draw nothing.
#[tokio::test]
async fn every_name_the_icon_block_offers_is_in_the_sprite() {
    let t = setup(section(vec![])).await;
    let sprite = t.html("/static/icons.svg").await;
    let icon = karb_core::site::block_def("icon").expect("the icon block");
    let schema = serde_json::to_value(&icon.schema).unwrap();
    let names = schema["properties"]["name"]["enum"].as_array().unwrap();
    assert!(!names.is_empty());
    for name in names {
        let id = format!("id=\"{}\"", name.as_str().unwrap());
        assert!(sprite.contains(&id), "{id}");
    }
}

/// The address takes Persian text and markup characters as text, an image in
/// a frame stays lazy, and the phone is centred only where `align` is unset.
#[tokio::test]
async fn a_frame_writes_its_address_as_text_and_keeps_its_image_lazy() {
    let shot = || {
        vec![leaf(
            "s",
            "image",
            json!({"image_src": "/static/samples/room.svg", "image_alt": "نما"}),
        )]
    };
    let props = json!({"label": "نمونه", "address": "مطب<نمونه>.ir"});
    // A page's first picture loads at once, so another stands before the frame.
    let first = leaf(
        "top",
        "image",
        json!({"image_src": "/static/samples/room.svg", "image_alt": "بالا"}),
    );
    let framed = frame("f", "browser", props, shot());
    let t = setup(section(vec![first, framed])).await;
    let html = t.html("/a").await;
    let main = main_of(&html);
    assert!(
        main.contains("dir=\"ltr\">مطب&lt;نمونه&gt;.ir</bdi>"),
        "{main}"
    );
    assert!(!main.contains("<نمونه>"), "{main}");
    let framed = &main[main.find("frame-screen").expect("the frame")..];
    assert!(framed.contains("loading=\"lazy\""), "{main}");
    assert!(
        html.contains(
            ".l-frame[data-variant=\"phone\"]:not([data-align]) .frame-device{margin-inline:auto}"
        ),
        "{html}"
    );
}

/// An icon takes a size step: the drawing is in `em`, so the font size the
/// step sets on its block is its size.
#[tokio::test]
async fn an_icon_takes_a_size_step() {
    let mut big = leaf("i0", "icon", json!({"name": "check"}));
    big["style"] = json!({"size": "display"});
    let blocks = vec![big, leaf("i1", "icon", json!({"name": "check"}))];
    let t = setup(section(blocks)).await;
    let html = t.html("/a").await;
    let css = &html;
    let at = css.find("[id=\"i0\"]{font-size:").expect("the size rule");
    assert!(
        css[at..]
            .split('}')
            .next()
            .unwrap()
            .contains("overflow-wrap"),
        "{css}"
    );
    assert!(!css.contains("[id=\"i1\"]{font-size:"), "{css}");
    assert!(main_of(&html).contains("width=\"1.25em\""));
}

// ---- A card is one link: the address on its heading covers the box ----

#[tokio::test]
async fn a_linked_heading_covers_its_card_and_only_its_card() {
    let head = |id: &str, href: Option<&str>| {
        let mut p = json!({"text": "عنوان", "level": 3});
        if let Some(h) = href {
            p["href"] = json!(h);
        }
        leaf(id, "heading", p)
    };
    let card = |id: &str, kids: Vec<Value>| holder(id, "box", Value::Null, kids);
    let press = |id: &str| {
        leaf(
            id,
            "button",
            json!({"label": "تماس", "href": "tel:+989000000000"}),
        )
    };
    let t = setup(section(vec![
        holder(
            "g",
            "grid",
            Value::Null,
            vec![
                card(
                    "one",
                    vec![head("h1", Some("/a1")), text("p1"), press("b1")],
                ),
                card(
                    "deep",
                    vec![holder(
                        "s",
                        "stack",
                        Value::Null,
                        vec![head("h2", Some("/a2"))],
                    )],
                ),
                card("plain", vec![head("h3", None), press("b3")]),
                card(
                    "two",
                    vec![head("h4", Some("/a4")), head("h5", Some("/a5"))],
                ),
                card("outer", vec![card("inner", vec![head("h6", Some("/a6"))])]),
                card(
                    "asks",
                    vec![
                        head("h7", Some("/a7")),
                        leaf("f", "form", json!({"target": "lead"})),
                    ],
                ),
            ],
        ),
        card("section", vec![head("h8", Some("/a8"))]),
    ]))
    .await;
    let body = t.html("/a").await;
    let main = main_of(&body);
    for (id, covered) in [
        ("one", true),
        ("deep", true),
        ("plain", false),
        ("two", false),
        ("outer", false),
        ("inner", true),
        ("asks", false),
        ("section", false),
    ] {
        let class = if covered { " card-linked" } else { "" };
        let want = format!(r#"<div id="{id}" class="block l l-box{class}">"#);
        assert!(main.contains(&want), "{want} in {main}");
    }
    // One link per address: the card adds no second stop and no second name.
    assert_eq!(main.matches(r#"href="/a1""#).count(), 1, "{main}");
    assert!(main.contains(r#"<a href="/a1">عنوان</a>"#), "{main}");
    // The other button stays above the cover.
    let css = page_style(&body).expect("a page with a box has a style");
    assert!(
        css.contains(".l-box.card-linked .l-heading>a::after"),
        "{css}"
    );
    assert!(css.contains("z-index:1"), "{css}");
}

#[tokio::test]
async fn a_page_without_a_linked_card_has_no_rule_for_one() {
    let t = setup(section(vec![holder(
        "g",
        "grid",
        Value::Null,
        vec![holder("x", "box", Value::Null, vec![text("p")])],
    )]))
    .await;
    assert!(!t.html("/a").await.contains(".l-box.card-linked"));
}
