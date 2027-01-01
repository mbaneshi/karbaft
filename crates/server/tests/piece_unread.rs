//! A saved piece this build cannot read (written by a later version): the
//! page still answers, a preview says something is missing, and the log names
//! the row, never the piece's words.
//!
//! One test in this file: it sets the process-wide log subscriber.
#![cfg(all(feature = "leads", feature = "appointments"))]

use axum::{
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
};
use karb_server::app::build_app_with;
use karb_site::{SiteModule, library};
use serde_json::{Value, json};
use std::io::Write;
use std::net::SocketAddr;
use std::sync::{Arc, Mutex};
use tower::ServiceExt;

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

#[derive(Clone, Default)]
struct Log(Arc<Mutex<Vec<u8>>>);

impl Write for Log {
    fn write(&mut self, b: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(b);
        Ok(b.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

#[tokio::test]
async fn a_preview_says_a_saved_piece_is_missing_and_the_log_keeps_its_words_out() {
    let log = Log::default();
    let writer = log.clone();
    tracing_subscriber::fmt()
        .with_max_level(tracing::Level::TRACE)
        .with_ansi(false)
        .with_writer(move || writer.clone())
        .init();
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
    let run = async |command: &str, input: Value| {
        let out = state.commands.run(&admin, command, input).await;
        out.unwrap_or_else(|e| panic!("{command}: {e:?}"))
    };
    let layout = json!({"group": "layout", "value": {"enabled": true}, "version": 0});
    run("settings.update", layout).await;

    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../core/tests/fixtures/pieces/price_row.json"
    );
    let mut piece: Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    piece["type"] = json!("lib_unread");
    piece["label"] = json!("piece-label-words");
    run(
        "composition.save",
        json!({"piece": piece, "base_version": 0}),
    )
    .await;
    let row = json!({"id": "pr1", "type": "lib_unread", "version": 1,
                     "props": {"title": "piece-content-words"}});
    let doc = json!({"sections": [{"blocks": [row]}]});
    run(
        "page.create",
        json!({"data": {"slug": "prices", "title": "t", "published": true, "doc": doc.clone()}}),
    )
    .await;

    let send = async |mut req: Request<Body>| {
        req.extensions_mut()
            .insert(ConnectInfo("127.0.0.1:1".parse::<SocketAddr>().unwrap()));
        let res = app.clone().oneshot(req).await.unwrap();
        let (status, headers) = (res.status(), res.headers().clone());
        let body = res.into_body().collect().await.unwrap().to_bytes();
        (status, headers, String::from_utf8(body.to_vec()).unwrap())
    };
    let visit = async || {
        let req = Request::builder()
            .uri("/prices")
            .body(Body::empty())
            .unwrap();
        let (status, _, html) = send(req).await;
        assert_eq!(status, StatusCode::OK, "{html}");
        html
    };
    assert!(visit().await.contains("piece-content-words"));

    // A later version's row: one key this build does not know, and its value.
    let changed = sqlx::query(
        "UPDATE site_composition SET data = json_set(data, '$.future_key', 'future-value-words')",
    )
    .execute(&state.pool)
    .await
    .unwrap();
    assert_eq!(changed.rows_affected(), 1);
    let mut conn = state.pool.acquire().await.unwrap();
    library::sync(&mut conn).await.unwrap();
    drop(conn);

    let visitor = visit().await;
    assert!(!visitor.contains("piece-content-words"), "{visitor}");
    assert!(!visitor.contains("piece-unread"), "{visitor}");

    let login = Request::builder()
        .method("POST")
        .uri("/v1/auth/login")
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(
            json!({"username": "admin", "password": password}).to_string(),
        ))
        .unwrap();
    let (status, headers, _) = send(login).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let cookie = headers[header::SET_COOKIE].to_str().unwrap();
    let preview = Request::builder()
        .method("POST")
        .uri("/v1/theme/preview")
        .header(header::COOKIE, cookie.split(';').next().unwrap())
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(json!({"page": "prices"}).to_string()))
        .unwrap();
    let (status, _, body) = send(preview).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let html = serde_json::from_str::<Value>(&body).unwrap()["html"]
        .as_str()
        .unwrap()
        .to_owned();
    assert!(html.contains("piece-unread"), "{html}");

    let log = String::from_utf8(log.0.lock().unwrap().clone()).unwrap();
    assert!(log.contains("stored piece does not read; skipped"), "{log}");
    assert!(log.contains("saved piece not available; left out"), "{log}");
    let own: Vec<&str> = log
        .lines()
        .filter(|l| l.contains("stored piece") || l.contains("saved piece"))
        .collect();
    for word in [
        "piece-label-words",
        "piece-content-words",
        "future-value-words",
        "lib_unread",
    ] {
        assert!(own.iter().all(|l| !l.contains(word)), "{word}: {own:#?}");
    }
}
