//! A shop with nothing published: visitors get no empty section and no
//! search over nothing; the owner sees why, and the checklist asks for the
//! first product.
#![cfg(feature = "shop")]

use axum::{
    Router,
    body::Body,
    http::{Request, StatusCode, header},
};
use http_body_util::BodyExt;
use karb_core::{
    auth::{Actor, ActorKind, create_user},
    changeset::Op,
    config::Config,
    ctx::Ctx,
};
use karb_server::app::{AppState, build_app};
use serde_json::{Value, json};
use tower::ServiceExt;

struct T {
    app: Router,
    state: AppState,
    owner: Ctx,
    cookie: String,
    _dir: tempfile::TempDir,
}

/// A password made for this run.
fn password() -> String {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    format!("{}{nanos}", std::process::id())
}

async fn setup() -> T {
    setup_in(tempfile::tempdir().unwrap()).await
}

async fn setup_in(dir: tempfile::TempDir) -> T {
    let password = password();
    let (app, state) = build_app(Config::minimal(dir.path())).await.unwrap();
    let owner = Ctx::system(
        create_user(&state.pool, "admin", &password, "admin")
            .await
            .unwrap(),
    );
    let body = json!({"username": "admin", "password": password});
    let res = app
        .clone()
        .oneshot(
            Request::post("/v1/auth/login")
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(body.to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::NO_CONTENT);
    let cookie = res.headers()[header::SET_COOKIE]
        .to_str()
        .unwrap()
        .split(';')
        .next()
        .unwrap()
        .to_owned();
    T {
        app,
        state,
        owner,
        cookie,
        _dir: dir,
    }
}

async fn run(t: &T, command: &str, input: Value) -> Value {
    t.state
        .commands
        .run(&t.owner, command, input)
        .await
        .unwrap_or_else(|e| panic!("{command}: {e:?}"))
}

async fn create(t: &T, type_: &str, data: Value) -> String {
    run(t, &format!("{type_}.create"), json!({ "data": data })).await["id"]
        .as_str()
        .unwrap()
        .to_owned()
}

async fn get(t: &T, uri: &str) -> (StatusCode, String) {
    let res = t
        .app
        .clone()
        .oneshot(
            Request::get(uri)
                .header(header::COOKIE, &t.cookie)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    let status = res.status();
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    (status, String::from_utf8(bytes.to_vec()).unwrap())
}

async fn category(t: &T) -> String {
    let data = json!({"name": "نان", "slug": "bread", "position": 1,
        "attributes": [], "published": true});
    create(t, "shop_category", data).await
}

async fn product(t: &T, category: &str, published: bool) -> String {
    let data = json!({"name": "نان سنگک", "slug": "sangak", "code": "S1",
        "category": category, "price_rial": 100_000, "in_stock": true,
        "photos": [], "description": "", "attributes": [], "published": published});
    create(t, "shop_product", data).await
}

const BLOCK_TITLE: &str = "پیشنهاد امروز";

const MORE: &str = "همهٔ منو";

/// The home page with a titled products block; returns its id.
async fn home(t: &T) -> String {
    let data = json!({"slug": "home", "title": "خانه", "published": true,
        "doc": {"sections": [{"blocks": [
            {"id": "goods", "type": "shop_products",
             "props": {"title": BLOCK_TITLE, "more_label": MORE}}]}]}});
    create(t, "page", data).await
}

#[tokio::test]
async fn an_empty_products_block_is_for_the_owners_eyes_only() {
    let t = setup().await;
    let page = home(&t).await;
    let (_, public) = get(&t, "/").await;
    assert!(!public.contains(BLOCK_TITLE), "{public}");
    assert!(!public.contains("shop-block"), "{public}");

    let agent = Ctx::system(Actor {
        sub: "agent:x".into(),
        username: "agent".into(),
        perms: vec!["*:*".into()],
        kind: ActorKind::Agent,
    });
    let op = Op {
        command: "page.set_block".into(),
        input: json!({"page_id": page, "version": 1, "block_id": "goods",
                      "props": {"title": BLOCK_TITLE, "more_label": MORE}}),
    };
    let changeset = t
        .state
        .changesets
        .propose(&agent, "تغییر", vec![op], None)
        .await
        .unwrap();
    let (status, preview) = get(&t, &format!("/v1/changesets/{changeset}/preview/{page}")).await;
    assert_eq!(status, StatusCode::OK, "{preview}");
    assert!(preview.contains(BLOCK_TITLE), "{preview}");
    // No button to a list that has nothing in it.
    assert!(!preview.contains(MORE), "{preview}");
    assert!(
        preview.contains("بازدیدکننده این بخش را نمی‌بیند"),
        "{preview}"
    );

    // With something published, visitors see the block.
    let bread = category(&t).await;
    product(&t, &bread, true).await;
    let (_, public) = get(&t, "/").await;
    assert!(public.contains(BLOCK_TITLE), "{public}");
    assert!(public.contains("نان سنگک"), "{public}");
    assert!(public.contains(MORE), "{public}");
    assert!(public.contains("href=\"/products\""), "{public}");
}

#[tokio::test]
async fn an_empty_catalogue_says_so_and_offers_the_contact_way() {
    let t = setup().await;
    let bread = category(&t).await;
    product(&t, &bread, false).await;
    const EMPTY: &str = "فهرست ما هنوز اینجا قرار نگرفته است.";

    // No contact page yet: the sentence alone.
    let (status, body) = get(&t, "/products").await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert!(body.contains(EMPTY), "{body}");
    assert!(!body.contains("<form class=\"shop-find\""), "{body}");
    assert!(!body.contains("category=bread"), "{body}");
    assert!(!body.contains("href=\"tel:"), "{body}");
    // The same for one category's address while nothing is published.
    let (_, body) = get(&t, "/products?category=bread").await;
    assert!(body.contains(EMPTY), "{body}");

    let contact = json!({"slug": "contact", "title": "تماس", "published": true,
        "doc": {"sections": [{"blocks": [
            {"id": "c", "type": "contact", "props": {"mobile": "0900-000-0000"}}]}]}});
    create(&t, "page", contact).await;
    let (_, body) = get(&t, "/products").await;
    assert!(body.contains("href=\"tel:09000000000\""), "{body}");

    product_published(&t).await;
    let (_, body) = get(&t, "/products").await;
    assert!(!body.contains(EMPTY), "{body}");
    assert!(body.contains("<form class=\"shop-find\""), "{body}");
    // A search with no match is not an empty shop.
    let (_, body) = get(&t, "/products?q=zzz").await;
    assert!(!body.contains(EMPTY), "{body}");
    assert!(body.contains("<form class=\"shop-find\""), "{body}");
}

async fn product_published(t: &T) {
    sqlx::query("UPDATE shop_shop_product SET data = json_set(data, '$.published', json('true'))")
        .execute(&t.state.pool)
        .await
        .unwrap();
}

async fn category_published(t: &T, on: bool) {
    let sql = "UPDATE shop_shop_category SET data = json_set(data, '$.published', json(?))";
    sqlx::query(sql)
        .bind(if on { "true" } else { "false" })
        .execute(&t.state.pool)
        .await
        .unwrap();
}

async fn step(t: &T) -> Option<Value> {
    let (status, body) = get(t, "/v1/onboarding").await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let body: Value = serde_json::from_str(&body).unwrap();
    body["steps"]
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["key"] == "first_product")
        .cloned()
}

#[tokio::test]
async fn the_checklist_asks_for_the_first_product_where_the_shop_is_on() {
    let t = setup().await;
    let bread = category(&t).await;
    product(&t, &bread, false).await;
    let s = step(&t).await.expect("a step where the shop is on");
    assert_eq!(s["done"], false, "{s}");
    assert_eq!(s["href"], "/shop/products/new");

    // Published, in a category no visitor sees.
    product_published(&t).await;
    category_published(&t, false).await;
    assert_eq!(step(&t).await.unwrap()["done"], false);
    category_published(&t, true).await;
    assert_eq!(step(&t).await.unwrap()["done"], true);

    // A pack's sample is not the owner's product.
    sqlx::query("UPDATE shop_shop_product SET created_by = 'system', updated_by = 'system'")
        .execute(&t.state.pool)
        .await
        .unwrap();
    assert_eq!(step(&t).await.unwrap()["done"], false);

    sqlx::query("UPDATE site_modules SET enabled = 0 WHERE module = 'shop'")
        .execute(&t.state.pool)
        .await
        .unwrap();
    assert_eq!(step(&t).await, None);
}

/// The products section is a page block like every other: it is marked as
/// one (which is what gives it the space before the next block, and lets its
/// own style reach it) and it carries its id.
#[tokio::test]
async fn the_products_section_is_drawn_as_a_page_block() {
    let t = setup().await;
    home(&t).await;
    let bread = category(&t).await;
    product(&t, &bread, true).await;
    let (_, public) = get(&t, "/").await;
    assert!(
        public.contains("<section id=\"goods\" class=\"block shop-block shop-block-"),
        "{public}"
    );
}

/// A style stored on the section (by hand, or before the section could show
/// it) now reaches it: the rules are written for the block's id, and the
/// element answers to them.
#[tokio::test]
async fn a_stored_style_of_the_products_section_reaches_it() {
    let t = setup().await;
    let data = json!({"slug": "home", "title": "خانه", "published": true,
        "doc": {"sections": [{"blocks": [
            {"id": "goods", "type": "shop_products", "props": {"title": BLOCK_TITLE},
             "style": {"space_after": "xl", "hide_below": "tablet"}}]}]}});
    create(&t, "page", data).await;
    let bread = category(&t).await;
    product(&t, &bread, true).await;
    let (_, public) = get(&t, "/").await;
    assert!(
        public.contains("section>.block[id=\"goods\"]"),
        "no rule: {public}"
    );
    assert!(
        public.contains("<section id=\"goods\" class=\"block shop-block"),
        "nothing for the rule to reach: {public}"
    );
}

/// The storefront theme draws its own products section: the same marks.
#[tokio::test]
async fn the_storefront_products_section_is_a_page_block_too() {
    let dir = tempfile::tempdir().unwrap();
    let theirs = "shop/products_block.html";
    let active = dir.path().join("themes/active");
    std::fs::create_dir_all(active.join("shop")).unwrap();
    let theme = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../themes/storefront");
    let read = |name: &str| std::fs::read_to_string(theme.join(name)).unwrap();
    // As a site's package is put together: its data stands where the mark is.
    let data = read("site/data.html");
    let data = data
        .split_once("-#}")
        .map_or(data.as_str(), |(_, rest)| rest);
    let source = read(theirs).replace("{#@site-data#}", data.trim());
    std::fs::write(active.join(theirs), source).unwrap();
    let t = setup_in(dir).await;
    home(&t).await;
    let bread = category(&t).await;
    product(&t, &bread, true).await;
    let (_, public) = get(&t, "/").await;
    assert!(public.contains("board-grid"), "not the theme's: {public}");
    assert!(
        public.contains("<section id=\"goods\" class=\"block shop-block shop-block-"),
        "{public}"
    );
}

/// The licences module's search section had the same gap.
#[tokio::test]
async fn the_licence_search_section_is_a_page_block_too() {
    let t = setup().await;
    let data = json!({"slug": "home", "title": "خانه", "published": true,
        "doc": {"sections": [{"blocks": [
            {"id": "find", "type": "licenses_search", "props": {},
             "style": {"space_after": "xl"}}]}]}});
    create(&t, "page", data).await;
    let (_, public) = get(&t, "/").await;
    assert!(
        public.contains("section>.block[id=\"find\"]"),
        "no rule: {public}"
    );
    assert!(
        public.contains("<section id=\"find\" class=\"block licenses-search\">"),
        "{public}"
    );
}
