//! Runs the messenger contract suite against `Bale`, pointed at a fake Bale
//! Bot API served by axum on 127.0.0.1.

use axum::extract::{Path, Query};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use ground_core::capability::contract::messenger_suite;
use ground_core::capability::{CapabilityError, MessengerProvider};
use ground_provider_bale::Bale;
use serde_json::{Value, json};
use std::collections::HashMap;

const TOKEN: &str = "123456:SECRET-token-do-not-leak";

fn err(status: StatusCode, description: &str) -> Response {
    (
        status,
        Json(json!({"ok": false, "error_code": status.as_u16(), "description": description})),
    )
        .into_response()
}

fn authorised(bot: &str) -> bool {
    bot == format!("bot{TOKEN}")
}

async fn send_message(Path(bot): Path<String>, Json(body): Json<Value>) -> Response {
    if !authorised(&bot) {
        return err(StatusCode::UNAUTHORIZED, "Unauthorized");
    }
    let chat = match &body["chat_id"] {
        Value::Number(n) => n.to_string(),
        Value::String(s) => s.clone(),
        _ => return err(StatusCode::BAD_REQUEST, "Bad Request: chat_id is required"),
    };
    match chat.as_str() {
        "777" => Json(json!({
            "ok": true,
            "result": {"message_id": 42, "chat": {"id": 777}, "text": body["text"]}
        }))
        .into_response(),
        "429" => err(StatusCode::TOO_MANY_REQUESTS, "Too Many Requests"),
        "502" => (StatusCode::BAD_GATEWAY, "bad gateway").into_response(),
        "rejected" => Json(json!({"ok": false, "error_code": 401, "description": "Unauthorized"}))
            .into_response(),
        _ => err(StatusCode::BAD_REQUEST, "Bad Request: chat not found"),
    }
}

async fn get_updates(
    Path(bot): Path<String>,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    if !authorised(&bot) {
        return err(StatusCode::UNAUTHORIZED, "Unauthorized");
    }
    assert_eq!(q.get("timeout").map(String::as_str), Some("0"));
    let offset: i64 = q.get("offset").and_then(|o| o.parse().ok()).unwrap_or(0);
    let all = [
        json!({"update_id": 5, "message": {"message_id": 1, "chat": {"id": 777}, "text": " ۱۲۳۴۵۶ "}}),
        json!({"update_id": 6, "edited_message": {"message_id": 2, "chat": {"id": 778}}}),
    ];
    let result: Vec<Value> = all
        .into_iter()
        .filter(|u| u["update_id"].as_i64().unwrap() >= offset)
        .collect();
    Json(json!({"ok": true, "result": result})).into_response()
}

async fn fake_bale() -> url::Url {
    let app = Router::new()
        .route("/{bot}/sendMessage", post(send_message))
        .route("/{bot}/getUpdates", get(get_updates));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    format!("http://{addr}/").parse().unwrap()
}

fn assert_no_token(e: &CapabilityError) {
    let shown = format!("{e} {e:?} {e:#}");
    assert!(!shown.contains(TOKEN), "token leaked: {shown}");
    assert!(!shown.contains("SECRET"), "token leaked: {shown}");
}

#[tokio::test]
async fn bale_passes_messenger_contract() {
    let bale = Bale::new(TOKEN, fake_bale().await).unwrap();
    messenger_suite(&bale, "777").await;
}

#[tokio::test]
async fn updates_carry_chat_and_text_and_respect_offset() {
    let bale = Bale::new(TOKEN, fake_bale().await).unwrap();
    let ups = bale.updates(0).await.unwrap();
    assert_eq!(ups.len(), 2);
    assert_eq!(ups[0].update_id, 5);
    assert_eq!(ups[0].chat_id, "777");
    assert_eq!(ups[0].text, " ۱۲۳۴۵۶ ");
    // an update without a text message is still returned, so the offset can pass it
    assert_eq!(ups[1].update_id, 6);
    assert_eq!(ups[1].text, "");
    let ups = bale.updates(6).await.unwrap();
    assert_eq!(ups.iter().map(|u| u.update_id).collect::<Vec<_>>(), vec![6]);
}

#[tokio::test]
async fn status_mapping() {
    let base = fake_bale().await;
    let bale = Bale::new(TOKEN, base.clone()).unwrap();

    let e = bale.send("429", "hi").await.unwrap_err();
    assert!(matches!(e, CapabilityError::Quota), "{e:?}");
    assert_no_token(&e);

    let e = bale.send("502", "hi").await.unwrap_err();
    assert!(matches!(e, CapabilityError::Unavailable(_)), "{e:?}");
    assert_no_token(&e);

    let e = bale.send("404404", "hi").await.unwrap_err();
    assert!(matches!(e, CapabilityError::InvalidRecipient), "{e:?}");

    // ok:false with error_code 401 inside a 200
    let e = bale.send("rejected", "hi").await.unwrap_err();
    assert!(matches!(e, CapabilityError::Other(_)), "{e:?}");
    assert_no_token(&e);

    // a bad token: HTTP 401
    let wrong = Bale::new("999:WRONG", base).unwrap();
    let e = wrong.send("777", "hi").await.unwrap_err();
    assert!(matches!(e, CapabilityError::Other(_)), "{e:?}");
    let e = wrong.updates(0).await.unwrap_err();
    assert!(matches!(e, CapabilityError::Other(_)), "{e:?}");
}

#[tokio::test]
async fn connect_error_is_unavailable_and_hides_token() {
    // bind then drop: nothing listens on this port any more
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    drop(listener);
    let bale = Bale::new(TOKEN, format!("http://{addr}/").parse().unwrap()).unwrap();
    let e = bale.send("777", "hi").await.unwrap_err();
    assert!(matches!(e, CapabilityError::Unavailable(_)), "{e:?}");
    assert_no_token(&e);
    let e = bale.updates(0).await.unwrap_err();
    assert!(matches!(e, CapabilityError::Unavailable(_)), "{e:?}");
    assert_no_token(&e);
}

#[test]
fn debug_hides_token() {
    let bale = Bale::new(TOKEN, Bale::default_api_base()).unwrap();
    let shown = format!("{bale:?}");
    assert!(!shown.contains("SECRET"), "{shown}");
    assert!(shown.contains("tapi.bale.ai"), "{shown}");
}

#[tokio::test]
async fn outbox_last_error_never_contains_token() {
    use ground_core::{auth::Actor, capability::Capabilities, ctx::Ctx, db, outbox};
    use std::sync::Arc;

    let dir = tempfile::tempdir().unwrap();
    let pool = db::open(dir.path()).await.unwrap();
    let ctx = Ctx::system(Actor::system());
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let dead = listener.local_addr().unwrap();
    drop(listener);
    let live = fake_bale().await;

    for (base, chat) in [
        (format!("http://{dead}/").parse().unwrap(), "777"), // connect error
        (live.clone(), "502"),                               // 5xx
        (live.clone(), "404404"),                            // chat not found
        (live, "rejected"),                                  // ok:false 401
    ] {
        let caps =
            Capabilities::default().with_messenger(Arc::new(Bale::new(TOKEN, base).unwrap()));
        let mut tx = pool.begin().await.unwrap();
        let id = outbox::enqueue(&mut tx, &ctx, "bale", chat, "hi")
            .await
            .unwrap();
        tx.commit().await.unwrap();
        outbox::run_due(&pool, &caps, ctx.clock.as_ref(), 20)
            .await
            .unwrap();
        let last_error: Option<String> =
            sqlx::query_scalar("SELECT last_error FROM outbox WHERE id = ?")
                .bind(&id)
                .fetch_one(&pool)
                .await
                .unwrap();
        let last_error = last_error.expect("a failed attempt records last_error");
        assert!(!last_error.contains("SECRET"), "{chat}: {last_error}");
    }
}
