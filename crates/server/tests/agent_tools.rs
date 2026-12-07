use axum::{
    Router,
    body::Body,
    http::{Request, Response, StatusCode, header},
};
use ground_core::{
    auth::create_user,
    config::Config,
    entity::Entity,
    module::{Capabilities, Module, ModuleBuilder},
};
use ground_server::app::{AppState, build_app_with};
use http_body_util::BodyExt;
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
    let config = Config {
        data_dir: dir.path().to_path_buf(),
        bind: "127.0.0.1:0".parse().unwrap(),
        base_url: "http://127.0.0.1/".parse().unwrap(),
        key_file: None,
        timezone: "Asia/Tehran".into(),
        bale: None,
        ai: vec![],
        sms: vec![],
        trust_proxy: false,
        zibal: None,
        wallet: None,
    };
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

async fn login_as(app: &Router, user: &str) -> String {
    let res = app
        .clone()
        .oneshot(req(
            "POST",
            "/v1/auth/login",
            None,
            Some(json!({"username": user, "password": "pw-123456"})),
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

#[tokio::test]
async fn tools_list_maps_command_names() {
    let (app, _s, _d) = setup().await;
    let cookie = login_as(&app, "admin").await;
    let (st, body) = call(&app, "GET", "/v1/agent/tools", &cookie, None).await;
    assert_eq!(st, StatusCode::OK);
    let tools = body["tools"].as_array().unwrap();
    let names: Vec<&str> = tools
        .iter()
        .map(|t| t["function"]["name"].as_str().unwrap())
        .collect();
    assert!(names.contains(&"settings__update"), "{names:?}");
    assert!(names.contains(&"note__create"), "{names:?}");
    assert!(names.iter().all(|n| !n.contains('.')));
    assert!(tools.iter().all(|t| t["type"] == "function"));
}

#[tokio::test]
async fn tools_respect_policy() {
    let (app, state, _d) = setup().await;
    sqlx::query("INSERT INTO roles (id, name, perms) VALUES ('r-none', 'norole', '[]')")
        .execute(&state.pool)
        .await
        .unwrap();
    create_user(&state.pool, "nobody", "pw-123456", "norole")
        .await
        .unwrap();
    let cookie = login_as(&app, "nobody").await;
    let (st, body) = call(&app, "GET", "/v1/agent/tools", &cookie, None).await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(body, json!({"tools": []}));
}

#[tokio::test]
async fn tool_parameters_have_no_schema_key() {
    let (app, _s, _d) = setup().await;
    let cookie = login_as(&app, "admin").await;
    let (_, body) = call(&app, "GET", "/v1/agent/tools", &cookie, None).await;
    for t in body["tools"].as_array().unwrap() {
        let p = t["function"]["parameters"].as_object().unwrap();
        assert!(!p.contains_key("$schema"));
        assert!(!p.contains_key("title"));
        assert_eq!(p["type"], "object", "{}", t["function"]["name"]);
        assert!(t["function"]["description"].is_string());
    }
}

fn tool_names(body: &Value) -> Vec<String> {
    body["tools"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["function"]["name"].as_str().unwrap().to_owned())
        .collect()
}

fn command_names(body: &Value) -> Vec<String> {
    body.as_array()
        .unwrap()
        .iter()
        .map(|c| c["name"].as_str().unwrap().to_owned())
        .collect()
}

#[tokio::test]
async fn disabled_module_commands_are_not_listed() {
    let (app, _s, _d) = setup().await;
    let cookie = login_as(&app, "admin").await;
    let toggle = |enabled: bool| json!({"module": "notes", "enabled": enabled});
    let (st, _) = call(
        &app,
        "POST",
        "/v1/commands/modules.set_enabled",
        &cookie,
        Some(toggle(false)),
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    let (_, tools) = call(&app, "GET", "/v1/agent/tools", &cookie, None).await;
    let tools = tool_names(&tools);
    assert!(!tools.iter().any(|n| n.starts_with("note__")), "{tools:?}");
    assert!(tools.contains(&"settings__update".to_owned()), "{tools:?}");
    let (_, cmds) = call(&app, "GET", "/v1/commands", &cookie, None).await;
    let cmds = command_names(&cmds);
    assert!(!cmds.iter().any(|n| n.starts_with("note.")), "{cmds:?}");
    assert!(cmds.contains(&"modules.set_enabled".to_owned()), "{cmds:?}");

    let (st, _) = call(
        &app,
        "POST",
        "/v1/commands/modules.set_enabled",
        &cookie,
        Some(toggle(true)),
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    let (_, tools) = call(&app, "GET", "/v1/agent/tools", &cookie, None).await;
    assert!(tool_names(&tools).contains(&"note__create".to_owned()));
    let (_, cmds) = call(&app, "GET", "/v1/commands", &cookie, None).await;
    assert!(command_names(&cmds).contains(&"note.delete".to_owned()));
}
