//! The badge (#670 package 2, ADR 0670) on the public page: one element with
//! its text escaped, a fill and a link as written, a surface as `data-band`,
//! and rules that never reset the background image a blend paints.

use axum::{
    Router,
    body::Body,
    extract::ConnectInfo,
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
};
use karb_server::app::{AppState, build_app_with};
use serde_json::{Value, json};
use std::net::SocketAddr;
use std::sync::Arc;
use tower::ServiceExt;

/// A throwaway password made at run time: nothing secret is written in the source.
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
    let page = json!({"slug": "a", "title": "t", "published": true, "doc": doc});
    state
        .commands
        .run(&admin, "page.create", json!({"data": page}))
        .await
        .unwrap();
    T {
        app,
        state,
        admin,
        theme_version: 0.into(),
        _dir: dir,
    }
}

fn theme(extra: Value) -> Value {
    let mut theme = json!({"preset": "orosi", "primary": "#16235A", "accent": "#C8553D", "type_pair": "vazirmatn",
        "roundness": "soft", "density": "comfortable", "motion": "subtle", "derivation_version": 1});
    for (k, v) in extra.as_object().unwrap() {
        theme[k] = v.clone();
    }
    theme
}

impl T {
    async fn set_theme(&self, extra: Value) {
        let version = self
            .theme_version
            .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        let input = json!({"group": "theme", "value": theme(extra), "version": version});
        self.state
            .commands
            .run(&self.admin, "settings.update", input)
            .await
            .unwrap();
    }

    async fn get(&self, uri: &str) -> String {
        let mut req = Request::builder().uri(uri).body(Body::empty()).unwrap();
        req.extensions_mut()
            .insert(ConnectInfo("127.0.0.1:1".parse::<SocketAddr>().unwrap()));
        let res = self.app.clone().oneshot(req).await.unwrap();
        assert_eq!(res.status(), StatusCode::OK, "{uri}");
        String::from_utf8(res.into_body().collect().await.unwrap().to_bytes().to_vec()).unwrap()
    }

    async fn html(&self) -> String {
        self.get("/a").await
    }
}

fn badge(id: &str, props: Value, style: Value) -> Value {
    let mut n = json!({"id": id, "type": "badge", "props": props});
    if !style.is_null() {
        n["style"] = style;
    }
    n
}

fn page_of(blocks: Vec<Value>) -> Value {
    json!({"sections": [{"blocks": blocks}]})
}

/// The `<style data-page-style>` of a page.
fn page_style(html: &str) -> &str {
    let start = html.find("<style data-page-style>").expect("a page style");
    &html[start..start + html[start..].find("</style>").unwrap()]
}

#[tokio::test]
async fn a_badge_is_one_element_with_its_text_escaped() {
    karb_core::site::node::write_look_in_tests();
    let t = setup(page_of(vec![
        badge("a", json!({"text": "<b>جدید</b>"}), Value::Null),
        json!({"id": "n", "type": "badge", "variant": "number", "props": {"text": "۱"}}),
        json!({"id": "s", "type": "badge", "variant": "sticker", "props": {"text": "رایگان"}}),
    ]))
    .await;
    let html = t.html().await;
    for want in [
        r#"<span id="a" class="block l-badge"><span>&lt;b&gt;جدید&lt;&#x2f;b&gt;</span></span>"#,
        r#"<span id="n" class="block l-badge l-badge-number"><span>۱</span></span>"#,
        r#"<span id="s" class="block l-badge l-badge-sticker"><span>رایگان</span></span>"#,
    ] {
        assert!(html.contains(want), "{want}\n{html}");
    }
    assert_eq!(page_style(&html).matches(".l-badge{").count(), 1);
}

#[tokio::test]
async fn each_fill_writes_its_attribute_and_full_writes_none() {
    karb_core::site::node::write_look_in_tests();
    let t = setup(page_of(
        ["full", "half", "outline"]
            .map(|f| badge(f, json!({"text": "x", "fill": f}), Value::Null))
            .to_vec(),
    ))
    .await;
    let html = t.html().await;
    for want in [
        r#"<span id="full" class="block l-badge"><span>"#,
        r#"<span id="half" class="block l-badge" data-fill="half"><span>"#,
        r#"<span id="outline" class="block l-badge" data-fill="outline"><span>"#,
    ] {
        assert!(html.contains(want), "{want}\n{html}");
    }
}

#[tokio::test]
async fn a_badge_with_href_is_a_link() {
    karb_core::site::node::write_look_in_tests();
    let props = json!({"text": "x", "href": "/contact"});
    let t = setup(page_of(vec![badge("a", props, Value::Null)])).await;
    let html = t.html().await;
    let want = r#"<a id="a" class="block l-badge" href="/contact"><span>x</span></a>"#;
    assert!(html.contains(want), "{html}");
}

#[tokio::test]
async fn a_badge_on_a_palette_step_asks_for_its_scheme_once() {
    karb_core::site::node::write_look_in_tests();
    let t = setup(page_of(vec![
        badge("a", json!({"text": "x"}), json!({"surface": "blend-1"})),
        badge("b", json!({"text": "y"}), json!({"surface": "blend-1"})),
    ]))
    .await;
    t.set_theme(json!({"palette": {"blends": {"blend-1": {"from": "primary"}}}}))
        .await;
    let html = t.html().await;
    let want = r#"<span id="a" class="block l-badge" data-band="blend-1">"#;
    assert!(html.contains(want), "{html}");
    let css = page_style(&html);
    assert_eq!(
        css.matches("[data-band='blend-1']{background-image:")
            .count(),
        1,
        "{css}"
    );
    // A blend paints a background image: no badge rule sets the shorthand or
    // an image, so none can reset it.
    for rule in css.split('}').filter(|r| r.contains(".l-badge")) {
        let body = rule.rsplit('{').next().unwrap();
        for one in body.split(';') {
            let property = one.split(':').next().unwrap().trim();
            assert!(
                property != "background" && property != "background-image",
                "{rule}"
            );
        }
    }
    assert!(
        css.contains(".l-badge[data-band]{background-color:"),
        "{css}"
    );
}

#[tokio::test]
async fn badge_css_uses_logical_properties_only() {
    karb_core::site::node::write_look_in_tests();
    let t = setup(page_of(vec![badge("a", json!({"text": "x"}), Value::Null)])).await;
    let html = t.html().await;
    let css = page_style(&html);
    for physical in [
        "left", "right", "-top", "top:", "bottom", "margin:", "{width:", ";width:", "height:",
    ] {
        assert!(!css.contains(physical), "{physical}: {css}");
    }
}

#[tokio::test]
async fn a_page_without_a_badge_has_no_badge_rule() {
    let t = setup(page_of(vec![json!(
        {"id": "p", "type": "paragraph", "props": {"text": "x"}}
    )]))
    .await;
    let html = t.html().await;
    assert!(
        html.contains(r#"<p id="p" class="block l-paragraph">x</p>"#),
        "{html}"
    );
    assert!(!html.contains(".l-badge"), "{html}");
}
