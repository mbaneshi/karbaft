//! A module's own dashboard read (`NamedRead::screen`), served at
//! `GET /v1/reads/{name}`; the CRM's sales numbers are its first user.

use axum::{
    Router,
    body::Body,
    http::{Request, StatusCode, header},
};
use http_body_util::BodyExt;
use karb_core::{auth::create_user, config::Config};
use karb_server::app::build_app;
use serde_json::{Value, json};
use tower::ServiceExt;

async fn send(
    app: &Router,
    method: &str,
    uri: &str,
    cookie: Option<&str>,
    body: Option<Value>,
) -> (StatusCode, header::HeaderMap, Value) {
    let mut b = Request::builder().method(method).uri(uri);
    if let Some(c) = cookie {
        b = b.header(header::COOKIE, c);
    }
    let body = body.map_or_else(Body::empty, |v| Body::from(v.to_string()));
    let req = b
        .header(header::CONTENT_TYPE, "application/json")
        .body(body)
        .unwrap();
    let res = app.clone().oneshot(req).await.unwrap();
    let (status, headers) = (res.status(), res.headers().clone());
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    let body = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
    (status, headers, body)
}

async fn login(app: &Router, user: &str) -> String {
    let body = json!({"username": user, "password": "pw-123456"});
    let (status, headers, _) = send(app, "POST", "/v1/auth/login", None, Some(body)).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let cookie = headers[header::SET_COOKIE].to_str().unwrap();
    cookie.split(';').next().unwrap().to_owned()
}

#[tokio::test]
async fn the_sales_numbers_are_read_by_name() {
    let dir = tempfile::tempdir().unwrap();
    let (app, state) = build_app(Config::minimal(dir.path())).await.unwrap();
    for (user, role) in [("boss", "admin"), ("writer", "writer")] {
        create_user(&state.pool, user, "pw-123456", role)
            .await
            .unwrap();
    }
    let boss = login(&app, "boss").await;
    let get = |uri: &'static str, cookie: &str| {
        let (app, cookie) = (app.clone(), cookie.to_owned());
        async move { send(&app, "GET", uri, Some(&cookie), None).await }
    };
    let create = |uri: &'static str, data: Value| {
        let (app, boss) = (app.clone(), boss.clone());
        async move {
            let data = Some(json!({"data": data}));
            let (status, _, body) = send(&app, "POST", uri, Some(&boss), data).await;
            assert!(status.is_success(), "{body}");
            body["id"].clone()
        }
    };
    let clinic = json!({"name": "کلینیک"});
    let business = create("/v1/entities/crm_business", clinic).await;
    let deal = json!({"title": "کلینیک", "stage": "proposal", "business": business});
    create("/v1/entities/crm_opportunity", deal).await;

    let (status, headers, body) = get("/v1/reads/crm.sales_numbers", &boss).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(headers[header::CACHE_CONTROL], "no-store");
    let numbers = &body["numbers"];
    assert_eq!(numbers["open"], 1);
    assert_eq!(numbers["qualified"], 1);
    assert_eq!(numbers["conversations"], 1);
    assert_eq!(numbers["proposals"], 1);
    assert_eq!(body["stages"].as_array().unwrap().len(), 14);
    assert_eq!(body["weeks"].as_array().unwrap().len(), 8);

    let (status, _, body) = get("/v1/reads/crm.sales_activity", &boss).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["activity"]["contacts"], 0);
    // It counts deal stages, so the activity right alone does not give it.
    assert_eq!(body["activity"].get("conversations"), None);
    assert_eq!(body["activity"]["reply_rate"], Value::Null);
    assert_eq!(body["days"].as_array().unwrap().len(), 14);

    let (_, _, views) = get("/v1/views", &boss).await;
    let listed = views["reads"].as_array().unwrap();
    let one = listed.iter().find(|r| r["name"] == "crm.sales_numbers");
    // How each field is shown comes with it, in the words a record has.
    let parts = &one.unwrap()["parts"];
    let money = &parts["numbers"]["schema"]["properties"]["collected_rial"];
    assert_eq!(
        (&money["x-money"], &parts["numbers"]["list"]),
        (&json!(true), &json!(false))
    );
    assert!(money["x-label"].is_string());
    let stage = &parts["stages"]["schema"]["properties"]["stage"];
    assert_eq!(parts["stages"]["list"], true);
    assert_eq!(
        stage["enum"].as_array().unwrap().len(),
        stage["x-labels"].as_array().unwrap().len()
    );
    let browse = listed.iter().find(|r| r["name"] == "daftar.browse");
    assert!(browse.unwrap().get("parts").is_none());

    // A read without a screen is not there, nor is a name nobody declared.
    for uri in ["/v1/reads/licenses.one", "/v1/reads/crm.nothing"] {
        assert_eq!(get(uri, &boss).await.0, StatusCode::NOT_FOUND, "{uri}");
    }
    let odd = get("/v1/reads/crm.sales_numbers?x=1", &boss).await.0;
    assert_eq!(odd, StatusCode::UNPROCESSABLE_ENTITY);

    // A customer's own roles may hold one of the two rights.
    for (user, right) in [
        ("deals", "crm_opportunity:read"),
        ("acts", "crm_activity:read"),
    ] {
        sqlx::query("INSERT INTO roles (id, name, perms) VALUES ($1, $1, $2)")
            .bind(user)
            .bind(format!("[\"{right}\"]"))
            .execute(&state.pool)
            .await
            .unwrap();
        create_user(&state.pool, user, "pw-123456", user)
            .await
            .unwrap();
    }
    let deals = login(&app, "deals").await;
    let (status, _, body) = get("/v1/reads/crm.sales_numbers", &deals).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["numbers"]["conversations"], 1);
    let other = get("/v1/reads/crm.sales_activity", &deals).await.0;
    assert_eq!(other, StatusCode::FORBIDDEN);
    let acts = login(&app, "acts").await;
    let (status, _, body) = get("/v1/reads/crm.sales_activity", &acts).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["activity"].get("conversations"), None);
    let other = get("/v1/reads/crm.sales_numbers", &acts).await.0;
    assert_eq!(other, StatusCode::FORBIDDEN);

    let writer = login(&app, "writer").await;
    let refused = get("/v1/reads/crm.sales_numbers", &writer).await.0;
    assert_eq!(refused, StatusCode::FORBIDDEN);
    let nobody = send(&app, "GET", "/v1/reads/crm.sales_numbers", None, None)
        .await
        .0;
    assert_eq!(nobody, StatusCode::UNAUTHORIZED);
}
