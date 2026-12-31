//! Tickets through the API, as the dashboard calls it. Made-up data.
#![cfg(feature = "tickets")]

use axum::Router;
use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use karb_core::auth::create_user;
use karb_core::config::Config;
use karb_server::app::{AppState, build_app};
use serde_json::{Value, json};
use tower::ServiceExt;

/// A password made at run time from the process id and the clock.
fn password() -> String {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    format!("p{}-{nanos:x}", std::process::id())
}

/// A person whose role holds exactly `perms`; their session cookie.
async fn person(app: &Router, s: &AppState, name: &str, perms: &[&str]) -> String {
    sqlx::query("INSERT INTO roles (id, name, perms) VALUES (?, ?, ?)")
        .bind(format!("r-{name}"))
        .bind(name)
        .bind(json!(perms).to_string())
        .execute(&s.pool)
        .await
        .unwrap();
    let pw = password();
    create_user(&s.pool, name, &pw, name).await.unwrap();
    let body = json!({"username": name, "password": pw});
    let req = Request::post("/v1/auth/login")
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(body.to_string()))
        .unwrap();
    let res = app.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::NO_CONTENT);
    let cookie = res.headers()[header::SET_COOKIE].to_str().unwrap();
    cookie.split(';').next().unwrap().to_owned()
}

async fn call(
    app: &Router,
    method: &str,
    uri: &str,
    cookie: Option<&str>,
    body: Option<Value>,
) -> (StatusCode, Value) {
    let mut req = Request::builder().method(method).uri(uri);
    if let Some(cookie) = cookie {
        req = req.header(header::COOKIE, cookie);
    }
    let req = match body {
        Some(body) => req
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(body.to_string())),
        None => req.body(Body::empty()),
    };
    let res = app.clone().oneshot(req.unwrap()).await.unwrap();
    let status = res.status();
    let bytes = axum::body::to_bytes(res.into_body(), usize::MAX);
    let body = serde_json::from_slice(&bytes.await.unwrap()).unwrap_or(Value::Null);
    (status, body)
}

#[tokio::test]
async fn who_sees_and_who_answers() {
    let dir = tempfile::tempdir().unwrap();
    let (app, s) = build_app(Config::minimal(dir.path())).await.unwrap();
    let writer = person(&app, &s, "t-owner", &["ticket:read", "ticket:write"]).await;
    let staff = person(&app, &s, "t-staff", &["ticket:read", "tickets:answer"]).await;
    let reader = person(&app, &s, "t-reader", &["ticket:read"]).await;
    let other = person(&app, &s, "t-other", &["page:read"]).await;

    let data = json!({"data": {"subject": "منو", "body": "منو را عوض کنید."}});
    let uri = "/v1/entities/ticket";
    let (status, made) = call(&app, "POST", uri, Some(&writer), Some(data)).await;
    assert_eq!(status, StatusCode::OK, "{made}");
    let id = made["id"].as_str().unwrap().to_owned();
    let one = format!("{uri}/{id}");
    let note = json!({"id": id, "version": 1, "text": "انجام شد"});
    let command = "/v1/commands/tickets.answer";
    let (status, out) = call(&app, "POST", command, Some(&staff), Some(note.clone())).await;
    assert_eq!(status, StatusCode::OK, "{out}");

    // Staff answer, and can't rewrite what was asked.
    let rewrite = json!({"data": {"subject": "منو", "body": "چیز دیگر"}, "version": 2});
    let (status, _) = call(&app, "PUT", &one, Some(&staff), Some(rewrite.clone())).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    let update = json!({"id": id, "version": 2, "data": rewrite["data"]});
    let path = "/v1/commands/ticket.update";
    let (status, _) = call(&app, "POST", path, Some(&staff), Some(update)).await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    for path in [uri, one.as_str()] {
        let (status, _) = call(&app, "GET", path, Some(&reader), None).await;
        assert_eq!(status, StatusCode::OK, "{path}");
        for (who, expected) in [
            (Some(other.as_str()), StatusCode::FORBIDDEN),
            (None, StatusCode::UNAUTHORIZED),
        ] {
            let (status, body) = call(&app, "GET", path, who, None).await;
            assert_eq!(status, expected, "{path}");
            assert!(!body.to_string().contains("منو"), "a ticket's text got out");
        }
    }
    for (who, expected) in [
        (Some(reader.as_str()), StatusCode::FORBIDDEN),
        (None, StatusCode::UNAUTHORIZED),
    ] {
        let (status, _) = call(&app, "POST", command, who, Some(note.clone())).await;
        assert_eq!(status, expected);
    }
}
