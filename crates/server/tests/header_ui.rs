use axum::Router;
use axum::body::Body;
use axum::extract::ConnectInfo;
use axum::http::{Request, StatusCode};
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

async fn setup() -> (Router, AppState, Ctx, tempfile::TempDir) {
    let dir = tempfile::tempdir().unwrap();
    let modules: Vec<Box<dyn Module>> = vec![Box::new(SiteModule)];
    let caps = Capabilities::default().with_messenger(Arc::new(FakeMessenger::default()));
    let (app, state) = build_app_with(Config::minimal(dir.path()), modules, caps)
        .await
        .unwrap();
    // Made at run time: nothing secret is written in the source.
    let password = format!("p{}-long-enough", std::process::id());
    let admin = Ctx::system(
        create_user(&state.pool, "admin", &password, "admin")
            .await
            .unwrap(),
    );
    (app, state, admin, dir)
}

async fn save(state: &AppState, admin: &Ctx, group: &str, value: Value, version: i64) {
    let input = json!({"group": group, "value": value, "version": version});
    state
        .commands
        .run(admin, "settings.update", input)
        .await
        .unwrap_or_else(|e| panic!("{group}: {e:?}"));
}

async fn home(app: &Router) -> String {
    let mut req = Request::builder().uri("/").body(Body::empty()).unwrap();
    req.extensions_mut()
        .insert(ConnectInfo("127.0.0.1:1".parse::<SocketAddr>().unwrap()));
    let res = app.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let body = res.into_body().collect().await.unwrap().to_bytes();
    String::from_utf8(body.to_vec()).unwrap()
}

#[tokio::test]
async fn a_header_that_stays_writes_its_rule_and_a_site_without_it_gets_todays_bytes() {
    let (app, state, admin, _d) = setup().await;
    let never = home(&app).await;
    assert!(!never.contains("data-stay") && !never.contains("scroll-padding-block-start:6rem"));
    save(&state, &admin, "header", json!({"stay": true}), 0).await;
    let on = home(&app).await;
    assert!(
        on.contains("<nav class=\"site-nav\" data-stay aria-label="),
        "{on}"
    );
    assert!(
        on.contains("@media (min-width:40rem) and (min-height:40rem){.site-nav[data-stay]{position:sticky;inset-block-start:0;z-index:10}html:has(.site-nav[data-stay]){scroll-padding-block-start:6rem;--stay-offset:6rem}"),
        "{on}"
    );
    // Set back, the page is byte for byte what it was.
    save(&state, &admin, "header", json!({"stay": false}), 1).await;
    assert_eq!(home(&app).await, never);
}

/// The folded menu and the centred header carry the mark too.
#[tokio::test]
async fn every_shape_of_the_header_carries_the_mark() {
    let (app, state, admin, _d) = setup().await;
    save(&state, &admin, "header", json!({"stay": true}), 0).await;
    let menu = json!([{"label": "خدمات", "href": "/services"}]);
    for (version, variant) in [(0, "bar"), (1, "centered")] {
        save(
            &state,
            &admin,
            "chrome",
            json!({"header_variant": variant, "menu": menu}),
            version,
        )
        .await;
        let plain = home(&app).await;
        assert!(
            plain.contains(" data-stay aria-label="),
            "{variant}: {plain}"
        );
    }
    save(&state, &admin, "phone", json!({"fold_menu": true}), 0).await;
    let folded = home(&app).await;
    assert!(
        folded.contains("data-fold data-stay aria-label="),
        "{folded}"
    );
}
