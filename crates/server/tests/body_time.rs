//! A request's body has a time limit, over a real socket: a slow sender who
//! keeps sending gets through, one who stops is answered 408 and let go.

use axum::{
    body::Body,
    http::{Request, header},
};
use karb_core::{auth::create_user, config::Config};
use karb_server::app::build_app_with;
use karb_server::body_time::BodyTime;
use serde_json::json;
use std::net::SocketAddr;
use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tower::ServiceExt;

/// Sends the head of a POST saying the body's length, then `parts` of it,
/// `every` apart, `size` bytes each, and reads until the server closes.
/// `None`: it did not close in ten seconds.
async fn post(
    at: SocketAddr,
    uri: &str,
    headers: &str,
    body: &[u8],
    (size, parts): (usize, usize),
    every: Duration,
) -> Option<String> {
    let stream = TcpStream::connect(at).await.unwrap();
    let (mut read, mut write) = stream.into_split();
    let head = format!(
        "POST {uri} HTTP/1.1\r\nhost: localhost\r\nconnection: close\r\n\
         sec-fetch-site: same-origin\r\n{headers}content-length: {}\r\n\r\n",
        body.len()
    );
    write.write_all(head.as_bytes()).await.unwrap();
    let body = body.to_vec();
    let sending = tokio::spawn(async move {
        for piece in body.chunks(size).take(parts) {
            tokio::time::sleep(every).await;
            if write.write_all(piece).await.is_err() {
                break;
            }
        }
        // Kept open: a sender who stops does not hang up.
        tokio::time::sleep(Duration::from_secs(30)).await;
        drop(write);
    });
    let mut all = Vec::new();
    let closed = tokio::time::timeout(Duration::from_secs(10), read.read_to_end(&mut all)).await;
    sending.abort();
    closed.ok()?.ok();
    Some(String::from_utf8_lossy(&all).into_owned())
}

#[tokio::test(flavor = "multi_thread")]
async fn a_body_has_a_time_limit() {
    let dir = tempfile::tempdir().unwrap();
    let (app, state) = build_app_with(
        Config::minimal(dir.path()),
        karb_modules::all(),
        Default::default(),
    )
    .await
    .unwrap();
    // A run-time password: no secret literal in the source.
    let password = format!("{:x}{:x}", rand::random::<u64>(), rand::random::<u64>());
    create_user(&state.pool, "admin", &password, "admin")
        .await
        .unwrap();
    let sign_in = Request::post("/v1/auth/login")
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(
            json!({"username": "admin", "password": password}).to_string(),
        ))
        .unwrap();
    let signed = app.clone().oneshot(sign_in).await.unwrap();
    let cookie = signed.headers()[header::SET_COOKIE].to_str().unwrap();
    let cookie = format!("cookie: {}\r\n", cookie.split(';').next().unwrap());

    *state.body_time.write().unwrap() = BodyTime {
        idle: Duration::from_millis(600),
        start: Duration::from_millis(1500),
        bytes_per_second: 1000,
    };
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let at = listener.local_addr().unwrap();
    tokio::spawn(async move {
        let app = app.into_make_service_with_connect_info::<SocketAddr>();
        axum::serve(listener, app).await.unwrap();
    });
    let step = Duration::from_millis(250);
    let as_json = "content-type: application/json\r\n";
    let signed_json = format!("{cookie}{as_json}");
    let signed_file = format!("{cookie}content-type: text/plain\r\n");

    // Slow, past the time every body gets, and faster than the least rate.
    let long = json!({"username": "nobody", "password": "x".repeat(3900)}).to_string();
    let parts = (400, usize::MAX);
    let got = post(at, "/v1/auth/login", as_json, long.as_bytes(), parts, step).await;
    let got = got.unwrap();
    assert!(got.starts_with("HTTP/1.1 401"), "{got}");

    // Sign-in, a command and an upload.
    let off = json!({"module": "crm", "enabled": false}).to_string() + &" ".repeat(1000);
    let upload = "/v1/storage/small?filename=a.txt";
    let file = "x".repeat(1000);
    let command = "/v1/commands/modules.set_enabled";
    for (uri, headers, body) in [
        ("/v1/auth/login", as_json, &long),
        (command, signed_json.as_str(), &off),
        (upload, signed_file.as_str(), &file),
    ] {
        // Stops after a first piece that is a whole value; and trickles,
        // never silent for long.
        for parts in [(500, 1), (1, 100)] {
            let got = post(at, uri, headers, body.as_bytes(), parts, step).await;
            let got = got.unwrap_or_else(|| panic!("{uri}: still open"));
            assert!(got.starts_with("HTTP/1.1 408"), "{uri}: {got}");
            assert!(got.contains("connection: close"), "{uri}: {got}");
            assert!(got.contains("request.body_timeout"), "{uri}: {got}");
        }
    }
    // Nothing ran and nothing was kept.
    for sql in [
        "SELECT count(*) FROM site_modules WHERE enabled = 0",
        "SELECT count(*) FROM storage_object",
    ] {
        match sqlx::query_scalar::<_, i64>(sql)
            .fetch_one(&state.pool)
            .await
        {
            Ok(n) => assert_eq!(n, 0, "{sql}"),
            Err(e) => panic!("{sql}: {e}"),
        }
    }

    // Nothing is held: the next one is served at once.
    let got = post(at, "/v1/auth/login", as_json, b"{}", (2, 1), Duration::ZERO).await;
    let got = got.unwrap();
    assert!(!got.starts_with("HTTP/1.1 408"), "{got}");
}
