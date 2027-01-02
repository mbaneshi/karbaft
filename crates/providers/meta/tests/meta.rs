//! Both senders against a fake Graph server on 127.0.0.1, and both hooks against signed
//! bodies. Response shapes are the ones the adapters assume (see the crate docs). Secrets are
//! made at run time; nothing touches the real service.

use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::post;
use axum::{Json, Router};
use hmac::{Hmac, KeyInit, Mac};
use karb_core::capability::contract::{inbound_suite, messenger_suite};
use karb_core::capability::inbound::{Headers, InboundProvider, Query, Refusal, SecretSet};
use karb_core::capability::{CapabilityError, MessengerProvider};
use karb_provider_meta::instagram::{Instagram, InstagramHook};
use karb_provider_meta::whatsapp::{WhatsApp, WhatsAppHook};
use serde_json::{Value, json};
use sha2::Sha256;
use std::sync::{Arc, Mutex};

type Seen = Arc<Mutex<Vec<(String, Value)>>>;

fn secret() -> String {
    use std::hash::{BuildHasher, Hasher};
    let h = std::collections::hash_map::RandomState::new()
        .build_hasher()
        .finish();
    format!("s{h:016x}")
}

async fn graph(
    State(seen): State<Seen>,
    uri: axum::http::Uri,
    h: HeaderMap,
    Json(b): Json<Value>,
) -> Response {
    seen.lock()
        .unwrap()
        .push((uri.path().to_owned(), b.clone()));
    let auth = h
        .get("authorization")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");
    if auth.ends_with("badtoken") {
        return (
            StatusCode::UNAUTHORIZED,
            Json(json!({"error": {"code": 190, "message": "token xyz leaked"}})),
        )
            .into_response();
    }
    let to = b["recipient"]["id"]
        .as_str()
        .or(b["to"].as_str())
        .unwrap_or("");
    let text = b["message"]["text"]
        .as_str()
        .or(b["text"]["body"].as_str())
        .unwrap_or("");
    let fail = |status, code: i64, sub: i64| {
        (
            status,
            Json(json!({"error": {"code": code, "error_subcode": sub, "message": "secret body"}})),
        )
            .into_response()
    };
    if text == "late" {
        return if uri.path().contains("/messages") && b["messaging_product"] == "whatsapp" {
            fail(StatusCode::BAD_REQUEST, 131047, 0)
        } else {
            fail(StatusCode::BAD_REQUEST, 10, 2534022)
        };
    }
    if text == "busy" {
        return fail(StatusCode::BAD_REQUEST, 4, 0);
    }
    if text == "down" {
        return StatusCode::BAD_GATEWAY.into_response();
    }
    if to == "000000000" {
        return fail(StatusCode::BAD_REQUEST, 131030, 0);
    }
    if b["messaging_product"] == "whatsapp" {
        Json(json!({"messaging_product":"whatsapp","contacts":[{"wa_id":to}],"messages":[{"id":"wamid.AAA"}]})).into_response()
    } else {
        Json(json!({"recipient_id": to, "message_id": "mid.AAA"})).into_response()
    }
}

async fn fake() -> (url::Url, Seen) {
    let seen = Seen::default();
    let app = Router::new().fallback(post(graph)).with_state(seen.clone());
    let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base = format!("http://{}/", l.local_addr().unwrap())
        .parse()
        .unwrap();
    tokio::spawn(async move { axum::serve(l, app).await.unwrap() });
    (base, seen)
}

fn sign(secret: &str, raw: &[u8]) -> Headers {
    let mut mac = <Hmac<Sha256> as KeyInit>::new_from_slice(secret.as_bytes()).unwrap();
    mac.update(raw);
    let hex: String = mac
        .finalize()
        .into_bytes()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    Headers::default().with("X-Hub-Signature-256", &format!("sha256={hex}"))
}

fn ig(base: url::Url, token: &str) -> Instagram {
    Instagram::new(token, "17841400000000000", "v23.0", base).unwrap()
}

fn wa(base: url::Url, token: &str) -> WhatsApp {
    WhatsApp::new(token, "106540352242922", "v23.0", base).unwrap()
}

#[tokio::test]
async fn senders_pass_the_messenger_contract() {
    let (base, _) = fake().await;
    messenger_suite(&ig(base.clone(), "tok"), "1234567890").await;
    messenger_suite(&wa(base, "tok"), "351912345678").await;
}

#[tokio::test]
async fn instagram_posts_to_the_account_with_a_bearer_token() {
    let (base, seen) = fake().await;
    let id = ig(base, "tok").send("1234567890", "olá").await.unwrap();
    assert_eq!(id, "mid.AAA");
    let s = seen.lock().unwrap();
    assert_eq!(s[0].0, "/v23.0/17841400000000000/messages");
    assert_eq!(
        s[0].1,
        json!({"recipient":{"id":"1234567890"},"message":{"text":"olá"}})
    );
}

#[tokio::test]
async fn whatsapp_posts_text_and_templates() {
    let (base, seen) = fake().await;
    let p = wa(base, "tok");
    assert_eq!(p.send("+351912345678", "olá").await.unwrap(), "wamid.AAA");
    assert_eq!(
        p.send_template("351912345678", "order_ready", "pt_PT", &["Ana", "42"])
            .await
            .unwrap(),
        "wamid.AAA"
    );
    let s = seen.lock().unwrap();
    assert_eq!(s[0].1["to"], "351912345678");
    assert_eq!(s[1].1["template"]["name"], "order_ready");
    assert_eq!(
        s[1].1["template"]["components"][0]["parameters"][1]["text"],
        "42"
    );
}

#[tokio::test]
async fn bad_input_is_refused_before_any_call() {
    let (base, seen) = fake().await;
    let (i, w) = (ig(base.clone(), "tok"), wa(base, "tok"));
    assert!(matches!(
        i.send("not-a-number", "x").await,
        Err(CapabilityError::InvalidRecipient)
    ));
    assert!(i.send("123", "").await.is_err());
    assert!(i.send("123", &"é".repeat(501)).await.is_err());
    assert!(matches!(
        w.send("12", "x").await,
        Err(CapabilityError::InvalidRecipient)
    ));
    assert!(w.send("351912345678", "").await.is_err());
    assert!(
        w.send_template("351912345678", "bad name!", "pt_PT", &[])
            .await
            .is_err()
    );
    assert!(Instagram::new(" ", "me", "v23.0", "https://a.invalid/".parse().unwrap()).is_err());
    assert!(WhatsApp::new("t", "../x", "v23.0", "https://a.invalid/".parse().unwrap()).is_err());
    assert!(seen.lock().unwrap().is_empty());
}

#[tokio::test]
async fn errors_map_to_what_a_caller_can_act_on_and_never_quote_the_body() {
    let (base, _) = fake().await;
    let (i, w) = (ig(base.clone(), "tok"), wa(base.clone(), "tok"));
    let bad = ig(base, "badtoken");
    assert!(matches!(
        bad.send("123", "x").await,
        Err(CapabilityError::Auth)
    ));
    assert!(matches!(
        i.send("123", "busy").await,
        Err(CapabilityError::Quota)
    ));
    assert!(matches!(
        i.send("123", "down").await,
        Err(CapabilityError::Unavailable(_))
    ));
    assert!(matches!(
        w.send("000000000", "x").await,
        Err(CapabilityError::InvalidRecipient)
    ));
    let e = i.send("123", "late").await.unwrap_err().to_string();
    assert!(e.contains("24 hour"), "{e}");
    let e = w
        .send("351912345678", "late")
        .await
        .unwrap_err()
        .to_string();
    assert!(e.contains("template"), "{e}");
    for e in [
        format!("{:?}", i),
        format!("{:?}", w),
        format!("{:?}", bad.send("123", "x").await),
    ] {
        assert!(!e.contains("badtoken"));
        assert!(!e.contains("secret body") && !e.contains("leaked"));
    }
}

const IG_BODY: &str = r#"{"object":"instagram","entry":[{"id":"17841400000000000","time":1,"messaging":[{"sender":{"id":"555"},"recipient":{"id":"17841400000000000"},"timestamp":1,"message":{"mid":"mid.1","text":"olá"}}]}]}"#;
const WA_BODY: &str = r#"{"object":"whatsapp_business_account","entry":[{"id":"waba1","changes":[{"field":"messages","value":{"metadata":{"phone_number_id":"106540352242922"},"contacts":[{"wa_id":"351912345678"}],"messages":[{"from":"351912345678","id":"wamid.1","timestamp":"1","type":"text","text":{"body":"olá"}}]}}]}]}"#;

#[test]
fn hooks_pass_the_inbound_contract_with_body_signing() {
    let s = secret();
    let set = SecretSet::new(vec![s.clone().into_bytes()]);
    inbound_suite(
        &InstagramHook,
        &sign(&s, IG_BODY.as_bytes()),
        IG_BODY.as_bytes(),
        &set,
        true,
    );
    inbound_suite(
        &WhatsAppHook,
        &sign(&s, WA_BODY.as_bytes()),
        WA_BODY.as_bytes(),
        &set,
        true,
    );
}

#[test]
fn a_delivery_is_named_by_its_message_and_its_account() {
    let s = secret();
    let set = SecretSet::new(vec![s.clone().into_bytes()]);
    let v = InstagramHook
        .verify(&sign(&s, IG_BODY.as_bytes()), IG_BODY.as_bytes(), &set)
        .unwrap();
    assert_eq!(
        (v.event_id.as_str(), v.account.as_str()),
        ("mid.1", "17841400000000000")
    );
    let v = WhatsAppHook
        .verify(&sign(&s, WA_BODY.as_bytes()), WA_BODY.as_bytes(), &set)
        .unwrap();
    assert_eq!(
        (v.event_id.as_str(), v.account.as_str()),
        ("wamid.1", "106540352242922")
    );
    let e = InstagramHook.parse(IG_BODY.as_bytes()).unwrap();
    assert_eq!(e[0].kind, "message");
    assert_eq!(e[0].payload["text"], "olá");
    assert_eq!(e[0].payload["sender_id"], "555");
}

#[test]
fn a_batch_is_named_by_a_digest_of_its_bytes() {
    let s = secret();
    let set = SecretSet::new(vec![s.clone().into_bytes()]);
    let two = IG_BODY.replace(
        r#"}}]}]}"#,
        r#"}},{"sender":{"id":"6"},"message":{"mid":"mid.2","text":"b"}}]}]}"#,
    );
    let a = InstagramHook
        .verify(&sign(&s, two.as_bytes()), two.as_bytes(), &set)
        .unwrap();
    let b = InstagramHook
        .verify(&sign(&s, two.as_bytes()), two.as_bytes(), &set)
        .unwrap();
    assert!(a.event_id.starts_with("d-") && a == b);
    assert_eq!(InstagramHook.parse(two.as_bytes()).unwrap().len(), 2);
}

#[test]
fn our_own_sends_come_back_as_echoes_not_messages() {
    let echo = IG_BODY.replace(r#""mid":"mid.1""#, r#""mid":"mid.1","is_echo":true"#);
    assert_eq!(
        InstagramHook.parse(echo.as_bytes()).unwrap()[0].kind,
        "echo"
    );
}

#[test]
fn whatsapp_statuses_are_named_with_their_state() {
    let s = secret();
    let set = SecretSet::new(vec![s.clone().into_bytes()]);
    let body = r#"{"object":"whatsapp_business_account","entry":[{"id":"w","changes":[{"field":"messages","value":{"metadata":{"phone_number_id":"106540352242922"},"statuses":[{"id":"wamid.9","status":"delivered","recipient_id":"351912345678"}]}}]}]}"#;
    let v = WhatsAppHook
        .verify(&sign(&s, body.as_bytes()), body.as_bytes(), &set)
        .unwrap();
    assert_eq!(v.event_id, "wamid.9-delivered");
    let e = WhatsAppHook.parse(body.as_bytes()).unwrap();
    assert_eq!(
        (e[0].kind.as_str(), e[0].payload["status"].as_str()),
        ("status", Some("delivered"))
    );
}

#[test]
fn the_wrong_channel_or_a_bad_signature_is_refused() {
    let s = secret();
    let set = SecretSet::new(vec![s.clone().into_bytes()]);
    // Right signature, wrong object: an Instagram body at the WhatsApp hook.
    assert_eq!(
        WhatsAppHook
            .verify(&sign(&s, IG_BODY.as_bytes()), IG_BODY.as_bytes(), &set)
            .unwrap_err(),
        Refusal::Malformed
    );
    assert_eq!(
        InstagramHook.parse(WA_BODY.as_bytes()).unwrap_err(),
        Refusal::Malformed
    );
    for h in [
        Headers::default().with("x-hub-signature-256", "sha256=zz"),
        Headers::default().with("x-hub-signature-256", "md5=00"),
        Headers::default().with("x-hub-signature-256", &format!("sha256={}", "0".repeat(64))),
    ] {
        assert_eq!(
            InstagramHook
                .verify(&h, IG_BODY.as_bytes(), &set)
                .unwrap_err(),
            Refusal::BadCredential
        );
    }
    assert_eq!(
        InstagramHook
            .verify(&Headers::default(), IG_BODY.as_bytes(), &set)
            .unwrap_err(),
        Refusal::MissingCredential
    );
}

#[test]
fn the_handshake_answers_only_our_token_with_a_plain_challenge() {
    let token = secret();
    let verify = format!("verify:{token}").into_bytes();
    let set = SecretSet::new(vec![secret().into_bytes(), verify]);
    let q = |mode: &str, t: &str, c: &str| {
        Query::default()
            .with("hub.mode", mode)
            .with("hub.verify_token", t)
            .with("hub.challenge", c)
    };
    let r = InstagramHook
        .handshake(&q("subscribe", &token, "1158201444"), &set)
        .unwrap();
    assert_eq!((r.status, r.body.as_str()), (200, "1158201444"));
    assert!(
        WhatsAppHook
            .handshake(&q("subscribe", &token, "42"), &set)
            .is_some()
    );
    for bad in [
        q("subscribe", "wrong", "42"),
        q("unsubscribe", &token, "42"),
        q("subscribe", &token, "<script>"),
        q("subscribe", &token, ""),
        q("subscribe", &token, &"9".repeat(65)),
        Query::default(),
    ] {
        assert!(InstagramHook.handshake(&bad, &set).is_none());
    }
    assert!(
        InstagramHook
            .handshake(&q("subscribe", &token, "42"), &SecretSet::default())
            .is_none()
    );
}

#[test]
fn each_secret_serves_its_own_check() {
    let (app, token) = (secret(), format!("{}x", secret()));
    let set = SecretSet::new(vec![
        app.clone().into_bytes(),
        format!("verify:{token}").into_bytes(),
    ]);
    let raw = json!({"object":"instagram","entry":[{"id":"1","messaging":[]}]})
        .to_string()
        .into_bytes();
    assert!(InstagramHook.verify(&sign(&app, &raw), &raw, &set).is_ok());
    for other in [token.clone(), format!("verify:{token}")] {
        assert_eq!(
            InstagramHook.verify(&sign(&other, &raw), &raw, &set),
            Err(Refusal::BadCredential)
        );
    }
    let q = |t: &str| {
        Query::default()
            .with("hub.mode", "subscribe")
            .with("hub.verify_token", t)
            .with("hub.challenge", "42")
    };
    assert!(InstagramHook.handshake(&q(&token), &set).is_some());
    assert!(InstagramHook.handshake(&q(&app), &set).is_none());
}

/// A stand-in that reads each request and writes `answer` (nothing at all when empty), counting
/// the requests.
async fn raw_server(answer: String) -> (url::Url, Arc<std::sync::atomic::AtomicUsize>) {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    let hits = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let count = hits.clone();
    let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base = format!("http://{}/", l.local_addr().unwrap());
    tokio::spawn(async move {
        loop {
            let (mut s, _) = l.accept().await.unwrap();
            count.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            let mut buf = [0u8; 4096];
            let _ = s.read(&mut buf).await;
            let _ = s.write_all(answer.as_bytes()).await;
        }
    });
    (base.parse().unwrap(), hits)
}

/// An answer of 200 with no stated length, longer than the adapter reads.
fn endless(body: &str) -> String {
    format!("HTTP/1.1 200 OK\r\nConnection: close\r\n\r\n{body}")
}

const MOVED: &str = "HTTP/1.1 307 Temporary Redirect\r\nLocation: /again\r\nContent-Length: 0\r\nConnection: close\r\n\r\n";

#[tokio::test]
async fn no_answer_after_the_request_may_have_arrived() {
    let huge = format!(
        r#"{{"message_id":"m","messages":[{{"id":"w"}}],"pad":"{}"}}"#,
        "x".repeat(70 * 1024)
    );
    for answer in [
        String::new(),
        endless(&huge),
        endless("{}"),
        "HTTP/1.1 504 Gateway Timeout\r\nContent-Length: 0\r\n\r\n".into(),
    ] {
        let (base, hits) = raw_server(answer).await;
        for e in [
            ig(base.clone(), "tok").send("1234567890", "x").await,
            wa(base, "tok").send("351912345678", "x").await,
        ] {
            assert!(matches!(e, Err(CapabilityError::Unknown(_))), "{e:?}");
        }
        assert_eq!(hits.load(std::sync::atomic::Ordering::SeqCst), 2);
    }
}

#[tokio::test]
async fn a_redirect_is_not_followed() {
    let (base, hits) = raw_server(MOVED.into()).await;
    assert!(ig(base, "tok").send("1234567890", "x").await.is_err());
    assert_eq!(hits.load(std::sync::atomic::Ordering::SeqCst), 1);
}

#[test]
fn a_base_that_is_not_http_is_refused() {
    let ftp: url::Url = "ftp://127.0.0.1/".parse().unwrap();
    assert!(Instagram::new("tok", "me", "v23.0", ftp.clone()).is_err());
    assert!(WhatsApp::new("tok", "1", "v23.0", ftp).is_err());
}
