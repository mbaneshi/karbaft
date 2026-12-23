//! The `facts` block's one-line look, `line` (#670).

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

fn facts(variant: &str, n: usize) -> Value {
    let items: Vec<Value> = (0..n)
        .map(|i| json!({"term": format!("عنوان {i}"), "value": format!("مقدار {i}")}))
        .collect();
    json!({"sections": [{"blocks": [{"id": "f", "type": "facts", "variant": variant, "props": {"items": items}}]}]})
}

#[tokio::test]
async fn the_line_look_is_a_plain_definition_list_with_its_own_class() {
    let html = setup(facts("line", 4)).await.html().await;
    let body = html.split("<body").nth(1).unwrap();
    assert!(
        body.contains(r#"<dl class="facts-list facts-line">"#),
        "{body}"
    );
    assert_eq!(body.matches("<dt>").count(), 4);
    let css = page_style(&html);
    // One line that wraps and is centred; the value is the bold one; no boxes.
    assert!(
        css.contains(".facts-list.facts-line{display:flex;flex-wrap:wrap;justify-content:center;"),
        "{css}"
    );
    assert!(css.contains(".facts-line dd{font-weight:700}"), "{css}");
    let line_rules: Vec<&str> = css
        .split('}')
        .filter(|r| r.contains(".facts-line"))
        .collect();
    assert!(
        !line_rules.iter().any(|r| r.contains("background-color")
            || r.contains("border:")
            || r.contains("box-shadow")),
        "no boxes: {line_rules:?}"
    );
    // A dot after each fact but the last, only from the tablet screen up.
    let at = css
        .find(".facts-line>div:not(:last-child)::after")
        .expect("dot rule");
    assert!(
        css[..at]
            .rfind("@media (min-width:")
            .is_some_and(|m| !css[m..at].contains('}')
                || css[m..at].matches('{').count() > css[m..at].matches('}').count()),
        "{css}"
    );
}

#[tokio::test]
async fn the_other_looks_are_unchanged() {
    for v in ["rows", "cells"] {
        let html = setup(facts(v, 3)).await.html().await;
        let body = html.split("<body").nth(1).unwrap();
        assert!(
            body.contains(&format!(r#"<dl class="facts-list facts-{v}">"#)),
            "{v}"
        );
    }
}
