//! The owner's Telegram alert for a message that arrives on one of his own channels.

use axum::extract::{Path, State};
use axum::http::{StatusCode, header};
use axum::response::{IntoResponse, Response};
use axum::routing::post;
use axum::{Json, Router, body::Body, http::Request};
use hmac::{Hmac, KeyInit, Mac};
use karb_core::{
    auth::Actor,
    capability::{Capabilities, Inbound},
    clock::FixedClock,
    config::{AlertConfig, Config, InboundConfig, TelegramAlertConfig},
    ctx::Ctx,
    module::Module,
    site::SiteModule,
};
use karb_provider_telegram::Telegram;
use karb_server::app::{AppState, build_app_with};
use karb_server::inbound_alert::{CAP, TelegramAlert, WINDOW_MINUTES};
use karb_server::inbound_work::Delivery;
use karb_server::inbound_work::InboundHandler;
use serde_json::{Value, json};
use sha2::Sha256;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tower::ServiceExt;

/// A secret made at run time, like the passwords in the other tests.
fn made(tag: &str) -> &'static str {
    use std::sync::{Mutex, OnceLock};
    static MADE: OnceLock<Mutex<std::collections::HashMap<String, &'static str>>> = OnceLock::new();
    let mut map = MADE.get_or_init(Default::default).lock().unwrap();
    map.entry(tag.to_owned()).or_insert_with(|| {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        Box::leak(format!("{tag}-{}-{nanos}", std::process::id()).into_boxed_str())
    })
}

const TOKEN: &str = "123:BOT-TOKEN-do-not-leak";
const CHAT: &str = "4242";
const PATH_SECRET: &str = "Abcdefghijklmnopqrstuv-_0123";

#[derive(Default)]
struct Bot {
    texts: Mutex<Vec<(String, String)>>,
    fail: Mutex<bool>,
}

async fn send(
    State(bot): State<Arc<Bot>>,
    Path(token): Path<String>,
    Json(b): Json<Value>,
) -> Response {
    if *bot.fail.lock().unwrap() {
        return (StatusCode::BAD_GATEWAY, "down").into_response();
    }
    assert_eq!(token, format!("bot{TOKEN}"));
    let chat = match &b["chat_id"] {
        Value::Number(n) => n.to_string(),
        Value::String(s) => s.clone(),
        _ => String::new(),
    };
    let mut t = bot.texts.lock().unwrap();
    t.push((chat, b["text"].as_str().unwrap_or("").to_owned()));
    Json(json!({"ok": true, "result": {"message_id": t.len()}})).into_response()
}

async fn fake_bot() -> (url::Url, Arc<Bot>) {
    let bot = Arc::new(Bot::default());
    let app = Router::new()
        .route("/{token}/sendMessage", post(send))
        .with_state(bot.clone());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base = url::Url::parse(&format!("http://{}/", listener.local_addr().unwrap())).unwrap();
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    (base, bot)
}

fn d(provider: &str) -> Delivery {
    Delivery {
        row_id: "row".into(),
        provider: provider.into(),
        account: "acct".into(),
        index: 0,
    }
}

fn modules() -> Vec<Box<dyn Module>> {
    let mut m: Vec<Box<dyn Module>> = vec![Box::new(SiteModule)];
    m.extend(karb_modules::all());
    m
}

fn ctx(at: &str) -> Ctx {
    Ctx {
        lang: None,
        actor: Actor::job(&["inbound:system"]),
        clock: Arc::new(FixedClock(
            chrono::DateTime::parse_from_rfc3339(at).unwrap().to_utc(),
        )),
        ids: Arc::new(karb_core::ids::UuidV7),
        cause: None,
    }
}

async fn plain_state() -> (AppState, tempfile::TempDir) {
    let dir = tempfile::tempdir().unwrap();
    let (_a, s) = build_app_with(
        Config::minimal(dir.path()),
        modules(),
        Capabilities::default(),
    )
    .await
    .unwrap();
    (s, dir)
}

fn handler(base: url::Url, pool: sqlx::SqlitePool) -> TelegramAlert {
    TelegramAlert::new(Telegram::new(TOKEN, base).unwrap(), CHAT.to_owned(), pool)
}

fn wa(id: &str, text: &str) -> Inbound {
    Inbound {
        kind: "message".into(),
        payload: json!({"chat_id": "1@s.whatsapp.net", "from": "971511111111@s.whatsapp.net",
            "from_name": "Someone", "message_id": id, "is_group": false, "text": text}),
    }
}

#[tokio::test]
async fn a_message_is_announced_once_with_a_short_clean_excerpt() {
    let (base, bot) = fake_bot().await;
    let (state, _d) = plain_state().await;
    let h = handler(base, state.pool.clone());
    let long = format!("hello\u{7}\n\n  world {}", "x".repeat(400));
    let c = ctx("2026-12-23T10:00:00Z");
    h.handle(&c, &d("gowa"), &wa("A1", &long)).await.unwrap();
    // The job may run twice: the same message is not announced again.
    h.handle(&c, &d("gowa"), &wa("A1", &long)).await.unwrap();
    let texts = bot.texts.lock().unwrap().clone();
    assert_eq!(texts.len(), 1);
    assert_eq!(texts[0].0, CHAT);
    assert!(
        texts[0]
            .1
            .starts_with("WhatsApp from Someone:\nhello world xxx"),
        "{}",
        texts[0].1
    );
    assert!(texts[0].1.ends_with('…'));
    assert!(!texts[0].1.contains('\u{7}'));
    assert!(texts[0].1.chars().count() < 260);
    let proof: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM event_log WHERE entity_type = 'inbound_alert' AND entity_id = 'gowa:acct:A1'",
    )
    .fetch_one(&state.pool)
    .await
    .unwrap();
    assert_eq!(proof, 1);
}

#[tokio::test]
async fn an_instagram_message_and_an_attachment_only_message() {
    let (base, bot) = fake_bot().await;
    let (state, _d) = plain_state().await;
    let h = handler(base, state.pool.clone());
    let c = ctx("2026-12-23T10:00:00Z");
    let ig = |id: &str, text: &str, att: Value| Inbound {
        kind: "message".into(),
        payload: json!({"igsid": "555", "account_id": "178", "message_id": id, "text": text, "attachments": att}),
    };
    h.handle(&c, &d("instagram"), &ig("m1", "salam", json!([])))
        .await
        .unwrap();
    h.handle(
        &c,
        &d("instagram"),
        &ig("m2", "", json!(["image", "audio"])),
    )
    .await
    .unwrap();
    let t = bot.texts.lock().unwrap().clone();
    assert_eq!(t[0].1, "Instagram from 555:\nsalam");
    assert_eq!(t[1].1, "Instagram from 555:\n(no text: image, audio)");
}

#[tokio::test]
async fn groups_and_the_owners_own_telegram_are_not_announced() {
    let (base, bot) = fake_bot().await;
    let (state, _d) = plain_state().await;
    let h = handler(base, state.pool.clone());
    let c = ctx("2026-12-23T10:00:00Z");
    let mut group = wa("G1", "hi all");
    group.payload["is_group"] = json!(true);
    h.handle(&c, &d("gowa"), &group).await.unwrap();
    h.handle(&c, &d("telegram"), &wa("T1", "to my own bot"))
        .await
        .unwrap();
    assert!(bot.texts.lock().unwrap().is_empty());
}

#[tokio::test]
async fn a_failed_send_is_an_error_so_the_job_retries_and_nothing_is_marked() {
    let (base, bot) = fake_bot().await;
    let (state, _d) = plain_state().await;
    let h = handler(base, state.pool.clone());
    let c = ctx("2026-12-23T10:00:00Z");
    *bot.fail.lock().unwrap() = true;
    let e = h.handle(&c, &d("gowa"), &wa("A1", "hi")).await.unwrap_err();
    assert!(!format!("{e:#}").contains("BOT-TOKEN"));
    *bot.fail.lock().unwrap() = false;
    h.handle(&c, &d("gowa"), &wa("A1", "hi")).await.unwrap();
    assert_eq!(bot.texts.lock().unwrap().len(), 1, "the retry delivers it");
}

#[tokio::test]
async fn a_burst_is_capped_with_one_summary_line_and_the_window_reopens() {
    let (base, bot) = fake_bot().await;
    let (state, _d) = plain_state().await;
    let h = handler(base, state.pool.clone());
    let c = ctx("2026-12-23T10:00:00Z");
    for i in 0..CAP + 5 {
        h.handle(&c, &d("gowa"), &wa(&format!("B{i}"), "hi"))
            .await
            .unwrap();
    }
    let t = bot.texts.lock().unwrap().clone();
    assert_eq!(t.len(), CAP + 1, "{CAP} alerts and one summary");
    assert!(t[CAP].1.starts_with(&format!("More than {CAP} messages")));
    let later = ctx("2026-12-23T10:11:00Z");
    const { assert!(WINDOW_MINUTES < 11) };
    h.handle(&later, &d("gowa"), &wa("B99", "after"))
        .await
        .unwrap();
    assert_eq!(bot.texts.lock().unwrap().len(), CAP + 2);
}

fn sign(raw: &[u8]) -> String {
    let mut m = Hmac::<Sha256>::new_from_slice(made("bridge-secret").as_bytes()).unwrap();
    m.update(raw);
    let hex: String = m
        .finalize()
        .into_bytes()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    format!("sha256={hex}")
}

#[tokio::test]
async fn end_to_end_a_signed_whatsapp_webhook_reaches_the_owners_telegram() {
    let (base, bot) = fake_bot().await;
    let dir = tempfile::tempdir().unwrap();
    let write = |name: &str, v: &str| {
        let p = dir.path().join(name);
        std::fs::write(&p, format!("{v}\n")).unwrap();
        p
    };
    let cfg = Config {
        lane: karb_core::capability::SiteLane::Foreign,
        inbound: vec![InboundConfig {
            provider: "gowa".into(),
            path_secret_file: write("path", PATH_SECRET),
            secret_files: vec![write("hook", made("bridge-secret"))],
            max_body: None,
        }],
        alert: AlertConfig {
            telegram: Some(TelegramAlertConfig {
                token_file: write("token", TOKEN),
                chat_id_file: write("chat", CHAT),
                api_base: Some(base),
            }),
        },
        ..Config::minimal(dir.path())
    };
    let (_app, state) = build_app_with(cfg, modules(), Capabilities::default())
        .await
        .unwrap();
    let hooks = karb_server::hooks::routes().with_state(state.clone());
    let body = json!({"event": "message", "payload": {"id": "E2E1", "chat_id": "1@s.whatsapp.net",
        "from": "971522222222@s.whatsapp.net", "from_name": "Ali", "is_from_me": false, "body": "price?"}})
    .to_string();
    let req = Request::post(format!("/hooks/gowa/{PATH_SECRET}"))
        .header(header::CONTENT_TYPE, "application/json")
        .header("x-hub-signature-256", sign(body.as_bytes()))
        .body(Body::from(body))
        .unwrap();
    assert_eq!(hooks.oneshot(req).await.unwrap().status(), StatusCode::OK);
    for _ in 0..100 {
        if !bot.texts.lock().unwrap().is_empty() {
            break;
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    let t = bot.texts.lock().unwrap().clone();
    assert_eq!(t.len(), 1);
    assert_eq!(
        t[0],
        (CHAT.to_owned(), "WhatsApp from Ali:\nprice?".to_owned())
    );
}

#[tokio::test]
async fn an_alert_section_with_a_missing_file_stops_the_site_without_echoing_a_secret() {
    let dir = tempfile::tempdir().unwrap();
    let cfg = Config {
        alert: AlertConfig {
            telegram: Some(TelegramAlertConfig {
                token_file: dir.path().join("no-such-token"),
                chat_id_file: dir.path().join("no-such-chat"),
                api_base: None,
            }),
        },
        ..Config::minimal(dir.path())
    };
    let e = match build_app_with(cfg, modules(), Capabilities::default()).await {
        Ok(_) => panic!("the site should not start"),
        Err(e) => format!("{e:#}"),
    };
    assert!(e.contains("no-such-token"), "{e}");
}
