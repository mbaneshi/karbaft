//! What the assistant's reading and linking addresses answer: the status, the
//! headers and the whole body of each answer and refusal.

mod bot_common;

use axum::{
    body::Body,
    http::{Request, header},
};
use bot_common::*;
use http_body_util::BodyExt;
use karb_core::auth::create_user;
use serde_json::{Value, json};
use tower::ServiceExt;

struct Said {
    status: u16,
    kind: String,
    cache: String,
    body: Value,
}

async fn ask(t: &T, method: &str, uri: &str, cookie: Option<&str>) -> Said {
    let mut req = Request::builder().method(method).uri(uri);
    if let Some(cookie) = cookie {
        req = req.header(header::COOKIE, cookie);
    }
    let res = t.app.clone().oneshot(req.body(Body::empty()).unwrap());
    let res = res.await.unwrap();
    let named = |name| {
        let value = res.headers().get(name);
        value.map_or(String::new(), |v| v.to_str().unwrap().to_owned())
    };
    let (kind, cache) = (named(header::CONTENT_TYPE), named(header::CACHE_CONTROL));
    let status = res.status().as_u16();
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    let body = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
    Said {
        status,
        kind,
        cache,
        body,
    }
}

fn refused(said: &Said, status: u16, title: &str, code: &str, detail: &str) {
    assert_eq!(said.status, status);
    assert_eq!(said.kind, "application/problem+json");
    let want = json!({"type": format!("/errors/{code}"), "title": title, "status": status,
        "code": code, "detail": detail});
    assert_eq!(said.body, want);
}

const READS: [(&str, &str); 3] = [
    ("GET", "/v1/agent/conversations"),
    ("GET", "/v1/agent/conversations/none"),
    ("GET", "/v1/agent/turns/none"),
];
const LINKS: [(&str, &str); 3] = [
    ("GET", "/v1/bot/links"),
    ("DELETE", "/v1/bot/links/none"),
    ("POST", "/v1/bot/link-codes"),
];

async fn reader(t: &T) -> String {
    sqlx::query(
        "INSERT INTO roles (id, name, perms) VALUES ('r-reader', 'reader', '[\"page:read\"]')",
    )
    .execute(&t.state.pool)
    .await
    .unwrap();
    let made = format!("pw-{}", 123_456);
    create_user(&t.state.pool, "reader", &made, "reader")
        .await
        .unwrap();
    login(&t.app, "reader").await
}

#[tokio::test]
async fn nobody_signed_in_is_told_only_that() {
    let t = setup().await;
    for (method, uri) in READS.into_iter().chain(LINKS) {
        let said = ask(&t, method, uri, None).await;
        refused(
            &said,
            401,
            "Unauthorized",
            "auth.unauthenticated",
            "authentication required",
        );
    }
}

/// The reads and the code need the right to chat; a person's own links do not.
#[tokio::test]
async fn the_right_to_chat_is_asked_where_it_was() {
    let t = setup().await;
    let cookie = reader(&t).await;
    for (method, uri) in READS.into_iter().chain([("POST", "/v1/bot/link-codes")]) {
        let said = ask(&t, method, uri, Some(&cookie)).await;
        refused(
            &said,
            403,
            "Forbidden",
            "auth.forbidden",
            "you do not have permission",
        );
    }
    let said = ask(&t, "GET", "/v1/bot/links", Some(&cookie)).await;
    assert_eq!((said.status, said.body), (200, json!({"links": []})));
}

#[tokio::test]
async fn what_is_not_there_is_said_in_the_same_words() {
    let t = setup().await;
    let admin = Some(t.admin.as_str());
    let said = ask(&t, "GET", "/v1/agent/conversations", admin).await;
    assert_eq!(said.status, 200);
    assert_eq!(said.kind, "application/json");
    assert_eq!(said.body, json!({"conversations": []}));
    let said = ask(&t, "GET", "/v1/agent/conversations/none", admin).await;
    let detail = "conversation not found";
    refused(
        &said,
        404,
        "Not Found",
        "agent.conversation_not_found",
        detail,
    );
    let said = ask(&t, "GET", "/v1/agent/turns/none", admin).await;
    refused(
        &said,
        404,
        "Not Found",
        "agent.turn_not_found",
        "turn not found",
    );
    let said = ask(&t, "DELETE", "/v1/bot/links/none", admin).await;
    refused(
        &said,
        404,
        "Not Found",
        "bot.link_not_found",
        "link not found",
    );
}

#[tokio::test]
async fn a_code_and_a_link_are_answered_as_they_were() {
    let t = setup().await;
    let admin = Some(t.admin.as_str());
    let said = ask(&t, "POST", "/v1/bot/link-codes", admin).await;
    assert_eq!(said.status, 200);
    assert_eq!(said.cache, "no-store");
    let keys: Vec<&String> = said.body.as_object().unwrap().keys().collect();
    assert_eq!(keys, ["code", "expires_at"]);
    // Whatever is sent with the ask is not read.
    let req = Request::builder()
        .method("POST")
        .uri("/v1/bot/link-codes")
        .header(header::COOKIE, &t.admin)
        .header(header::CONTENT_TYPE, "text/plain")
        .body(Body::from("anything"))
        .unwrap();
    let res = t.app.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status().as_u16(), 200);

    let (_, link_id) = link(&t, "ext:7").await;
    let said = ask(&t, "GET", "/v1/bot/links", admin).await;
    assert_eq!(said.status, 200);
    let row = said.body["links"][0].as_object().unwrap();
    let keys: Vec<&String> = row.keys().collect();
    assert_eq!(
        keys,
        [
            "created_at",
            "expires_at",
            "external_ref",
            "id",
            "last_used_at"
        ]
    );
    assert_eq!(row["external_ref"], "ext:7");

    // Another person's link is the same "not there".
    let other = reader(&t).await;
    let path = format!("/v1/bot/links/{link_id}");
    let said = ask(&t, "DELETE", &path, Some(&other)).await;
    refused(
        &said,
        404,
        "Not Found",
        "bot.link_not_found",
        "link not found",
    );

    let said = ask(&t, "DELETE", &path, admin).await;
    assert_eq!((said.status, said.body), (204, Value::Null));
    assert_eq!(said.kind, "");
}

#[tokio::test]
async fn a_write_from_another_site_is_refused() {
    let t = setup().await;
    for (method, uri) in [LINKS[1], LINKS[2]] {
        let req = Request::builder()
            .method(method)
            .uri(uri)
            .header(header::COOKIE, &t.admin)
            .header("sec-fetch-site", "cross-site")
            .body(Body::empty())
            .unwrap();
        let res = t.app.clone().oneshot(req).await.unwrap();
        assert_eq!(res.status().as_u16(), 403);
    }
}

#[tokio::test]
async fn the_tools_are_the_callers_own_commands_as_functions() {
    let t = setup().await;
    let said = ask(&t, "GET", "/v1/agent/tools", None).await;
    let detail = "authentication required";
    refused(&said, 401, "Unauthorized", "auth.unauthenticated", detail);

    let names = |said: &Said| -> Vec<String> {
        assert_eq!((said.status, said.kind.as_str()), (200, "application/json"));
        let tools = said.body["tools"].as_array().unwrap();
        for tool in tools {
            assert_eq!(tool["type"], "function");
            let function = tool["function"].as_object().unwrap();
            let keys: Vec<&String> = function.keys().collect();
            assert_eq!(keys, ["description", "name", "parameters"]);
        }
        tools
            .iter()
            .map(|t| t["function"]["name"].as_str().unwrap().to_owned())
            .collect()
    };
    let all = names(&ask(&t, "GET", "/v1/agent/tools", Some(&t.admin)).await);
    assert!(all.iter().any(|n| n == "page__create"), "{all:?}");
    // Without the right to chat the list is still answered, and holds only
    // what that person may run.
    let cookie = reader(&t).await;
    let few = names(&ask(&t, "GET", "/v1/agent/tools", Some(&cookie)).await);
    assert!(few.len() < all.len() && few.iter().all(|n| all.contains(n)));
    assert!(!few.iter().any(|n| n == "page__create"), "{few:?}");
}
