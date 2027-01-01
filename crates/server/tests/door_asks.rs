//! `POST /v1/commands/{name}` of a command that must be confirmed, as a page
//! sees it: the question, its answer in the contract's types, and the second
//! request (`docs/door-asks.md`).

use async_trait::async_trait;
use axum::{
    Router,
    body::Body,
    http::{Request, StatusCode, header},
};
use http_body_util::BodyExt;
use karb_contract::{CommandInfo, Problem, command, problem::codes};
use karb_core::{
    auth::create_user,
    capability::Capabilities,
    config::Config,
    sdk::{Autonomy, Command, CommandError, Ctx, Effect, Module, ModuleBuilder, OnceBy},
};
use karb_server::{api::commands::CONFIRM_HEADER, app::build_app_with};
use serde_json::{Value, json};
use std::sync::{Arc, Mutex};
use tower::ServiceExt;

#[derive(Clone, Default)]
struct Toy(Arc<Mutex<Vec<Value>>>);

#[async_trait]
impl Command for Toy {
    const NAME: &'static str = "toy.send";
    const DESCRIPTION: &'static str = "Test command.";
    const PERMISSION: &'static str = "toy:send";
    const AUTONOMY: Autonomy = Autonomy::Ask;
    const EFFECT: Option<Effect> = Some(Effect::Outward(OnceBy::State("a toy")));
    type Input = Value;
    type Output = Value;
    async fn execute(&self, _: &Ctx, input: Value) -> Result<Value, CommandError> {
        self.0.lock().unwrap().push(input);
        Ok(json!({"sent": true}))
    }
    async fn dry_run(&self, _: &Ctx, input: Value) -> Result<Option<Value>, CommandError> {
        let sent = self.0.lock().unwrap().len();
        Ok(Some(json!({"before": {"sent": sent}, "after": input})))
    }
}

impl Module for Toy {
    fn manifest(&self) -> &'static str {
        "id = \"toy\"\nversion = \"0.1.0\"\nlabel = \"toy\"\nkernel = \">=0.0.1\""
    }
    fn register(&self, m: &mut ModuleBuilder) {
        m.command(self.clone());
    }
}

async fn send(
    app: &Router,
    req: axum::http::request::Builder,
    body: &Value,
) -> (StatusCode, Value, String) {
    let req = req
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(body.to_string()))
        .unwrap();
    let res = app.clone().oneshot(req).await.unwrap();
    let status = res.status();
    let cookie = res.headers().get(header::SET_COOKIE);
    let cookie = cookie.map_or("", |c| c.to_str().unwrap().split(';').next().unwrap());
    let cookie = cookie.to_owned();
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    let body = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
    (status, body, cookie)
}

#[tokio::test]
async fn the_page_is_asked_and_sends_the_same_again_with_the_confirmation() {
    assert_eq!(command::CONFIRM_HEADER, CONFIRM_HEADER);
    let dir = tempfile::tempdir().unwrap();
    let toy = Toy::default();
    let modules: Vec<Box<dyn Module>> = vec![Box::new(toy.clone())];
    let config = Config::minimal(dir.path());
    let (app, state) = build_app_with(config, modules, Capabilities::default())
        .await
        .unwrap();
    let word = format!("pw-{}-door-asks", std::process::id());
    create_user(&state.pool, "admin", &word, "admin")
        .await
        .unwrap();
    let login = json!({"username": "admin", "password": word});
    let (_, _, cookie) = send(&app, Request::post("/v1/auth/login"), &login).await;

    let input = json!({"text": "hello"});
    let run = |confirm: Option<String>| {
        let mut r = Request::post(command::run_path("toy.send")).header(header::COOKIE, &cookie);
        if let Some(c) = confirm {
            r = r.header(CONFIRM_HEADER, c);
        }
        r
    };
    let question = |(status, body, _): (StatusCode, Value, String)| {
        assert_eq!(status, StatusCode::CONFLICT, "{body}");
        let p: Problem = serde_json::from_value(body).unwrap();
        assert!(p.well_formed() && p.is(codes::COMMAND_CONFIRMATION_NEEDED));
        (p.preview.unwrap(), p.confirm.unwrap())
    };
    let (preview, confirm) = question(send(&app, run(None), &input).await);
    assert_eq!(
        preview,
        json!({"before": {"sent": 0}, "after": {"text": "hello"}})
    );
    question(send(&app, run(Some("wrong".into())), &input).await);
    assert!(toy.0.lock().unwrap().is_empty());

    let (status, body, _) = send(&app, run(Some(confirm.clone())), &input).await;
    assert_eq!((status, body), (StatusCode::OK, json!({"sent": true})));
    // Pressed twice: the preview says one is sent already, so it asks again.
    let (preview, _) = question(send(&app, run(Some(confirm)), &input).await);
    assert_eq!(preview["before"]["sent"], 1);
    assert_eq!(toy.0.lock().unwrap().len(), 1);

    let list = Request::get(command::COMMANDS).header(header::COOKIE, &cookie);
    let (_, list, _) = send(&app, list, &Value::Null).await;
    let list: Vec<CommandInfo> = serde_json::from_value(list).unwrap();
    let toy = list.iter().find(|c| c.name == "toy.send").unwrap();
    assert_eq!(toy.effect, Some(command::Effect::Outward));
    assert_eq!(toy.once, Some(command::OnceBy::State("a toy".into())));
}
