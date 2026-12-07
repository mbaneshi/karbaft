use axum::{
    Router,
    body::Body,
    http::{Request, Response, StatusCode, header},
};
use ground_core::config::Config;
use ground_server::app::build_app;
use http_body_util::BodyExt;
use tower::ServiceExt;

async fn setup() -> (Router, tempfile::TempDir) {
    let dir = tempfile::tempdir().unwrap();
    let config = Config {
        data_dir: dir.path().to_path_buf(),
        bind: "127.0.0.1:0".parse().unwrap(),
        base_url: "http://127.0.0.1/".parse().unwrap(),
        key_file: None,
        timezone: "Asia/Tehran".into(),
        bale: None,
        ai: vec![],
        sms: vec![],
        trust_proxy: false,
        zibal: None,
        wallet: None,
    };
    let (app, _state) = build_app(config).await.unwrap();
    (app, dir)
}

async fn get(app: &Router, uri: &str) -> Response<Body> {
    app.clone()
        .oneshot(Request::get(uri).body(Body::empty()).unwrap())
        .await
        .unwrap()
}

async fn text(res: Response<Body>) -> String {
    String::from_utf8(res.into_body().collect().await.unwrap().to_bytes().to_vec()).unwrap()
}

#[tokio::test]
async fn admin_root_serves_rtl_shell() {
    let (app, _d) = setup().await;
    let res = get(&app, "/admin/").await;
    assert_eq!(res.status(), StatusCode::OK);
    assert!(
        res.headers()[header::CONTENT_TYPE]
            .to_str()
            .unwrap()
            .starts_with("text/html")
    );
    assert_eq!(res.headers()["x-content-type-options"], "nosniff");
    assert_eq!(res.headers()["x-frame-options"], "DENY");
    assert_eq!(
        res.headers()["content-security-policy"],
        "frame-ancestors 'none'"
    );
    assert!(text(res).await.contains("dir=\"rtl\""));
}

#[tokio::test]
async fn admin_spa_route_falls_back_to_index() {
    let (app, _d) = setup().await;
    let index = text(get(&app, "/admin/").await).await;
    let res = get(&app, "/admin/settings/site").await;
    assert_eq!(res.status(), StatusCode::OK);
    assert_eq!(text(res).await, index);
}

#[tokio::test]
async fn admin_without_slash_redirects() {
    let (app, _d) = setup().await;
    let res = get(&app, "/admin").await;
    assert_eq!(res.status(), StatusCode::PERMANENT_REDIRECT);
    assert_eq!(res.headers()[header::LOCATION], "/admin/");
}

#[tokio::test]
async fn admin_serves_font_with_mime() {
    let (app, _d) = setup().await;
    let res = get(&app, "/admin/fonts/Vazirmatn.woff2").await;
    assert_eq!(res.status(), StatusCode::OK);
    assert_eq!(res.headers()[header::CONTENT_TYPE], "font/woff2");
}

#[tokio::test]
async fn admin_missing_asset_is_404_not_index() {
    let (app, _d) = setup().await;
    let res = get(&app, "/admin/_app/does-not-exist.js").await;
    assert_eq!(res.status(), StatusCode::NOT_FOUND);
}
