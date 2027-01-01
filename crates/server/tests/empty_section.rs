//! A page section whose blocks all draw nothing for a visitor draws nothing
//! itself: no band, no gap. The editor's preview keeps it.

use axum::{
    Router,
    body::Body,
    extract::ConnectInfo,
    http::{Request, StatusCode},
};
use http_body_util::BodyExt;
use karb_core::module::Module;
use karb_core::{auth::create_user, capability::Capabilities, config::Config, ctx::Ctx};
use karb_server::app::{AppState, build_app_with};
use karb_server::public::{FormState, render_page};
use karb_site::SiteModule;
use karb_theme::settings::ThemeSettings;
use serde_json::{Value, json};
use std::net::SocketAddr;
use tower::ServiceExt;

struct T {
    app: Router,
    state: AppState,
    #[cfg_attr(not(feature = "shop"), allow(dead_code))]
    admin: Ctx,
    _dir: tempfile::TempDir,
}

/// A site with one page `a` of `sections`; `theme` files override the
/// default theme's.
async fn setup(sections: Value, theme: &[(&str, &str)]) -> T {
    let dir = tempfile::tempdir().unwrap();
    for (name, body) in theme {
        let path = dir.path().join("themes/active").join(name);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, body).unwrap();
    }
    let mut modules: Vec<Box<dyn Module>> = vec![Box::new(SiteModule)];
    modules.extend(karb_modules::all());
    let (app, state) = build_app_with(
        Config::minimal(dir.path()),
        modules,
        Capabilities::default(),
    )
    .await
    .unwrap();
    let password = format!("p{}-long-enough", std::process::id());
    let user = create_user(&state.pool, "admin", &password, "admin").await;
    let admin = Ctx::system(user.unwrap());
    let page = json!({"slug": "a", "title": "t", "published": true, "doc": {"sections": sections}});
    state
        .commands
        .run(&admin, "page.create", json!({"data": page}))
        .await
        .unwrap();
    T {
        app,
        state,
        admin,
        _dir: dir,
    }
}

impl T {
    async fn html(&self) -> String {
        let mut req = Request::get("/a").body(Body::empty()).unwrap();
        req.extensions_mut()
            .insert(ConnectInfo("127.0.0.1:1".parse::<SocketAddr>().unwrap()));
        let res = self.app.clone().oneshot(req).await.unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        let bytes = res.into_body().collect().await.unwrap().to_bytes();
        String::from_utf8(bytes.to_vec()).unwrap()
    }

    /// The page's own style and its `<main>`.
    async fn drawn(&self) -> String {
        drawn(&self.html().await)
    }

    #[cfg(feature = "shop")]
    async fn run(&self, command: &str, input: Value) -> Value {
        self.state
            .commands
            .run(&self.admin, command, input)
            .await
            .unwrap()
    }

    /// Changes the stored page past the checks a save makes.
    async fn store(&self, path: &str, value: &str) {
        let sql = "UPDATE site_page SET data = json_set(data, ?, json(?))";
        let done = sqlx::query(sql)
            .bind(path)
            .bind(value)
            .execute(&self.state.pool)
            .await
            .unwrap();
        assert_eq!(done.rows_affected(), 1);
    }
}

fn drawn(html: &str) -> String {
    let style = html.find("<style data-page-style>").map_or("", |at| {
        &html[at..at + html[at..].find("</style>").unwrap() + 8]
    });
    let main = &html[html.find("<main").unwrap()..html.find("</main>").unwrap()];
    format!("{style}\n{main}")
}

fn text(id: &str) -> Value {
    json!({"id": id, "type": "text", "props": {"markdown": "متن"}})
}

fn gallery(id: &str) -> Value {
    json!({"id": id, "type": "gallery", "props": {"title": "نگارخانه",
        "items": [{"image_src": "/static/a.png", "image_alt": "a"}]}})
}

fn posts(id: &str) -> Value {
    json!({"id": id, "type": "posts", "props": {"title": "تازه‌ها"}})
}

#[cfg(feature = "shop")]
fn shop(id: &str) -> Value {
    json!({"id": id, "type": "shop_products", "props": {"title": "کالاها"}})
}

/// A styled section, so a band and a gap would show if it were drawn.
fn band(blocks: Value) -> Value {
    json!({"band": "muted", "gap": "m", "blocks": blocks})
}

/// Nothing of the first section: the page draws exactly the second.
async fn assert_only_the_text(t: &T) {
    let alone = setup(json!([{"blocks": [text("t1")]}]), &[]).await;
    assert_eq!(t.drawn().await, alone.drawn().await);
}

#[tokio::test]
async fn a_section_holding_one_visible_block_is_unchanged_to_the_byte() {
    let t = setup(
        json!([band(json!([text("t1")])), band(json!([gallery("g1")]))]),
        &[],
    )
    .await;
    // Captured from the renderer as it was before empty sections were dropped.
    // Since then two coloured bands touch, and the last one touches the footer.
    let want = include_str!("fixtures/golden/visible_sections.html");
    assert_eq!(t.drawn().await, want);
}

#[cfg(feature = "shop")]
#[tokio::test]
async fn a_block_whose_module_is_off_leaves_no_section() {
    let t = setup(
        json!([band(json!([shop("s1")])), {"blocks": [text("t1")]}]),
        &[],
    )
    .await;
    // An empty shop draws nothing by itself: this one has a product.
    let category = json!({"data": {"name": "نوشیدنی", "slug": "drinks", "position": 1,
        "attributes": [], "published": true}});
    let category = t.run("shop_category.create", category).await["id"].clone();
    let product = json!({"data": {"name": "چای", "slug": "tea", "code": "TEA",
        "category": category, "price_rial": 1000, "in_stock": true, "photos": [],
        "description": "توضیح", "attributes": [], "published": true}});
    t.run("shop_product.create", product).await;
    assert!(t.html().await.contains(r#"data-band="muted""#));
    t.run(
        "modules.set_enabled",
        json!({"module": "shop", "enabled": false}),
    )
    .await;
    assert_only_the_text(&t).await;
}

/// A gallery with no picture cannot be saved; a stored one is skipped.
#[tokio::test]
async fn a_block_with_invalid_props_leaves_no_section() {
    let t = setup(
        json!([band(json!([gallery("g1")])), {"blocks": [text("t1")]}]),
        &[],
    )
    .await;
    t.store("$.doc.sections[0].blocks[0].props.items", "[]")
        .await;
    assert_only_the_text(&t).await;
}

#[tokio::test]
async fn a_block_of_an_unknown_type_leaves_no_section() {
    let t = setup(
        json!([band(json!([text("x1")])), {"blocks": [text("t1")]}]),
        &[],
    )
    .await;
    t.store("$.doc.sections[0].blocks[0].type", r#""from_later""#)
        .await;
    assert_only_the_text(&t).await;
}

/// A site's own template may write nothing for latest posts, shop products or
/// a gallery; a container of such blocks draws nothing too.
#[tokio::test]
async fn templates_that_write_nothing_leave_no_section() {
    let empty = [
        ("blocks/posts.html", "{% if posts %}x{% endif %}\n"),
        ("blocks/gallery.html", " \n"),
        ("shop/products_block.html", ""),
    ];
    let boxed = json!({"id": "c1", "type": "box", "props": {}, "children": [posts("p2")]});
    #[cfg(feature = "shop")]
    let of_modules = vec![shop("s1")];
    #[cfg(not(feature = "shop"))]
    let of_modules = vec![];
    for block in [posts("p1"), gallery("g1"), boxed]
        .into_iter()
        .chain(of_modules)
    {
        let t = setup(
            json!([band(json!([block])), {"blocks": [text("t1")]}]),
            &empty,
        )
        .await;
        assert_only_the_text(&t).await;
    }
}

#[tokio::test]
async fn a_section_with_one_visible_block_stays() {
    let empty = [("blocks/posts.html", "")];
    let t = setup(json!([band(json!([posts("p1"), text("t1")]))]), &empty).await;
    let alone = setup(json!([band(json!([text("t1")]))]), &[]).await;
    assert_eq!(t.drawn().await, alone.drawn().await);
}

#[tokio::test]
async fn the_preview_keeps_the_section_and_what_the_block_says_there() {
    let t = setup(
        json!([band(json!([posts("p1")]))]),
        &[("blocks/posts.html", "")],
    )
    .await;
    assert!(!t.html().await.contains("data-band=\"muted\""));
    let page = karb_core::site::Page::lenient(&json!({"slug": "a", "title": "t",
        "published": false, "doc": {"sections": [band(json!([posts("p1")]))]}}))
    .unwrap();
    // A changeset preview, and the page editor's draft render.
    let theme = ThemeSettings::default();
    for (preview, draft) in [(true, None), (false, Some(&theme))] {
        let res = render_page(&t.state, &page, &FormState::default(), preview, draft).await;
        let bytes = res.into_body().collect().await.unwrap().to_bytes();
        let html = String::from_utf8(bytes.to_vec()).unwrap();
        assert!(html.contains("data-band=\"muted\""), "{html}");
    }
}
