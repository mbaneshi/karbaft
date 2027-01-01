//! Nothing a sender typed reaches the logs. This test has its own file, and so its own process:
//! a thread-local log capture is only reliable when no other test is running beside it.

use axum::{
    Router,
    body::Body,
    http::{Request, header},
};
use http_body_util::BodyExt;
use karb_core::{
    capability::{Capabilities, FakeInbound, SecretSet, SiteLane},
    config::Config,
    module::Module,
};
use karb_server::app::build_app_with;
use karb_server::hooks;
use karb_site::SiteModule;
use std::sync::{Arc, Mutex};
use tower::ServiceExt;

const PATH_SECRET: &str = "Abcdefghijklmnopqrstuv-_0123";
const TOKEN: &str = "s3cret-value";

async fn rig() -> (Router, tempfile::TempDir) {
    let dir = tempfile::tempdir().unwrap();
    let mut modules: Vec<Box<dyn Module>> = vec![Box::new(SiteModule)];
    modules.extend(karb_modules::all());
    let (_app, state) = build_app_with(
        Config::minimal(dir.path()),
        modules,
        Capabilities::default(),
    )
    .await
    .unwrap();
    state.inbound.set_lane(SiteLane::Foreign);
    state
        .inbound
        .register(
            Arc::new(FakeInbound::default()),
            SecretSet::new(vec![PATH_SECRET.as_bytes().to_vec()]),
            SecretSet::new(vec![TOKEN.as_bytes().to_vec()]),
            hooks::DEFAULT_BODY_CAP,
        )
        .unwrap();
    (hooks::routes().with_state(state), dir)
}

async fn send(app: &Router, path: &str, token: &str, body: &str) {
    let req = Request::post(path)
        .header(header::CONTENT_TYPE, "application/json")
        .header("x-fake-token", token)
        .body(Body::from(body.to_owned()))
        .unwrap();
    let res = app.clone().oneshot(req).await.unwrap();
    let _ = res.into_body().collect().await;
}

#[derive(Clone, Default)]
struct Logs(Arc<Mutex<Vec<u8>>>);

impl std::io::Write for Logs {
    fn write(&mut self, b: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(b);
        Ok(b.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

impl<'a> tracing_subscriber::fmt::MakeWriter<'a> for Logs {
    type Writer = Logs;
    fn make_writer(&'a self) -> Logs {
        self.clone()
    }
}

#[tokio::test(flavor = "current_thread")]
async fn nothing_a_sender_typed_reaches_the_logs() {
    let logs = Logs::default();
    let sub = tracing_subscriber::fmt()
        .with_writer(logs.clone())
        .with_ansi(false)
        .with_max_level(tracing::Level::TRACE)
        .finish();
    let _guard = tracing::subscriber::set_default(sub);
    let (app, _dir) = rig().await;
    let path = format!("/hooks/fake/{PATH_SECRET}");
    send(
        &app,
        &path,
        TOKEN,
        r#"{"id":"e1","note":"PRIVATE-CUSTOMER-TEXT"}"#,
    )
    .await;
    send(&app, &path, "WRONG-TOKEN-VALUE", r#"{"id":"e2"}"#).await;
    send(
        &app,
        "/hooks/fake/WRONGWRONGWRONGWRONGWRONG",
        TOKEN,
        r#"{"id":"e3"}"#,
    )
    .await;
    let text = String::from_utf8(logs.0.lock().unwrap().clone()).unwrap();
    assert!(
        text.contains("inbound"),
        "the route logs the outcome; got {text:?}"
    );
    for secret in [
        "PRIVATE-CUSTOMER-TEXT",
        "WRONG-TOKEN-VALUE",
        TOKEN,
        PATH_SECRET,
        "WRONGWRONGWRONG",
    ] {
        assert!(!text.contains(secret), "{secret} must not be logged");
    }
}
