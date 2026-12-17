//! The theme's look on the public page: nothing for `classic` (a site that
//! never chose one renders exactly as before), the id on `<html>` otherwise.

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

struct T {
    app: Router,
    state: AppState,
    admin: Ctx,
    _dir: tempfile::TempDir,
}

async fn setup() -> T {
    let dir = tempfile::tempdir().unwrap();
    let mut modules: Vec<Box<dyn Module>> = vec![Box::new(SiteModule)];
    modules.extend(karb_modules::all());
    let caps = Capabilities::default().with_messenger(Arc::new(FakeMessenger::default()));
    let (app, state) = build_app_with(Config::minimal(dir.path()), modules, caps).await.unwrap();
    let admin = Ctx::system(create_user(&state.pool, "admin", "pw-123456", "admin").await.unwrap());
    let page = json!({"slug": "a", "title": "t", "published": true, "doc": {"sections": []}});
    state.commands.run(&admin, "page.create", json!({"data": page})).await.unwrap();
    T { app, state, admin, _dir: dir }
}

impl T {
    async fn set_look(&self, look: Option<&str>) {
        let mut theme = json!({"preset": "orosi", "primary": "#16235A", "accent": "#C8553D", "type_pair": "vazirmatn",
            "roundness": "soft", "density": "comfortable", "motion": "subtle", "derivation_version": 1});
        if let Some(l) = look {
            theme["look"] = json!(l);
        }
        let input = json!({"group": "theme", "value": theme, "version": 0});
        self.state.commands.run(&self.admin, "settings.update", input).await.unwrap();
    }

    async fn html(&self) -> String {
        let mut req = Request::builder().uri("/a").body(Body::empty()).unwrap();
        req.extensions_mut().insert(ConnectInfo("127.0.0.1:1".parse::<SocketAddr>().unwrap()));
        let res = self.app.clone().oneshot(req).await.unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        String::from_utf8(res.into_body().collect().await.unwrap().to_bytes().to_vec()).unwrap()
    }
}

#[tokio::test]
async fn classic_and_a_site_that_never_chose_render_without_a_look() {
    let t = setup().await;
    let never = t.html().await;
    assert!(never.contains("<html lang=\"fa\" dir=\"rtl\">") && !never.contains("data-look"), "{}", &never[..200]);
    t.set_look(Some("classic")).await;
    assert_eq!(t.html().await, never);
}

#[tokio::test]
async fn a_chosen_look_is_on_the_html_element() {
    let t = setup().await;
    t.set_look(Some("orosi")).await;
    let html = t.html().await;
    assert!(html.contains("<html lang=\"fa\" dir=\"rtl\" data-look=\"orosi\">"), "{}", &html[..200]);
    let _: Value = json!(null);
}
