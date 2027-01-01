//! The `steps` block (#670): numbered steps lit by the scroll, all lit without it.

#![allow(dead_code)] // the scaffold is shared with the theme tests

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
};
use karb_server::app::{AppState, build_app_with};
use karb_site::SiteModule;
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
    let password = test_password();
    let admin = Ctx::system(
        create_user(&state.pool, "admin", &password, "admin")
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

/// The page's own style: what `node_css` wrote.
fn page_style(html: &str) -> String {
    let from = html.find("data-page-style").expect("a page style");
    let to = html[from..].find("</style>").expect("its end") + from;
    html[from..to].to_owned()
}

fn frame(id: &str, label: &str) -> Value {
    json!({"id": id, "type": "frame", "variant": "phone", "props": {"label": label},
        "children": [{"id": format!("{id}-img"), "type": "image",
            "props": {"image_src": "/static/samples/room.svg", "image_alt": label}}]})
}

fn stage(children: Vec<Value>) -> Value {
    json!({"id": "scene", "type": "stage", "props": {"label": "پنج سایت نمونه"}, "children": children})
}

fn page(children: Vec<Value>) -> Value {
    json!({"sections": [{"blocks": [stage(children)]}]})
}

fn five() -> Vec<Value> {
    (1..=5)
        .map(|i| frame(&format!("f{i}"), &format!("نمونهٔ {i}")))
        .collect()
}

fn ds(html: &str) -> Vec<i32> {
    // Only the markup of the page: the rules also name `data-d`.
    let body = html.split("<body").nth(1).unwrap_or(html);
    body.split("data-d=\"")
        .skip(1)
        .filter_map(|r| r.split('"').next()?.parse().ok())
        .collect()
}

fn steps(n: usize) -> Value {
    let items: Vec<Value> = (0..n)
        .map(|i| json!({"title": format!("گام {i}"), "text": format!("توضیح {i}")}))
        .collect();
    json!({"sections": [{"blocks": [{"id": "st", "type": "steps", "props": {"label": "از اول تا تحویل", "items": items}}]}]})
}

#[tokio::test]
async fn the_steps_are_a_real_numbered_list_with_a_name() {
    let html = setup(steps(4)).await.html().await;
    let body = html.split("<body").nth(1).unwrap();
    assert!(
        body.contains(
            r#"<ol id="st" class="block l l-steps" data-n="4" aria-label="از اول تا تحویل">"#
        ),
        "{body}"
    );
    assert_eq!(body.matches(r#"<li data-i=""#).count(), 4);
    assert!(body.contains(r#"<span class="step-badge" aria-hidden="true"></span>"#));
    assert!(
        body.contains(
            "<strong class=\"step-title\">گام 0</strong><p class=\"step-text\">توضیح 0</p>"
        ),
        "{body}"
    );
    let ol = &body[body.find("<ol id=\"st\"").unwrap()..body.find("</ol>").unwrap()];
    assert!(!ol.contains("<script"), "no script in the block");
}

#[tokio::test]
async fn every_step_is_lit_at_rest_and_the_scroll_only_follows_where_it_can_and_may() {
    let html = setup(steps(5)).await.html().await;
    let css = page_style(&html);
    // At rest the lit amount is one, so print, reduced motion and old browsers see all lit.
    assert!(
        css.contains("@property --lit{syntax:'<number>';inherits:true;initial-value:1}"),
        "{css}"
    );
    // The scroll rules live only inside the screen, no-preference and @supports gates.
    let at = css
        .find("animation-timeline:view(block 0px 30%)")
        .expect("timeline rule");
    let gate = css[..at].rfind("@media screen and (prefers-reduced-motion:no-preference){@supports (animation-timeline:view()){").expect("gate");
    assert!(
        !css[gate..at].contains("}}"),
        "the rule sits inside both gates: {css}"
    );
    assert_eq!(css.matches("animation-timeline:view(block").count(), 1);
    assert!(css.contains("@keyframes karb-lit{from{--lit:0}to{--lit:1}}"));
    // Waiting reads as text: colours only, never opacity.
    assert!(
        !css[css.find(".l-steps{list-style").unwrap()..].contains("opacity"),
        "no opacity on steps"
    );
    // The numbers are Persian digits on a right-to-left page.
    assert!(css.contains(".step-badge:dir(rtl)::before{content:counter(step,persian)}"));
}

#[tokio::test]
async fn four_or_fewer_stand_in_a_row_and_light_one_after_another() {
    let html = setup(steps(4)).await.html().await;
    let css = page_style(&html);
    assert!(css.contains("grid-auto-flow:column"), "{css}");
    for i in 0..4 {
        let want = format!(
            "li[data-i=\"{i}\"]{{animation-timeline:--steps;animation-range:cover {}% cover {}%}}",
            i * 10,
            i * 10 + 10
        );
        assert!(css.contains(&want), "{want}");
    }
    assert!(css.contains("view-timeline:--steps block;view-timeline-inset:0px 30%"));
}

#[tokio::test]
async fn items_outside_two_to_six_are_refused() {
    let t = setup(steps(3)).await;
    for n in [1usize, 7] {
        let items: Vec<Value> = (0..n)
            .map(|i| json!({"title": format!("گام {i}")}))
            .collect();
        let page = json!({"slug": "b", "title": "t", "published": true, "doc": {"sections": [{"blocks": [{"id": "x", "type": "steps", "props": {"items": items}}]}]}});
        let r = t
            .state
            .commands
            .run(&t.admin, "page.create", json!({"data": page}))
            .await;
        assert!(r.is_err(), "{n} steps must be refused");
    }
}
