//! Public pages from a module (ADR 0026), served for the shop: the
//! catalogue, a product's page with its request form, the sitemap, the
//! module switched off, and a site's own template.

#![cfg(feature = "shop")]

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
    command::CommandError,
    config::Config,
    ctx::Ctx,
    module::Module,
};
use karb_server::app::{AppState, build_app_with};
use karb_site::SiteModule;
use serde_json::{Value, json};
use std::net::SocketAddr;
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;
use tower::ServiceExt;

struct T {
    app: Router,
    state: AppState,
    admin: Ctx,
    /// The id of `galaxy-a55`.
    product: String,
    _dir: tempfile::TempDir,
}

async fn setup() -> T {
    setup_in(tempfile::tempdir().unwrap()).await
}

/// A store with two published categories, three published products (one
/// out of stock, one priced 0) and one unpublished product.
async fn setup_in(dir: tempfile::TempDir) -> T {
    let config = Config::minimal(dir.path());
    let mut modules: Vec<Box<dyn Module>> = vec![Box::new(SiteModule)];
    modules.extend(karb_modules::all());
    let caps = Capabilities::default().with_messenger(Arc::new(FakeMessenger::default()));
    let (app, state) = build_app_with(config, modules, caps).await.unwrap();
    let admin = Ctx::system(
        create_user(&state.pool, "admin", "pw-123456", "admin")
            .await
            .unwrap(),
    );
    let run = |name: &str, input: Value| {
        let (state, admin, name) = (state.clone(), admin.clone(), name.to_owned());
        async move { state.commands.run(&admin, &name, input).await.unwrap() }
    };
    let set = json!([
        {"key": "storage", "label": "حافظه", "kind": "number", "unit": "گیگابایت",
         "choices": [], "required": true, "on_site": true, "varies": true},
        {"key": "dual_sim", "label": "دو سیم‌کارت", "kind": "boolean", "unit": null,
         "choices": [], "required": false, "on_site": true, "varies": false}
    ]);
    let phones = run(
        "shop_category.create",
        json!({"data": {"name": "گوشی موبایل", "slug": "phones", "position": 1,
            "attributes": set, "published": true}}),
    )
    .await["id"]
        .as_str()
        .unwrap()
        .to_owned();
    let cases = run(
        "shop_category.create",
        json!({"data": {"name": "قاب", "slug": "cases", "position": 2,
            "attributes": [], "published": true}}),
    )
    .await["id"]
        .as_str()
        .unwrap()
        .to_owned();
    let product = |name: &str, slug: &str, category: &str, price: i64, stock: bool, on: bool| {
        json!({"data": {"name": name, "slug": slug, "code": slug.to_uppercase(),
            "category": category, "price_rial": price, "in_stock": stock,
            "photos": [{"image": format!("img-{slug}"), "alt": format!("عکس {name}")}],
            "description": "گوشی خوب\nبا باتری قوی",
            "attributes": [{"key": "storage", "value": "256"}, {"key": "dual_sim", "value": "true"}],
            "published": on}})
    };
    let a55 = run(
        "shop_product.create",
        product("گلکسی A55", "galaxy-a55", &phones, 150_000_000, true, true),
    )
    .await["id"]
        .as_str()
        .unwrap()
        .to_owned();
    run(
        "shop_product.create",
        product("آیفون ۱۵", "iphone-15", &phones, 0, false, true),
    )
    .await;
    run(
        "shop_product.create",
        product(
            "قاب سیلیکونی",
            "silicone-case",
            &cases,
            2_500_000,
            true,
            true,
        ),
    )
    .await;
    run(
        "shop_product.create",
        product("پیش‌نویس", "draft-phone", &phones, 1_000_000, true, false),
    )
    .await;
    T {
        app,
        state,
        admin,
        product: a55,
        _dir: dir,
    }
}

async fn get(t: &T, uri: &str) -> (StatusCode, String) {
    let res = t
        .app
        .clone()
        .oneshot(Request::get(uri).body(Body::empty()).unwrap())
        .await
        .unwrap();
    let status = res.status();
    let body = res.into_body().collect().await.unwrap().to_bytes();
    (status, String::from_utf8(body.to_vec()).unwrap())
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

async fn post(
    t: &T,
    uri: &str,
    fields: &[(&str, &str)],
    headers: &[(&str, &str)],
) -> (StatusCode, Option<String>, String) {
    let peer: SocketAddr = "203.0.113.7:40000".parse().unwrap();
    let body = fields
        .iter()
        .map(|(k, v)| format!("{k}={}", enc(v)))
        .collect::<Vec<_>>()
        .join("&");
    let mut b = Request::builder()
        .method("POST")
        .uri(uri)
        .header(header::CONTENT_TYPE, "application/x-www-form-urlencoded")
        .extension(ConnectInfo(peer));
    for (k, v) in headers {
        b = b.header(*k, *v);
    }
    let res = t
        .app
        .clone()
        .oneshot(b.body(Body::from(body)).unwrap())
        .await
        .unwrap();
    let status = res.status();
    let location = res
        .headers()
        .get(header::LOCATION)
        .map(|v| v.to_str().unwrap().to_owned());
    let body = res.into_body().collect().await.unwrap().to_bytes();
    (status, location, String::from_utf8(body.to_vec()).unwrap())
}

async fn requests(t: &T) -> Vec<Value> {
    let rows: Vec<String> = sqlx::query_scalar("SELECT data FROM shop_shop_request")
        .fetch_all(&t.state.pool)
        .await
        .unwrap();
    rows.iter()
        .map(|r| serde_json::from_str(r).unwrap())
        .collect()
}

async fn events(t: &T) -> i64 {
    sqlx::query_scalar("SELECT COUNT(*) FROM event_log")
        .fetch_one(&t.state.pool)
        .await
        .unwrap()
}

const NOT_FOUND: &str = "صفحه پیدا نشد";

#[tokio::test]
async fn the_catalogue_renders_inside_the_site_chrome() {
    let t = setup().await;
    let (status, body) = get(&t, "/products").await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert!(body.contains("dir=\"rtl\""));
    assert!(body.contains("class=\"site-nav"), "site header: {body}");
    assert!(body.contains("site-footer"), "site footer");
    assert!(body.contains("گلکسی A55") && body.contains("قاب سیلیکونی"));
    assert!(!body.contains("پیش‌نویس"), "unpublished product shown");
    assert!(body.contains("۱۵٬۰۰۰٬۰۰۰ تومان"), "price in toman: {body}");
    assert!(body.contains("تماس بگیرید"), "price 0");
    assert!(body.contains("ناموجود"), "out of stock");
    assert!(body.contains("/media/img-galaxy-a55?w=640"));
    assert!(body.contains("href=\"/products/galaxy-a55\""));
    assert!(body.contains("href=\"/products?category=cases\""));
    // One category.
    let (status, body) = get(&t, "/products?category=cases").await;
    assert_eq!(status, StatusCode::OK);
    assert!(body.contains("قاب سیلیکونی") && !body.contains("گلکسی A55"));
    // An unknown category or cursor is the not-found page.
    for uri in ["/products?category=nope", "/products?after=nope"] {
        let (status, body) = get(&t, uri).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{uri}");
        assert!(body.contains(NOT_FOUND), "{uri}");
    }
}

/// The guarantee of the product section's strip (as the gallery block's
/// scroll variant): the row that scrolls sideways takes focus and has a
/// name, so a keyboard user can scroll it; the grid needs neither.
#[tokio::test]
async fn the_product_strip_takes_focus_and_has_a_name() {
    let t = setup().await;
    let block = |id: &str, variant: &str, props: Value| json!({"blocks": [{"id": id, "type": "shop_products", "variant": variant, "props": props}]});
    let sections = json!([
        block("named", "strip", json!({"title": "تازه‌ها"})),
        block("bare", "strip", json!({})),
        block("grid", "grid", json!({"title": "همه"})),
    ]);
    t.state
        .commands
        .run(
            &t.admin,
            "page.create",
            json!({"data": {"slug": "strips", "title": "ردیف‌ها", "published": true,
                "doc": {"sections": sections}}}),
        )
        .await
        .unwrap();
    let (status, body) = get(&t, "/strips").await;
    assert_eq!(status, StatusCode::OK, "{body}");
    // With a title: named by its heading.
    assert!(body.contains("<h2 id=\"named-t\">تازه‌ها</h2>"), "{body}");
    assert!(
        body.contains(
            "<ul class=\"shop-grid plain-list\" tabindex=\"0\" aria-labelledby=\"named-t\">"
        ),
        "{body}"
    );
    // Without one: named by the shop's own word.
    assert!(
        body.contains("<ul class=\"shop-grid plain-list\" tabindex=\"0\" aria-label=\"محصولات\">"),
        "{body}"
    );
    // Two strips, and only they take focus: the grid does not scroll.
    assert_eq!(
        body.matches("class=\"shop-block shop-block-strip\"")
            .count(),
        2
    );
    assert_eq!(body.matches("tabindex=\"0\"").count(), 2, "{body}");
    assert!(
        body.contains("<ul class=\"shop-grid plain-list\">"),
        "{body}"
    );
}

/// Search, sort and the filters are a plain GET form: the address holds
/// them, the form shows them again, and nothing unpublished is found.
#[tokio::test]
async fn the_catalogue_finds_sorts_and_filters_from_its_address() {
    let t = setup().await;
    let (status, body) = get(&t, "/products").await;
    assert_eq!(status, StatusCode::OK);
    assert!(
        body.contains("<form class=\"shop-find\" method=\"get\" action=\"/products\""),
        "{body}"
    );
    for field in [
        "name=\"q\"",
        "name=\"sort\"",
        "name=\"min\"",
        "name=\"max\"",
        "name=\"stock\"",
    ] {
        assert!(body.contains(field), "{field}");
    }
    assert!(body.contains("<option value=\"newest\" selected>تازه‌ترین</option>"));
    assert!(body.contains("۳ کالا"), "the count: {body}");
    // A product priced 0 has its own list, away from the priced cards.
    let (cards, quoted) = body
        .split_once("class=\"shop-services\"")
        .expect("the call-for-price list");
    assert!(cards.contains("گلکسی A55") && cards.contains("قاب سیلیکونی"));
    assert!(!cards.contains("href=\"/products/iphone-15\""), "{cards}");
    assert!(quoted.contains("href=\"/products/iphone-15\""));
    assert!(body.contains("قیمت با تماس"));

    // A search by name, cheapest first, in stock, at most 20 million toman.
    let q = enc("گلکسی");
    let (status, body) = get(
        &t,
        &format!("/products?q={q}&sort=cheapest&max=20000000&stock=1"),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert!(body.contains("href=\"/products/galaxy-a55\""));
    assert!(!body.contains("href=\"/products/silicone-case\""));
    assert!(body.contains("name=\"q\" value=\"گلکسی\""), "{body}");
    assert!(body.contains("<option value=\"cheapest\" selected>"));
    assert!(body.contains("name=\"max\" value=\"20000000\""));
    assert!(body.contains("name=\"stock\" value=\"1\" checked"));
    assert!(body.contains("پاک کردن فیلترها"));
    // By code; the draft's code finds nothing.
    let (_, body) = get(&t, "/products?q=silicone-case").await;
    assert!(body.contains("href=\"/products/silicone-case\""));
    let (status, body) = get(&t, "/products?q=draft-phone").await;
    assert_eq!(status, StatusCode::OK);
    assert!(!body.contains("پیش‌نویس"), "a draft was found: {body}");
    assert!(body.contains("کالایی با این مشخصات پیدا نشد."));
    // A wildcard is a plain character, and a value the page cannot read is
    // ignored: the store still opens.
    let (_, body) = get(&t, "/products?q=%25").await;
    assert!(!body.contains("href=\"/products/galaxy-a55\""), "{body}");
    for uri in [
        "/products?sort=random",
        "/products?min=abc&max=-1&stock=maybe",
    ] {
        let (status, body) = get(&t, uri).await;
        assert_eq!(status, StatusCode::OK, "{uri}");
        assert!(body.contains("href=\"/products/galaxy-a55\""), "{uri}");
    }
}

#[tokio::test]
async fn a_product_page_shows_price_attributes_breadcrumb_form_and_json_ld() {
    let t = setup().await;
    let (status, body) = get(&t, "/products/galaxy-a55").await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert!(body.contains("<h1>گلکسی A55</h1>"), "{body}");
    assert!(body.contains("۱۵٬۰۰۰٬۰۰۰ تومان"));
    // The specifications are a table from the category's attributes.
    assert!(
        body.contains("<tr><th scope=\"row\">حافظه</th><td>۲۵۶ گیگابایت</td></tr>"),
        "{body}"
    );
    assert!(
        body.contains("<tr><th scope=\"row\">دو سیم‌کارت</th><td>دارد</td></tr>"),
        "{body}"
    );
    assert!(body.contains("موجود"), "the stock state");
    // The other published product of the category is related; the draft is not.
    let related = body.split("id=\"related-title\"").nth(1).expect("related");
    assert!(related.contains("href=\"/products/iphone-15\""), "{body}");
    assert!(!body.contains("draft-phone") && !body.contains("silicone-case"));
    assert!(body.contains("href=\"/products?category=phones\">گوشی موبایل</a>"));
    assert!(body.contains("src=\"/media/img-galaxy-a55?w=640\" alt=\"عکس گلکسی A55\""));
    assert!(
        body.contains("<p>با باتری قوی</p>"),
        "description lines: {body}"
    );
    // The request form posts to the same address, with the product and a honeypot.
    assert!(body.contains("action=\"/products/galaxy-a55\""), "{body}");
    assert!(body.contains(&format!("name=\"product\" value=\"{}\"", t.product)));
    assert!(body.contains("name=\"website\""));
    // schema.org Product for price-comparison crawlers.
    let ld = body
        .split("<script type=\"application/ld+json\">")
        .nth(1)
        .and_then(|s| s.split("</script>").next())
        .expect("JSON-LD");
    let ld: Value = serde_json::from_str(ld).unwrap();
    assert_eq!(ld["@type"], "Product");
    assert_eq!(ld["name"], "گلکسی A55");
    assert_eq!(ld["offers"]["price"], 150_000_000);
    assert_eq!(ld["offers"]["priceCurrency"], "IRR");
    assert_eq!(ld["offers"]["availability"], "https://schema.org/InStock");
    assert_eq!(ld["image"][0], "/media/img-galaxy-a55?w=640");
    // Out of stock, no price.
    let (_, body) = get(&t, "/products/iphone-15").await;
    assert!(body.contains("ناموجود") && body.contains("تماس بگیرید"));
    assert!(body.contains("https://schema.org/OutOfStock"));
    // Unknown and unpublished products are the not-found page.
    for uri in ["/products/nope", "/products/draft-phone"] {
        let (status, body) = get(&t, uri).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{uri}");
        assert!(body.contains(NOT_FOUND), "{uri}");
    }
}

#[tokio::test]
async fn a_page_view_writes_no_event_and_takes_no_write_lock() {
    let t = setup().await;
    let before = events(&t).await;
    // Another writer holds the write lock for the whole view.
    let mut writer = t.state.pool.acquire().await.unwrap();
    sqlx::query("BEGIN IMMEDIATE")
        .execute(&mut *writer)
        .await
        .unwrap();
    for uri in [
        "/products",
        "/products/galaxy-a55",
        "/products/nope",
        "/sitemap.xml",
    ] {
        let (status, _) = tokio::time::timeout(Duration::from_secs(3), get(&t, uri))
            .await
            .unwrap_or_else(|_| panic!("{uri} waited on the write lock"));
        assert!(
            status.is_success() || status == StatusCode::NOT_FOUND,
            "{uri}"
        );
    }
    sqlx::query("ROLLBACK").execute(&mut *writer).await.unwrap();
    drop(writer);
    assert_eq!(events(&t).await, before, "a page view wrote an event");
}

#[tokio::test]
async fn with_the_module_off_both_addresses_are_not_found_and_the_prefix_stays_reserved() {
    let t = setup().await;
    t.state
        .commands
        .run(
            &t.admin,
            "modules.set_enabled",
            json!({"module": "shop", "enabled": false}),
        )
        .await
        .unwrap();
    for uri in ["/products", "/products/galaxy-a55"] {
        let (status, body) = get(&t, uri).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{uri}");
        assert!(body.contains(NOT_FOUND), "{uri}");
    }
    let (status, _, _) = post(
        &t,
        "/products/galaxy-a55",
        &[("name", "مریم"), ("phone", "09123456789")],
        &[],
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert!(requests(&t).await.is_empty());
    let (_, sitemap) = get(&t, "/sitemap.xml").await;
    assert!(!sitemap.contains("/products"), "{sitemap}");
    let err = t
        .state
        .commands
        .run(
            &t.admin,
            "page.create",
            json!({"data": {"slug": "products", "title": "x", "published": true,
                "doc": {"sections": []}}}),
        )
        .await
        .unwrap_err();
    assert!(matches!(err, CommandError::Invalid(_)), "{err:?}");
}

#[tokio::test]
async fn a_request_from_the_product_page_creates_a_shop_request() {
    let t = setup().await;
    let product = t.product.clone();
    let (status, location, _) = post(
        &t,
        "/products/galaxy-a55",
        &[
            ("name", "مریم"),
            ("phone", "۰۹۱۲ ۳۴۵ ۶۷۸۹"),
            ("message", "رنگ مشکی دارید؟"),
            ("product", &product),
            ("website", ""),
            ("from", "search"),
            // Not the visitor's to set: dropped.
            ("status", "done"),
            ("page", "elsewhere"),
        ],
        &[("sec-fetch-site", "same-origin")],
    )
    .await;
    assert_eq!(status, StatusCode::SEE_OTHER);
    assert_eq!(location.as_deref(), Some("/products/galaxy-a55?sent=1"));
    let rows = requests(&t).await;
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["product"], product.as_str());
    assert_eq!(rows[0]["phone"], "09123456789");
    assert_eq!(rows[0]["status"], "new");
    assert_eq!(rows[0]["page"], "products/galaxy-a55");
    let kind: String =
        sqlx::query_scalar("SELECT actor_kind FROM event_log WHERE event = 'shop_request.created'")
            .fetch_one(&t.state.pool)
            .await
            .unwrap();
    assert_eq!(kind, "visitor");
    let causes: Vec<Option<String>> =
        sqlx::query_scalar("SELECT cause FROM event_log WHERE event = 'shop_request.created'")
            .fetch_all(&t.state.pool)
            .await
            .unwrap();
    // Sent through a marked link, and saying nothing of it: only the listed say.
    assert_eq!(causes, [None]);
    let (_, body) = get(&t, "/products/galaxy-a55?sent=1").await;
    assert!(body.contains("class=\"thanks\""), "{body}");
}

#[tokio::test]
async fn the_request_form_keeps_the_honeypot_the_limit_and_the_origin_check() {
    let t = setup().await;
    let uri = "/products/galaxy-a55";
    // Honeypot: pretend it worked.
    let (status, location, _) = post(
        &t,
        uri,
        &[
            ("name", "x"),
            ("phone", "09123456789"),
            ("website", "http://spam"),
        ],
        &[],
    )
    .await;
    assert_eq!(status, StatusCode::SEE_OTHER);
    assert_eq!(location.as_deref(), Some("/products/galaxy-a55?sent=1"));
    assert!(requests(&t).await.is_empty());
    // Cross-site posts are refused before anything else.
    let (status, _, _) = post(
        &t,
        uri,
        &[("name", "x"), ("phone", "09123456789")],
        &[("sec-fetch-site", "cross-site")],
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    assert!(requests(&t).await.is_empty());
    // A bad phone re-renders the page with the error and the values.
    let (status, _, body) = post(
        &t,
        uri,
        &[
            ("name", "مریم"),
            ("phone", "02112345678"),
            ("message", "سلام"),
        ],
        &[],
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert!(body.contains("شمارهٔ موبایل درست نیست."), "{body}");
    assert!(body.contains("value=\"مریم\""), "{body}");
    assert!(body.contains("<h1>گلکسی A55</h1>"));
    // Only stored requests count (not the honeypot hit, not the bad phone):
    // five pass, the sixth is put off.
    for i in 0..5 {
        let (status, _, _) = post(&t, uri, &[("name", "علی"), ("phone", "09123456789")], &[]).await;
        assert_eq!(status, StatusCode::SEE_OTHER, "submission {i}");
    }
    let (status, _, _) = post(&t, uri, &[("name", "علی"), ("phone", "09123456789")], &[]).await;
    assert_eq!(status, StatusCode::TOO_MANY_REQUESTS);
    assert_eq!(requests(&t).await.len(), 5);
}

#[tokio::test]
async fn the_sitemap_lists_published_products_only() {
    let t = setup().await;
    let (status, xml) = get(&t, "/sitemap.xml").await;
    assert_eq!(status, StatusCode::OK);
    for path in [
        "/products</loc>",
        "/products/galaxy-a55</loc>",
        "/products/iphone-15</loc>",
        "/products/silicone-case</loc>",
    ] {
        assert!(xml.contains(path), "{path}: {xml}");
    }
    assert!(!xml.contains("draft-phone"), "{xml}");
}

#[tokio::test]
async fn a_sites_own_template_replaces_the_modules() {
    let dir = tempfile::tempdir().unwrap();
    let over = dir.path().join("themes/active/shop");
    std::fs::create_dir_all(&over).unwrap();
    std::fs::write(
        Path::new(&over).join("product.html"),
        "{% extends \"base.html\" %}{% block content %}<p>قالب خود سایت: {{ data.name }}</p>{% endblock %}",
    )
    .unwrap();
    let t = setup_in(dir).await;
    let (status, body) = get(&t, "/products/galaxy-a55").await;
    assert_eq!(status, StatusCode::OK);
    assert!(body.contains("<p>قالب خود سایت: گلکسی A55</p>"), "{body}");
    // The catalogue keeps the module's own template.
    let (_, body) = get(&t, "/products").await;
    assert!(body.contains("گلکسی A55") && !body.contains("قالب خود سایت"));
}

#[tokio::test]
async fn the_page_form_passes_the_targets_intake_fields() {
    let t = setup().await;
    t.state
        .commands
        .run(
            &t.admin,
            "page.create",
            json!({"data": {"slug": "buy", "title": "خرید", "published": true,
                "doc": {"sections": [{"blocks": [{"id": "ask", "type": "form",
                    "props": {"target": "shop_request"}}]}]}}}),
        )
        .await
        .unwrap();
    let product = t.product.clone();
    let (status, location, _) = post(
        &t,
        "/f/buy/ask",
        &[
            ("name", "مریم"),
            ("phone", "09123456789"),
            ("product", &product),
            ("status", "done"),
        ],
        &[],
    )
    .await;
    assert_eq!(status, StatusCode::SEE_OTHER);
    assert_eq!(location.as_deref(), Some("/buy?sent=1#ask"));
    let rows = requests(&t).await;
    assert_eq!(rows[0]["product"], product.as_str());
    assert_eq!(rows[0]["page"], "buy");
    assert_eq!(rows[0]["status"], "new");
}
