//! One-time owner setup link (#201, RFC §10): a new site's owner sets a
//! first password with a token sent once by SMS. The token is a credential:
//! only its hash is stored, it works once, it expires, and it never reaches
//! the event log or the audit table.

use karb_core::auth::{
    AuthError, PasswordGate, ReissueError, create_user, issue_setup_link, login, redeem_setup_link,
    reissue_setup_link, session_user, set_password,
};
use karb_core::db;
use karb_core::phone_signin::set_phone;
use sha2::{Digest, Sha256};
use sqlx::SqlitePool;
use std::time::Duration;

/// The password these tests set: made per run, so no fixed password sits in the source.
static PASS: std::sync::LazyLock<String> = std::sync::LazyLock::new(|| {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    let mut s = std::process::id().to_string();
    s.push('-');
    s.push_str(&nanos.to_string());
    s
});

/// The password a site's owner starts with, which nobody is told.
static FIRST: std::sync::LazyLock<String> =
    std::sync::LazyLock::new(|| format!("first-{}", PASS.as_str()));

const TTL: Duration = Duration::from_secs(72 * 3600);

async fn site() -> (tempfile::TempDir, SqlitePool, String) {
    let dir = tempfile::tempdir().unwrap();
    let pool = db::open(dir.path()).await.unwrap();
    let user = create_user(&pool, "owner", &FIRST, "admin").await.unwrap();
    (dir, pool, user.sub)
}

#[tokio::test]
async fn link_works_once() {
    let (_d, pool, sub) = site().await;
    let token = issue_setup_link(&pool, &sub, TTL).await.unwrap();
    assert!(token.len() >= 43, "256 bits: {token}");

    let username = redeem_setup_link(&pool, &token, &PASS).await.unwrap();
    assert_eq!(username, "owner");
    let session = login(&pool, "owner", &PASS).await.unwrap();
    assert!(session_user(&pool, &session).await.unwrap().is_some());

    let again = redeem_setup_link(&pool, &token, "second-pass-2").await;
    assert!(
        matches!(again, Err(AuthError::InvalidCredentials)),
        "{again:?}"
    );
    login(&pool, "owner", &PASS).await.unwrap();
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
    let r = redeem_setup_link(&pool, &token, &PASS).await;
    assert!(matches!(r, Err(AuthError::Expired)), "{r:?}");
    let left: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM setup_link")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(left, 1, "the row stays: this owner never signed in");
    assert!(login(&pool, "owner", &PASS).await.is_err());
    // And it stays expired, however often it is tried.
    let r = redeem_setup_link(&pool, &token, &PASS).await;
    assert!(matches!(r, Err(AuthError::Expired)), "{r:?}");
}

/// #355: the SMS with the link never arrived. A new link replaces it.
#[tokio::test]
async fn a_reissued_link_replaces_the_unused_one() {
    let (_d, pool, sub) = site().await;
    let old = issue_setup_link(&pool, &sub, TTL).await.unwrap();
    let new = reissue_setup_link(&pool, "owner", TTL).await.unwrap();
    assert_ne!(old, new);
    let rows: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM setup_link")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(rows, 1, "one link per owner");

    let r = redeem_setup_link(&pool, &old, &PASS).await;
    assert!(matches!(r, Err(AuthError::InvalidCredentials)), "{r:?}");
    redeem_setup_link(&pool, &new, &PASS).await.unwrap();
    login(&pool, "owner", &PASS).await.unwrap();

    let events: Vec<String> =
        sqlx::query_scalar("SELECT event FROM event_log WHERE event = 'user.setup_link_reissued'")
            .fetch_all(&pool)
            .await
            .unwrap();
    assert_eq!(events.len(), 1);
    for table in ["event_log", "setup_link"] {
        for row in every_row(&pool, table).await {
            assert!(!row.contains(&new) && !row.contains(&old), "{table}: {row}");
        }
    }
}

#[tokio::test]
async fn an_expired_unused_link_can_be_reissued() {
    let (_d, pool, sub) = site().await;
    let old = issue_setup_link(&pool, &sub, Duration::ZERO).await.unwrap();
    let r = redeem_setup_link(&pool, &old, &PASS).await;
    assert!(matches!(r, Err(AuthError::Expired)), "{r:?}");
    let new = reissue_setup_link(&pool, "owner", TTL).await.unwrap();
    redeem_setup_link(&pool, &new, &PASS).await.unwrap();
}

/// A resend is not a reset: an owner who set a password gets no new link.
#[tokio::test]
async fn an_owner_who_signed_in_gets_no_new_link() {
    let (_d, pool, sub) = site().await;
    let token = issue_setup_link(&pool, &sub, TTL).await.unwrap();
    redeem_setup_link(&pool, &token, &PASS).await.unwrap();
    let r = reissue_setup_link(&pool, "owner", TTL).await;
    assert!(matches!(r, Err(ReissueError::Active)), "{r:?}");
    login(&pool, "owner", &PASS).await.unwrap();
    let live: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM setup_link")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(live, 0);
}

/// v0.18.35 removes the row when an expired link is tried. A database it left
/// so has nothing to send again, as before this change.
#[tokio::test]
async fn an_expired_link_that_v0_18_35_removed_is_not_reissued() {
    let (_d, pool, sub) = site().await;
    issue_setup_link(&pool, &sub, Duration::ZERO).await.unwrap();
    sqlx::query("DELETE FROM setup_link")
        .execute(&pool)
        .await
        .unwrap();
    let r = reissue_setup_link(&pool, "owner", TTL).await;
    assert!(matches!(r, Err(ReissueError::NoLink)), "{r:?}");
}

/// What v0.18.35 leaves after a used link: no row, and the password event.
/// This program leaves the same, so one test stands for both.
#[tokio::test]
async fn a_used_link_leaves_no_row_and_the_event() {
    let (_d, pool, sub) = site().await;
    let token = issue_setup_link(&pool, &sub, TTL).await.unwrap();
    redeem_setup_link(&pool, &token, &PASS).await.unwrap();
    let rows: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM setup_link")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(rows, 0);
    let events: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM event_log WHERE entity_id = ? AND event = 'user.password_changed'",
    )
    .bind(&sub)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(events, 1);
    let r = reissue_setup_link(&pool, "owner", TTL).await;
    assert!(matches!(r, Err(ReissueError::Active)), "{r:?}");
}

/// The link's own row is left as it was: nothing was issued.
async fn assert_no_new_link(pool: &SqlitePool) {
    let r = reissue_setup_link(pool, "owner", TTL).await;
    assert!(matches!(r, Err(ReissueError::Active)), "{r:?}");
    let links: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM setup_link")
        .fetch_one(pool)
        .await
        .unwrap();
    assert_eq!(links, 1);
}

#[tokio::test]
async fn a_password_set_on_the_host_means_no_new_link() {
    let (_d, pool, sub) = site().await;
    issue_setup_link(&pool, &sub, TTL).await.unwrap();
    set_password(&pool, "owner", &PASS).await.unwrap();
    assert_no_new_link(&pool).await;
}

#[tokio::test]
async fn a_password_the_user_changed_means_no_new_link() {
    let (_d, pool, sub) = site().await;
    issue_setup_link(&pool, &sub, TTL).await.unwrap();
    let session = login(&pool, "owner", &FIRST).await.unwrap();
    PasswordGate::new(1, Duration::from_secs(60))
        .change_password(&pool, &sub, &FIRST, &PASS, &session)
        .await
        .unwrap();
    assert_no_new_link(&pool).await;
}

#[tokio::test]
async fn a_phone_that_takes_a_code_means_no_new_link() {
    let (_d, pool, sub) = site().await;
    issue_setup_link(&pool, &sub, TTL).await.unwrap();
    set_phone(&pool, "owner", "09000000000").await.unwrap();
    assert_no_new_link(&pool).await;
}

#[tokio::test]
async fn a_user_without_a_link_or_an_unknown_one_gets_none() {
    let (_d, pool, _sub) = site().await;
    let r = reissue_setup_link(&pool, "owner", TTL).await;
    assert!(matches!(r, Err(ReissueError::NoLink)), "{r:?}");
    let r = reissue_setup_link(&pool, "nobody", TTL).await;
    assert!(matches!(r, Err(ReissueError::NoUser)), "{r:?}");
}

/// A link for a switched-off account would be refused when used.
#[tokio::test]
async fn a_switched_off_account_gets_no_new_link() {
    let (_d, pool, sub) = site().await;
    let old = issue_setup_link(&pool, &sub, TTL).await.unwrap();
    sqlx::query("UPDATE users SET active = 0 WHERE id = ?")
        .bind(&sub)
        .execute(&pool)
        .await
        .unwrap();
    let r = reissue_setup_link(&pool, "owner", TTL).await;
    assert!(matches!(r, Err(ReissueError::SwitchedOff)), "{r:?}");
    // Nothing was replaced: switched on again, the old link still works.
    sqlx::query("UPDATE users SET active = 1 WHERE id = ?")
        .bind(&sub)
        .execute(&pool)
        .await
        .unwrap();
    redeem_setup_link(&pool, &old, &PASS).await.unwrap();
}

#[tokio::test]
async fn unknown_token_is_refused() {
    let (_d, pool, _sub) = site().await;
    let r = redeem_setup_link(&pool, "not-a-token", &PASS).await;
    assert!(matches!(r, Err(AuthError::InvalidCredentials)), "{r:?}");
}

#[tokio::test]
async fn redeeming_ends_the_users_sessions() {
    let (_d, pool, sub) = site().await;
    let old = login(&pool, "owner", &FIRST).await.unwrap();
    let token = issue_setup_link(&pool, &sub, TTL).await.unwrap();
    redeem_setup_link(&pool, &token, &PASS).await.unwrap();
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
    redeem_setup_link(&pool, &token, &PASS).await.unwrap();
    let events = every_row(&pool, "event_log").await;
    assert!(
        events.iter().any(|e| e.contains("user.password_changed")),
        "the password change is recorded: {events:?}"
    );
    for table in ["event_log", "audit"] {
        for row in every_row(&pool, table).await {
            assert!(!row.contains(&token), "{table} holds the token: {row}");
            assert!(!row.contains(&hash), "{table} holds the token hash: {row}");
            assert!(!row.contains(PASS.as_str()), "{table} holds the password");
        }
    }
}
