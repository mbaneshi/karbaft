//! Tickets through the API, as the dashboard calls it. Made-up data.
#![cfg(feature = "tickets")]

use axum::Router;
use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use karb_core::auth::{Actor, create_user};
use karb_core::config::Config;
use karb_core::ctx::Ctx;
use karb_core::end_user;
use karb_server::app::{AppState, build_app};
use karb_server::end_users::erase_account;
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

/// A customer signed in by a code: their id and their cookie.
async fn customer(s: &AppState, phone: &str) -> (String, String) {
    let now = s.clock.now();
    let code = end_user::issue_code(&s.pool, phone, now)
        .await
        .unwrap()
        .code;
    let ids = s.ids.clone();
    let inside = end_user::verify_code(&s.pool, phone, &code, now, ids.as_ref())
        .await
        .unwrap();
    (inside.subject_id, format!("karb_member={}", inside.token))
}

#[tokio::test]
async fn a_customer_reads_their_own_tickets_and_no_other() {
    let dir = tempfile::tempdir().unwrap();
    let config = Config {
        end_users: Some(Default::default()),
        ..Config::minimal(dir.path())
    };
    let (app, s) = build_app(config).await.unwrap();
    let owner = person(&app, &s, "t-owner", &["ticket:read", "ticket:write"]).await;
    let (one, first) = customer(&s, "09120000001").await;
    let (two, second) = customer(&s, "09120000002").await;
    let mut ids = Vec::new();
    for (subject, whose) in [
        ("منو", Some(&one)),
        ("ساعت کار", Some(&two)),
        ("تلفنی", None),
    ] {
        let mut data = json!({"subject": subject, "body": "متن ساختگی", "assignee": "همکار"});
        if let Some(whose) = whose {
            data["subject_id"] = json!(whose);
        }
        let body = Some(json!({ "data": data }));
        let (status, made) = call(&app, "POST", "/v1/entities/ticket", Some(&owner), body).await;
        assert_eq!(status, StatusCode::OK, "{made}");
        ids.push(made["id"].as_str().unwrap().to_owned());
    }
    let mine = "/v1/tickets/mine";
    for cookie in [None, Some(owner.as_str())] {
        let (status, _) = call(&app, "GET", mine, cookie, None).await;
        assert_eq!(status, StatusCode::UNAUTHORIZED);
    }
    for (cookie, own, other) in [(&first, &ids[0], &ids[1]), (&second, &ids[1], &ids[0])] {
        let (status, list) = call(&app, "GET", mine, Some(cookie), None).await;
        assert_eq!(status, StatusCode::OK, "{list}");
        let told = list["tickets"].as_array().unwrap();
        assert_eq!(told.len(), 1, "{list}");
        assert_eq!(told[0]["id"], own.as_str());
        assert_eq!(told[0]["status"], "open");
        for kept in ["assignee", "subject_id"] {
            assert!(told[0].get(kept).is_none(), "{kept}");
        }
        let uri = format!("{mine}/{own}");
        let (status, got) = call(&app, "GET", &uri, Some(cookie), None).await;
        assert_eq!(status, StatusCode::OK, "{got}");
        assert_eq!(got["id"], own.as_str());
        // Somebody else's, the one typed for a caller, and none at all.
        for not_mine in [other.as_str(), ids[2].as_str(), "none"] {
            let uri = format!("{mine}/{not_mine}");
            let (status, _) = call(&app, "GET", &uri, Some(cookie), None).await;
            assert_eq!(status, StatusCode::NOT_FOUND, "{not_mine}");
        }
    }
}

#[tokio::test]
async fn a_customer_writes_and_answers_on_their_own_alone() {
    let dir = tempfile::tempdir().unwrap();
    let config = Config {
        end_users: Some(Default::default()),
        ..Config::minimal(dir.path())
    };
    let (app, s) = build_app(config).await.unwrap();
    let staff = person(&app, &s, "t-staff", &["ticket:read", "tickets:answer"]).await;
    let owner = person(&app, &s, "t-owner", &["*:*"]).await;
    let (one, first) = customer(&s, "09120000001").await;
    let (two, second) = customer(&s, "09120000002").await;
    let mine = "/v1/tickets/mine";
    let post = async |uri: &str, cookie: Option<&str>, body: Value| {
        let mut req = Request::post(uri)
            .header(header::HOST, "localhost")
            .header(header::ORIGIN, "http://localhost")
            .header(header::CONTENT_TYPE, "application/json");
        if let Some(cookie) = cookie {
            req = req.header(header::COOKIE, cookie);
        }
        let res = app
            .clone()
            .oneshot(req.body(Body::from(body.to_string())).unwrap())
            .await
            .unwrap();
        let status = res.status();
        let bytes = axum::body::to_bytes(res.into_body(), usize::MAX);
        let body: Value = serde_json::from_slice(&bytes.await.unwrap()).unwrap_or(Value::Null);
        (status, body)
    };
    let new = json!({"subject": "سؤال", "body": "متن ساختگی"});
    for cookie in [None, Some(owner.as_str())] {
        let (status, _) = post(mine, cookie, new.clone()).await;
        assert_eq!(status, StatusCode::UNAUTHORIZED);
    }
    // A customer cannot say whose it is.
    let named = json!({"subject": "سؤال", "body": "متن", "customer": two});
    let (status, _) = post(mine, Some(&first), named).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    let (status, made) = post(mine, Some(&first), new.clone()).await;
    assert_eq!(status, StatusCode::CREATED, "{made}");
    let id = made["id"].as_str().unwrap().to_owned();
    let uri = format!("{mine}/{id}");
    let (_, got) = call(&app, "GET", &uri, Some(&first), None).await;
    assert_eq!(got["subject"], "سؤال");
    assert_eq!(got["status"], "open");

    // Nobody else answers on it, and no dashboard person runs the commands.
    let text = json!({"text": "یک چیز دیگر"});
    let (status, _) = post(&uri, Some(&second), text.clone()).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    for (name, input) in [
        (
            "tickets.write",
            json!({"customer": one, "subject": "x", "body": "x"}),
        ),
        (
            "tickets.reply",
            json!({"customer": one, "id": id, "text": "x"}),
        ),
    ] {
        let run = format!("/v1/commands/{name}");
        for cookie in [&owner, &staff] {
            let (status, out) = call(&app, "POST", &run, Some(cookie), Some(input.clone())).await;
            assert_eq!(status, StatusCode::FORBIDDEN, "{name} {out}");
        }
    }

    // Twice the same words are one answer.
    for _ in 0..2 {
        let (status, out) = post(&uri, Some(&first), text.clone()).await;
        assert_eq!(status, StatusCode::OK, "{out}");
        assert_eq!(out["status"], "open");
    }
    let (_, got) = call(&app, "GET", &uri, Some(&first), None).await;
    assert_eq!(got["replies"].as_array().unwrap().len(), 1, "{got}");
    assert_eq!(got["replies"][0]["by"], "customer");

    // What is refused does not count; the eleventh ticket of a day does not go.
    for _ in 0..12 {
        let (status, _) = post(mine, Some(&second), json!({"subject": "", "body": "x"})).await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    }
    for _ in 0..10 {
        let (status, out) = post(mine, Some(&second), new.clone()).await;
        assert_eq!(status, StatusCode::CREATED, "{out}");
    }
    let (status, _) = post(mine, Some(&second), new.clone()).await;
    assert_eq!(status, StatusCode::TOO_MANY_REQUESTS);
    // Somebody else is not held back.
    let (status, _) = post(mine, Some(&first), new).await;
    assert_eq!(status, StatusCode::CREATED);
}

/// Reads the log for new events and runs what they asked for.
async fn follow(s: &AppState) {
    let job = Ctx::system(Actor::job(&["subscription:system"]));
    s.commands
        .run(&job, "subscription.scan", json!({}))
        .await
        .unwrap();
    s.jobs.run_due().await.unwrap();
}

async fn erase(s: &AppState, id: &str) {
    assert!(erase_account(s, id, &Actor::system(), None).await.unwrap());
}

async fn count(s: &AppState, sql: &str) -> i64 {
    sqlx::query_scalar(sqlx::AssertSqlSafe(sql.to_owned()))
        .fetch_one(&s.pool)
        .await
        .unwrap()
}

const LEFT: &str = "SELECT COUNT(*) FROM tickets_ticket";

/// A site with sign-in on, one customer and one ticket of theirs, and one
/// typed for a caller; the subscriptions have begun.
async fn with_a_ticket(dir: &std::path::Path) -> (Router, AppState, String, String) {
    let config = Config {
        end_users: Some(Default::default()),
        ..Config::minimal(dir)
    };
    let (app, s) = build_app(config).await.unwrap();
    follow(&s).await;
    let owner = person(&app, &s, "t-owner", &["*:*"]).await;
    let (one, _) = customer(&s, "09120000001").await;
    for (subject, whose) in [("رازِ موضوع", Some(&one)), ("تلفنی", None)] {
        let mut data = json!({"subject": subject, "body": "رازِ متن"});
        if let Some(whose) = whose {
            data["subject_id"] = json!(whose);
        }
        let body = Some(json!({ "data": data }));
        let (status, made) = call(&app, "POST", "/v1/entities/ticket", Some(&owner), body).await;
        assert_eq!(status, StatusCode::OK, "{made}");
    }
    (app, s, one, owner)
}

#[tokio::test]
async fn an_erased_accounts_tickets_go_and_the_log_says_so_without_words() {
    let dir = tempfile::tempdir().unwrap();
    let (_app, s, one, _) = with_a_ticket(dir.path()).await;
    erase(&s, &one).await;
    assert_eq!(count(&s, LEFT).await, 2, "it happens after, not with");
    follow(&s).await;
    // The one typed for a caller has no account and stays.
    assert_eq!(count(&s, LEFT).await, 1);
    let deleted = "SELECT COUNT(*) FROM event_log WHERE event = 'ticket.deleted'";
    assert_eq!(count(&s, deleted).await, 1);
    let words = "SELECT COUNT(*) FROM event_log WHERE entity_type = 'ticket' \
                 AND (IFNULL(before, '') || IFNULL(after, '')) LIKE '%راز%'";
    assert_eq!(count(&s, words).await, 0);
}

/// The program stops after the account is gone and before the module heard:
/// the next start catches up.
#[tokio::test]
async fn a_stop_in_between_is_caught_up_at_the_next_start() {
    let dir = tempfile::tempdir().unwrap();
    let (app, s, one, _) = with_a_ticket(dir.path()).await;
    erase(&s, &one).await;
    drop(app);
    s.pool.close().await;
    let config = Config {
        end_users: Some(Default::default()),
        ..Config::minimal(dir.path())
    };
    let (_app, s) = build_app(config).await.unwrap();
    follow(&s).await;
    assert_eq!(count(&s, LEFT).await, 1);
}

/// NOT WHAT IS WANTED, written down so it is seen: with the module switched
/// off at that moment the job is skipped for good, and the ticket stays after
/// the module is back. A question for F (`tickets-account-deletion.md`).
#[tokio::test]
async fn a_module_switched_off_at_that_moment_misses_the_deletion() {
    let dir = tempfile::tempdir().unwrap();
    let (app, s, one, owner) = with_a_ticket(dir.path()).await;
    let switch = async |on: bool| {
        let input = Some(json!({"module": "tickets", "enabled": on}));
        let uri = "/v1/commands/modules.set_enabled";
        let (status, out) = call(&app, "POST", uri, Some(&owner), input).await;
        assert_eq!(status, StatusCode::OK, "{out}");
    };
    switch(false).await;
    erase(&s, &one).await;
    follow(&s).await;
    switch(true).await;
    follow(&s).await;
    assert_eq!(count(&s, LEFT).await, 2, "the deletion was lost");
    let failed = "SELECT COUNT(*) FROM job_once WHERE command = 'tickets.forget' \
                  AND status = 'failed' AND last_outcome = 'skipped'";
    assert_eq!(count(&s, failed).await, 1);
}
