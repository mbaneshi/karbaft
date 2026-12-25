//! A payment section must not decide the brand: a site with a folder of its
//! own and `[zarinpal]` still shows its own. A file of its own: the brand is
//! kept for the life of the process.

use axum::{body::Body, http::Request};
use http_body_util::BodyExt;
use karb_core::config::{Config, ZarinpalConfig};
use karb_server::app::build_app;
use tower::ServiceExt;

#[tokio::test]
async fn a_payment_section_keeps_the_sites_own_brand() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir(dir.path().join("brand")).unwrap();
    std::fs::write(
        dir.path().join("brand/brand.toml"),
        "name = \"Encadeiateia\"\n",
    )
    .unwrap();
    let mut config = Config::minimal(dir.path());
    let zarinpal: ZarinpalConfig = toml::from_str("merchant = \"test-merchant\"").unwrap();
    config.zarinpal = Some(zarinpal);
    let (app, _) = build_app(config).await.unwrap();
    for uri in ["/", "/admin/manifest.webmanifest"] {
        let request = Request::get(uri).body(Body::empty()).unwrap();
        let body = app.clone().oneshot(request).await.unwrap().into_body();
        let text =
            String::from_utf8_lossy(&body.collect().await.unwrap().to_bytes()).to_lowercase();
        for word in ["karbaft", "کاربافت", "mbaneshi"] {
            assert!(!text.contains(word), "{uri} says {word}: {text}");
        }
    }
}
