//! A grid's `flow` (#670): its children in the written order or the reverse one, per screen.
//! One picture block can stand above the words on a phone and beside them on a tablet.

#![allow(dead_code)]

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
        _dir: dir,
    }
}

impl T {
    async fn html(&self) -> String {
        let mut req = Request::get("/a").body(Body::empty()).unwrap();
        req.extensions_mut()
            .insert(ConnectInfo("127.0.0.1:9".parse::<SocketAddr>().unwrap()));
        let res = self.app.clone().oneshot(req).await.unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        String::from_utf8(res.into_body().collect().await.unwrap().to_bytes().to_vec()).unwrap()
    }
}

fn page_style(html: &str) -> String {
    let at = html.find("<style data-page-style>").expect("page style");
    let rest = &html[at..];
    rest[..rest.find("</style>").unwrap()].to_owned()
}

fn doc(flow: Value) -> Value {
    json!({"sections": [{"blocks": [{
        "id": "g", "type": "grid", "props": {},
        "style": {"columns": {"base": "1", "tablet": "2"}, "flow": flow},
        "children": [
            {"id": "words", "type": "paragraph", "props": {"text": "نوشته"}},
            {"id": "pic", "type": "image", "props": {"image_src": "/static/drawings/room-tooth-still.svg", "image_alt": "نقاشی"}}
        ]
    }]}]})
}

#[tokio::test]
async fn reverse_on_a_phone_and_normal_from_the_tablet_is_written_as_order_rules() {
    let html = setup(doc(json!({"base": "reverse", "tablet": "normal"})))
        .await
        .html()
        .await;
    let css = page_style(&html);
    // The attribute carries the step for each screen.
    assert!(html.contains(r#"data-flow="reverse""#), "{html}");
    assert!(html.contains(r#"data-flow-tablet="normal""#), "{html}");
    // On a phone the Nth child takes order -N: the last child (the picture) comes first.
    assert!(
        css.contains(r#".l-grid[data-flow="reverse"]>:nth-child(1){order:-1}"#),
        "{css}"
    );
    assert!(
        css.contains(r#".l-grid[data-flow="reverse"]>:nth-child(2){order:-2}"#),
        "{css}"
    );
    // From the tablet screen the written order is back, and it comes after the phone rule.
    let normal = css
        .find(r#".l-grid[data-flow-tablet="normal"]>:nth-child(n){order:0}"#)
        .expect("normal rule");
    let media = css[..normal]
        .rfind("@media (min-width:")
        .expect("inside a screen rule");
    assert!(
        css[media..normal].matches('{').count() > css[media..normal].matches('}').count(),
        "{css}"
    );
    assert!(css.find(r#"[data-flow="reverse"]"#).unwrap() < normal);
}

#[tokio::test]
async fn a_grid_without_flow_carries_none_of_it() {
    let mut d = doc(json!(null));
    d["sections"][0]["blocks"][0]["style"] = json!({"columns": {"base": "1", "tablet": "2"}});
    let html = setup(d).await.html().await;
    assert!(!html.contains("data-flow"), "{html}");
    assert!(!page_style(&html).contains("order:-"), "no flow rules");
}

#[tokio::test]
async fn flow_is_a_style_of_a_grid_only() {
    let t = setup(doc(json!({"base": "reverse"}))).await;
    let bad = json!({"slug": "b", "title": "t", "published": true, "doc": {"sections": [{"blocks": [{
        "id": "s", "type": "stack", "props": {}, "style": {"flow": {"base": "reverse"}}, "children": []}]}]}});
    let r = t
        .state
        .commands
        .run(&t.admin, "page.create", json!({"data": bad}))
        .await;
    assert!(r.is_err(), "a stack takes no flow");
}
