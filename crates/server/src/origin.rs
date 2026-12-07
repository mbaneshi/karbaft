//! H0-11 (invariant K15): mutating `/v1` requests are accepted only from the
//! same origin.
//!
//! `SameSite=Lax` cookies do not separate sibling subdomains
//! (`biz-a.karbaft.ir` and `biz-b.karbaft.ir` are one "site"), and several
//! routes (changeset approve/reject, logout) take no body, so a plain HTML
//! form could trigger them. Rules, in order:
//! 1. reads (GET, HEAD, OPTIONS) pass;
//! 2. `Sec-Fetch-Site` present → only `same-origin` or `none` pass;
//! 3. else `Origin` present → its host[:port] must equal `Host`;
//! 4. neither header → pass: a non-browser client (CLI, script). Browsers
//!    send at least one of them on every mutating request.

use crate::problem::Problem;
use axum::{
    extract::Request,
    http::{HeaderMap, Method, Uri, header},
    middleware::Next,
    response::{IntoResponse, Response},
};

pub async fn same_origin(req: Request, next: Next) -> Response {
    if allowed(req.method(), req.headers()) {
        next.run(req).await
    } else {
        Problem::cross_origin().into_response()
    }
}

fn allowed(method: &Method, headers: &HeaderMap) -> bool {
    if matches!(*method, Method::GET | Method::HEAD | Method::OPTIONS) {
        return true;
    }
    if let Some(site) = headers.get("sec-fetch-site") {
        return matches!(site.to_str(), Ok("same-origin" | "none"));
    }
    match headers.get(header::ORIGIN) {
        None => true,
        Some(origin) => {
            let host = headers.get(header::HOST).and_then(|h| h.to_str().ok());
            let origin_authority = origin
                .to_str()
                .ok()
                .and_then(|o| o.parse::<Uri>().ok())
                .and_then(|u| u.authority().map(|a| a.as_str().to_ascii_lowercase()));
            match (origin_authority, host) {
                (Some(o), Some(h)) => o == h.to_ascii_lowercase(),
                _ => false,
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::http::HeaderValue;

    fn h(pairs: &[(&'static str, &'static str)]) -> HeaderMap {
        let mut m = HeaderMap::new();
        for (k, v) in pairs {
            m.insert(*k, HeaderValue::from_static(v));
        }
        m
    }

    #[test]
    fn rules() {
        let post = Method::POST;
        assert!(allowed(
            &Method::GET,
            &h(&[("sec-fetch-site", "cross-site")])
        ));
        assert!(allowed(&post, &h(&[])));
        assert!(allowed(&post, &h(&[("sec-fetch-site", "same-origin")])));
        assert!(allowed(&post, &h(&[("sec-fetch-site", "none")])));
        assert!(!allowed(&post, &h(&[("sec-fetch-site", "same-site")])));
        assert!(!allowed(&post, &h(&[("sec-fetch-site", "cross-site")])));
        let host = ("host", "a.karbaft.ir:8080");
        assert!(allowed(
            &post,
            &h(&[host, ("origin", "https://A.karbaft.ir:8080")])
        ));
        assert!(!allowed(
            &post,
            &h(&[host, ("origin", "https://a.karbaft.ir")])
        ));
        assert!(!allowed(
            &post,
            &h(&[host, ("origin", "https://b.karbaft.ir:8080")])
        ));
        assert!(!allowed(&post, &h(&[host, ("origin", "null")])));
        assert!(!allowed(&post, &h(&[("origin", "https://a.karbaft.ir")])));
    }
}
