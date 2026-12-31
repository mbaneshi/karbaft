//! Every `/v1` answer says which program gave it, so a dashboard left open
//! across an upgrade can tell; the mark does not spell the release.
use axum::{Router, body::Body, http::Request};
use karb_core::config::Config;
use karb_server::app::build_app;
use tower::ServiceExt;

async fn mark(app: &Router, uri: &str) -> Option<String> {
    let req = Request::builder().uri(uri).body(Body::empty()).unwrap();
    let res = app.clone().oneshot(req).await.unwrap();
    let value = res.headers().get("x-karb-program")?;
    Some(value.to_str().unwrap().to_owned())
}

#[tokio::test]
async fn every_api_answer_carries_the_same_mark_of_the_program() {
    let dir = tempfile::tempdir().unwrap();
    let (app, _state) = build_app(Config::minimal(dir.path())).await.unwrap();
    let signed_out = mark(&app, "/v1/auth/me").await.expect("a refusal has it");
    let gone = mark(&app, "/v1/no-such-address").await;
    assert_eq!(gone.as_deref(), Some(signed_out.as_str()));
    assert_eq!(signed_out.len(), 12, "{signed_out}");
    assert!(signed_out.bytes().all(|b| b.is_ascii_hexdigit()));
    assert!(!signed_out.contains(karb_server::api::site::VERSION));
    assert_eq!(mark(&app, "/healthz").await, None);
}

/// Another release, or another build of one, is another mark.
#[test]
fn the_mark_changes_with_the_program() {
    let of = karb_server::program::mark_of;
    assert_eq!(of("0.18.59", "abc"), of("0.18.59", "abc"));
    assert_ne!(of("0.18.59", "abc"), of("0.18.60", "abc"));
    assert_ne!(of("0.18.59", "abc"), of("0.18.59", "abd"));
}
