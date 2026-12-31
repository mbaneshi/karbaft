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

#[derive(Serialize, Deserialize, JsonSchema, Default)]
#[serde(rename_all = "lowercase")]
#[schemars(inline)]
enum Stage {
    #[default]
    New,
    Held,
    Done,
}

/// Not inline and documented: the schema holds it by `$ref`, one `const` each.
#[derive(Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
enum Via {
    /// By phone.
    Phone,
    /// At the desk.
    Desk,
}

#[derive(Serialize, Deserialize, JsonSchema)]
struct Ticket {
    title: String,
    #[serde(default)]
    stage: Stage,
    #[serde(default)]
    urgent: bool,
    via: Option<Via>,
    #[serde(default)]
    count: u32,
}

impl Entity for Ticket {
    const TYPE: &'static str = "ticket";
    const LABEL: &'static str = "برگه";
    const LABEL_PLURAL: &'static str = "برگه‌ها";
    const TITLE_FIELD: &'static str = "title";
}

struct Tickets;

impl Module for Tickets {
    fn manifest(&self) -> &'static str {
        "id = \"desk\"\nversion = \"0.1.0\"\nlabel = \"-\"\nkernel = \">=0.1\"\n"
    }
    fn register(&self, m: &mut ModuleBuilder) {
        m.entity::<Ticket>();
    }
}

/// Six tickets, `t0` the oldest: the even ones `held`, `t1` urgent and at
/// the desk, `t3` by phone.
async fn tickets() -> (Router, AppState, tempfile::TempDir, String) {
    let dir = tempfile::tempdir().unwrap();
    let config = Config::minimal(dir.path());
    let (app, state) = build_app_with(config, vec![Box::new(Tickets)], Capabilities::default())
        .await
        .unwrap();
    create_user(&state.pool, "admin", "pw-123456", "admin")
        .await
        .unwrap();
    let c = login(&app).await;
    for i in 0..6 {
        let data = json!({
            "title": format!("t{i}"),
            "stage": if i % 2 == 0 { "held" } else if i == 5 { "done" } else { "new" },
            "urgent": i == 1,
            "via": match i { 1 => Some("desk"), 3 => Some("phone"), _ => None },
        });
        let body = Some(json!({ "data": data }));
        let (status, out) = call(&app, "POST", "/v1/entities/ticket", &c, body).await;
        assert_eq!(status, StatusCode::OK, "{out}");
    }
    (app, state, dir, c)
}

/// The titles of every page of a filtered list, in order.
async fn walk(app: &Router, cookie: &str, query: &str) -> Vec<String> {
    let mut seen = Vec::new();
    let mut after = String::new();
    loop {
        let uri = format!("/v1/entities/ticket?{query}{after}");
        let (status, page) = call(app, "GET", &uri, cookie, None).await;
        assert_eq!(status, StatusCode::OK, "{uri}: {page}");
        let items = page["items"].as_array().unwrap();
        seen.extend(
            items
                .iter()
                .map(|i| i["data"]["title"].as_str().unwrap().to_owned()),
        );
        match page["next"].as_str() {
            Some(next) => after = format!("&after={next}"),
            None => return seen,
        }
    }
}

#[tokio::test]
async fn a_list_is_narrowed_by_one_closed_field_across_pages() {
    let (app, state, _dir, c) = tickets().await;
    let all = |query| walk(&app, &c, query);
    assert_eq!(all("by=stage&is=held&limit=2").await, ["t4", "t2", "t0"]);
    assert_eq!(
        all("by=stage&is=held&is=done&is=held&limit=1").await,
        ["t5", "t4", "t2", "t0"]
    );
    assert_eq!(
        all("by=stage&is=new&is=held&sort=updated_at&limit=2").await,
        ["t0", "t1", "t2", "t3", "t4"]
    );
    assert_eq!(all("by=stage&is=held&q=t2").await, ["t2"]);
    assert_eq!(all("by=urgent&is=true").await, ["t1"]);
    assert_eq!(
        all("by=urgent&is=false&limit=2").await,
        ["t5", "t4", "t3", "t2", "t0"]
    );
    assert_eq!(all("by=via&is=phone").await, ["t3"]);
    assert_eq!(all("by=via&is=phone&is=desk").await, ["t3", "t1"]);
    // Without `by`, nothing changes: a stray `status=` is still ignored.
    assert_eq!(all("status=new").await.len(), 6);
    // A row from before the field is read as the field's default.
    sqlx::query("UPDATE desk_ticket SET data = json_remove(data, '$.stage')")
        .execute(&state.pool)
        .await
        .unwrap();
    assert_eq!(all("by=stage&is=new").await.len(), 6);
    assert!(all("by=stage&is=held").await.is_empty());
}

#[tokio::test]
async fn a_filter_outside_the_closed_lists_is_422() {
    let (app, state, _dir, c) = tickets().await;
    for (query, pointer, code) in [
        ("by=nope&is=x", "/nope", "filter.field"),
        ("by=title&is=t1", "/title", "filter.field"),
        ("by=count&is=0", "/count", "filter.field"),
        ("by=stage%27)--&is=new", "/stage')--", "filter.field"),
        ("is=held", "/by", "filter.field"),
        ("by=stage&is=lost", "/stage", "filter.value"),
        ("by=stage&is=held&is=lost", "/stage", "filter.value"),
        ("by=stage", "/stage", "filter.value"),
        ("by=urgent&is=1", "/urgent", "filter.value"),
        ("by=via&is=null", "/via", "filter.value"),
    ] {
        let uri = format!("/v1/entities/ticket?{query}");
        let (status, body) = call(&app, "GET", &uri, &c, None).await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{uri}: {body}");
        assert_eq!(body["error_codes"][pointer], code, "{uri}: {body}");
    }
    // Without the right to read, the answer is the same 403, filter or not.
    sqlx::query("INSERT INTO roles (id, name, perms) VALUES ('r-none', 'norole', '[]')")
        .execute(&state.pool)
        .await
        .unwrap();
    create_user(&state.pool, "nobody", "pw-123456", "norole")
        .await
        .unwrap();
    let body = Some(json!({"username": "nobody", "password": "pw-123456"}));
    let res = app
        .clone()
        .oneshot(req("POST", "/v1/auth/login", None, body))
        .await
        .unwrap();
    let cookie = res.headers()[header::SET_COOKIE].to_str().unwrap();
    let cookie = cookie.split(';').next().unwrap().to_owned();
    for query in ["", "?by=stage&is=held", "?by=nope&is=x"] {
        let uri = format!("/v1/entities/ticket{query}");
        let (status, body) = call(&app, "GET", &uri, &cookie, None).await;
        assert_eq!(status, StatusCode::FORBIDDEN, "{uri}: {body}");
    }
}
