//! The Instagram token refresh against a fake server: when it is due, what it writes and
//! how, that the new token is used at once, and that failures leave the old token alone.

use axum::extract::{Query, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use karb_core::capability::{CapabilityError, MessengerProvider};
use karb_provider_meta::instagram::Instagram;
use karb_provider_meta::refresh::{MIN_AGE_SECS, Outcome, REFRESH_WITHIN_SECS, TokenState, due};
use serde_json::{Value, json};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

const DAY: u64 = 86_400;

#[derive(Clone, Default)]
struct Stub {
    refreshes: Arc<Mutex<Vec<HashMap<String, String>>>>,
    bearers: Arc<Mutex<Vec<String>>>,
}

async fn refresh(State(s): State<Stub>, Query(q): Query<HashMap<String, String>>) -> Response {
    s.refreshes.lock().unwrap().push(q.clone());
    match q.get("access_token").map(String::as_str) {
        Some("dead-token") => (
            StatusCode::BAD_REQUEST,
            Json(json!({"error": {"code": 190, "message": "dead-token echoed"}})),
        )
            .into_response(),
        Some("odd-token") => {
            Json(json!({"access_token": "has space", "expires_in": 5_000_000})).into_response()
        }
        Some("short-token") => {
            Json(json!({"access_token": "fresh", "expires_in": 60})).into_response()
        }
        _ => Json(
            json!({"access_token": "fresh-token", "token_type": "bearer", "expires_in": 5_183_944}),
        )
        .into_response(),
    }
}

async fn send(State(s): State<Stub>, h: HeaderMap, Json(_): Json<Value>) -> Response {
    let b = h["authorization"].to_str().unwrap().to_owned();
    s.bearers.lock().unwrap().push(b);
    Json(json!({"recipient_id": "1", "message_id": "mid.1"})).into_response()
}

async fn fake() -> (url::Url, Stub) {
    let s = Stub::default();
    let app = Router::new()
        .route("/refresh_access_token", get(refresh))
        .route("/v23.0/me/messages", post(send))
        .with_state(s.clone());
    let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base = format!("http://{}/", l.local_addr().unwrap())
        .parse()
        .unwrap();
    tokio::spawn(async move { axum::serve(l, app).await.unwrap() });
    (base, s)
}

fn dir(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("karb-ig-refresh-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn put_state(key: &std::path::Path, issued: u64, expires: u64) {
    let mut p = key.as_os_str().to_owned();
    p.push(".state");
    std::fs::write(
        p,
        json!({"issued_at": issued, "expires_at": expires}).to_string(),
    )
    .unwrap();
}

fn ig(base: url::Url, token: &str) -> Instagram {
    Instagram::new(token, "me", "v23.0", base).unwrap()
}

#[test]
fn due_follows_the_remaining_life_and_the_minimum_age() {
    let s = |issued, expires| {
        Some(TokenState {
            issued_at: issued,
            expires_at: expires,
        })
    };
    let now = 100 * DAY;
    assert!(due(None, now));
    assert!(!due(s(now - 5 * DAY, now + 55 * DAY), now));
    assert!(due(s(now - 40 * DAY, now + REFRESH_WITHIN_SECS), now));
    assert!(due(s(now - 59 * DAY, now + DAY), now));
    assert!(due(s(now - 70 * DAY, now - DAY), now));
    // Close to expiry but issued less than a day ago: the API would refuse.
    assert!(!due(s(now - MIN_AGE_SECS + 1, now + 5 * DAY), now));
}

#[tokio::test]
async fn a_due_token_is_replaced_on_disk_and_in_use() {
    let (base, stub) = fake().await;
    let d = dir("due");
    let key = d.join("ig-token");
    std::fs::write(&key, "old-token").unwrap();
    put_state(&key, 10 * DAY, 100 * DAY + 3 * DAY);
    let p = ig(base, "old-token");
    let now = 100 * DAY;
    let out = p.refresh_if_due(&key, now).await.unwrap();
    assert_eq!(
        out,
        Outcome::Refreshed {
            expires_at: now + 5_183_944
        }
    );
    assert_eq!(std::fs::read_to_string(&key).unwrap(), "fresh-token");
    let q = stub.refreshes.lock().unwrap()[0].clone();
    assert_eq!(q["grant_type"], "ig_refresh_token");
    assert_eq!(q["access_token"], "old-token");
    // The next send already uses the new token.
    p.send("123", "olá").await.unwrap();
    assert_eq!(stub.bearers.lock().unwrap()[0], "Bearer fresh-token");
    // The state moved, so a second run the same day does nothing and asks nothing.
    let again = p.refresh_if_due(&key, now + 60).await.unwrap();
    assert_eq!(
        again,
        Outcome::NotDue {
            expires_at: now + 5_183_944
        }
    );
    assert_eq!(stub.refreshes.lock().unwrap().len(), 1);
    // No temp file is left behind.
    let names: Vec<_> = std::fs::read_dir(&d)
        .unwrap()
        .map(|e| e.unwrap().file_name())
        .collect();
    assert_eq!(names.len(), 2, "{names:?}");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        for n in ["ig-token", "ig-token.state"] {
            let mode = std::fs::metadata(d.join(n)).unwrap().permissions().mode() & 0o777;
            assert_eq!(mode, 0o600, "{n}");
        }
    }
}

#[tokio::test]
async fn a_token_with_plenty_of_life_is_left_alone() {
    let (base, stub) = fake().await;
    let d = dir("fresh");
    let key = d.join("ig-token");
    std::fs::write(&key, "tok").unwrap();
    put_state(&key, 99 * DAY, 100 * DAY + 55 * DAY);
    let out = ig(base, "tok")
        .refresh_if_due(&key, 100 * DAY)
        .await
        .unwrap();
    assert!(matches!(out, Outcome::NotDue { .. }));
    assert!(stub.refreshes.lock().unwrap().is_empty());
    assert_eq!(std::fs::read_to_string(&key).unwrap(), "tok");
}

#[tokio::test]
async fn an_unknown_state_tries_a_refresh() {
    let (base, stub) = fake().await;
    let d = dir("unknown");
    let key = d.join("ig-token");
    std::fs::write(&key, "tok").unwrap();
    let out = ig(base, "tok")
        .refresh_if_due(&key, 100 * DAY)
        .await
        .unwrap();
    assert!(matches!(out, Outcome::Refreshed { .. }));
    assert_eq!(stub.refreshes.lock().unwrap().len(), 1);
}

#[tokio::test]
async fn a_dead_token_says_auth_and_nothing_changes_or_leaks() {
    let (base, _) = fake().await;
    let d = dir("dead");
    let key = d.join("ig-token");
    std::fs::write(&key, "dead-token").unwrap();
    let p = ig(base, "dead-token");
    let e = p.refresh_if_due(&key, 100 * DAY).await.unwrap_err();
    assert!(matches!(e, CapabilityError::Auth), "{e:?}");
    assert!(!format!("{e} {e:?} {p:?}").contains("dead-token"));
    assert_eq!(std::fs::read_to_string(&key).unwrap(), "dead-token");
    assert!(!d.join("ig-token.state").exists());
}

#[tokio::test]
async fn an_unusable_answer_changes_nothing() {
    for t in ["odd-token", "short-token"] {
        let (base, _) = fake().await;
        let d = dir(t);
        let key = d.join("ig-token");
        std::fs::write(&key, t).unwrap();
        let e = ig(base, t)
            .refresh_if_due(&key, 100 * DAY)
            .await
            .unwrap_err();
        assert!(matches!(e, CapabilityError::Other(_)), "{t}: {e:?}");
        assert_eq!(std::fs::read_to_string(&key).unwrap(), t);
    }
}

#[tokio::test]
async fn an_unwritable_folder_keeps_the_old_token_in_use() {
    let (base, stub) = fake().await;
    let key = std::env::temp_dir()
        .join("karb-ig-no-such-folder")
        .join("ig-token");
    let p = ig(base, "old-token");
    let e = p.refresh_if_due(&key, 100 * DAY).await.unwrap_err();
    assert!(matches!(e, CapabilityError::Other(_)));
    p.send("123", "x").await.unwrap();
    assert_eq!(stub.bearers.lock().unwrap()[0], "Bearer old-token");
}
