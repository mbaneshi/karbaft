//! NC-14 (#438): old addresses answer 301 or 410 where the site would
//! otherwise answer 404, and never hide a live page.

#![cfg(feature = "redirects")]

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
    let pw = format!("pw-{}-redirects", std::process::id());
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

async fn rule(
    app: &Router,
    cookie: &str,
    from: &str,
    to: &str,
    kind: &str,
) -> (StatusCode, String) {
    post(
        app,
        cookie,
        "/v1/entities/redirects_rule",
        json!({"data": {"from": from, "to": to, "kind": kind}}),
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

#[tokio::test]
async fn prefix_rule_moves_get_and_head_but_not_post() {
    let (app, cookie, _dir) = site().await;
    let (s, b) = rule(&app, &cookie, "/articles/*", "/blog/*", "moved").await;
    assert!(s.is_success(), "{s} {b}");
    for method in ["GET", "HEAD"] {
        let (status, location, _) = get(&app, method, "/articles/foo").await;
        assert_eq!(status, StatusCode::MOVED_PERMANENTLY, "{method}");
        assert_eq!(location.as_deref(), Some("/blog/foo"));
    }
    let (status, _, _) = get(&app, "POST", "/articles/foo").await;
    assert_ne!(status, StatusCode::MOVED_PERMANENTLY);
}

#[tokio::test]
async fn persian_address_matches_raw_and_escaped_and_a_bad_escape_is_refused_plainly() {
    let (app, cookie, _dir) = site().await;
    let (s, b) = rule(&app, &cookie, "/مقاله-قدیمی", "/blog/new", "moved").await;
    assert!(s.is_success(), "{s} {b}");
    let (status, location, _) = get(
        &app,
        "GET",
        "/%D9%85%D9%82%D8%A7%D9%84%D9%87-%D9%82%D8%AF%DB%8C%D9%85%DB%8C",
    )
    .await;
    assert_eq!(status, StatusCode::MOVED_PERMANENTLY);
    assert_eq!(location.as_deref(), Some("/blog/new"));
    // The framework answers 400 to a path that is not UTF-8 before any handler
    // runs; either way it is a plain refusal, never a redirect or a crash.
    let (status, location, _) = get(&app, "GET", "/%FF%FE").await;
    assert!(
        matches!(status, StatusCode::NOT_FOUND | StatusCode::BAD_REQUEST),
        "{status}"
    );
    assert!(location.is_none());
}

#[tokio::test]
async fn nested_html_address_and_its_trailing_slash_land_in_one_hop() {
    let (app, cookie, _dir) = site().await;
    let (s, b) = rule(
        &app,
        &cookie,
        "/blog/n8n/ch01-mindset.html",
        "/blog/n8n-ch01-mindset",
        "moved",
    )
    .await;
    assert!(s.is_success(), "{s} {b}");
    for uri in [
        "/blog/n8n/ch01-mindset.html",
        "/blog/n8n/ch01-mindset.html/",
    ] {
        let (status, location, _) = get(&app, "GET", uri).await;
        assert_eq!(status, StatusCode::MOVED_PERMANENTLY, "{uri}");
        assert_eq!(location.as_deref(), Some("/blog/n8n-ch01-mindset"), "{uri}");
    }
}

#[tokio::test]
async fn gone_answers_410_with_the_not_found_page() {
    let (app, cookie, _dir) = site().await;
    let (s, b) = rule(&app, &cookie, "/old-offer", "", "gone").await;
    assert!(s.is_success(), "{s} {b}");
    let (status, location, body) = get(&app, "GET", "/old-offer").await;
    assert_eq!(status, StatusCode::GONE);
    assert!(location.is_none());
    assert!(body.contains("html"), "the site's own not-found page");
}

#[tokio::test]
async fn a_live_page_always_wins_over_a_rule() {
    let (app, cookie, _dir) = site().await;
    let page = json!({"data": {"slug": "about", "title": "درباره", "published": true,
        "doc": {"sections": [{"blocks": [{"id": "t", "type": "text", "props": {"markdown": "درباره ما"}}]}]}}});
    let (s, b) = post(&app, &cookie, "/v1/entities/page", page).await;
    assert!(s.is_success(), "{s} {b}");
    let (s, b) = rule(&app, &cookie, "/about", "/elsewhere", "moved").await;
    assert!(s.is_success(), "{s} {b}");
    let (status, _, _) = get(&app, "GET", "/about").await;
    assert_eq!(status, StatusCode::OK);
}

#[tokio::test]
async fn loops_and_off_site_targets_are_refused_at_save() {
    let (app, cookie, _dir) = site().await;
    assert!(
        rule(&app, &cookie, "/a", "/b", "moved")
            .await
            .0
            .is_success()
    );
    let (status, _) = rule(&app, &cookie, "/b", "/a", "moved").await;
    assert!(!status.is_success(), "a circle must be refused");
    let (status, _) = rule(&app, &cookie, "/self", "/self", "moved").await;
    assert!(!status.is_success(), "a rule to itself must be refused");
    for to in [
        "https://elsewhere.example/x",
        "//evil.example",
        "/a?x=1",
        "/a#b",
        "/a\\b",
    ] {
        let (status, _) = rule(&app, &cookie, "/c", to, "moved").await;
        assert!(!status.is_success(), "{to} must be refused");
    }
    let (status, _) = rule(&app, &cookie, "/c", "/d", "gone").await;
    assert!(!status.is_success(), "gone takes no target");
}

#[tokio::test]
async fn a_chain_answers_with_the_final_address() {
    let (app, cookie, _dir) = site().await;
    assert!(
        rule(&app, &cookie, "/a", "/b", "moved")
            .await
            .0
            .is_success()
    );
    assert!(
        rule(&app, &cookie, "/b", "/c", "moved")
            .await
            .0
            .is_success()
    );
    let (status, location, _) = get(&app, "GET", "/a").await;
    assert_eq!(status, StatusCode::MOVED_PERMANENTLY);
    assert_eq!(location.as_deref(), Some("/c"));
}

#[tokio::test]
async fn a_site_with_no_rules_answers_as_before() {
    let (app, _cookie, _dir) = site().await;
    let (status, _, _) = get(&app, "GET", "/nothing-here").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let (status, location, _) = get(&app, "GET", "/about/").await;
    assert_eq!(status, StatusCode::MOVED_PERMANENTLY);
    assert_eq!(location.as_deref(), Some("/about"));
}

#[tokio::test]
async fn a_switched_off_redirects_module_moves_nothing() {
    let (app, cookie, _dir) = site().await;
    let (s, b) = rule(&app, &cookie, "/articles/*", "/blog/*", "moved").await;
    assert!(s.is_success(), "{s} {b}");
    let (s, b) = post(
        &app,
        &cookie,
        "/v1/commands/modules.set_enabled",
        json!({"module": "redirects", "enabled": false}),
    )
    .await;
    assert!(s.is_success(), "{s} {b}");
    let (status, location, _) = get(&app, "GET", "/articles/foo").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(location, None);
}

/// Two spellings of one address are both accepted; the older rule answers.
#[tokio::test]
async fn two_rules_for_one_address_the_older_one_answers() {
    let (app, cookie, _dir) = site().await;
    for (from, to) in [
        ("/Twice", "/about"),
        ("/twice", "/blog"),
        ("/twice/", "/contact"),
        ("/deep/*", "/about"),
        ("/Deep/*", "/blog"),
    ] {
        let (status, body) = rule(&app, &cookie, from, to, "moved").await;
        assert!(status.is_success(), "{from}: {body}");
    }
    for uri in ["/twice", "/Twice", "/deep/x"] {
        let (_, location, _) = get(&app, "GET", uri).await;
        assert_eq!(location.as_deref(), Some("/about"), "{uri}");
    }
}

async fn row(app: &Router, cookie: &str, id: &str) -> Value {
    let req = Request::get(format!("/v1/entities/redirects_rule/{id}"))
        .header(header::COOKIE, cookie)
        .body(Body::empty())
        .unwrap();
    let res = app.clone().oneshot(req).await.unwrap();
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    serde_json::from_slice(&bytes).unwrap()
}

async fn change(
    app: &Router,
    cookie: &str,
    id: &str,
    from: &str,
    to: &str,
) -> (StatusCode, String) {
    let version = row(app, cookie, id).await["version"].clone();
    let input = json!({"id": id, "version": version,
                       "data": {"from": from, "to": to, "kind": "moved"}});
    post(app, cookie, "/v1/commands/redirects_rule.update", input).await
}

fn id_of(body: &str) -> String {
    let v: Value = serde_json::from_str(body).unwrap();
    v["id"].as_str().unwrap().to_owned()
}

/// A saved rule is checked again when it is changed, not only when it is made.
#[tokio::test]
async fn a_change_that_closes_a_circle_is_refused_and_changes_nothing() {
    let (app, cookie, _dir) = site().await;
    assert!(
        rule(&app, &cookie, "/a", "/b", "moved")
            .await
            .0
            .is_success()
    );
    let (status, body) = rule(&app, &cookie, "/b", "/c", "moved").await;
    assert!(status.is_success(), "{body}");
    let (status, _) = change(&app, &cookie, &id_of(&body), "/b", "/a").await;
    assert!(!status.is_success(), "a circle must be refused");
    let (_, location, _) = get(&app, "GET", "/a").await;
    assert_eq!(location.as_deref(), Some("/c"));
}

/// Editing a rule does not hand its address to a younger one.
#[tokio::test]
async fn the_older_rule_still_answers_after_it_was_changed() {
    let (app, cookie, _dir) = site().await;
    let (_, first) = rule(&app, &cookie, "/twice", "/one", "moved").await;
    assert!(
        rule(&app, &cookie, "/Twice", "/two", "moved")
            .await
            .0
            .is_success()
    );
    tokio::time::sleep(std::time::Duration::from_millis(5)).await;
    let (status, body) = change(&app, &cookie, &id_of(&first), "/twice", "/three").await;
    assert!(status.is_success(), "{body}");
    let (_, location, _) = get(&app, "GET", "/twice").await;
    assert_eq!(location.as_deref(), Some("/three"));
}

/// The last of many rules answers too.
#[tokio::test]
async fn every_rule_is_read_however_many_there_are() {
    let (app, cookie, dir) = site().await;
    assert!(
        rule(&app, &cookie, "/old-0", "/new-0", "moved")
            .await
            .0
            .is_success()
    );
    let pool = karb_core::db::open(dir.path()).await.unwrap();
    sqlx::query(
        "WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < 1500)
         INSERT INTO redirects_redirects_rule (id, data, version, search_key, created_at, updated_at)
         SELECT 'r' || i, json_object('from', '/old-' || i, 'to', '/new-' || i, 'kind', 'moved'),
                1, '', '2999-01-01T00:00:00.000Z', '2999-01-01T00:00:00.000Z' FROM n",
    )
    .execute(&pool)
    .await
    .unwrap();
    for i in [0, 1, 100, 1000, 1500] {
        let (_, location, _) = get(&app, "GET", &format!("/old-{i}")).await;
        assert_eq!(location, Some(format!("/new-{i}")));
    }
}

/// One stored rule that cannot be read is passed over; the others answer.
#[tokio::test]
async fn an_unreadable_rule_silences_only_itself() {
    let (app, cookie, dir) = site().await;
    let (_, bad) = rule(&app, &cookie, "/broken", "/x", "moved").await;
    assert!(
        rule(&app, &cookie, "/old", "/new", "moved")
            .await
            .0
            .is_success()
    );
    let pool = karb_core::db::open(dir.path()).await.unwrap();
    sqlx::query("UPDATE redirects_redirects_rule SET data = '{\"from\":5}' WHERE id = ?")
        .bind(id_of(&bad))
        .execute(&pool)
        .await
        .unwrap();
    let (status, location, _) = get(&app, "GET", "/old").await;
    assert_eq!(status, StatusCode::MOVED_PERMANENTLY);
    assert_eq!(location.as_deref(), Some("/new"));
    assert_eq!(get(&app, "GET", "/broken").await.0, StatusCode::NOT_FOUND);
}

async fn switch(app: &Router, cookie: &str, module: &str, on: bool) {
    let to = json!({"module": module, "enabled": on});
    let (status, body) = post(app, cookie, "/v1/commands/modules.set_enabled", to).await;
    assert!(status.is_success(), "{status} {body}");
}

/// A module's page is asked like the site's own: where it is not there, its
/// module on or off, the owner's list answers; what stands is never hidden.
#[tokio::test]
#[cfg(feature = "shop")]
async fn a_modules_missing_page_asks_the_list_on_and_off() {
    let (app, cookie, _dir) = site().await;
    let made = async |type_: &str, data: Value| {
        let uri = format!("/v1/entities/{type_}");
        let (status, body) = post(&app, &cookie, &uri, json!({"data": data})).await;
        assert!(status.is_success(), "{status} {body}");
        serde_json::from_str::<Value>(&body).unwrap()["id"].clone()
    };
    let things = json!({"name": "c", "slug": "things", "position": 1, "attributes": [],
                        "published": true});
    let things = made("shop_category", things).await;
    let lamp = json!({"name": "x", "slug": "lamp", "code": "C1", "category": things,
                      "price_rial": 1000, "in_stock": true, "photos": [], "description": "",
                      "attributes": [], "published": true});
    made("shop_product", lamp).await;
    for from in ["/products/gone", "/products/lamp", "/en/products/gone"] {
        let to = "/blog/new";
        assert!(rule(&app, &cookie, from, to, "moved").await.0.is_success());
    }
    let moved = (StatusCode::MOVED_PERMANENTLY, Some("/blog/new".to_owned()));
    let seen = async |method: &str, uri: &str| {
        let (status, location, _) = get(&app, method, uri).await;
        (status, location)
    };
    for method in ["GET", "HEAD"] {
        assert_eq!(seen(method, "/products/gone").await, moved, "{method}");
        assert_eq!(seen(method, "/en/products/gone").await, moved, "{method}");
        let none = (StatusCode::NOT_FOUND, None);
        assert_eq!(seen(method, "/products/other").await, none, "{method}");
        // The page that stands wins over its own rule.
        assert_eq!(seen(method, "/products/lamp").await, (StatusCode::OK, None));
    }
    switch(&app, &cookie, "shop", false).await;
    assert_eq!(seen("GET", "/products/gone").await, moved);
    assert_eq!(seen("GET", "/products/lamp").await, moved);
    let none = (StatusCode::NOT_FOUND, None);
    assert_eq!(seen("GET", "/products/other").await, none);
}

/// An address that is one visitor's own, or the API's, never asks the list: a
/// wide rule leads nobody away from a cancel link or an order.
#[tokio::test]
async fn a_visitors_own_address_never_asks_the_list() {
    let (app, cookie, _dir) = site().await;
    for from in ["/b/*", "/orders/*", "/proposal/*", "/v1/*", "/products/*"] {
        assert!(
            rule(&app, &cookie, from, "/blog/new", "moved")
                .await
                .0
                .is_success()
        );
    }
    let mut own = vec!["/v1/nothing"];
    if cfg!(feature = "appointments") {
        own.extend([
            "/b/cancel/wrong",
            "/b/home/bk/code/x",
            "/b/home/bk/done/x",
            "/b/home/bk/ticket/x",
        ]);
    }
    if cfg!(feature = "shop") {
        own.push("/orders/wrong");
    }
    for uri in own {
        let (status, location, _) = get(&app, "GET", uri).await;
        assert_eq!((status, location), (StatusCode::NOT_FOUND, None), "{uri}");
    }
    // A send is never led elsewhere: its body would be lost.
    if cfg!(feature = "shop") {
        switch(&app, &cookie, "shop", false).await;
        let send = Request::post("/products/gone")
            .header(header::CONTENT_TYPE, "application/x-www-form-urlencoded")
            .body(Body::from("name=x"));
        let res = app.clone().oneshot(send.unwrap()).await.unwrap();
        assert_eq!(res.status(), StatusCode::NOT_FOUND);
    }
}
