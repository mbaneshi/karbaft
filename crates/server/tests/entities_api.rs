use axum::{
    Router,
    body::Body,
    http::{Request, Response, StatusCode, header},
};
use http_body_util::BodyExt;
use karb_core::{
    auth::create_user,
    command::CommandError,
    config::Config,
    ctx::Ctx,
    entity::Entity,
    module::{Capabilities, Module, ModuleBuilder},
};
use karb_server::app::{AppState, build_app_with};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use tower::ServiceExt;

#[derive(Serialize, Deserialize, JsonSchema)]
struct Note {
    title: String,
    body: String,
}

impl Entity for Note {
    const TYPE: &'static str = "note";
    const LABEL: &'static str = "یادداشت";
    const LABEL_PLURAL: &'static str = "یادداشت‌ها";
    const TITLE_FIELD: &'static str = "title";
    const AUDIT_VALUES: &'static [&'static str] = &["title", "body"];
}

struct Notes;

impl Module for Notes {
    fn manifest(&self) -> &'static str {
        r#"
id = "notes"
version = "0.1.0"
label = "یادداشت"
kernel = ">=0.1"
requires = []
provides = []
"#
    }
    fn register(&self, m: &mut ModuleBuilder) {
        m.entity::<Note>();
    }
}

async fn setup() -> (Router, AppState, tempfile::TempDir) {
    let dir = tempfile::tempdir().unwrap();
    let config = Config::minimal(dir.path());
    let (app, state) = build_app_with(config, vec![Box::new(Notes)], Capabilities::default())
        .await
        .unwrap();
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
    res.headers()[header::SET_COOKIE]
        .to_str()
        .unwrap()
        .split(';')
        .next()
        .unwrap()
        .to_owned()
}

async fn call(
    app: &Router,
    method: &str,
    uri: &str,
    cookie: &str,
    body: Option<Value>,
) -> (StatusCode, Value) {
    let res = app
        .clone()
        .oneshot(req(method, uri, Some(cookie), body))
        .await
        .unwrap();
    (res.status(), json_of(res).await)
}

fn note(title: &str) -> Value {
    json!({"title": title, "body": "text"})
}

#[tokio::test]
async fn modules_list_shows_notes_with_schema() {
    let (app, _state, _dir) = setup().await;
    let c = login(&app).await;
    let (status, body) = call(&app, "GET", "/v1/modules", &c, None).await;
    assert_eq!(status, StatusCode::OK);
    // `site` is a part of the server, there whatever modules are given.
    let mut list = body.as_array().unwrap().iter();
    let notes = list.find(|m| m["id"] == "notes").unwrap();
    assert_eq!(notes["enabled"], true);
    assert_eq!(notes["entities"][0]["type"], "note");
    assert!(notes["entities"][0]["schema"]["properties"]["title"].is_object());
}

#[tokio::test]
async fn crud_over_http() {
    let (app, _state, _dir) = setup().await;
    let c = login(&app).await;
    let (status, created) = call(
        &app,
        "POST",
        "/v1/entities/note",
        &c,
        Some(json!({"data": note("alpha")})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{created}");
    let id = created["id"].as_str().unwrap().to_owned();
    let version = created["version"].as_i64().unwrap();

    let (status, got) = call(&app, "GET", &format!("/v1/entities/note/{id}"), &c, None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(got["data"]["title"], "alpha");
    assert_eq!(got["version"], version);

    let (status, updated) = call(
        &app,
        "PUT",
        &format!("/v1/entities/note/{id}"),
        &c,
        Some(json!({"data": note("beta"), "version": version})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{updated}");
    let version = updated["version"].as_i64().unwrap();

    let (status, listed) = call(&app, "GET", "/v1/entities/note?q=beta", &c, None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(listed["items"].as_array().unwrap().len(), 1);
    let (_, none) = call(&app, "GET", "/v1/entities/note?q=alpha", &c, None).await;
    assert_eq!(none["items"].as_array().unwrap().len(), 0);
    // Sorting by last change is accepted in both directions (order: core tests).
    for qs in ["sort=updated_at", "sort=updated_at&desc=true"] {
        let (status, sorted) =
            call(&app, "GET", &format!("/v1/entities/note?{qs}"), &c, None).await;
        assert_eq!(status, StatusCode::OK, "{qs}");
        assert_eq!(sorted["items"][0]["id"], id.as_str(), "{qs}");
    }

    let (status, out) = call(
        &app,
        "DELETE",
        &format!("/v1/entities/note/{id}?version={version}"),
        &c,
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{out}");

    let (status, gone) = call(&app, "GET", &format!("/v1/entities/note/{id}"), &c, None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(gone["code"], "entity.not_found");
}

#[tokio::test]
async fn stale_put_returns_409_with_current_version() {
    let (app, _state, _dir) = setup().await;
    let c = login(&app).await;
    let (_, created) = call(
        &app,
        "POST",
        "/v1/entities/note",
        &c,
        Some(json!({"data": note("a")})),
    )
    .await;
    let id = created["id"].as_str().unwrap();
    let v = created["version"].as_i64().unwrap();
    let uri = format!("/v1/entities/note/{id}");
    let (s, u) = call(
        &app,
        "PUT",
        &uri,
        &c,
        Some(json!({"data": note("b"), "version": v})),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    let (status, body) = call(
        &app,
        "PUT",
        &uri,
        &c,
        Some(json!({"data": note("c"), "version": v})),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(body["code"], "entity.conflict");
    assert_eq!(body["current_version"], u["version"]);
}

#[tokio::test]
async fn delete_without_version_is_422() {
    let (app, _state, _dir) = setup().await;
    let c = login(&app).await;
    let (_, created) = call(
        &app,
        "POST",
        "/v1/entities/note",
        &c,
        Some(json!({"data": note("a")})),
    )
    .await;
    let id = created["id"].as_str().unwrap();
    for q in ["", "?version=abc"] {
        let (status, body) = call(
            &app,
            "DELETE",
            &format!("/v1/entities/note/{id}{q}"),
            &c,
            None,
        )
        .await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{body}");
        assert_eq!(body["code"], "validation.failed");
    }
}

#[tokio::test]
async fn unknown_type_is_404() {
    let (app, _state, _dir) = setup().await;
    let c = login(&app).await;
    let (status, body) = call(&app, "GET", "/v1/entities/nope", &c, None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(body["code"], "entity.not_found");
}

#[tokio::test]
async fn disabled_module_http_404_module_disabled() {
    let (app, state, _dir) = setup().await;
    let c = login(&app).await;
    let (_, created) = call(
        &app,
        "POST",
        "/v1/entities/note",
        &c,
        Some(json!({"data": note("a")})),
    )
    .await;
    let id = created["id"].as_str().unwrap().to_owned();
    let admin = create_user(&state.pool, "ops", "pw-123456", "admin")
        .await
        .unwrap();
    let ctx = Ctx::system(admin);
    let r: Result<Value, CommandError> = state
        .commands
        .run(
            &ctx,
            "modules.set_enabled",
            json!({"module": "notes", "enabled": false}),
        )
        .await;
    r.unwrap();
    for (m, uri, body) in [
        ("GET", "/v1/entities/note".to_owned(), None),
        ("GET", format!("/v1/entities/note/{id}"), None),
        (
            "POST",
            "/v1/entities/note".to_owned(),
            Some(json!({"data": note("x")})),
        ),
    ] {
        let (status, b) = call(&app, m, &uri, &c, body).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{m} {uri}");
        assert_eq!(b["code"], "module.disabled");
    }
}

#[tokio::test]
async fn unauthenticated_is_401() {
    let (app, _state, _dir) = setup().await;
    for (m, uri) in [
        ("GET", "/v1/modules"),
        ("GET", "/v1/entities/note"),
        ("GET", "/v1/entities/note/x"),
        ("POST", "/v1/entities/note"),
        ("PUT", "/v1/entities/note/x"),
        ("DELETE", "/v1/entities/note/x?version=1"),
    ] {
        let res = app
            .clone()
            .oneshot(req(m, uri, None, Some(json!({}))))
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::UNAUTHORIZED, "{m} {uri}");
    }
}

#[tokio::test]
async fn writes_to_non_entity_type_are_404_entity_not_found() {
    let (app, _state, _dir) = setup().await;
    let c = login(&app).await;
    for type_ in ["nope", "settings"] {
        for (m, uri, body) in [
            (
                "POST",
                format!("/v1/entities/{type_}"),
                Some(json!({"data": {}})),
            ),
            (
                "PUT",
                format!("/v1/entities/{type_}/site"),
                Some(json!({"data": {}, "version": 1})),
            ),
            ("DELETE", format!("/v1/entities/{type_}/x?version=1"), None),
        ] {
            let (status, b) = call(&app, m, &uri, &c, body).await;
            assert_eq!(status, StatusCode::NOT_FOUND, "{m} {uri}: {b}");
            assert_eq!(b["code"], "entity.not_found", "{m} {uri}");
        }
    }
}

#[tokio::test]
async fn disabled_module_put_and_delete_are_404_module_disabled() {
    let (app, state, _dir) = setup().await;
    let c = login(&app).await;
    let (_, created) = call(
        &app,
        "POST",
        "/v1/entities/note",
        &c,
        Some(json!({"data": note("a")})),
    )
    .await;
    let id = created["id"].as_str().unwrap().to_owned();
    let admin = create_user(&state.pool, "ops", "pw-123456", "admin")
        .await
        .unwrap();
    state
        .commands
        .run(
            &Ctx::system(admin),
            "modules.set_enabled",
            json!({"module": "notes", "enabled": false}),
        )
        .await
        .unwrap();
    for (m, uri, body) in [
        (
            "PUT",
            format!("/v1/entities/note/{id}"),
            Some(json!({"data": note("b"), "version": 1})),
        ),
        ("DELETE", format!("/v1/entities/note/{id}?version=1"), None),
    ] {
        let (status, b) = call(&app, m, &uri, &c, body).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{m} {uri}");
        assert_eq!(b["code"], "module.disabled", "{m} {uri}");
    }
}

#[tokio::test]
async fn revisions_route() {
    let (app, _state, _dir) = setup().await;
    let c = login(&app).await;
    let (_, created) = call(
        &app,
        "POST",
        "/v1/entities/note",
        &c,
        Some(json!({"data": note("alpha")})),
    )
    .await;
    let id = created["id"].as_str().unwrap().to_owned();
    let (status, _) = call(
        &app,
        "PUT",
        &format!("/v1/entities/note/{id}"),
        &c,
        Some(json!({"data": note("beta"), "version": 1})),
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    let uri = format!("/v1/entities/note/{id}/revisions");
    let (status, body) = call(&app, "GET", &uri, &c, None).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let items = body["items"].as_array().unwrap();
    assert_eq!(items.len(), 2);
    assert_eq!(items[0]["version"], 2);
    assert_eq!(items[0]["event"], "updated");
    assert_eq!(items[0]["data"]["title"], "beta");
    assert_eq!(items[1]["version"], 1);

    let (status, body) = call(
        &app,
        "GET",
        &format!("/v1/entities/nope/{id}/revisions"),
        &c,
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(body["code"], "entity.not_found");
}

/// A task points at a note (`x-ref`).
#[derive(Serialize, Deserialize, JsonSchema)]
struct Task {
    title: String,
    #[serde(default)]
    #[schemars(extend("x-ref" = "note"))]
    note: Option<String>,
}

impl Entity for Task {
    const TYPE: &'static str = "task";
    const LABEL: &'static str = "کار";
    const LABEL_PLURAL: &'static str = "کارها";
    const TITLE_FIELD: &'static str = "title";
}

struct NotesAndTasks;

impl Module for NotesAndTasks {
    fn manifest(&self) -> &'static str {
        "id = \"notes\"\nversion = \"0.1.0\"\nlabel = \"-\"\nkernel = \">=0.1\"\n"
    }
    fn register(&self, m: &mut ModuleBuilder) {
        m.entity::<Note>();
        m.entity::<Task>();
    }
}

#[tokio::test]
async fn references_over_http() {
    let dir = tempfile::tempdir().unwrap();
    let (app, state) = build_app_with(
        Config::minimal(dir.path()),
        vec![Box::new(NotesAndTasks)],
        Capabilities::default(),
    )
    .await
    .unwrap();
    create_user(&state.pool, "admin", "pw-123456", "admin")
        .await
        .unwrap();
    let c = login(&app).await;
    let (_, n) = call(
        &app,
        "POST",
        "/v1/entities/note",
        &c,
        Some(json!({"data": note("خرید")})),
    )
    .await;
    let note_id = n["id"].as_str().unwrap().to_owned();

    // An unknown target is a field error with code `ref`.
    let (status, body) = call(
        &app,
        "POST",
        "/v1/entities/task",
        &c,
        Some(json!({"data": {"title": "t", "note": "missing"}})),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{body}");
    assert_eq!(body["error_codes"]["/data/note"], "ref", "{body}");

    let (status, _) = call(
        &app,
        "POST",
        "/v1/entities/task",
        &c,
        Some(json!({"data": {"title": "t", "note": note_id}})),
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    // The list carries the target's title.
    let (status, list) = call(&app, "GET", "/v1/entities/task", &c, None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(list["ref_titles"][&note_id], "خرید", "{list}");

    // The note cannot go while the task points at it.
    let (status, body) = call(
        &app,
        "DELETE",
        &format!("/v1/entities/note/{note_id}?version=1"),
        &c,
        None,
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT, "{body}");
    assert_eq!(body["code"], "entity.referenced", "{body}");
}
