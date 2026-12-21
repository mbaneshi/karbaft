//! Pieces (compositions) through the server (UI primitives stage 5c, #670):
//! the library over HTTP, pieces rendered expanded, repeats over a public
//! source, packs that carry pieces.
#![cfg(all(feature = "leads", feature = "appointments"))]

use axum::{
    Router,
    body::Body,
    extract::ConnectInfo,
    http::{Request, StatusCode, header},
};
use http_body_util::BodyExt;
use karb_core::{
    auth::create_user,
    capability::{Capabilities, FakeMessenger},
    config::Config,
    ctx::Ctx,
    module::Module,
    site::SiteModule,
};
use karb_server::app::{AppState, build_app_with};
use serde_json::{Value, json};
use std::net::SocketAddr;
use std::sync::Arc;
use tower::ServiceExt;

/// Every test boots a site, which loads the process-wide piece library from
/// its own database: the tests of this file run one at a time.
static ONE: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

/// A throwaway password made at run time from the process id and the clock.
fn test_password() -> String {
    format!(
        "p{}-{:x}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    )
}

struct T {
    app: Router,
    state: AppState,
    admin: Ctx,
    password: String,
    _dir: tempfile::TempDir,
    _one: tokio::sync::MutexGuard<'static, ()>,
}

/// A site with every module, the page builder on.
async fn setup() -> T {
    let one = ONE.lock().await;
    let dir = tempfile::tempdir().unwrap();
    let mut modules: Vec<Box<dyn Module>> = vec![Box::new(SiteModule)];
    modules.extend(karb_modules::all());
    let caps = Capabilities::default().with_messenger(Arc::new(FakeMessenger::default()));
    let (app, state) = build_app_with(Config::minimal(dir.path()), modules, caps)
        .await
        .unwrap();
    let password = test_password();
    let admin = Ctx::system(
        create_user(&state.pool, "admin", &password, "admin")
            .await
            .unwrap(),
    );
    let t = T {
        app,
        state,
        admin,
        password,
        _dir: dir,
        _one: one,
    };
    let layout = json!({"group": "layout", "value": {"enabled": true}, "version": 0});
    t.run("settings.update", layout).await;
    t
}

/// A test piece from the kernel's fixtures, under `type_`.
fn fixture(file: &str, type_: &str) -> Value {
    let path = format!(
        "{}/../core/tests/fixtures/pieces/{file}.json",
        env!("CARGO_MANIFEST_DIR")
    );
    let mut v: Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    v["type"] = json!(type_);
    v
}

impl T {
    async fn run(&self, command: &str, input: Value) -> Value {
        self.try_run(command, input)
            .await
            .unwrap_or_else(|e| panic!("{command}: {e:?}"))
    }

    async fn try_run(
        &self,
        command: &str,
        input: Value,
    ) -> Result<Value, karb_core::command::CommandError> {
        self.state.commands.run(&self.admin, command, input).await
    }

    async fn page(&self, slug: &str, doc: Value) -> String {
        let page = json!({"slug": slug, "title": "t", "published": true, "doc": doc});
        let out = self.run("page.create", json!({"data": page})).await;
        out["id"].as_str().unwrap().to_owned()
    }

    async fn save(&self, piece: Value, base: u32) -> Value {
        self.run(
            "composition.save",
            json!({"piece": piece, "base_version": base}),
        )
        .await
    }

    async fn send(&self, req: Request<Body>) -> (StatusCode, String) {
        let mut req = req;
        req.extensions_mut()
            .insert(ConnectInfo("127.0.0.1:1".parse::<SocketAddr>().unwrap()));
        let res = self.app.clone().oneshot(req).await.unwrap();
        let status = res.status();
        let body = res.into_body().collect().await.unwrap().to_bytes();
        (status, String::from_utf8(body.to_vec()).unwrap())
    }

    async fn get(&self, uri: &str) -> (StatusCode, String) {
        let req = Request::builder().uri(uri).body(Body::empty()).unwrap();
        self.send(req).await
    }

    async fn html(&self, uri: &str) -> String {
        let (status, body) = self.get(uri).await;
        assert_eq!(status, StatusCode::OK, "{uri}: {body}");
        body
    }

    async fn cookie(&self) -> String {
        let body = json!({"username": "admin", "password": self.password});
        let req = Request::builder()
            .method("POST")
            .uri("/v1/auth/login")
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(body.to_string()))
            .unwrap();
        let mut req = req;
        req.extensions_mut()
            .insert(ConnectInfo("127.0.0.1:1".parse::<SocketAddr>().unwrap()));
        let res = self.app.clone().oneshot(req).await.unwrap();
        assert_eq!(res.status(), StatusCode::NO_CONTENT);
        let c = res.headers()[header::SET_COOKIE].to_str().unwrap();
        c.split(';').next().unwrap().to_owned()
    }

    async fn post(&self, uri: &str, body: Value) -> (StatusCode, Value) {
        let req = Request::builder()
            .method("POST")
            .uri(uri)
            .header(header::COOKIE, self.cookie().await)
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(body.to_string()))
            .unwrap();
        let (status, body) = self.send(req).await;
        (status, serde_json::from_str(&body).unwrap_or(Value::Null))
    }
}

#[tokio::test]
async fn the_generic_create_is_checked_like_save() {
    let t = setup().await;
    let ty = "lib_generic_cycle";
    let mut p = fixture("price_row", ty);
    p["variants"][0]["body"]["children"][0] =
        json!({"id": "me", "type": ty, "version": 1, "props": {"title": "x"}});
    let (status, body) = t.post("/v1/entities/composition", json!({"data": p})).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{body}");
    assert!(body.to_string().contains("composition.cycle"), "{body}");
    let n: i64 = sqlx::query_scalar("SELECT count(*) FROM site_composition")
        .fetch_one(&t.state.pool)
        .await
        .unwrap();
    assert_eq!(n, 0);
    // The same piece without the cycle is written, and reaches the registry
    // at the next composition command.
    let good = fixture("price_row", ty);
    let (status, body) = t
        .post("/v1/entities/composition", json!({"data": good}))
        .await;
    assert_eq!(status, StatusCode::OK, "{body}");
}
