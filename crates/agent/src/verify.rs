//! Signed-request verification, as one axum middleware.
//!
//! Order (each step cheaper than the next, and nothing is remembered for a
//! request that fails):
//! 1. body cap (64 KiB, 413) and `..` in the path (404);
//! 2. parse the signed headers;
//! 3. timestamp within ±60 s of the agent clock;
//! 4. Ed25519 signature over this agent's host id, method, path (with query),
//!    body hash, timestamp, nonce (a request signed for another host fails here);
//! 5. only then the nonce goes into the replay cache; a nonce seen before is refused.
//!
//! Every auth failure is a bare 401 with an empty body. Header values are
//! never logged: a log line carries the path, the outcome and, once the
//! signature has verified, the key id.

use crate::AgentState;
use axum::body::{Body, Bytes};
use axum::extract::{FromRequest, Request, State};
use axum::http::StatusCode;
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use karb_fleet_proto::SignedHeaders;
use std::collections::HashMap;

/// Largest accepted request body.
pub const BODY_LIMIT: usize = 64 * 1024;
/// Accepted clock difference between the control room and the agent.
pub const WINDOW_SECS: u64 = 60;
/// A nonce is remembered this long (twice the window, so a replay of a
/// forgotten nonce is already outside the window).
pub const NONCE_TTL_SECS: i64 = 120;
/// Most nonces remembered at once; when full (after pruning), requests are
/// refused until entries age out.
pub const NONCE_CAP: usize = 10_000;

/// Nonces of verified requests, keyed to their request timestamp.
#[derive(Debug)]
pub struct NonceCache {
    seen: HashMap<String, i64>,
    cap: usize,
}

impl Default for NonceCache {
    fn default() -> Self {
        NonceCache::new(NONCE_CAP)
    }
}

impl NonceCache {
    pub fn new(cap: usize) -> NonceCache {
        NonceCache {
            seen: HashMap::new(),
            cap,
        }
    }

    /// Record `nonce`. False when it was seen before or the cache is full.
    pub fn insert(&mut self, nonce: &str, timestamp: i64, now: i64) -> bool {
        self.seen
            .retain(|_, ts| now.saturating_sub(*ts) <= NONCE_TTL_SECS);
        if self.seen.contains_key(nonce) || self.seen.len() >= self.cap {
            return false;
        }
        self.seen.insert(nonce.to_string(), timestamp);
        true
    }

    pub fn len(&self) -> usize {
        self.seen.len()
    }

    pub fn is_empty(&self) -> bool {
        self.seen.is_empty()
    }
}

fn unauthorized(path: &str, reason: &'static str) -> Response {
    tracing::warn!(path, outcome = "unauthorized", reason, "request refused");
    StatusCode::UNAUTHORIZED.into_response()
}

pub async fn layer(State(st): State<AgentState>, req: Request, next: Next) -> Response {
    let (parts, body) = req.into_parts();
    let path = parts.uri.path().to_string();

    // 1. Size cap: `Bytes` honours the router's `DefaultBodyLimit` (413).
    let body = match Bytes::from_request(Request::from_parts(parts.clone(), body), &()).await {
        Ok(b) => b,
        Err(rejection) => {
            let resp = rejection.into_response();
            tracing::warn!(
                path,
                outcome = "body_rejected",
                status = resp.status().as_u16()
            );
            return resp;
        }
    };
    if path.contains("..") {
        tracing::warn!(path, outcome = "not_found", "dot-dot path");
        return StatusCode::NOT_FOUND.into_response();
    }

    // 2. Headers.
    let Ok(h) = SignedHeaders::from_headers(&parts.headers) else {
        return unauthorized(&path, "headers");
    };

    // 3. Time window.
    let now = (st.clock)();
    if now.abs_diff(h.timestamp) > WINDOW_SECS {
        return unauthorized(&path, "window");
    }

    // 4. Signature. The query (if any) is signed too, so none can be added.
    let signed_path = parts
        .uri
        .path_and_query()
        .map(|p| p.as_str())
        .unwrap_or(&path);
    if karb_fleet_proto::verify(
        &st.keys,
        &st.cfg.host_id,
        parts.method.as_str(),
        signed_path,
        &body,
        &h,
    )
    .is_err()
    {
        return unauthorized(&path, "signature");
    }

    // 5. Replay, only for a verified request.
    let fresh = {
        let mut cache = st.nonces.lock().unwrap_or_else(|e| e.into_inner());
        cache.insert(&h.nonce, h.timestamp, now)
    };
    if !fresh {
        return unauthorized(&path, "nonce");
    }

    let resp = next.run(Request::from_parts(parts, Body::from(body))).await;
    tracing::info!(
        key_id = %h.key_id,
        path,
        outcome = "answered",
        status = resp.status().as_u16(),
        "request"
    );
    resp
}

#[cfg(test)]
mod tests {
    use super::*;

    const N1: &str = "00000000000000000000000000000001";
    const N2: &str = "00000000000000000000000000000002";

    #[test]
    fn duplicate_nonce_is_refused() {
        let mut c = NonceCache::default();
        assert!(c.insert(N1, 1000, 1000));
        assert!(!c.insert(N1, 1000, 1001));
    }

    #[test]
    fn old_entries_are_pruned() {
        let mut c = NonceCache::default();
        assert!(c.insert(N1, 1000, 1000));
        assert!(c.insert(N2, 1121, 1121));
        assert_eq!(c.len(), 1, "the 121 s old entry is gone");
        assert!(c.insert(N1, 1121, 1121));
    }

    #[test]
    fn future_entries_are_kept() {
        let mut c = NonceCache::default();
        assert!(c.insert(N1, 1060, 1000));
        assert!(!c.insert(N1, 1060, 1179));
    }

    #[test]
    fn full_cache_refuses_until_entries_age_out() {
        let mut c = NonceCache::new(2);
        assert!(c.insert("a", 1000, 1000));
        assert!(c.insert("b", 1000, 1000));
        assert!(!c.insert("c", 1000, 1000));
        assert!(c.insert("c", 1200, 1200));
        assert_eq!(c.len(), 1);
    }
}
