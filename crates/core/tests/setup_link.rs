//! One-time owner setup link (#201, RFC §10): a new site's owner sets a
//! first password with a token sent once by SMS. The token is a credential:
//! only its hash is stored, it works once, it expires, and it never reaches
//! the event log.

use karb_core::auth::{
    AuthError, create_user, issue_setup_link, login, redeem_setup_link, session_user,
};
use karb_core::db;
use sha2::{Digest, Sha256};
use sqlx::SqlitePool;
use std::time::Duration;

const TTL: Duration = Duration::from_secs(72 * 3600);

async fn site() -> (tempfile::TempDir, SqlitePool, String) {
    let dir = tempfile::tempdir().unwrap();
    let pool = db::open(dir.path()).await.unwrap();
    let user = create_user(&pool, "owner", "unknown-to-anyone-1", "admin")
        .await
        .unwrap();
    (dir, pool, user.sub)
}

#[tokio::test]
async fn link_works_once() {
    let (_d, pool, sub) = site().await;
    let token = issue_setup_link(&pool, &sub, TTL).await.unwrap();
    assert!(token.len() >= 43, "256 bits: {token}");

    let username = redeem_setup_link(&pool, &token, "first-pass-1")
        .await
        .unwrap();
    assert_eq!(username, "owner");
    let session = login(&pool, "owner", "first-pass-1").await.unwrap();
    assert!(session_user(&pool, &session).await.unwrap().is_some());

    let again = redeem_setup_link(&pool, &token, "second-pass-2").await;
    assert!(
        matches!(again, Err(AuthError::InvalidCredentials)),
        "{again:?}"
    );
    login(&pool, "owner", "first-pass-1").await.unwrap();
}

#[tokio::test]
async fn a_weak_password_does_not_use_up_the_link() {
    let (_d, pool, sub) = site().await;
    let token = issue_setup_link(&pool, &sub, TTL).await.unwrap();
    let weak = redeem_setup_link(&pool, &token, "short").await;
    assert!(matches!(weak, Err(AuthError::WeakPassword(_))), "{weak:?}");
    redeem_setup_link(&pool, &token, "long-enough-1")
        .await
        .unwrap();
}

#[tokio::test]
async fn expired_link_is_refused() {
    let (_d, pool, sub) = site().await;
    let token = issue_setup_link(&pool, &sub, Duration::ZERO).await.unwrap();
    let r = redeem_setup_link(&pool, &token, "first-pass-1").await;
    assert!(matches!(r, Err(AuthError::Expired)), "{r:?}");
    let left: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM setup_link")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(left, 0, "an expired link is removed");
    assert!(login(&pool, "owner", "first-pass-1").await.is_err());
}

#[tokio::test]
async fn unknown_token_is_refused() {
    let (_d, pool, _sub) = site().await;
    let r = redeem_setup_link(&pool, "not-a-token", "first-pass-1").await;
    assert!(matches!(r, Err(AuthError::InvalidCredentials)), "{r:?}");
}

#[tokio::test]
async fn redeeming_ends_the_users_sessions() {
    let (_d, pool, sub) = site().await;
    let old = login(&pool, "owner", "unknown-to-anyone-1").await.unwrap();
    let token = issue_setup_link(&pool, &sub, TTL).await.unwrap();
    redeem_setup_link(&pool, &token, "first-pass-1")
        .await
        .unwrap();
    assert!(session_user(&pool, &old).await.unwrap().is_none());
}

#[tokio::test]
async fn token_is_stored_hashed() {
    let (_d, pool, sub) = site().await;
    let token = issue_setup_link(&pool, &sub, TTL).await.unwrap();
    let rows: Vec<(String, String, String)> =
        sqlx::query_as("SELECT token_hash, user_id, expires_at FROM setup_link")
            .fetch_all(&pool)
            .await
            .unwrap();
    assert_eq!(rows.len(), 1);
    let (hash, user_id, _) = &rows[0];
    assert_eq!(user_id, &sub);
    let want: String = Sha256::digest(token.as_bytes())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    assert_eq!(hash, &want);
    assert!(!rows[0].0.contains(&token) && !rows[0].2.contains(&token));
}

/// Every text column of every table, as one string per row.
async fn every_row(pool: &SqlitePool, table: &str) -> Vec<String> {
    let cols: Vec<String> = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "SELECT name FROM pragma_table_info('{table}')"
    )))
    .fetch_all(pool)
    .await
    .unwrap();
    assert!(!cols.is_empty(), "{table} has columns");
    let concat = cols
        .iter()
        .map(|c| format!("COALESCE(CAST(\"{c}\" AS TEXT), '')"))
        .collect::<Vec<_>>()
        .join(" || '|' || ");
    sqlx::query_scalar(sqlx::AssertSqlSafe(format!("SELECT {concat} FROM {table}")))
        .fetch_all(pool)
        .await
        .unwrap()
}

#[tokio::test]
async fn token_never_in_event_log() {
    let (_d, pool, sub) = site().await;
    let token = issue_setup_link(&pool, &sub, TTL).await.unwrap();
    let hash: String = sqlx::query_scalar("SELECT token_hash FROM setup_link")
        .fetch_one(&pool)
        .await
        .unwrap();
    redeem_setup_link(&pool, &token, "first-pass-1")
        .await
        .unwrap();
    let events = every_row(&pool, "event_log").await;
    assert!(
        events.iter().any(|e| e.contains("user.password_changed")),
        "the password change is recorded: {events:?}"
    );
    for row in events {
        assert!(
            !row.contains(&token),
            "the event log holds the token: {row}"
        );
        assert!(
            !row.contains(&hash),
            "the event log holds the token hash: {row}"
        );
        assert!(
            !row.contains("first-pass-1"),
            "the event log holds the password"
        );
    }
}
