//! A build without booking still answers booking's addresses; no visitor may read `??` there.
use axum::{body::Body, http::Request};
use http_body_util::BodyExt;
use karb_core::config::Config;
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
