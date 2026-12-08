//! `POST /a/e`: the beacon. Same origin only, no sign-in, no cookie. The
//! body is a small JSON object sent with `navigator.sendBeacon` by the
//! inline script (`themes/default/bazdid.html`):
//!
//! ```json
//! {"p": "/path", "s": 12, "f": 1, "w": 390, "c": [["l", "/contact"], ["b", "ارسال"], ["t", "call"]]}
//! ```
//!
//! `p` page path, `s` seconds visible since the last beacon, `f` first beacon
//! of the page view (carries `w`, the viewport width), `c` clicks as
//! `[kind, target]` with kind `l` link, `b` button, `t` a `data-track` name.
//! Answers 204 (also when ignored: bots), 400 malformed, 403 cross-origin,
//! 413 over [`BODY_LIMIT`], 429 over the per-address rate.

use super::Beacon;
use crate::analytics::normalize_path;
use crate::api::bazdid::{CLICK_LABEL_MAX, ClickKind};
use crate::app::AppState;
use crate::forms::{ClientKey, RateLimiter};
use axum::{
    Router,
    body::Bytes,
    extract::{DefaultBodyLimit, State},
    http::{HeaderMap, StatusCode, Uri, header},
    routing::post,
};
use serde::Deserialize;

/// Bodies above this are refused with 413.
pub const BODY_LIMIT: usize = 2 * 1024;
/// Clicks taken from one beacon; the rest are ignored.
pub const MAX_CLICKS: usize = 20;

/// Beacons per client address: 60 a minute (a page sends one or two).
pub fn limiter() -> RateLimiter {
    RateLimiter::new(60, chrono::Duration::minutes(1), 10_000)
}

pub fn routes() -> Router<AppState> {
    Router::new().route(
        "/a/e",
        post(receive).layer(DefaultBodyLimit::max(BODY_LIMIT)),
    )
}

/// `Sec-GPC: 1` or `DNT: 1`: the visitor asked not to be tracked.
pub fn private(headers: &HeaderMap) -> bool {
    ["sec-gpc", "dnt"]
        .iter()
        .any(|h| headers.get(*h).and_then(|v| v.to_str().ok()).map(str::trim) == Some("1"))
}

fn same_origin(headers: &HeaderMap) -> bool {
    if let Some(site) = headers.get("sec-fetch-site") {
        return matches!(site.to_str(), Ok("same-origin"));
    }
    let Some(origin) = headers.get(header::ORIGIN) else {
        return true;
    };
    let host = headers
        .get(header::HOST)
        .and_then(|h| h.to_str().ok())
        .map(str::to_ascii_lowercase);
    let origin = origin
        .to_str()
        .ok()
        .and_then(|o| o.parse::<Uri>().ok())
        .and_then(|u| u.authority().map(|a| a.as_str().to_ascii_lowercase()));
    matches!((origin, host), (Some(o), Some(h)) if o == h)
}

#[derive(Deserialize)]
struct Payload {
    p: String,
    #[serde(default)]
    s: f64,
    #[serde(default)]
    f: Option<serde_json::Value>,
    #[serde(default)]
    w: Option<f64>,
    #[serde(default)]
    c: Vec<(String, String)>,
}

/// Validates a body into a [`Beacon`]; `None` when malformed.
pub fn parse(body: &[u8]) -> Option<Beacon> {
    let p: Payload = serde_json::from_slice(body).ok()?;
    if !p.p.starts_with('/') || !p.s.is_finite() || p.s < 0.0 {
        return None;
    }
    let first = matches!(p.f, Some(serde_json::Value::Bool(true)))
        || p.f.as_ref().and_then(|v| v.as_i64()) == Some(1);
    let clicks =
        p.c.into_iter()
            .take(MAX_CLICKS)
            .filter_map(|(k, t)| {
                let kind = match k.as_str() {
                    "l" => ClickKind::Link,
                    "b" => ClickKind::Button,
                    "t" => ClickKind::Tracked,
                    _ => return None,
                };
                let t = match kind {
                    ClickKind::Link if t.starts_with('/') => normalize_path(&t),
                    _ => super::label(&t, CLICK_LABEL_MAX),
                };
                (!t.is_empty()).then_some((kind, t))
            })
            .collect();
    Some(Beacon {
        path: normalize_path(&p.p),
        seconds: p.s.min(f64::from(super::MAX_BEACON_SECONDS)) as u32,
        first,
        width: p
            .w
            .filter(|w| w.is_finite() && *w >= 0.0)
            .map(|w| w.min(100_000.0) as u32),
        clicks,
    })
}

async fn receive(
    State(state): State<AppState>,
    ClientKey(client): ClientKey,
    headers: HeaderMap,
    body: Bytes,
) -> StatusCode {
    if !same_origin(&headers) {
        return StatusCode::FORBIDDEN;
    }
    let now = state.clock.now();
    if !state.bazdid.limiter.allow(&client, now) {
        return StatusCode::TOO_MANY_REQUESTS;
    }
    let ua = headers
        .get(header::USER_AGENT)
        .and_then(|v| v.to_str().ok());
    if crate::analytics::is_bot(ua) {
        return StatusCode::NO_CONTENT;
    }
    let Some(b) = parse(&body) else {
        return StatusCode::BAD_REQUEST;
    };
    state.bazdid.beacon(&b, ua, &client, private(&headers), now);
    StatusCode::NO_CONTENT
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_and_cleans() {
        let b = parse(
            br#"{"p":"/a/?x=1","s":12.6,"f":1,"w":390,"c":[["l","/contact/?q=secret"],["b","  send\n now "],["t","call"],["x","nope"],["l","t.me"]]}"#,
        )
        .unwrap();
        assert_eq!(b.path, "/a");
        assert_eq!(b.seconds, 12);
        assert!(b.first);
        assert_eq!(b.width, Some(390));
        assert_eq!(
            b.clicks,
            vec![
                (ClickKind::Link, "/contact".to_owned()),
                (ClickKind::Button, "send now".to_owned()),
                (ClickKind::Tracked, "call".to_owned()),
                (ClickKind::Link, "t.me".to_owned()),
            ]
        );
    }

    #[test]
    fn refuses_malformed() {
        for body in [
            &b"not json"[..],
            br#"{"s":1}"#,
            br#"{"p":"http://x/","s":1}"#,
            br#"{"p":"/","s":-1}"#,
        ] {
            assert!(parse(body).is_none(), "{}", String::from_utf8_lossy(body));
        }
        let b = parse(br#"{"p":"/","s":99999999}"#).unwrap();
        assert_eq!(b.seconds, super::super::MAX_BEACON_SECONDS);
    }

    #[test]
    fn privacy_headers() {
        let mut h = HeaderMap::new();
        assert!(!private(&h));
        h.insert("dnt", "1".parse().unwrap());
        assert!(private(&h));
        let mut h = HeaderMap::new();
        h.insert("sec-gpc", "1".parse().unwrap());
        assert!(private(&h));
        h.insert("sec-gpc", "0".parse().unwrap());
        assert!(!private(&h));
    }
}
