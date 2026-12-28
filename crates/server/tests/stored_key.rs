//! A key already given out is still accepted: a fixed text in, its stored form
//! written out, the door's ordinary answer. All made up.
#![cfg(feature = "mcp")]

use axum::{
    body::Body,
    http::{Request, StatusCode, header},
};
use karb_core::{auth::create_user, config::Config};
use karb_server::app::build_app;
use serde_json::json;
use tower::ServiceExt;

#[tokio::test]
async fn a_key_stored_today_is_accepted() {
    let dir = tempfile::tempdir().unwrap();
    let (app, state) = build_app(Config::minimal(dir.path())).await.unwrap();
    let owner = create_user(&state.pool, "admin", "pw-123456", "admin")
        .await
        .unwrap();
    sqlx::query(
        "INSERT INTO mcp_key (id, user_id, label, token_hash, created_at, expires_at) VALUES
         ('k1', ?, 'old', 'b954c6b66a09fdd0c7fa5a18a22c6ebbe3196b3e6fb02cebdc2ef62b1c688d6e',
          '2026-01-01T00:00:00.000Z', '2999-01-01T00:00:00.000Z')",
    )
    .bind(&owner.sub)
    .execute(&state.pool)
    .await
    .unwrap();

    let list = Request::post("/v1/mcp")
        .header(header::AUTHORIZATION, "Bearer karb_mcp_made-up-key")
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(
            json!({"jsonrpc": "2.0", "id": 1, "method": "tools/list"}).to_string(),
        ))
        .unwrap();
    let answer = app.oneshot(list).await.unwrap();
    assert_eq!(answer.status(), StatusCode::OK);
}
