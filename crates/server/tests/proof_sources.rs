//! Item fields a repeat can show (UI primitives stage 5e, the proof, #670):
//! `site.posts` and `shop.products` hand out a link, a date, an excerpt, an
//! image address, a price and a stock note ready made, derived on the
//! server from fields the sources already expose, so a repeated card shows
//! facts through Binding with no text written in the page.
#![cfg(all(feature = "leads", feature = "appointments"))]

use axum::{
    Router,
    body::Body,
    http::{Request, StatusCode},
};
use http_body_util::BodyExt;
use karb_core::{
    auth::create_user,
    capability::{Capabilities, FakeMessenger},
    config::Config,
    ctx::Ctx,
    module::Module,
    site::SiteModule,
    text::Lang,
};
use karb_server::app::{AppState, build_app_with};
use serde_json::{Value, json};
use std::sync::Arc;
use tower::ServiceExt;

/// Every test boots a site, which loads the process-wide piece library from
/// its own database: the tests of this file run one at a time.
static ONE: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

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
    _dir: tempfile::TempDir,
    _one: tokio::sync::MutexGuard<'static, ()>,
}

async fn setup() -> T {
    let one = ONE.lock().await;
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
        _dir: dir,
        _one: one,
    };
    let layout = json!({"group": "layout", "value": {"enabled": true}, "version": 0});
    t.run("settings.update", layout).await;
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

    async fn page(&self, slug: &str, blocks: Vec<Value>) {
        let doc = json!({"sections": [{"blocks": blocks}]});
        let page = json!({"slug": slug, "title": "t", "published": true, "doc": doc});
        self.run("page.create", json!({"data": page})).await;
    }

    async fn html(&self, uri: &str) -> String {
        let res = self
            .app
            .clone()
            .oneshot(Request::get(uri).body(Body::empty()).unwrap())
            .await
            .unwrap();
        let status = res.status();
        let body = res.into_body().collect().await.unwrap().to_bytes();
        let body = String::from_utf8(body.to_vec()).unwrap();
        assert_eq!(status, StatusCode::OK, "{uri}: {body}");
        body
    }

    /// The items a binding reads, as a page block bound to it gets them.
    async fn read(&self, bind: Value, lang: Option<Lang>) -> Vec<Value> {
        let bind: karb_core::sdk::source::Bind = serde_json::from_value(bind).unwrap();
        let mut r = karb_core::sdk::Read::begin(&self.state.read_pool)
            .await
            .unwrap();
        let v = karb_core::sdk::source::read(&mut r, &bind, lang)
            .await
            .unwrap();
        let key = v.as_object().unwrap().keys().next().unwrap().clone();
        v[key].as_array().unwrap().clone()
    }
}

fn main_of(html: &str) -> &str {
    let from = html.find("<main").unwrap_or(0);
    let to = html.find("</main>").unwrap_or(html.len());
    &html[from..to]
}

async fn post(t: &T, slug: &str, title: &str, body: &str, at: &str, published: bool) -> String {
    let p = json!({"slug": slug, "title": title, "body": body, "published": published,
                   "published_at": at});
    t.run("post.create", json!({"data": p})).await["id"]
        .as_str()
        .unwrap()
        .to_owned()
}

#[tokio::test]
async fn posts_give_href_date_and_excerpt() {
    let t = setup().await;
    post(
        &t,
        "first",
        "نوشتهٔ یک",
        "<!--excerpt: کوتاه -->\nمتن کامل",
        "2026-12-01T08:00:00.000Z",
        true,
    )
    .await;
    post(
        &t,
        "second",
        "نوشتهٔ دو",
        "بی‌خلاصه",
        "2026-12-02T08:00:00.000Z",
        true,
    )
    .await;
    let items = t.read(json!({"from": "site.posts"}), None).await;
    assert_eq!(items.len(), 2, "{items:?}");
    let (second, first) = (&items[0], &items[1]);
    assert_eq!(first["href"], "/blog/first");
    assert_eq!(first["date"], "۱۰ آذر ۱۴۰۵");
    assert_eq!(first["excerpt"], "کوتاه");
    assert_eq!(second["href"], "/blog/second");
    assert_eq!(second["date"], "۱۱ آذر ۱۴۰۵");
    assert!(second.get("excerpt").is_none(), "{second}");
}

/// 22:00 UTC is the next day in Tehran: the item says the site's day, as the
/// blog does.
#[tokio::test]
async fn a_posts_date_is_the_sites_own_day() {
    let t = setup().await;
    let at = "2026-11-26T22:00:00.000Z";
    post(&t, "late", "دیر", "متن", at, true).await;
    let items = t.read(json!({"from": "site.posts"}), None).await;
    assert_eq!(items[0]["date"], "۶ آذر ۱۴۰۵");
}

#[tokio::test]
async fn posts_in_a_second_language_link_under_its_prefix() {
    let t = setup().await;
    let id = post(
        &t,
        "first",
        "نوشتهٔ یک",
        "متن",
        "2026-12-01T08:00:00.000Z",
        true,
    )
    .await;
    let langs = json!({"group": "languages", "version": 0,
                       "value": {"base": "fa", "enabled": ["en"]}});
    t.run("settings.update", langs).await;
    t.run(
        "translation.set",
        json!({"target_type": "post", "target_id": id, "lang": "en",
               "fields": {"title": "Post one", "body": "<!--excerpt: Short -->\nText"},
               "published": true}),
    )
    .await;
    let items = t.read(json!({"from": "site.posts"}), Some(Lang::En)).await;
    assert_eq!(items.len(), 1, "{items:?}");
    assert_eq!(items[0]["href"], "/en/blog/first");
    assert_eq!(items[0]["title"], "Post one");
    assert_eq!(items[0]["excerpt"], "Short");
    // An English page shows the day as /blog does there: the ISO day.
    assert_eq!(items[0]["date"], "2026-12-01");
}

#[cfg(feature = "shop")]
async fn category(t: &T) -> String {
    t.run(
        "shop_category.create",
        json!({"data": {"name": "میز", "slug": "tables", "position": 1,
            "attributes": [], "published": true}}),
    )
    .await["id"]
        .as_str()
        .unwrap()
        .to_owned()
}

#[cfg(feature = "shop")]
async fn product(
    t: &T,
    cat: &str,
    (name, slug, price, in_stock, photo, published): (&str, &str, i64, bool, &str, bool),
) {
    let photos = if photo.is_empty() {
        json!([])
    } else {
        json!([{"image": photo, "alt": name}])
    };
    let p = json!({"data": {"name": name, "slug": slug, "code": slug.to_uppercase(),
        "category": cat, "price_rial": price, "in_stock": in_stock, "photos": photos,
        "description": "توضیح", "attributes": [], "published": published}});
    t.run("shop_product.create", p).await;
}

#[tokio::test]
#[cfg(feature = "shop")]
async fn products_give_href_image_price_and_stock_note() {
    let t = setup().await;
    let cat = category(&t).await;
    product(
        &t,
        &cat,
        ("میز گرد", "round", 1_500_000, false, "abc-123", true),
    )
    .await;
    let items = t.read(json!({"from": "shop.products"}), None).await;
    assert_eq!(items.len(), 1);
    let p = &items[0];
    assert_eq!(p["href"], "/products/round");
    assert_eq!(p["image"], "/media/abc-123?w=640");
    assert_eq!(p["price"], "۱۵۰٬۰۰۰ تومان");
    assert_eq!(p["stock_note"], "ناموجود");
    let items = t
        .read(json!({"from": "shop.products"}), Some(Lang::En))
        .await;
    assert_eq!(items[0]["href"], "/en/products/round");
}

#[tokio::test]
#[cfg(feature = "shop")]
async fn a_free_product_has_no_price_field() {
    let t = setup().await;
    let cat = category(&t).await;
    product(&t, &cat, ("میز رایگان", "free", 0, true, "", true)).await;
    let items = t.read(json!({"from": "shop.products"}), None).await;
    let p = items[0].as_object().unwrap();
    for absent in ["price", "stock_note", "image"] {
        assert!(!p.contains_key(absent), "{absent}: {p:?}");
    }
    assert_eq!(p["href"], "/products/free");
}

#[tokio::test]
async fn a_draft_post_and_a_hidden_product_never_appear() {
    let t = setup().await;
    post(
        &t,
        "shown",
        "نوشتهٔ پیدا",
        "متن",
        "2026-12-01T08:00:00.000Z",
        true,
    )
    .await;
    post(
        &t,
        "draft",
        "پیش‌نویس پنهان",
        "<!--excerpt: خلاصهٔ پنهان -->",
        "2026-12-02T08:00:00.000Z",
        false,
    )
    .await;
    let items = t.read(json!({"from": "site.posts"}), None).await;
    let text = serde_json::to_string(&items).unwrap();
    assert!(!text.contains("draft") && !text.contains("پنهان"), "{text}");
    #[cfg(feature = "shop")]
    {
        let cat = category(&t).await;
        product(&t, &cat, ("میز پیدا", "seen", 10, true, "", true)).await;
        product(&t, &cat, ("میز پنهان", "hidden", 10, true, "", false)).await;
        let items = t.read(json!({"from": "shop.products"}), None).await;
        let text = serde_json::to_string(&items).unwrap();
        assert!(
            !text.contains("hidden") && !text.contains("پنهان"),
            "{text}"
        );
    }
    let card = json!({"id": "c", "type": "box", "props": {}, "children": [
        {"id": "t", "type": "heading", "props": {"text": "{{item.title}}", "level": 3, "href": "{{item.href}}"}},
        {"id": "e", "type": "paragraph", "props": {"text": "{{item.excerpt}}"}}]});
    let grid = json!({"id": "g", "type": "grid", "props": {}, "bind": {"from": "site.posts"},
                      "children": [card]});
    t.page("a", vec![grid]).await;
    let body = t.html("/a").await;
    assert!(main_of(&body).contains("نوشتهٔ پیدا"));
    assert!(
        !body.contains("پنهان") && !body.contains("/blog/draft"),
        "{body}"
    );
}

/// The product card of the plan's "Interfaces": nothing of its text is
/// written in the page.
#[cfg(feature = "shop")]
fn product_grid() -> Value {
    json!({"id": "g", "type": "grid", "props": {}, "style": {"columns": {"base": "2", "desktop": "4"}},
        "bind": {"from": "shop.products", "limit": 8},
        "children": [{"id": "p", "type": "box", "variant": "card", "props": {}, "style": {"gap": "xs"}, "children": [
            {"id": "img", "type": "image", "props": {"image_src": "{{item.image}}", "image_alt": "{{item.name}}"}},
            {"id": "name", "type": "heading", "props": {"text": "{{item.name}}", "level": 3, "href": "{{item.href}}"}},
            {"id": "price", "type": "paragraph", "variant": "price", "props": {"text": "{{item.price}}"}},
            {"id": "stock", "type": "paragraph", "variant": "muted", "props": {"text": "{{item.stock_note}}"}}]}]})
}

#[tokio::test]
#[cfg(feature = "shop")]
async fn a_repeat_shows_a_product_card_from_fields_alone() {
    let t = setup().await;
    let cat = category(&t).await;
    product(
        &t,
        &cat,
        ("میز گرد", "round", 1_500_000, true, "abc-123", true),
    )
    .await;
    product(&t, &cat, ("میز بلند", "tall", 2_000_000, true, "", true)).await;
    t.page("a", vec![product_grid()]).await;
    let body = t.html("/a").await;
    let main = main_of(&body);
    // Newest first: "tall", then "round".
    let tall = main.find(r#"id="p-1""#).unwrap();
    let round = main.find(r#"id="p-2""#).unwrap();
    assert!(tall < round, "{main}");
    assert!(
        main.contains(r#"<a href="/products/round">میز گرد</a>"#),
        "{main}"
    );
    assert!(
        main.contains(r#"<a href="/products/tall">میز بلند</a>"#),
        "{main}"
    );
    assert!(
        main.contains(r#"src="/media/abc-123?w=640" alt="میز گرد""#),
        "{main}"
    );
    assert!(main.contains("۱۵۰٬۰۰۰ تومان") && main.contains("۲۰۰٬۰۰۰ تومان"));
    // The second card has no photo: its image node is left out.
    assert_eq!(main.matches("<img").count(), 1, "{main}");
    assert!(!main.contains("p-3") && !main.contains("{{"), "{main}");
    assert!(!main.contains("ناموجود"), "{main}");
}

#[tokio::test]
#[cfg(feature = "shop")]
async fn an_out_of_stock_note_appears_only_when_out_of_stock() {
    let t = setup().await;
    let cat = category(&t).await;
    product(&t, &cat, ("میز گرد", "round", 10, false, "", true)).await;
    product(&t, &cat, ("میز بلند", "tall", 10, true, "", true)).await;
    t.page("a", vec![product_grid()]).await;
    let body = t.html("/a").await;
    let main = main_of(&body);
    assert_eq!(main.matches("ناموجود").count(), 1, "{main}");
    // The note sits in the out-of-stock card (the second, older one): a
    // repeated child's id is its own id and the item's number.
    assert!(main.contains(r#"id="stock-2""#), "{main}");
    assert!(!main.contains(r#"id="stock-1""#), "{main}");
    let at = main.find("ناموجود").unwrap();
    assert!(at > main.find(r#"id="p-2""#).unwrap(), "{main}");
}
