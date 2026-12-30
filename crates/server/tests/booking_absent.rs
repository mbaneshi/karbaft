//! A build without booking still answers booking's addresses; no visitor may read `??` there.
use axum::{body::Body, http::Request};
use http_body_util::BodyExt;
use karb_core::auth::{Actor, ActorKind};
use karb_core::config::Config;
use karb_core::ctx::Ctx;
use serde_json::json;
use tower::ServiceExt;

#[tokio::test]
async fn a_build_without_booking_shows_words_not_marks() {
    let dir = tempfile::tempdir().unwrap();
    let (app, _s) = karb_server::app::build_app(Config::minimal(dir.path()))
        .await
        .unwrap();
    let mut bad = vec![];
    for uri in [
        "/b/cancel/made-up",
        "/b/home/x/done/made-up",
        "/b/home/x/ticket/made-up",
        "/b/home/x/code/made-up",
    ] {
        let res = app
            .clone()
            .oneshot(Request::get(uri).body(Body::empty()).unwrap())
            .await
            .unwrap();
        let st = res.status();
        let body = String::from_utf8_lossy(&res.into_body().collect().await.unwrap().to_bytes())
            .into_owned();
        let main = body
            .split("<main")
            .nth(1)
            .unwrap_or(&body)
            .split("</main")
            .next()
            .unwrap()
            .to_owned();
        let text = regexless(&main);
        println!("PAGE {uri} {st} {text}");
        if body.contains("??") {
            bad.push(uri);
        }
    }
    assert!(bad.is_empty(), "?? on {bad:?}");
}
/// A page can still carry the booking block, and a visitor an old link: the
/// site was built with booking before.
#[tokio::test]
async fn an_old_link_to_a_page_with_the_block_shows_words_not_marks() {
    let dir = tempfile::tempdir().unwrap();
    let (app, state) = karb_server::app::build_app(Config::minimal(dir.path()))
        .await
        .unwrap();
    let owner = Ctx::system(Actor {
        sub: "owner".into(),
        username: "owner".into(),
        perms: vec!["*:*".into()],
        kind: ActorKind::Human,
    });
    let doc = json!({"sections": [{"blocks": [{"id": "bk", "type": "booking", "props": {}}]}]});
    let page = json!({"slug": "book", "title": "نوبت", "published": true, "doc": doc});
    state
        .commands
        .run(&owner, "page.create", json!({ "data": page }))
        .await
        .unwrap();
    let mut bad = vec![];
    for (method, uri) in [
        ("GET", "/book"),
        ("GET", "/b/book/bk/code/old"),
        ("GET", "/b/book/bk/done/old"),
        ("GET", "/b/book/bk/ticket/old"),
        ("POST", "/b/book/bk/hold"),
        ("POST", "/b/book/bk/confirm"),
        ("GET", "/b/cancel/old"),
        ("POST", "/b/cancel/old"),
    ] {
        let req = Request::builder()
            .method(method)
            .uri(uri)
            .header("content-type", "application/x-www-form-urlencoded")
            .body(Body::empty())
            .unwrap();
        let res = app.clone().oneshot(req).await.unwrap();
        let status = res.status();
        assert!(!status.is_server_error(), "{method} {uri}: {status}");
        let body = res.into_body().collect().await.unwrap().to_bytes();
        if String::from_utf8_lossy(&body).contains("??") {
            bad.push(format!("{method} {uri}"));
        }
    }
    assert!(bad.is_empty(), "?? on {bad:?}");
}

fn regexless(s: &str) -> String {
    let (mut out, mut tag) = (String::new(), true);
    for c in s.chars() {
        match c {
            '<' => tag = true,
            '>' => {
                tag = false;
                out.push(' ')
            }
            c if !tag => out.push(c),
            _ => {}
        }
    }
    out.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .chars()
        .take(160)
        .collect()
}
