use axum::{
    Router,
    body::Body,
    http::{Request, Response, StatusCode, header},
};
use ground_core::{auth::create_user, config::Config};
use ground_server::app::{AppState, build_app};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use tower::ServiceExt;

async fn setup() -> (Router, AppState, tempfile::TempDir) {
    let dir = tempfile::tempdir().unwrap();
    let config = Config {
        data_dir: dir.path().to_path_buf(),
        bind: "127.0.0.1:0".parse().unwrap(),
        base_url: "http://127.0.0.1/".parse().unwrap(),
        key_file: None,
    };
    let (app, state) = build_app(config).await.unwrap();
    create_user(&state.pool, "admin", "pw-123456", "admin")
        .await
        .unwrap();
    (app, state, dir)
}

fn req(method: &str, uri: &str, cookie: Option<&str>, body: Option<Value>) -> Request<Body> {
    let mut b = Request::builder().method(method).uri(uri);
    if let Some(c) = cookie {
        b = b.header(header::COOKIE, c);
    }
    match body {
        Some(v) => b
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(v.to_string()))
            .unwrap(),
        None => b.body(Body::empty()).unwrap(),
    }
}

async fn json_of(res: Response<Body>) -> Value {
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    serde_json::from_slice(&bytes).unwrap_or(Value::Null)
}

async fn login(app: &Router) -> String {
    let res = app
        .clone()
        .oneshot(req(
            "POST",
            "/v1/auth/login",
            None,
            Some(json!({"username": "admin", "password": "pw-123456"})),
        ))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::NO_CONTENT);
    let set = res.headers()[header::SET_COOKIE]
        .to_str()
        .unwrap()
        .to_owned();
    assert!(set.starts_with("ground_session="));
    assert!(set.contains("HttpOnly"));
    assert!(set.contains("SameSite=Lax"));
    assert!(set.contains("Path=/"));
    assert!(!set.contains("Secure"));
    set.split(';').next().unwrap().to_owned()
}

#[tokio::test]
async fn login_sets_cookie_and_me_works() {
    let (app, _s, _d) = setup().await;
    let cookie = login(&app).await;
    let res = app
        .oneshot(req("GET", "/v1/auth/me", Some(&cookie), None))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let me = json_of(res).await;
    assert_eq!(me["username"], "admin");
    assert!(me["sub"].is_string());
    assert!(me["perms"].is_array());
}

#[tokio::test]
async fn bad_cookie_is_401() {
    let (app, _s, _d) = setup().await;
    let check = |res: Response<Body>| {
        assert_eq!(res.status(), StatusCode::UNAUTHORIZED);
        assert_eq!(
            res.headers()[header::CONTENT_TYPE],
            "application/problem+json"
        );
    };
    check(
        app.clone()
            .oneshot(req("GET", "/v1/auth/me", None, None))
            .await
            .unwrap(),
    );
    check(
        app.clone()
            .oneshot(req(
                "GET",
                "/v1/auth/me",
                Some("ground_session=forged"),
                None,
            ))
            .await
            .unwrap(),
    );

    let cookie = login(&app).await;
    let res = app
        .clone()
        .oneshot(req("POST", "/v1/auth/logout", Some(&cookie), None))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::NO_CONTENT);
    assert!(
        res.headers()[header::SET_COOKIE]
            .to_str()
            .unwrap()
            .contains("Max-Age=0")
    );
    check(
        app.oneshot(req("GET", "/v1/auth/me", Some(&cookie), None))
            .await
            .unwrap(),
    );
}

#[tokio::test]
async fn schema_endpoint_lists_site_group() {
    let (app, _s, _d) = setup().await;
    let cookie = login(&app).await;
    let res = app
        .oneshot(req("GET", "/v1/schema", Some(&cookie), None))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let body = json_of(res).await;
    assert!(body.to_string().contains("site"));
}

#[tokio::test]
async fn settings_put_get_roundtrip() {
    let (app, _s, _d) = setup().await;
    let cookie = login(&app).await;
    let res = app
        .clone()
        .oneshot(req("GET", "/v1/settings/site", Some(&cookie), None))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let got = json_of(res).await;
    let version = got["version"].as_i64().unwrap();
    let mut value = got["value"].clone();
    value["name"] = json!("نمونه");

    let res = app
        .clone()
        .oneshot(req(
            "PUT",
            "/v1/settings/site",
            Some(&cookie),
            Some(json!({"value": value, "version": version})),
        ))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let new_version = json_of(res).await["version"].as_i64().unwrap();
    assert!(new_version > version);

    let res = app
        .oneshot(req("GET", "/v1/settings/site", Some(&cookie), None))
        .await
        .unwrap();
    let got = json_of(res).await;
    assert_eq!(got["value"]["name"], "نمونه");
    assert_eq!(got["version"], new_version);
}

#[tokio::test]
async fn settings_conflict_is_409_with_current_version() {
    let (app, _s, _d) = setup().await;
    let cookie = login(&app).await;
    let res = app
        .clone()
        .oneshot(req("GET", "/v1/settings/site", Some(&cookie), None))
        .await
        .unwrap();
    let got = json_of(res).await;
    let put = |version: i64| {
        req(
            "PUT",
            "/v1/settings/site",
            Some(&cookie),
            Some(json!({"value": got["value"], "version": version})),
        )
    };
    let v = got["version"].as_i64().unwrap();
    let res = app.clone().oneshot(put(v)).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let current = json_of(res).await["version"].as_i64().unwrap();

    let res = app.oneshot(put(v)).await.unwrap();
    assert_eq!(res.status(), StatusCode::CONFLICT);
    assert_eq!(
        res.headers()[header::CONTENT_TYPE],
        "application/problem+json"
    );
    assert_eq!(json_of(res).await["current_version"], current);
}

#[tokio::test]
async fn settings_invalid_is_422_with_field_errors() {
    let (app, _s, _d) = setup().await;
    let cookie = login(&app).await;
    let res = app
        .clone()
        .oneshot(req("GET", "/v1/settings/site", Some(&cookie), None))
        .await
        .unwrap();
    let got = json_of(res).await;
    let mut value = got["value"].clone();
    value["name"] = json!("");
    let res = app
        .oneshot(req(
            "PUT",
            "/v1/settings/site",
            Some(&cookie),
            Some(json!({"value": value, "version": got["version"]})),
        ))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::UNPROCESSABLE_ENTITY);
    let body = json_of(res).await;
    assert!(body["errors"]["/name"].is_string());
}
