//! A site of the foreign lane with no brand folder shows no name, no logo and
//! no credit. A file of its own: the brand is kept for the life of the
//! process.

use axum::{body::Body, http::Request, http::StatusCode};
use http_body_util::BodyExt;
use karb_core::{
    capability::Capabilities,
    config::{Config, Lane},
    module::Module,
};
use karb_server::app::build_app_with;
use karb_site::SiteModule;
use tower::ServiceExt;

#[tokio::test]
async fn a_foreign_site_without_a_folder_is_neutral() {
    let dir = tempfile::tempdir().unwrap();
    let mut config = Config::minimal(dir.path());
    config.lane = Lane::Foreign;
    let modules: Vec<Box<dyn Module>> = vec![Box::new(SiteModule)];
    let (app, _) = build_app_with(config, modules, Capabilities::default())
        .await
        .unwrap();
    let get = async |uri: &str| {
        let request = Request::get(uri).body(Body::empty()).unwrap();
        let (parts, body) = app.clone().oneshot(request).await.unwrap().into_parts();
        let body = body.collect().await.unwrap().to_bytes();
        (parts.status, String::from_utf8_lossy(&body).to_lowercase())
    };

    let (_, home) = get("/").await;
    assert!(!home.contains("class=\"footer-credit\""), "{home}");
    assert!(!home.contains("apple-touch-icon.png"), "{home}");
    let (_, manifest) = get("/admin/manifest.webmanifest").await;
    assert!(!manifest.contains("short_name"), "{manifest}");
    for uri in ["/", "/admin/favicon.svg", "/admin/manifest.webmanifest"] {
        let (status, body) = get(uri).await;
        assert_eq!(status, StatusCode::OK, "{uri}");
        for word in ["karbaft", "کاربافت", "mbaneshi", "encadeia"] {
            assert!(!body.contains(word), "{uri} says {word}: {body}");
        }
    }
    let (_, css) = get("/admin/brand.css").await;
    assert!(!css.contains("--color"), "{css}");
    let (_, icon) = get("/admin/favicon.svg").await;
    assert!(icon.contains("></text>"), "{icon}");
    let (status, _) = get("/admin/icons/icon-192.png").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let (status, _) = get("/whats-new").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}
