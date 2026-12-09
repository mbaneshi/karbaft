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
    let config = Config::minimal(dir.path());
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

#[tokio::test]
async fn admin_serves_manifest_and_icons_with_types() {
    let (app, _d) = setup().await;
    let res = get(&app, "/admin/manifest.webmanifest").await;
    assert_eq!(res.status(), StatusCode::OK);
    let ct = res.headers()[header::CONTENT_TYPE]
        .to_str()
        .unwrap()
        .to_owned();
    assert!(ct.contains("json"), "manifest content type {ct}");
    let manifest: serde_json::Value = serde_json::from_str(&text(res).await).unwrap();
    assert_eq!(manifest["start_url"], "/admin/");
    assert_eq!(manifest["scope"], "/admin/");
    for icon in manifest["icons"].as_array().unwrap() {
        let src = icon["src"].as_str().unwrap();
        let res = get(&app, src).await;
        assert_eq!(res.status(), StatusCode::OK, "{src}");
        assert_eq!(res.headers()[header::CONTENT_TYPE], "image/png", "{src}");
    }
    let res = get(&app, "/admin/favicon.svg").await;
    assert_eq!(res.status(), StatusCode::OK);
    assert_eq!(res.headers()[header::CONTENT_TYPE], "image/svg+xml");
    let res = get(&app, "/admin/icons/icon-192.png").await;
    assert_eq!(res.headers()[header::CONTENT_TYPE], "image/png");
    let res = get(&app, "/admin/icons/x.png").await;
    assert_eq!(res.status(), StatusCode::NOT_FOUND);
    let shell = text(get(&app, "/admin/").await).await;
    assert!(
        shell.contains("rel=\"manifest\""),
        "shell links the manifest"
    );
}
