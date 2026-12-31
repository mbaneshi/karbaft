//! A site in memory with an owner and a writer, asked over its addresses: for
//! the tests of the modules' dashboard reads.
#![allow(dead_code)]

use axum::{
    Router,
    body::Body,
    http::{Request, header},
};
use http_body_util::BodyExt;
use karb_core::{auth::create_user, config::Config};
use karb_server::app::build_app;
use serde_json::{Value, json};
use tower::ServiceExt;

pub struct Site {
    _dir: tempfile::TempDir,
    pub pool: sqlx::SqlitePool,
    app: Router,
    pub boss: String,
    pub writer: String,
}

impl Site {
    pub async fn new() -> Site {
        let dir = tempfile::tempdir().unwrap();
        let (app, state) = build_app(Config::minimal(dir.path())).await.unwrap();
        let mut cookies = vec![];
        for (user, role) in [("boss", "admin"), ("writer", "writer")] {
            create_user(&state.pool, user, "pw-123456", role)
                .await
                .unwrap();
            let body = json!({"username": user, "password": "pw-123456"});
            let req = Request::post("/v1/auth/login")
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(body.to_string()))
                .unwrap();
            let res = app.clone().oneshot(req).await.unwrap();
            let cookie = res.headers()[header::SET_COOKIE].to_str().unwrap();
            cookies.push(cookie.split(';').next().unwrap().to_owned());
        }
        let (writer, boss) = (cookies.pop().unwrap(), cookies.pop().unwrap());
        Site {
            _dir: dir,
            pool: state.pool.clone(),
            app,
            boss,
            writer,
        }
    }

    pub async fn send(&self, who: &str, method: &str, uri: &str, body: Body) -> (u16, Value) {
        let req = Request::builder()
            .method(method)
            .uri(uri)
            .header(header::COOKIE, who)
            .header(header::CONTENT_TYPE, "application/json")
            .body(body)
            .unwrap();
        let res = self.app.clone().oneshot(req).await.unwrap();
        let status = res.status().as_u16();
        let bytes = res.into_body().collect().await.unwrap().to_bytes();
        (
            status,
            serde_json::from_slice(&bytes).unwrap_or(Value::Null),
        )
    }

    pub async fn run(&self, command: &str, input: Value) -> Value {
        let uri = format!("/v1/commands/{command}");
        let body = Body::from(input.to_string());
        let (status, out) = self.send(&self.boss, "POST", &uri, body).await;
        assert_eq!(status, 200, "{command}: {out}");
        out
    }

    pub async fn create(&self, type_: &str, data: Value) -> String {
        let out = self
            .run(&format!("{type_}.create"), json!({"data": data}))
            .await;
        out["id"].as_str().unwrap().to_owned()
    }

    pub async fn read(&self, who: &str, name: &str) -> (u16, Value) {
        let uri = format!("/v1/reads/{name}");
        self.send(who, "GET", &uri, Body::empty()).await
    }

    pub async fn given(&self, name: &str) -> Value {
        let (status, out) = self.read(&self.boss, name).await;
        assert_eq!(status, 200, "{name}: {out}");
        out
    }
}
