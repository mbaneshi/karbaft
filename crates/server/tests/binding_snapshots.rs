//! What bound blocks and visitor forms do before UI stage 4 (Binding and
//! Action, #670), frozen.
//!
//! Taken on the unchanged code: the posts list and the shop's product grid
//! with data, in Persian and English and with the shop switched off; every
//! outcome of the contact form and of a product page's request form. A later
//! change that moves code must leave both files byte for byte the same.
//! Never refresh them to make a test pass: a diff is a bug in the change.
//! (`UPDATE_GOLDEN=1` wrote them once.)
//! One deliberate exception: `bound_blocks.txt`'s two `/data-blocks` lines
//! were rewritten when a section that draws nothing stopped being drawn; the
//! only difference was the empty `<section></section>` elements.
#![cfg(all(feature = "leads", feature = "appointments", feature = "shop"))]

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
};
use karb_server::app::{AppState, build_app_with};
use karb_site::SiteModule;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::net::SocketAddr;
use std::sync::Arc;
use tower::ServiceExt;

struct Site {
    app: Router,
    state: AppState,
    owner: Ctx,
    /// Row ids that differ on every run (UUID v7), replaced before hashing.
    ids: Vec<(String, &'static str)>,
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

async fn demo_site() -> Site {
    let dir = tempfile::tempdir().unwrap();
    let mut modules: Vec<Box<dyn Module>> = vec![Box::new(SiteModule)];
    modules.extend(karb_modules::all());
    let caps = Capabilities::default().with_messenger(Arc::new(FakeMessenger::default()));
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
        ids: vec![],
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

async fn page(s: &Site, slug: &str, title: &str, sections: Value) -> String {
    let data = json!({"slug": slug, "title": title, "published": true,
                      "doc": {"sections": sections}});
    create(s, "page", data).await
}

async fn translate(s: &Site, target: (&str, &str), fields: Value) {
    run(
        s,
        "translation.set",
        json!({"target_type": target.0, "target_id": target.1, "lang": "en",
               "fields": fields, "published": true}),
    )
    .await;
}

/// A home page, English switched on and made ready (site name, menu, home).
async fn english(s: &Site) {
    let home = page(
        s,
        "home",
        "خانه",
        json!([{"blocks": [{"id": "h1", "type": "text", "props": {"markdown": "سلام"}}]}]),
    )
    .await;
    for (group, value) in [
        ("languages", json!({"base": "fa", "enabled": ["en"]})),
        (
            "site",
            json!({"name": "نمونه", "tagline": "", "primary_color": "#16235A", "show_tagline": true}),
        ),
        ("chrome", json!({"menu": [{"label": "خانه", "href": "/"}]})),
    ] {
        run(
            s,
            "settings.update",
            json!({"group": group, "version": 0, "value": value}),
        )
        .await;
    }
    translate(s, ("settings", "site"), json!({"name": "Sample"})).await;
    translate(s, ("settings", "chrome"), json!({"menu://label": "Home"})).await;
    translate(
        s,
        ("page", &home),
        json!({"title": "Home", "block:h1/markdown": "Hello"}),
    )
    .await;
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

fn enc(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' => out.push(b as char),
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

fn form(fields: &[(&str, &str)]) -> String {
    fields
        .iter()
        .map(|(k, v)| format!("{k}={}", enc(v)))
        .collect::<Vec<_>>()
        .join("&")
}

/// A POST from one client address: status, `Location` and body.
async fn submit(
    s: &Site,
    uri: &str,
    fields: &[(&str, &str)],
    headers: &[(&str, &str)],
) -> (StatusCode, Option<String>, String) {
    let peer: SocketAddr = "203.0.113.7:40000".parse().unwrap();
    let mut b = Request::builder()
        .method("POST")
        .uri(uri)
        .header(header::CONTENT_TYPE, "application/x-www-form-urlencoded")
        .extension(ConnectInfo(peer));
    for (k, v) in headers {
        b = b.header(*k, *v);
    }
    let res = s
        .app
        .clone()
        .oneshot(b.body(Body::from(form(fields))).unwrap())
        .await
        .unwrap();
    let status = res.status();
    let location = res
        .headers()
        .get(header::LOCATION)
        .map(|v| v.to_str().unwrap().to_owned());
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    (status, location, String::from_utf8(bytes.to_vec()).unwrap())
}

fn golden(file: &str, body: &str) {
    let path = format!(
        "{}/tests/fixtures/golden/{file}",
        env!("CARGO_MANIFEST_DIR")
    );
    if std::env::var_os("UPDATE_GOLDEN").is_some() {
        std::fs::write(&path, body).unwrap();
    }
    let want = std::fs::read_to_string(&path)
        .unwrap_or_else(|_| panic!("missing {path}; run with UPDATE_GOLDEN=1"));
    assert_eq!(body, want, "{file} changed; this stage must not change it");
}

/// The hash of a body with this run's row ids replaced by stable names.
fn sha256_hex(s: &Site, body: &str) -> String {
    let mut body = body.to_owned();
    for (id, name) in &s.ids {
        body = body.replace(id.as_str(), name);
    }
    Sha256::digest(body.as_bytes())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// Categories `phones` (published) and `hidden` (not); eight products: five
/// in phones (one unpublished, one out of stock, one priced 0, one named
/// `<i>x</i>`), two in hidden, one more in phones created last. Products
/// are created one by one, so their order is their creation order.
async fn shop(s: &mut Site) {
    let category = |name: &str, slug: &str, published: bool| json!({"name": name, "slug": slug, "position": 1, "attributes": [], "published": published});
    let phones = create(s, "shop_category", category("گوشی", "phones", true)).await;
    let hidden = create(s, "shop_category", category("پنهان", "hidden", false)).await;
    let products: [(&str, &str, &str, i64, bool, bool); 8] = [
        ("گلکسی", "galaxy", &phones, 150_000_000, true, true),
        ("پیش‌نویس", "draft", &phones, 1_000_000, true, false),
        ("آیفون", "iphone", &phones, 90_000_000, false, true),
        ("رایگان", "free", &phones, 0, true, true),
        ("<i>x</i>", "markup", &phones, 5_000_000, true, true),
        ("پنهان یک", "hidden-one", &hidden, 3_000_000, true, true),
        ("پنهان دو", "hidden-two", &hidden, 4_000_000, true, true),
        ("تازه", "newest", &phones, 7_000_000, true, true),
    ];
    for (name, slug, category, price, stock, published) in products {
        let id = create(
            s,
            "shop_product",
            json!({"name": name, "slug": slug, "code": slug.to_uppercase(),
                "category": category, "price_rial": price, "in_stock": stock,
                "photos": [{"image": format!("img-{slug}"), "alt": format!("عکس {name}")}],
                "description": "متن", "attributes": [], "published": published}),
        )
        .await;
        let stable: &'static str = Box::leak(format!("<product {slug}>").into_boxed_str());
        s.ids.push((id, stable));
        // Distinct creation times keep "newest first" one order.
        tokio::time::sleep(std::time::Duration::from_millis(5)).await;
    }
    s.ids.push((phones, "<category phones>"));
    s.ids.push((hidden, "<category hidden>"));
}

/// Seven posts: four published with distinct dates, one published and
/// dated titled `<b>&"</b>`, one published with no date, one unpublished;
/// the first two translated to English.
async fn posts(s: &Site) {
    let posts: [(&str, &str, Option<&str>, bool); 7] = [
        ("one", "نوشتهٔ یک", Some("2026-12-05T08:00:00.000Z"), true),
        ("two", "نوشتهٔ دو", Some("2026-12-04T08:00:00.000Z"), true),
        ("three", "نوشتهٔ سه", Some("2026-12-03T08:00:00.000Z"), true),
        ("four", "نوشتهٔ چهار", Some("2026-12-02T08:00:00.000Z"), true),
        (
            "markup",
            "<b>&\"</b>",
            Some("2026-12-06T08:00:00.000Z"),
            true,
        ),
        ("undated", "بی‌تاریخ", None, true),
        ("draft", "پیش‌نویس", Some("2026-12-07T08:00:00.000Z"), false),
    ];
    for (i, (slug, title, at, published)) in posts.into_iter().enumerate() {
        let id = create(
            s,
            "post",
            json!({"slug": slug, "title": title, "body": format!("متن {slug}"),
                   "published": published, "published_at": at}),
        )
        .await;
        if i < 2 {
            translate(
                s,
                ("post", &id),
                json!({"title": format!("Post {slug}"), "body": format!("Text {slug}")}),
            )
            .await;
        }
    }
}

#[tokio::test]
async fn bound_blocks_render_unchanged() {
    let mut s = demo_site().await;
    english(&s).await;
    shop(&mut s).await;
    posts(&s).await;
    let block = |id: &str, type_: &str, variant: &str, props: Value| json!({"blocks": [{"id": id, "type": type_, "variant": variant, "props": props}]});
    let sections = json!([
        block("p1", "posts", "list", json!({})),
        block("p2", "posts", "cards", json!({"count": 1})),
        block("p3", "posts", "list", json!({"count": 12})),
        block("p4", "posts", "list", json!({"count": 3})),
        block("s1", "shop_products", "grid", json!({})),
        block(
            "s2",
            "shop_products",
            "strip",
            json!({"category": "phones", "limit": 2})
        ),
        block("s3", "shop_products", "grid", json!({"category": ""})),
        block("s4", "shop_products", "grid", json!({"category": "nope"})),
        block("t1", "text", "default", json!({"markdown": "پایان"})),
    ]);
    page(&s, "data-blocks", "داده‌ها", sections.clone()).await;
    // A page with a module block cannot be published in a second language
    // (`translation.untranslatable`), so the English posts are on a page of
    // their own: the same posts blocks and the text block.
    let posts_only: Vec<Value> = [0, 1, 2, 3, 8].map(|i| sections[i].clone()).into();
    let id = page(&s, "data-posts", "نوشته‌ها", json!(posts_only)).await;
    translate(
        &s,
        ("page", &id),
        json!({"title": "Posts", "block:t1/markdown": "End"}),
    )
    .await;

    let mut out = String::new();
    for uri in ["/data-blocks", "/data-posts", "/en/data-posts"] {
        let (status, body) = get(&s, uri).await;
        // The setup reached the page: data is shown, drafts are not.
        let shown: &[&str] = match uri {
            "/data-blocks" => &["گلکسی", "&lt;i&gt;x&lt;", "تازه", "نوشتهٔ یک"],
            "/data-posts" => &["&lt;b&gt;&amp;&quot;&lt;", "بی‌تاریخ", "پایان"],
            _ => &["Post one", "Post two", "End"],
        };
        for text in shown {
            assert!(body.contains(text), "{uri} lacks {text}: {body}");
        }
        assert!(!body.contains("پیش‌نویس"), "{uri} shows a draft");
        out.push_str(&format!(
            "{uri} {} {}\n",
            status.as_u16(),
            sha256_hex(&s, &body)
        ));
    }
    run(
        &s,
        "modules.set_enabled",
        json!({"module": "shop", "enabled": false}),
    )
    .await;
    let (status, body) = get(&s, "/data-blocks").await;
    assert!(
        !body.contains("گلکسی") && body.contains("نوشتهٔ یک"),
        "shop off: {body}"
    );
    out.push_str(&format!(
        "/data-blocks (shop off) {} {}\n",
        status.as_u16(),
        sha256_hex(&s, &body)
    ));
    golden("bound_blocks.txt", &out);
}

const GOOD: &[(&str, &str)] = &[
    ("name", "مریم"),
    ("phone", "۰۹۱۲ ۳۴۵ ۶۷۸۹"),
    ("message", "سلام"),
    ("website", ""),
];

fn with<'a>(base: &[(&'a str, &'a str)], extra: &[(&'a str, &'a str)]) -> Vec<(&'a str, &'a str)> {
    let mut out: Vec<(&str, &str)> = base
        .iter()
        .filter(|(k, _)| !extra.iter().any(|(e, _)| e == k))
        .copied()
        .collect();
    out.extend_from_slice(extra);
    out
}

/// A fresh site with the page `contact`: a default form (`main`) and a
/// compact form (`quick`), both sending a lead, and its English translation.
async fn contact_site() -> Site {
    let s = demo_site().await;
    english(&s).await;
    let id = page(
        &s,
        "contact",
        "تماس",
        json!([{"blocks": [
            {"id": "main", "type": "form", "props": {"title": "درخواست", "target": "lead"}},
            {"id": "quick", "type": "form", "variant": "compact", "props": {"target": "lead"}}
        ]}]),
    )
    .await;
    translate(
        &s,
        ("page", &id),
        json!({"title": "Contact", "block:main/title": "Request"}),
    )
    .await;
    s
}

fn line(
    out: &mut String,
    s: &Site,
    group: &str,
    step: &str,
    (status, location, body): (StatusCode, Option<String>, String),
) {
    out.push_str(&format!(
        "{group} {step} {} {} {}\n",
        status.as_u16(),
        location.as_deref().unwrap_or("-"),
        sha256_hex(s, &body)
    ));
}

#[tokio::test]
async fn form_outcomes_are_unchanged() {
    let mut out = String::new();
    let main = "/f/contact/main";
    let quick = "/f/contact/quick";

    // a. The page, a valid post, a bad phone, an empty name.
    let s = contact_site().await;
    let (status, body) = get(&s, "/contact").await;
    line(&mut out, &s, "a", "get", (status, None, body));
    let r = submit(&s, main, GOOD, &[]).await;
    line(&mut out, &s, "a", "valid", r);
    let r = submit(&s, main, &with(GOOD, &[("phone", "12")]), &[]).await;
    line(&mut out, &s, "a", "bad-phone", r);
    let r = submit(&s, main, &with(GOOD, &[("name", "")]), &[]).await;
    line(&mut out, &s, "a", "empty-name", r);

    // b. Consent, the honeypot, an unknown block.
    let s = contact_site().await;
    let short = &[("name", "مریم"), ("phone", "09123456789"), ("website", "")];
    let r = submit(&s, quick, short, &[]).await;
    line(&mut out, &s, "b", "no-consent", r);
    let r = submit(&s, quick, &with(short, &[("consent", "1")]), &[]).await;
    line(&mut out, &s, "b", "consent", r);
    let r = submit(&s, main, &with(GOOD, &[("website", "x")]), &[]).await;
    line(&mut out, &s, "b", "honeypot", r);
    let r = submit(&s, "/f/contact/nope", GOOD, &[]).await;
    line(&mut out, &s, "b", "unknown-block", r);

    // c. The three error posts, sent from the English page.
    let s = contact_site().await;
    let (status, body) = get(&s, "/en/contact").await;
    line(&mut out, &s, "c", "get", (status, None, body));
    let en = &[("lang", "en")];
    let r = submit(&s, main, &with(GOOD, &[("phone", "12"), en[0]]), &[]).await;
    line(&mut out, &s, "c", "bad-phone", r);
    let r = submit(&s, main, &with(GOOD, &[("name", ""), en[0]]), &[]).await;
    line(&mut out, &s, "c", "empty-name", r);
    let r = submit(&s, quick, &with(short, &[en[0]]), &[]).await;
    line(&mut out, &s, "c", "no-consent", r);

    // d. Six valid posts from one address: the sixth is refused.
    let s = contact_site().await;
    for i in 1..=6 {
        let r = submit(&s, main, GOOD, &[]).await;
        line(&mut out, &s, "d", &format!("valid-{i}"), r);
    }

    // e. A product page and its request form.
    let mut s = contact_site().await;
    shop(&mut s).await;
    let product = s.ids[0].0.clone();
    let (status, body) = get(&s, "/products/galaxy").await;
    line(&mut out, &s, "e", "get", (status, None, body));
    let request = [
        ("name", "مریم"),
        ("phone", "۰۹۱۲ ۳۴۵ ۶۷۸۹"),
        ("message", "رنگ مشکی دارید؟"),
        ("product", product.as_str()),
        ("website", ""),
    ];
    let origin = &[("sec-fetch-site", "same-origin")];
    let r = submit(&s, "/products/galaxy", &request, origin).await;
    line(&mut out, &s, "e", "valid", r);
    let r = submit(
        &s,
        "/products/galaxy",
        &with(&request, &[("phone", "12")]),
        origin,
    )
    .await;
    line(&mut out, &s, "e", "bad-phone", r);

    // f. A form block that names the shop's request record.
    let s = contact_site().await;
    page(
        &s,
        "other",
        "دیگر",
        json!([{"blocks": [
            {"id": "req", "type": "form", "props": {"target": "shop_request"}}
        ]}]),
    )
    .await;
    let r = submit(&s, "/f/other/req", GOOD, &[]).await;
    line(&mut out, &s, "f", "shop-request", r);

    golden("form_outcomes.txt", &out);
}
