//! NC-12 (#436): a card may link, carry an image and a marker; a section may
//! carry an anchor. Through the real app.

use axum::{
    Router,
    body::Body,
    http::{Request, StatusCode, header},
};
use http_body_util::BodyExt;
use karb_core::{auth::create_user, config::Config};
use karb_server::app::build_app;
use serde_json::{Value, json};
use tower::ServiceExt;

async fn site() -> (Router, String, tempfile::TempDir) {
    let dir = tempfile::tempdir().unwrap();
    let (app, state) = build_app(Config::minimal(dir.path())).await.unwrap();
    // Built at run time so no secret-looking literal sits in the source.
    let pw = format!("pw-{}-cards", std::process::id());
    create_user(&state.pool, "admin", &pw, "admin")
        .await
        .unwrap();
    let res = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/v1/auth/login")
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(
                    json!({"username": "admin", "password": pw}).to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    let cookie = res.headers()[header::SET_COOKIE]
        .to_str()
        .unwrap()
        .split(';')
        .next()
        .unwrap()
        .to_owned();
    (app, cookie, dir)
}

async fn post(app: &Router, cookie: &str, uri: &str, body: Value) -> (StatusCode, String) {
    let res = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri(uri)
                .header(header::COOKIE, cookie)
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(body.to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
    let status = res.status();
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    (status, String::from_utf8_lossy(&bytes).into_owned())
}

async fn entity(app: &Router, cookie: &str, ty: &str, data: Value) -> (StatusCode, String) {
    post(
        app,
        cookie,
        &format!("/v1/entities/{ty}"),
        json!({ "data": data }),
    )
    .await
}

async fn get(app: &Router, method: &str, uri: &str) -> (StatusCode, Option<String>, String) {
    let res = app
        .clone()
        .oneshot(
            Request::builder()
                .method(method)
                .uri(uri)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    let status = res.status();
    let location = res
        .headers()
        .get(header::LOCATION)
        .map(|v| v.to_str().unwrap().to_owned());
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    (
        status,
        location,
        String::from_utf8_lossy(&bytes).into_owned(),
    )
}

fn cards_page(section_extra: Value, item: Value) -> Value {
    let mut section = json!({"blocks": [{"id": "c", "type": "cards", "props": {"items": [item]}}]});
    for (k, v) in section_extra.as_object().unwrap() {
        section[k] = v.clone();
    }
    json!({"slug": "problems", "title": "مشکلات", "published": true, "doc": {"sections": [section]}})
}

#[tokio::test]
async fn a_card_links_shows_its_marker_and_the_section_has_an_anchor() {
    let (app, cookie, _d) = site().await;
    let data = cards_page(
        json!({"anchor": "problems"}),
        json!({"title": "شکست ایمپلنت", "body": "بررسی علت", "href": "/diagnosis", "marker": "01"}),
    );
    let (s, b) = entity(&app, &cookie, "page", data).await;
    assert!(s.is_success(), "{s} {b}");
    let (status, _, html) = get(&app, "GET", "/problems").await;
    assert_eq!(status, StatusCode::OK);
    assert!(html.contains("<section id=\"problems\""), "{html}");
    assert!(
        html.contains("<a class=\"card-link\" href=\"/diagnosis\">شکست ایمپلنت</a>"),
        "{html}"
    );
    assert!(
        html.contains("<span class=\"card-marker\">01</span>"),
        "{html}"
    );
}

#[tokio::test]
async fn a_card_without_the_new_fields_renders_as_before() {
    let (app, cookie, _d) = site().await;
    let (s, b) = entity(
        &app,
        &cookie,
        "page",
        cards_page(json!({}), json!({"title": "ساده"})),
    )
    .await;
    assert!(s.is_success(), "{s} {b}");
    let (_, _, html) = get(&app, "GET", "/problems").await;
    assert!(html.contains("<h3>ساده</h3>"), "{html}");
    assert!(
        !html.contains("class=\"card-link\"") && !html.contains("class=\"card-marker\""),
        "{html}"
    );
    assert!(!html.contains("<section id="), "{html}");
}

#[tokio::test]
async fn bad_anchor_link_and_image_without_alt_are_refused() {
    let (app, cookie, _d) = site().await;
    for (extra, item) in [
        (json!({"anchor": "Bad Anchor"}), json!({"title": "t"})),
        (
            json!({}),
            json!({"title": "t", "href": "javascript:alert(1)"}),
        ),
        (json!({}), json!({"title": "t", "image_src": "/media/x"})),
    ] {
        let (s, b) = entity(
            &app,
            &cookie,
            "page",
            cards_page(extra.clone(), item.clone()),
        )
        .await;
        assert!(!s.is_success(), "{extra} {item} was accepted: {b}");
    }
}
