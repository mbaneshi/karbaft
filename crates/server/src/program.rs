//! The mark of the program on every `/v1` answer (`x-karb-program`): a
//! dashboard left open across an upgrade sees it change and says so. A digest,
//! because the release itself is told only to people who are signed in.
use axum::{
    extract::Request,
    http::{HeaderName, HeaderValue},
    middleware::Next,
    response::Response,
};
use sha2::{Digest, Sha256};
use std::sync::LazyLock;

const HEADER: HeaderName = HeaderName::from_static("x-karb-program");

static MARK: LazyLock<HeaderValue> = LazyLock::new(|| {
    let mark = mark_of(crate::api::site::VERSION, crate::api::site::BUILD);
    HeaderValue::from_str(&mark).expect("hex is a header value")
});

/// Twelve hex digits for one release and build.
pub fn mark_of(version: &str, build: &str) -> String {
    let digest = Sha256::digest(format!("{version}\n{build}"));
    digest[..6].iter().map(|b| format!("{b:02x}")).collect()
}

pub async fn mark(req: Request, next: Next) -> Response {
    let api = req.uri().path().starts_with("/v1/");
    let mut res = next.run(req).await;
    if api {
        res.headers_mut().insert(HEADER, MARK.clone());
    }
    res
}
