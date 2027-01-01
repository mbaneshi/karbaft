use axum::{
    Router,
    body::Body,
    http::{Request, Response, StatusCode, header},
};
use http_body_util::BodyExt;
use karb_core::{
    auth::{Actor, create_user},
    config::Config,
    ctx::Ctx,
    db,
    eventlog::{self, NewEvent},
};
use karb_server::app::{AppState, build_app};
use karb_theme::settings::ThemeSettings;
use serde_json::{Value, json};
use tower::ServiceExt;

async fn setup() -> (Router, AppState, tempfile::TempDir) {
    let dir = tempfile::tempdir().unwrap();
    let config = Config::minimal(dir.path());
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
    assert!(set.starts_with("karb_session="));
    assert!(set.contains("HttpOnly"));
    assert!(set.contains("SameSite=Lax"));
    assert!(set.contains("Path=/"));
    assert!(!set.contains("Secure"));
    set.split(';').next().unwrap().to_owned()
}

/// A password made once per test run, so no literal secret sits in the tests.
fn test_password() -> String {
    static PASSWORD: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    PASSWORD
        .get_or_init(|| {
            let nanos = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0);
            format!("pw-{}-{nanos}", std::process::id())
        })
        .clone()
}

/// As `login`, with the password of a user a test made itself.
async fn login_with(app: &Router, password: &str) -> String {
    let res = app
        .clone()
        .oneshot(req(
            "POST",
            "/v1/auth/login",
            None,
            Some(json!({"username": "admin", "password": password})),
        ))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::NO_CONTENT);
    let set = res.headers()[header::SET_COOKIE]
        .to_str()
        .unwrap()
        .to_owned();
    assert!(set.starts_with("karb_session="));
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
            .oneshot(req("GET", "/v1/auth/me", Some("karb_session=forged"), None))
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
async fn theme_revisions_endpoint_returns_only_pre_document_events() {
    // Seed a saved theme and its legacy event before the server boots. Boot's
    // document backfill then creates the boundary event after this row.
    let dir = tempfile::tempdir().unwrap();
    let config = Config::minimal(dir.path());
    let pool = db::open(dir.path()).await.unwrap();
    let old = serde_json::to_value(ThemeSettings::default()).unwrap();
    sqlx::query(
        "INSERT INTO settings (\"group\", value, version, updated_by, updated_at)
		 VALUES ('theme', ?, 1, 'system', '2026-12-22T00:00:00.000Z')",
    )
    .bind(old.to_string())
    .execute(&pool)
    .await
    .unwrap();
    let ctx = Ctx::system(Actor::system());
    let mut tx = pool.begin_with("BEGIN IMMEDIATE").await.unwrap();
    eventlog::append(
        &mut tx,
        &ctx,
        Some("settings.update"),
        NewEvent {
            entity_type: "settings",
            entity_id: "theme",
            event: "settings.updated",
            before: None,
            after: Some(old.clone()),
            changed: None,
        },
    )
    .await
    .unwrap();
    tx.commit().await.unwrap();
    pool.close().await;

    let (app, state) = build_app(config).await.unwrap();
    create_user(&state.pool, "admin", &test_password(), "admin")
        .await
        .unwrap();
    let cookie = login_with(&app, &test_password()).await;
    let res = app
        .clone()
        .oneshot(req("GET", "/v1/settings/theme", Some(&cookie), None))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let got = json_of(res).await;

    // A save after the backfill belongs to document history, not to this
    // compatibility endpoint.
    let res = app
        .clone()
        .oneshot(req(
            "PUT",
            "/v1/settings/theme",
            Some(&cookie),
            Some(json!({ "value": old.clone(), "version": got["version"] })),
        ))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);

    let res = app
        .oneshot(req(
            "GET",
            "/v1/settings/theme/revisions",
            Some(&cookie),
            None,
        ))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let body = json_of(res).await;
    assert_eq!(body["items"].as_array().unwrap().len(), 1);
    assert_eq!(body["items"][0]["event"], "updated");
    assert_eq!(body["items"][0]["version"], 1);
    assert_eq!(body["items"][0]["data"], old);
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

#[tokio::test]
async fn problem_has_stable_code() {
    let (app, _s, _d) = setup().await;

    // 401: no cookie
    let res = app
        .clone()
        .oneshot(req("GET", "/v1/auth/me", Some("karb_session=forged"), None))
        .await
        .unwrap();
    let body = json_of(res).await;
    assert_eq!(body["code"], "auth.unauthenticated");
    assert_eq!(body["type"], "/errors/auth.unauthenticated");

    // 409: stale version
    let cookie = login(&app).await;
    let res = app
        .clone()
        .oneshot(req("GET", "/v1/settings/site", Some(&cookie), None))
        .await
        .unwrap();
    let got = json_of(res).await;
    let put = |v: i64| {
        req(
            "PUT",
            "/v1/settings/site",
            Some(&cookie),
            Some(json!({"value": got["value"], "version": v})),
        )
    };
    let v = got["version"].as_i64().unwrap();
    let res = app.clone().oneshot(put(v)).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let res = app.clone().oneshot(put(v)).await.unwrap();
    assert_eq!(res.status(), StatusCode::CONFLICT);
    let body = json_of(res).await;
    assert_eq!(body["code"], "settings.conflict");
    assert_eq!(body["type"], "/errors/settings.conflict");

    // malformed JSON
    let res = app
        .clone()
        .oneshot(
            Request::builder()
                .method("PUT")
                .uri("/v1/settings/site")
                .header(header::COOKIE, &cookie)
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from("{not json"))
                .unwrap(),
        )
        .await
        .unwrap();
    assert!(res.status().is_client_error());
    assert_eq!(json_of(res).await["code"], "request.malformed");

    // unknown group
    let res = app
        .oneshot(req(
            "PUT",
            "/v1/settings/nope",
            Some(&cookie),
            Some(json!({"value": {}, "version": 0})),
        ))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::NOT_FOUND);
    assert_eq!(json_of(res).await["code"], "settings.unknown_group");
}

#[tokio::test]
async fn commands_endpoint_lists_settings_update() {
    let (app, _s, _d) = setup().await;
    let res = app
        .clone()
        .oneshot(req("GET", "/v1/commands", None, None))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::UNAUTHORIZED);
    let cookie = login(&app).await;
    let res = app
        .oneshot(req("GET", "/v1/commands", Some(&cookie), None))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let list = json_of(res).await;
    let cmd = list
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["name"] == "settings.update")
        .expect("settings.update is listed");
    assert_eq!(cmd["permission"], "settings:write");
}

#[tokio::test]
async fn put_without_write_permission_is_403() {
    let (app, state, _d) = setup().await;
    sqlx::query(
        "INSERT INTO roles (id, name, perms) VALUES ('r-viewer', 'viewer', '[\"settings:read\"]')",
    )
    .execute(&state.pool)
    .await
    .unwrap();
    create_user(&state.pool, "vera", "pw-123456", "viewer")
        .await
        .unwrap();
    let res = app
        .clone()
        .oneshot(req(
            "POST",
            "/v1/auth/login",
            None,
            Some(json!({"username": "vera", "password": "pw-123456"})),
        ))
        .await
        .unwrap();
    let cookie = res.headers()[header::SET_COOKIE]
        .to_str()
        .unwrap()
        .split(';')
        .next()
        .unwrap()
        .to_owned();

    for body in [
        json!({"nonsense": true}),
        json!("garbage"),
        json!({"value": {"name": "x", "tagline": "", "primary_color": "#16235A", "show_tagline": true}, "version": 0}),
    ] {
        let res = app
            .clone()
            .oneshot(req("PUT", "/v1/settings/site", Some(&cookie), Some(body)))
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::FORBIDDEN);
        assert_eq!(json_of(res).await["code"], "auth.forbidden");
    }
    let res = app
        .oneshot(req("GET", "/v1/settings/site", Some(&cookie), None))
        .await
        .unwrap();
    assert_eq!(json_of(res).await["version"], 0);
}

#[tokio::test]
async fn invalid_put_has_error_codes() {
    let (app, _s, _d) = setup().await;
    let cookie = login(&app).await;
    let res = app
        .clone()
        .oneshot(req("GET", "/v1/settings/site", Some(&cookie), None))
        .await
        .unwrap();
    let got = json_of(res).await;

    let cases = [
        ("/name", "name", json!(""), "minLength"),
        ("/show_tagline", "show_tagline", json!("yes"), "type"),
        ("", "foo", json!(1), "additionalProperties"),
    ];
    for (pointer, field, bad, code) in cases {
        let mut value = got["value"].clone();
        value[field] = bad;
        let res = app
            .clone()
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
        assert_eq!(body["error_codes"][pointer], code, "{body}");
        assert!(body["errors"][pointer].is_string(), "{body}");
    }
}

#[tokio::test]
async fn logout_with_expired_or_missing_session_clears_cookie() {
    let (app, _s, _d) = setup().await;
    for cookie in [None, Some("karb_session=forged")] {
        let res = app
            .clone()
            .oneshot(req("POST", "/v1/auth/logout", cookie, None))
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::NO_CONTENT);
        assert!(
            res.headers()[header::SET_COOKIE]
                .to_str()
                .unwrap()
                .contains("Max-Age=0")
        );
    }
}

#[tokio::test]
async fn password_change_and_sign_out_elsewhere() {
    let (app, _state, _dir) = setup().await;
    let here = login(&app).await;
    let other = login(&app).await;
    let call = |uri: &'static str, cookie: String, body: Option<Value>| {
        let app = app.clone();
        async move {
            app.oneshot(req("POST", uri, Some(&cookie), body))
                .await
                .unwrap()
        }
    };
    let me_status = |cookie: String| {
        let app = app.clone();
        async move {
            app.oneshot(req("GET", "/v1/auth/me", Some(&cookie), None))
                .await
                .unwrap()
                .status()
        }
    };

    // Wrong current password: 403, not 401 (the caller is still signed in).
    let res = call(
        "/v1/auth/password",
        here.clone(),
        Some(json!({"current": "wrong-one", "new": "new-pass-2026"})),
    )
    .await;
    assert_eq!(res.status(), StatusCode::FORBIDDEN);
    assert_eq!(json_of(res).await["code"], "auth.wrong_password");

    let res = call(
        "/v1/auth/password",
        here.clone(),
        Some(json!({"current": "pw-123456", "new": "short"})),
    )
    .await;
    assert_eq!(res.status(), StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(json_of(res).await["code"], "auth.weak_password");

    let res = call(
        "/v1/auth/password",
        here.clone(),
        Some(json!({"current": "pw-123456", "new": "new-pass-2026"})),
    )
    .await;
    assert_eq!(res.status(), StatusCode::NO_CONTENT);
    assert_eq!(me_status(here.clone()).await, StatusCode::OK);
    assert_eq!(me_status(other.clone()).await, StatusCode::UNAUTHORIZED);

    // Signed out: no change without a session.
    let res = app
        .clone()
        .oneshot(req(
            "POST",
            "/v1/auth/password",
            None,
            Some(json!({"current": "new-pass-2026", "new": "another-pass-1"})),
        ))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::UNAUTHORIZED);

    // A second device signs in with the new password, then is signed out
    // from here.
    let res = app
        .clone()
        .oneshot(req(
            "POST",
            "/v1/auth/login",
            None,
            Some(json!({"username": "admin", "password": "new-pass-2026"})),
        ))
        .await
        .unwrap();
    let laptop = res.headers()[header::SET_COOKIE]
        .to_str()
        .unwrap()
        .split(';')
        .next()
        .unwrap()
        .to_owned();
    let res = call("/v1/auth/sessions/revoke", here.clone(), None).await;
    assert_eq!(res.status(), StatusCode::OK);
    assert_eq!(json_of(res).await["revoked"], 1);
    assert_eq!(me_status(laptop).await, StatusCode::UNAUTHORIZED);
    assert_eq!(me_status(here).await, StatusCode::OK);
}
