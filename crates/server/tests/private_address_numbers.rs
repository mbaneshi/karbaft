//! The visit numbers keep a module's private address as its pattern, never the
//! key in it: from a page's beacon, where the page and its links are named by
//! the browser, and from a counted view.

use axum::extract::FromRequestParts;
use axum::{
    Router,
    body::Body,
    http::{Request, StatusCode, header},
};
use karb_core::{
    config::Config,
    module::{Capabilities, Module, ModuleBuilder},
    sdk::{Address, Answer, Refuse, Who, async_trait, json},
    site::SiteModule,
};
use karb_server::app::build_app_with;
use tower::ServiceExt;

const UA: &str =
    "Mozilla/5.0 (Linux; Android 14) AppleWebKit/537.36 Chrome/126.0 Mobile Safari/537.36";

struct Held;

#[async_trait]
impl Address for Held {
    fn path(&self) -> &'static str {
        "/held/{key}/of/{n}"
    }
    fn who(&self) -> Who {
        Who::Visitor("held:see")
    }
    fn private(&self) -> bool {
        true
    }
    async fn answer(&self, _: karb_core::sdk::Request) -> Result<Answer, Refuse> {
        Err(Refuse::NotFound)
    }
}

struct Holds;

impl Module for Holds {
    fn manifest(&self) -> &'static str {
        "id = \"holds\"\nversion = \"0.1.0\"\nlabel = \"x\"\nkernel = \">=0.1\"\n"
    }
    fn register(&self, m: &mut ModuleBuilder) {
        m.address(Held);
    }
}

async fn beacon(app: &Router, body: serde_json::Value) {
    let req = Request::post("/a/e")
        .header(header::USER_AGENT, UA)
        .header(header::HOST, "example.ir")
        .header("sec-fetch-site", "same-origin")
        .body(Body::from(body.to_string()))
        .unwrap();
    let res = app.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::NO_CONTENT);
}

#[tokio::test]
async fn a_key_in_a_private_address_is_never_stored() {
    let dir = tempfile::tempdir().unwrap();
    let modules: Vec<Box<dyn Module>> = vec![Box::new(SiteModule), Box::new(Holds)];
    let config = Config::minimal(dir.path());
    let (app, state) = build_app_with(config, modules, Capabilities::default())
        .await
        .unwrap();
    let pattern = "/held/{key}/of/{n}";
    beacon(
        &app,
        json!({"p": "/held/S3CRET/of/2/?sent=S3CRET", "s": 5, "f": 1, "c": [
            ["l", "/held/S3CRET/of/3#S3CRET"], ["l", "/en/held/S3CRET/of/4"], ["l", "/held/open"]]}),
    )
    .await;
    // A view, as a page's handler counts it.
    let view = Request::get("/held/S3CRET/of/7?x=S3CRET")
        .header(header::USER_AGENT, UA)
        .header(header::HOST, "example.ir")
        .body(())
        .unwrap();
    let (mut parts, ()) = view.into_parts();
    let visit = karb_visits::analytics::Visit::from_request_parts(&mut parts, &state).await;
    let now = state.clock.now();
    visit.unwrap().count(&state.analytics, &state.bazdid, now);

    state.analytics.flush(&state.pool).await.unwrap();
    state.bazdid.flush(&state.pool, now).await.unwrap();
    let texts = async |sql: &'static str| -> Vec<String> {
        let found = sqlx::query_scalar(sql).fetch_all(&state.pool).await;
        found.unwrap()
    };
    assert_eq!(texts("SELECT path FROM pageview_daily").await, [pattern]);
    assert_eq!(texts("SELECT path FROM visit_daily_page").await, [pattern]);
    assert_eq!(
        texts("SELECT target FROM visit_daily_click ORDER BY target").await,
        [
            format!("/en{pattern}"),
            "/held/open".to_owned(),
            pattern.to_owned()
        ]
    );
    let entry = texts("SELECT entry_path || exit_path || paths FROM visit_session").await;
    assert!(entry.iter().all(|p| !p.contains("S3CRET")), "{entry:?}");
}
