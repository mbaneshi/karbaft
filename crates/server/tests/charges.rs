//! The rent module in a built site: a record's own refusal reaches the screen
//! as the field it is about, not as a server error.
#![cfg(feature = "charges")]

mod read_site;
#[path = "charges/reads.rs"]
mod reads;

use axum::{
    body::Body,
    http::{Request, StatusCode, header},
};
use http_body_util::BodyExt;
use karb_core::{auth::create_user, config::Config};
use karb_server::app::build_app;
use serde_json::{Value, json};
use tower::ServiceExt;

#[tokio::test]
async fn a_second_lease_on_a_unit_is_refused_on_its_field() {
    let dir = tempfile::tempdir().unwrap();
    let (app, state) = build_app(Config::minimal(dir.path())).await.unwrap();
    let password = format!("pw-{}-charges", std::process::id());
    create_user(&state.pool, "owner", &password, "admin")
        .await
        .unwrap();
    let body = json!({"username": "owner", "password": password});
    let login = Request::post("/v1/auth/login")
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(body.to_string()))
        .unwrap();
    let res = app.clone().oneshot(login).await.unwrap();
    assert_eq!(res.status(), StatusCode::NO_CONTENT);
    let cookie = res.headers()[header::SET_COOKIE].to_str().unwrap();
    let cookie = cookie.split(';').next().unwrap().to_owned();

    let create = async |type_: &str, data: Value| {
        let req = Request::post(format!("/v1/commands/{type_}.create"))
            .header(header::CONTENT_TYPE, "application/json")
            .header(header::COOKIE, &cookie)
            .body(Body::from(json!({"data": data}).to_string()))
            .unwrap();
        let res = app.clone().oneshot(req).await.unwrap();
        let status = res.status();
        let bytes = res.into_body().collect().await.unwrap().to_bytes();
        let got: Value = serde_json::from_slice(&bytes).unwrap();
        (status, got)
    };
    let made = async |type_: &str, data: Value| {
        let (status, got) = create(type_, data).await;
        assert_eq!(status, StatusCode::OK, "{type_}: {got}");
        got["result"]["id"]
            .as_str()
            .map_or_else(|| got["id"].as_str().unwrap().to_owned(), str::to_owned)
    };
    let building = made("charges_building", json!({"title": "ساختمان نمونه"})).await;
    let unit = made("charges_unit", json!({"label": "۱", "building": building})).await;
    let tenant = made("charges_tenant", json!({"name": "مستأجر نمونه"})).await;
    let lease = json!({"unit": unit, "tenant": tenant, "from": "2026-01-01", "rent_rial": 1});
    made("charges_lease", lease.clone()).await;
    let (status, got) = create("charges_lease", lease).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{got}");
    assert!(got.to_string().contains("/from"), "{got}");
}

/// A site made before the table was declared: it starts, and its rows stay.
#[tokio::test]
async fn an_older_reminder_table_is_taken_as_it_is() {
    let dir = tempfile::tempdir().unwrap();
    let (_, state) = build_app(Config::minimal(dir.path())).await.unwrap();
    let old = "DROP TABLE charges_reminder;
        CREATE TABLE charges_reminder (
            id INTEGER PRIMARY KEY, tenant_id TEXT NOT NULL, lease_id TEXT NOT NULL,
            by_user TEXT NOT NULL, at TEXT NOT NULL);
        INSERT INTO charges_reminder VALUES (1, 't', 'l', 'owner', '2026-12-01T10:00:00.000Z');";
    sqlx::raw_sql(old).execute(&state.pool).await.unwrap();
    state.pool.close().await;
    let (_, state) = build_app(Config::minimal(dir.path())).await.unwrap();
    let rows: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM charges_reminder")
        .fetch_one(&state.pool)
        .await
        .unwrap();
    assert_eq!(rows, 1);
}
