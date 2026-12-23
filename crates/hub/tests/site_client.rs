//! The site client against a tiny axum fake of the two bot routes.

use axum::{
    Router,
    body::Bytes,
    http::{HeaderMap, StatusCode, Uri},
    response::IntoResponse,
};
use karb_hub::config::SiteEntry;
use karb_hub::site::{FakeSite, HttpSite, SiteApi, SiteError};
use std::sync::{Arc, Mutex};
use std::time::Duration;

#[derive(Clone, Default)]
struct Seen(Arc<Mutex<Vec<(String, HeaderMap, String)>>>);

/// Serves every request with the scripted status and body, recording what
/// arrived. `delay` stalls the reply (timeout tests).
async fn spawn(
    status: u16,
    body: &'static str,
    delay: Duration,
) -> (HttpSite, Seen, tokio::task::JoinHandle<()>) {
    let seen = Seen::default();
    let s = seen.clone();
    let app = Router::new().fallback(move |uri: Uri, h: HeaderMap, b: Bytes| {
        let s = s.clone();
        async move {
            s.0.lock().unwrap().push((
                uri.path().to_string(),
                h,
                String::from_utf8_lossy(&b).into_owned(),
            ));
            tokio::time::sleep(delay).await;
            (
                StatusCode::from_u16(status).unwrap(),
                [("content-type", "application/problem+json")],
                body,
            )
                .into_response()
        }
    });
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let handle = tokio::spawn(async move {
        axum::serve(listener, app).await.unwrap();
    });
    let sites = [SiteEntry {
        id: "demo".into(),
        base_url: format!("http://{addr}/").parse().unwrap(),
    }];
    (
        HttpSite::new(&sites, Duration::from_millis(500)),
        seen,
        handle,
    )
}

async fn chat_err(status: u16, body: &'static str) -> SiteError {
    let (site, _, _h) = spawn(status, body, Duration::ZERO).await;
    site.chat("demo", "tok", "t1", None, "hi")
        .await
        .unwrap_err()
}

async fn redeem_err(status: u16, body: &'static str) -> SiteError {
    let (site, _, _h) = spawn(status, body, Duration::ZERO).await;
    site.redeem("demo", "demo-123456", "bale:7")
        .await
        .unwrap_err()
}

#[tokio::test]
async fn redeem_ok_and_request_shape() {
    let (site, seen, _h) = spawn(
        200,
        r#"{"token":"secret-tok","link_id":"l1","expires_at":"2030-01-01T00:00:00Z"}"#,
        Duration::ZERO,
    )
    .await;
    let r = site.redeem("demo", "demo-123456", "bale:7").await.unwrap();
    assert_eq!(r.token, "secret-tok");
    assert_eq!(r.link_id, "l1");
    let seen = seen.0.lock().unwrap();
    assert_eq!(seen[0].0, "/v1/bot/links/redeem");
    let v: serde_json::Value = serde_json::from_str(&seen[0].2).unwrap();
    assert_eq!(v["code"], "demo-123456");
    assert_eq!(v["external_ref"], "bale:7");
    assert!(!seen[0].1.contains_key("authorization"));
    assert!(!format!("{r:?}").contains("secret-tok"));
}

#[tokio::test]
async fn redeem_status_mapping() {
    assert_eq!(
        redeem_err(404, r#"{"code":"bot.invalid_code"}"#).await,
        SiteError::InvalidCode
    );
    assert_eq!(
        redeem_err(429, r#"{"code":"rate_limited"}"#).await,
        SiteError::RateLimited
    );
    assert_eq!(
        redeem_err(422, r#"{"code":"validation.failed"}"#).await,
        SiteError::Other
    );
    assert_eq!(redeem_err(503, "{}").await, SiteError::Unavailable);
    assert_eq!(redeem_err(418, "{}").await, SiteError::Other);
}

#[tokio::test]
async fn chat_ok_omits_conversation_id_when_none() {
    let (site, seen, _h) = spawn(
        200,
        r#"{"reply":"salam","conversation_id":"c9","changeset_id":null}"#,
        Duration::ZERO,
    )
    .await;
    let c = site.chat("demo", "tok", "t1", None, "hi").await.unwrap();
    assert_eq!(c.reply, "salam");
    assert_eq!(c.conversation_id, "c9");
    assert_eq!(c.changeset_id, None);
    assert_eq!(c.review_url, None);
    let seen = seen.0.lock().unwrap();
    assert_eq!(seen[0].0, "/v1/bot/chat");
    let v: serde_json::Value = serde_json::from_str(&seen[0].2).unwrap();
    assert!(v.get("conversation_id").is_none());
    assert_eq!(v["text"], "hi");
    assert_eq!(v["turn_ref"], "t1");
}

#[tokio::test]
async fn chat_sends_conversation_id_and_review_fields_parse() {
    let (site, seen, _h) = spawn(
        200,
        r#"{"reply":"r","conversation_id":"c1","changeset_id":"cs","review_url":"http://x/r"}"#,
        Duration::ZERO,
    )
    .await;
    let c = site
        .chat("demo", "tok", "t1", Some("c1"), "hi")
        .await
        .unwrap();
    assert_eq!(c.changeset_id.as_deref(), Some("cs"));
    assert_eq!(c.review_url.as_deref(), Some("http://x/r"));
    let v: serde_json::Value = serde_json::from_str(&seen.0.lock().unwrap()[0].2).unwrap();
    assert_eq!(v["conversation_id"], "c1");
}

#[tokio::test]
async fn agent_paused_has_its_own_message() {
    let got = chat_err(503, r#"{"code":"agent.paused"}"#).await;
    assert_eq!(got, SiteError::Paused);
    assert_ne!(
        karb_hub::texts::site_error(got),
        karb_hub::texts::site_error(SiteError::Unavailable)
    );
}

#[tokio::test]
async fn a_turn_stopped_half_way_says_it_is_unfinished_and_what_it_cost() {
    let body = r#"{"code":"agent.paused","unfinished":true,"charged_rial":12000}"#;
    let got = chat_err(503, body).await;
    let charged_rial = Some(12_000);
    assert_eq!(got, SiteError::Stopped { charged_rial });
    let text = karb_hub::texts::site_error(got);
    assert!(text.contains("کامل نشد"), "{text}");
    assert!(text.contains("۱۲٬۰۰۰ ریال"), "{text}");

    let got = chat_err(
        503,
        r#"{"code":"agent.paused","unfinished":true,"charged_rial":0}"#,
    )
    .await;
    let free = karb_hub::texts::site_error(got);
    assert!(free.contains("کامل نشد") && free.contains("چیزی"), "{free}");
    assert!(!free.contains("ریال"), "{free}");

    // The site could not read the charge: no number is given.
    let got = chat_err(503, r#"{"code":"agent.paused","unfinished":true}"#).await;
    assert_eq!(got, SiteError::Stopped { charged_rial: None });
    let unknown = karb_hub::texts::site_error(got);
    assert!(unknown.contains("کامل نشد"), "{unknown}");
    assert!(!unknown.contains("ریال"), "{unknown}");
}

#[tokio::test]
async fn chat_status_mapping() {
    assert_eq!(chat_err(401, "{}").await, SiteError::LinkRevoked);
    assert_eq!(
        chat_err(404, r#"{"code":"agent.conversation_not_found"}"#).await,
        SiteError::ConversationNotFound
    );
    assert_eq!(chat_err(404, "{}").await, SiteError::Other);
    assert_eq!(
        chat_err(409, r#"{"code":"agent.turn_in_progress"}"#).await,
        SiteError::TurnInProgress
    );
    assert_eq!(
        chat_err(409, r#"{"code":"wallet_required"}"#).await,
        SiteError::WalletRequired
    );
    // No AI provider configured on the site: the assistant is unavailable.
    assert_eq!(
        chat_err(409, r#"{"code":"capability.missing"}"#).await,
        SiteError::Unavailable
    );
    assert_eq!(
        chat_err(403, r#"{"code":"auth.forbidden"}"#).await,
        SiteError::Forbidden
    );
    // The site's own switch for AI: not a permission issue, not an outage.
    assert_eq!(
        chat_err(403, r#"{"code":"ai.off"}"#).await,
        SiteError::AiOff
    );
    assert_eq!(
        chat_err(503, r#"{"code":"ai.no_local_model"}"#).await,
        SiteError::NoLocalModel
    );
    // Any other 403 (e.g. a cross-origin refusal) is not a permission issue.
    assert_eq!(
        chat_err(403, r#"{"code":"request.cross_origin"}"#).await,
        SiteError::Other
    );
    assert_eq!(
        chat_err(401, r#"{"code":"auth.unauthenticated"}"#).await,
        SiteError::LinkRevoked
    );
    assert_eq!(
        chat_err(422, r#"{"code":"validation.failed"}"#).await,
        SiteError::Other
    );
    assert_eq!(chat_err(409, r#"{"code":"other"}"#).await, SiteError::Other);
    assert_eq!(chat_err(409, "not json").await, SiteError::Other);
    assert_eq!(
        chat_err(402, r#"{"code":"wallet.insufficient_funds"}"#).await,
        SiteError::InsufficientFunds
    );
    assert_eq!(chat_err(402, "{}").await, SiteError::InsufficientFunds);
    assert_eq!(chat_err(429, "{}").await, SiteError::RateLimited);
    assert_eq!(
        chat_err(503, r#"{"code":"agent.unavailable"}"#).await,
        SiteError::Unavailable
    );
    assert_eq!(chat_err(500, "{}").await, SiteError::Unavailable);
    assert_eq!(chat_err(418, "{}").await, SiteError::Other);
}

#[tokio::test]
async fn unparseable_ok_body_is_other() {
    let (site, _, _h) = spawn(200, "garbage", Duration::ZERO).await;
    assert_eq!(
        site.chat("demo", "t", "r", None, "x").await.unwrap_err(),
        SiteError::Other
    );
    assert_eq!(
        site.redeem("demo", "c", "e").await.unwrap_err(),
        SiteError::Other
    );
}

#[tokio::test]
async fn unknown_site_is_other() {
    let (site, seen, _h) = spawn(200, "{}", Duration::ZERO).await;
    assert_eq!(
        site.chat("nope", "t", "r", None, "x").await.unwrap_err(),
        SiteError::Other
    );
    assert_eq!(
        site.redeem("nope", "c", "e").await.unwrap_err(),
        SiteError::Other
    );
    assert!(seen.0.lock().unwrap().is_empty());
}

#[tokio::test]
async fn timeout_is_unavailable() {
    let (site, _, _h) = spawn(200, "{}", Duration::from_secs(3)).await;
    assert_eq!(
        site.chat("demo", "t", "r", None, "x").await.unwrap_err(),
        SiteError::Unavailable
    );
}

#[tokio::test]
async fn connect_error_is_unavailable() {
    let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let port = l.local_addr().unwrap().port();
    drop(l);
    let sites = [SiteEntry {
        id: "demo".into(),
        base_url: format!("http://127.0.0.1:{port}/").parse().unwrap(),
    }];
    let site = HttpSite::new(&sites, Duration::from_millis(500));
    assert_eq!(
        site.chat("demo", "t", "r", None, "x").await.unwrap_err(),
        SiteError::Unavailable
    );
}

#[tokio::test]
async fn redirects_are_not_followed() {
    let (site, _, _h) = spawn(302, "{}", Duration::ZERO).await;
    assert_eq!(
        site.chat("demo", "t", "r", None, "x").await.unwrap_err(),
        SiteError::Other
    );
}

#[tokio::test]
async fn request_has_no_origin_header_and_sends_bearer() {
    let (site, seen, _h) = spawn(
        200,
        r#"{"reply":"r","conversation_id":"c"}"#,
        Duration::ZERO,
    )
    .await;
    site.chat("demo", "tok-123", "t1", None, "hi")
        .await
        .unwrap();
    let seen = seen.0.lock().unwrap();
    let h = &seen[0].1;
    assert_eq!(h.get("authorization").unwrap(), "Bearer tok-123");
    assert!(!h.contains_key("origin"));
    assert!(!h.contains_key("sec-fetch-site"));
}

#[tokio::test]
async fn site_error_body_is_not_copied_into_errors() {
    let body = r#"{"code":"agent.unavailable","detail":"LEAKME-secret-detail","title":"LEAKME"}"#;
    for status in [400u16, 401, 402, 403, 404, 409, 422, 429, 500, 503] {
        let e = chat_err(status, body).await;
        let text = format!("{e} {e:?}");
        assert!(!text.contains("LEAKME"), "{status}: {text}");
    }
    let e = redeem_err(500, body).await;
    assert!(!format!("{e} {e:?}").contains("LEAKME"));
}

#[tokio::test]
async fn fake_site_records_and_scripts() {
    let f = FakeSite::new();
    let r = f.redeem("demo", "demo-1", "bale:1").await.unwrap();
    assert_eq!(r.token, "fake-token-1");
    f.push_chat(Err(SiteError::WalletRequired));
    assert_eq!(
        f.chat("demo", &r.token, "t1", Some("c"), "hi")
            .await
            .unwrap_err(),
        SiteError::WalletRequired
    );
    let c = f.chat("demo", &r.token, "t2", None, "yo").await.unwrap();
    assert_eq!(c.conversation_id, "fake-conversation");
    let calls = f.chat_calls();
    assert_eq!(calls.len(), 2);
    assert_eq!(calls[0].turn_ref, "t1");
    assert_eq!(calls[0].conversation_id.as_deref(), Some("c"));
    assert_eq!(f.redeem_calls()[0].external_ref, "bale:1");
}

/// Answers `closed` times as a site in maintenance, then answers `chat`.
async fn spawn_closed(closed: usize) -> (HttpSite, Arc<Mutex<usize>>) {
    let asked = Arc::new(Mutex::new(0));
    let n = asked.clone();
    let app = Router::new().fallback(move || {
        let n = n.clone();
        async move {
            let mut n = n.lock().unwrap();
            *n += 1;
            if *n <= closed {
                (
                    StatusCode::SERVICE_UNAVAILABLE,
                    [("x-karb-maintenance", "on")],
                    "closed",
                )
                    .into_response()
            } else {
                r#"{"reply":"hi","conversation_id":"c1"}"#.into_response()
            }
        }
    });
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    let sites = [SiteEntry {
        id: "demo".into(),
        base_url: format!("http://{addr}/").parse().unwrap(),
    }];
    let site = HttpSite::new(&sites, Duration::from_secs(5))
        .holding(Duration::from_millis(20), Duration::from_millis(500));
    (site, asked)
}

#[tokio::test]
async fn a_message_for_a_site_in_maintenance_waits_until_it_opens() {
    let (site, asked) = spawn_closed(3).await;
    let chat = site.chat("demo", "tok", "t1", None, "hi").await.unwrap();
    assert_eq!(chat.reply, "hi");
    assert_eq!(*asked.lock().unwrap(), 4);
    // Not for ever: a site that stays closed is reported unavailable.
    let (site, _) = spawn_closed(usize::MAX).await;
    let err = site
        .chat("demo", "tok", "t1", None, "hi")
        .await
        .unwrap_err();
    assert_eq!(err, SiteError::Unavailable);
}
