//! Chat link: one-time codes, bearer tokens for an external chat bot, and
//! every way a link ends (or must not end).

use chrono::{DateTime, Duration, TimeZone, Utc};
use karb_core::auth::{
    PasswordGate, create_user, login, logout, revoke_other_sessions, session_user, set_password,
};
use karb_core::bot_link::{self, LinkError};
use karb_core::clock::FixedClock;
use karb_core::db;
use sqlx::SqlitePool;

/// Made at run time: no password is written into the test.
fn made() -> String {
    format!("t-{}", uuid::Uuid::now_v7().simple())
}
static FIRST: std::sync::LazyLock<String> = std::sync::LazyLock::new(made);
static SECOND: std::sync::LazyLock<String> = std::sync::LazyLock::new(made);

async fn pool() -> (tempfile::TempDir, SqlitePool) {
    let dir = tempfile::tempdir().unwrap();
    let pool = db::open(dir.path()).await.unwrap();
    (dir, pool)
}

fn t0() -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 12, 9, 8, 0, 0).unwrap()
}

fn at(d: Duration) -> FixedClock {
    FixedClock(t0() + d)
}

fn now() -> FixedClock {
    FixedClock(t0())
}

/// A real-time clock reading, for links that must agree with
/// `session_user` (which reads the system clock).
fn real() -> FixedClock {
    FixedClock(Utc::now())
}

async fn user(pool: &SqlitePool, name: &str) -> String {
    create_user(pool, name, &FIRST, "admin").await.unwrap().sub
}

/// Issues a code for `sub` and redeems it as `ext`; returns the token.
async fn link(pool: &SqlitePool, clock: &FixedClock, sub: &str, ext: &str) -> String {
    let issued = bot_link::issue_code(pool, clock, sub, "site")
        .await
        .unwrap();
    bot_link::redeem(pool, clock, &issued.code, ext)
        .await
        .unwrap()
        .token
}

#[tokio::test]
async fn code_has_site_prefix_and_six_digits() {
    let (_d, pool) = pool().await;
    let sub = user(&pool, "owner").await;
    let issued = bot_link::issue_code(&pool, &now(), &sub, "shop")
        .await
        .unwrap();
    let (prefix, digits) = issued.code.split_once('-').unwrap();
    assert_eq!(prefix, "shop");
    assert_eq!(digits.len(), 6);
    assert!(digits.chars().all(|c| c.is_ascii_digit()));
    assert_eq!(issued.expires_at, "2026-12-09T08:10:00.000Z");
}

#[tokio::test]
async fn code_is_single_use() {
    let (_d, pool) = pool().await;
    let sub = user(&pool, "owner").await;
    let issued = bot_link::issue_code(&pool, &now(), &sub, "site")
        .await
        .unwrap();
    // Surrounding whitespace is forgiven.
    let padded = format!("  {}\n", issued.code);
    bot_link::redeem(&pool, &now(), &padded, "ext-1")
        .await
        .unwrap();
    let again = bot_link::redeem(&pool, &now(), &issued.code, "ext-2").await;
    assert!(matches!(again, Err(LinkError::InvalidCode)));
    let unknown = bot_link::redeem(&pool, &now(), "site-000000x", "ext-2").await;
    assert!(matches!(unknown, Err(LinkError::InvalidCode)));
}

#[tokio::test]
async fn a_new_code_replaces_the_unused_one() {
    let (_d, pool) = pool().await;
    let sub = user(&pool, "owner").await;
    let first = bot_link::issue_code(&pool, &now(), &sub, "site")
        .await
        .unwrap();
    let second = bot_link::issue_code(&pool, &now(), &sub, "site")
        .await
        .unwrap();
    if first.code != second.code {
        let r = bot_link::redeem(&pool, &now(), &first.code, "ext-1").await;
        assert!(matches!(r, Err(LinkError::InvalidCode)));
    }
    bot_link::redeem(&pool, &now(), &second.code, "ext-1")
        .await
        .unwrap();
}

#[tokio::test]
async fn expired_code_is_rejected() {
    let (_d, pool) = pool().await;
    let sub = user(&pool, "owner").await;
    let issued = bot_link::issue_code(&pool, &now(), &sub, "site")
        .await
        .unwrap();
    let late = bot_link::redeem(&pool, &at(Duration::minutes(10)), &issued.code, "ext-1").await;
    assert!(matches!(late, Err(LinkError::InvalidCode)));
}

#[tokio::test]
async fn bad_external_ref_is_rejected_without_burning_the_code() {
    let (_d, pool) = pool().await;
    let sub = user(&pool, "owner").await;
    let issued = bot_link::issue_code(&pool, &now(), &sub, "site")
        .await
        .unwrap();
    for bad in ["", "   ", &"x".repeat(129)] {
        let r = bot_link::redeem(&pool, &now(), &issued.code, bad).await;
        assert!(matches!(r, Err(LinkError::InvalidRef)), "{bad:?}");
    }
    bot_link::redeem(&pool, &now(), &issued.code, &"x".repeat(128))
        .await
        .unwrap();
}

#[tokio::test]
async fn redeem_returns_token_once_and_stores_only_hash() {
    let dir = tempfile::tempdir().unwrap();
    let pool = db::open(dir.path()).await.unwrap();
    let sub = user(&pool, "owner").await;
    let issued = bot_link::issue_code(&pool, &now(), &sub, "site")
        .await
        .unwrap();
    let r = bot_link::redeem(&pool, &now(), &issued.code, "ext-1")
        .await
        .unwrap();
    assert!(r.token.len() >= 43, "32 random bytes");
    assert_eq!(r.expires_at, "2027-01-08T08:00:00.000Z");
    let (link_id, u) = bot_link::resolve(&pool, &now(), &r.token)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(link_id, r.link_id);
    assert_eq!(u.sub, sub);

    // Nothing that is handed out ever leaks through Debug or the list.
    for dbg in [format!("{issued:?}"), format!("{r:?}")] {
        assert!(!dbg.contains(&issued.code), "{dbg}");
        assert!(!dbg.contains(&r.token), "{dbg}");
    }
    let listed = bot_link::list(&pool, &now(), &sub).await.unwrap();
    let json = serde_json::to_string(&listed).unwrap();
    assert!(!json.contains(&r.token));

    // Neither secret is anywhere in the database files.
    sqlx::query("PRAGMA wal_checkpoint(TRUNCATE)")
        .execute(&pool)
        .await
        .unwrap();
    let mut bytes = Vec::new();
    for entry in std::fs::read_dir(dir.path()).unwrap() {
        bytes.extend(std::fs::read(entry.unwrap().path()).unwrap());
    }
    pool.close().await;
    for entry in std::fs::read_dir(dir.path()).unwrap() {
        bytes.extend(std::fs::read(entry.unwrap().path()).unwrap());
    }
    let has = |needle: &str| bytes.windows(needle.len()).any(|w| w == needle.as_bytes());
    assert!(has("ext-1"), "the scan sees the database contents");
    assert!(!has(&r.token), "plaintext token in the database");
    assert!(!has(&issued.code), "plaintext code in the database");
}

#[tokio::test]
async fn new_redeem_replaces_old_link_for_same_user() {
    let (_d, pool) = pool().await;
    let sub = user(&pool, "owner").await;
    let old = link(&pool, &now(), &sub, "ext-1").await;
    let new = link(&pool, &now(), &sub, "ext-2").await;
    assert_ne!(old, new);
    assert!(
        bot_link::resolve(&pool, &now(), &old)
            .await
            .unwrap()
            .is_none()
    );
    assert!(
        bot_link::resolve(&pool, &now(), &new)
            .await
            .unwrap()
            .is_some()
    );
    let listed = bot_link::list(&pool, &now(), &sub).await.unwrap();
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].external_ref, "ext-2");
}

#[tokio::test]
async fn same_external_ref_for_other_user_replaces_old_link() {
    let (_d, pool) = pool().await;
    let a = user(&pool, "alice").await;
    let b = user(&pool, "bob").await;
    let ta = link(&pool, &now(), &a, "ext-1").await;
    let tb = link(&pool, &now(), &b, "ext-1").await;
    assert!(
        bot_link::resolve(&pool, &now(), &ta)
            .await
            .unwrap()
            .is_none()
    );
    let (_, u) = bot_link::resolve(&pool, &now(), &tb)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(u.sub, b);
    assert!(bot_link::list(&pool, &now(), &a).await.unwrap().is_empty());
    assert_eq!(bot_link::list(&pool, &now(), &b).await.unwrap().len(), 1);
}

#[tokio::test]
async fn resolve_unknown_expired_revoked_return_none() {
    let (_d, pool) = pool().await;
    let sub = user(&pool, "owner").await;
    let other = user(&pool, "other").await;
    assert!(
        bot_link::resolve(&pool, &now(), "no-such-token")
            .await
            .unwrap()
            .is_none()
    );

    // Idle for 30 days: expired (use would have renewed it).
    let idle = link(&pool, &now(), &sub, "ext-idle").await;
    assert!(
        bot_link::resolve(&pool, &at(Duration::days(30)), &idle)
            .await
            .unwrap()
            .is_none()
    );

    let token = link(&pool, &now(), &sub, "ext-1").await;
    let (link_id, _) = bot_link::resolve(&pool, &now(), &token)
        .await
        .unwrap()
        .unwrap();
    // Another user cannot revoke it.
    assert!(!bot_link::revoke(&pool, &other, &link_id).await.unwrap());
    assert!(
        bot_link::resolve(&pool, &now(), &token)
            .await
            .unwrap()
            .is_some()
    );
    assert!(bot_link::revoke(&pool, &sub, &link_id).await.unwrap());
    assert!(!bot_link::revoke(&pool, &sub, &link_id).await.unwrap());
    assert!(
        bot_link::resolve(&pool, &now(), &token)
            .await
            .unwrap()
            .is_none()
    );
    assert!(
        bot_link::list(&pool, &now(), &sub)
            .await
            .unwrap()
            .is_empty()
    );
}

#[tokio::test]
async fn resolve_records_last_use() {
    let (_d, pool) = pool().await;
    let sub = user(&pool, "owner").await;
    let token = link(&pool, &now(), &sub, "ext-1").await;
    assert_eq!(
        bot_link::list(&pool, &now(), &sub).await.unwrap()[0].last_used_at,
        None
    );
    bot_link::resolve(&pool, &at(Duration::hours(1)), &token)
        .await
        .unwrap()
        .unwrap();
    let listed = bot_link::list(&pool, &now(), &sub).await.unwrap();
    assert_eq!(
        listed[0].last_used_at.as_deref(),
        Some("2026-12-09T09:00:00.000Z")
    );
    assert_eq!(listed[0].created_at, "2026-12-09T08:00:00.000Z");
}

#[tokio::test]
async fn password_change_set_and_other_session_revoke_kill_links() {
    let (_d, pool) = pool().await;
    let sub = user(&pool, "owner").await;

    // Change with the current password.
    let token = link(&pool, &real(), &sub, "ext-1").await;
    let here = login(&pool, "owner", &FIRST).await.unwrap();
    PasswordGate::new(1, std::time::Duration::from_secs(60))
        .change_password(&pool, &sub, &FIRST, &SECOND, &here)
        .await
        .unwrap();
    assert!(
        bot_link::resolve(&pool, &real(), &token)
            .await
            .unwrap()
            .is_none()
    );

    // CLI reset.
    let token = link(&pool, &real(), &sub, "ext-1").await;
    set_password(&pool, "owner", "reset-pass-2026")
        .await
        .unwrap();
    assert!(
        bot_link::resolve(&pool, &real(), &token)
            .await
            .unwrap()
            .is_none()
    );

    // "Sign out of all other devices".
    let token = link(&pool, &real(), &sub, "ext-1").await;
    let here = login(&pool, "owner", "reset-pass-2026").await.unwrap();
    revoke_other_sessions(&pool, &sub, &here).await.unwrap();
    assert!(
        bot_link::resolve(&pool, &real(), &token)
            .await
            .unwrap()
            .is_none()
    );
    assert!(session_user(&pool, &here).await.unwrap().is_some());
}

#[tokio::test]
async fn revoke_all_for_user_touches_only_that_user() {
    let (_d, pool) = pool().await;
    let a = user(&pool, "alice").await;
    let b = user(&pool, "bob").await;
    let ta = link(&pool, &now(), &a, "ext-a").await;
    let tb = link(&pool, &now(), &b, "ext-b").await;
    assert_eq!(bot_link::revoke_all_for_user(&pool, &a).await.unwrap(), 1);
    assert_eq!(bot_link::revoke_all_for_user(&pool, &a).await.unwrap(), 0);
    assert!(
        bot_link::resolve(&pool, &now(), &ta)
            .await
            .unwrap()
            .is_none()
    );
    assert!(
        bot_link::resolve(&pool, &now(), &tb)
            .await
            .unwrap()
            .is_some()
    );
}

#[tokio::test]
async fn logout_and_session_expiry_keep_links() {
    let (_d, pool) = pool().await;
    let sub = user(&pool, "owner").await;
    let token = link(&pool, &real(), &sub, "ext-1").await;
    let session = login(&pool, "owner", &FIRST).await.unwrap();
    logout(&pool, &session).await.unwrap();
    let other = login(&pool, "owner", &FIRST).await.unwrap();
    sqlx::query("UPDATE sessions SET expires_at = '2000-01-01T00:00:00.000Z'")
        .execute(&pool)
        .await
        .unwrap();
    assert!(session_user(&pool, &other).await.unwrap().is_none());
    assert!(
        bot_link::resolve(&pool, &real(), &token)
            .await
            .unwrap()
            .is_some()
    );
}

#[tokio::test]
async fn user_delete_cascades() {
    let (_d, pool) = pool().await;
    let sub = user(&pool, "owner").await;
    let token = link(&pool, &now(), &sub, "ext-1").await;
    bot_link::issue_code(&pool, &now(), &sub, "site")
        .await
        .unwrap();
    sqlx::query("DELETE FROM users WHERE id = ?")
        .bind(&sub)
        .execute(&pool)
        .await
        .unwrap();
    assert!(
        bot_link::resolve(&pool, &now(), &token)
            .await
            .unwrap()
            .is_none()
    );
    for t in ["chat_link", "chat_link_code"] {
        let n: i64 = sqlx::query_scalar(sqlx::AssertSqlSafe(format!("SELECT count(*) FROM {t}")))
            .fetch_one(&pool)
            .await
            .unwrap();
        assert_eq!(n, 0, "{t}");
    }
}

#[tokio::test]
async fn resolve_returns_user_with_current_permissions() {
    let (_d, pool) = pool().await;
    sqlx::query("INSERT INTO roles (id, name, perms) VALUES ('role-viewer', 'viewer', '[\"site_page:read\"]')")
        .execute(&pool)
        .await
        .unwrap();
    let sub = create_user(&pool, "viewer", &FIRST, "viewer")
        .await
        .unwrap()
        .sub;
    let token = link(&pool, &now(), &sub, "ext-1").await;
    let (_, u) = bot_link::resolve(&pool, &now(), &token)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(u.username, "viewer");
    assert!(u.can("site_page:read"));
    assert!(!u.can("settings:write"));

    sqlx::query(
        "UPDATE user_roles SET role_id = '00000000-0000-7000-8000-000000000001' WHERE user_id = ?",
    )
    .bind(&sub)
    .execute(&pool)
    .await
    .unwrap();
    let (_, u) = bot_link::resolve(&pool, &now(), &token)
        .await
        .unwrap()
        .unwrap();
    assert!(u.can("settings:write"));
}

#[tokio::test]
async fn site_prefix_must_be_ascii_alphanumeric() {
    let (_d, pool) = pool().await;
    let sub = user(&pool, "owner").await;
    for bad in ["", "a-b", "a b", " site", "سایت", "site\n"] {
        let r = bot_link::issue_code(&pool, &now(), &sub, bad).await;
        assert!(r.is_err(), "{bad:?}");
    }
    bot_link::issue_code(&pool, &now(), &sub, "Site42")
        .await
        .unwrap();
}

#[tokio::test]
async fn external_ref_is_stored_trimmed() {
    let (_d, pool) = pool().await;
    let a = user(&pool, "alice").await;
    let b = user(&pool, "bob").await;
    let ta = link(&pool, &now(), &a, "  ext-1\n").await;
    assert_eq!(
        bot_link::list(&pool, &now(), &a).await.unwrap()[0].external_ref,
        "ext-1"
    );
    // The same identity, padded differently, still replaces the old link.
    link(&pool, &now(), &b, "ext-1").await;
    assert!(
        bot_link::resolve(&pool, &now(), &ta)
            .await
            .unwrap()
            .is_none()
    );
}

#[tokio::test]
async fn sweep_removes_stale_codes_and_ended_links_only() {
    let (_d, pool) = pool().await;
    let a = user(&pool, "alice").await;
    let b = user(&pool, "bob").await;
    let c = user(&pool, "carol").await;
    // Day 0: a redeems (used code), b's code just expires, c stays linked.
    let ta = link(&pool, &now(), &a, "ext-a").await;
    bot_link::issue_code(&pool, &now(), &b, "site")
        .await
        .unwrap();
    // c links on day 89, so c's link is live on day 92.
    let tc = link(&pool, &at(Duration::days(89)), &c, "ext-c").await;
    // a's link is revoked on day 1.
    bot_link::revoke_all_for_user(&pool, &a).await.unwrap();
    sqlx::query("UPDATE chat_link SET revoked_at = ? WHERE revoked_at IS NOT NULL")
        .bind("2026-12-10T08:00:00.000Z")
        .execute(&pool)
        .await
        .unwrap();
    // A fresh live code that must survive.
    let live = bot_link::issue_code(&pool, &at(Duration::days(92)), &c, "site")
        .await
        .unwrap();

    // Hours after: nothing is old enough yet.
    let s = bot_link::sweep(&pool, t0() + Duration::hours(20))
        .await
        .unwrap();
    assert_eq!((s.codes, s.links), (0, 0));

    let s = bot_link::sweep(&pool, t0() + Duration::days(92))
        .await
        .unwrap();
    // a's used code, b's expired code, c's used code are past a day;
    // c's live code is not.
    assert_eq!(s.codes, 3);
    // a's link was revoked on day 1 (> 90 days ago); c's is live.
    assert_eq!(s.links, 1);
    assert!(
        bot_link::resolve(&pool, &at(Duration::days(92)), &ta)
            .await
            .unwrap()
            .is_none()
    );
    assert!(
        bot_link::resolve(&pool, &at(Duration::days(92)), &tc)
            .await
            .unwrap()
            .is_some()
    );
    bot_link::redeem(&pool, &at(Duration::days(92)), &live.code, "ext-c2")
        .await
        .unwrap();

    // An expired, never-revoked link goes 90 days after it expired (the
    // day-92 link expires on day 122).
    let s = bot_link::sweep(&pool, t0() + Duration::days(92 + 30 + 91))
        .await
        .unwrap();
    assert_eq!(s.links, 2, "c's replaced link and c's expired new link");
}

#[tokio::test]
async fn retention_sweep_reports_chat_links() {
    let (_d, pool) = pool().await;
    let sub = user(&pool, "owner").await;
    // Clocks far in the past, so the real-time sweep sees them as stale.
    link(&pool, &now(), &sub, "ext-1").await;
    sqlx::query("UPDATE chat_link SET expires_at = '2000-01-01T00:00:00.000Z'")
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query("UPDATE chat_link_code SET used_at = '2000-01-01T00:00:00.000Z'")
        .execute(&pool)
        .await
        .unwrap();
    let report = karb_core::retention::sweep(
        &pool,
        &[],
        std::sync::Arc::new(karb_core::clock::SystemClock),
    )
    .await
    .unwrap();
    assert_eq!(report.chat_links.codes, 1);
    assert_eq!(report.chat_links.links, 1);
}

#[tokio::test]
async fn redeem_and_revoke_are_audited_with_the_link_id_only() {
    let (_d, pool) = pool().await;
    let sub = user(&pool, "owner").await;
    let issued = bot_link::issue_code(&pool, &real(), &sub, "site")
        .await
        .unwrap();
    let r = bot_link::redeem(&pool, &real(), &issued.code, "ext-777")
        .await
        .unwrap();
    assert!(bot_link::revoke(&pool, &sub, &r.link_id).await.unwrap());
    let rows: Vec<(String, String, String, String, Option<String>)> = sqlx::query_as(
        "SELECT event, entity_id, actor, actor_kind, after FROM event_log \
         WHERE event LIKE 'user.chat_%' ORDER BY seq",
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    assert_eq!(rows.len(), 2, "{rows:?}");
    assert_eq!(
        (rows[0].0.as_str(), rows[0].1.as_str(), rows[0].3.as_str()),
        ("user.chat_linked", sub.as_str(), "system")
    );
    assert_eq!(
        (rows[1].0.as_str(), rows[1].2.as_str(), rows[1].3.as_str()),
        ("user.chat_unlinked", sub.as_str(), "human")
    );
    let expected = serde_json::json!({ "link_id": r.link_id }).to_string();
    for row in &rows {
        assert_eq!(row.4.as_deref(), Some(expected.as_str()));
    }
    let all: Vec<(String,)> = sqlx::query_as(
        "SELECT COALESCE(before, '') || COALESCE(after, '') || COALESCE(changed, '') \
         FROM event_log",
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    for (text,) in all {
        assert!(!text.contains(&r.token) && !text.contains(&issued.code));
        assert!(!text.contains("ext-777"));
    }
    assert_eq!(
        karb_core::eventlog::verify(&pool)
            .await
            .unwrap()
            .first_bad_seq,
        None
    );
}

#[tokio::test]
async fn links_replaced_by_redeem_are_audited_as_their_owners() {
    let (_d, pool) = pool().await;
    let a = user(&pool, "a").await;
    let b = user(&pool, "b").await;
    let redeem_for = |sub: String, ext: &'static str| {
        let pool = pool.clone();
        async move {
            let issued = bot_link::issue_code(&pool, &real(), &sub, "site")
                .await
                .unwrap();
            bot_link::redeem(&pool, &real(), &issued.code, ext)
                .await
                .unwrap()
                .link_id
        }
    };
    let first = redeem_for(a.clone(), "ext-1").await;
    // A re-links: A's first link is replaced.
    let second = redeem_for(a.clone(), "ext-2").await;
    // B takes the same external_ref: A's second link is replaced.
    let third = redeem_for(b.clone(), "ext-2").await;
    let rows: Vec<(String, String, String, String, Option<String>)> = sqlx::query_as(
        "SELECT event, entity_id, actor, actor_kind, after FROM event_log \
         WHERE event LIKE 'user.chat_%' ORDER BY seq",
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    let link = |id: &str| Some(serde_json::json!({ "link_id": id }).to_string());
    let want = vec![
        (
            "user.chat_linked".to_owned(),
            a.clone(),
            "system".to_owned(),
            "system".to_owned(),
            link(&first),
        ),
        (
            "user.chat_unlinked".to_owned(),
            a.clone(),
            a.clone(),
            "human".to_owned(),
            link(&first),
        ),
        (
            "user.chat_linked".to_owned(),
            a.clone(),
            "system".to_owned(),
            "system".to_owned(),
            link(&second),
        ),
        (
            "user.chat_unlinked".to_owned(),
            a.clone(),
            a.clone(),
            "human".to_owned(),
            link(&second),
        ),
        (
            "user.chat_linked".to_owned(),
            b.clone(),
            "system".to_owned(),
            "system".to_owned(),
            link(&third),
        ),
    ];
    assert_eq!(rows, want);
    assert_eq!(
        karb_core::eventlog::verify(&pool)
            .await
            .unwrap()
            .first_bad_seq,
        None
    );
}

#[tokio::test]
async fn list_hides_expired_links() {
    let (_d, pool) = pool().await;
    let sub = user(&pool, "owner").await;
    link(&pool, &now(), &sub, "ext-1").await;
    let just_before = at(Duration::days(30) - Duration::milliseconds(1));
    assert_eq!(
        bot_link::list(&pool, &just_before, &sub)
            .await
            .unwrap()
            .len(),
        1
    );
    assert!(
        bot_link::list(&pool, &at(Duration::days(30)), &sub)
            .await
            .unwrap()
            .is_empty()
    );
}

fn expires(listed: &[bot_link::LinkInfo]) -> &str {
    &listed[0].expires_at
}

#[tokio::test]
async fn use_slides_expiry_to_thirty_days_from_now() {
    let (_d, pool) = pool().await;
    let sub = user(&pool, "owner").await;
    let token = link(&pool, &now(), &sub, "ext-1").await;
    // Day 20: 10 days left, so the use renews to day 50.
    bot_link::resolve(&pool, &at(Duration::days(20)), &token)
        .await
        .unwrap()
        .unwrap();
    let listed = bot_link::list(&pool, &at(Duration::days(20)), &sub)
        .await
        .unwrap();
    assert_eq!(expires(&listed), "2027-01-28T08:00:00.000Z");
    assert_eq!(
        listed[0].last_used_at.as_deref(),
        Some("2026-12-29T08:00:00.000Z")
    );
    // Day 45 is past the original expiry but inside the renewed one.
    assert!(
        bot_link::resolve(&pool, &at(Duration::days(45)), &token)
            .await
            .unwrap()
            .is_some()
    );
    // Then idle: 30 days after the last use (day 75) it is gone.
    let last = at(Duration::days(75) - Duration::milliseconds(1));
    let listed = bot_link::list(&pool, &last, &sub).await.unwrap();
    assert_eq!(expires(&listed), "2027-02-22T08:00:00.000Z");
    assert!(
        bot_link::resolve(&pool, &at(Duration::days(75)), &token)
            .await
            .unwrap()
            .is_none()
    );
}

#[tokio::test]
async fn renewal_is_throttled_to_under_twenty_nine_days_left() {
    let (_d, pool) = pool().await;
    let sub = user(&pool, "owner").await;
    let token = link(&pool, &now(), &sub, "ext-1").await;
    // Exactly 29 days left: no write to expires_at.
    bot_link::resolve(&pool, &at(Duration::days(1)), &token)
        .await
        .unwrap()
        .unwrap();
    let listed = bot_link::list(&pool, &now(), &sub).await.unwrap();
    assert_eq!(expires(&listed), "2027-01-08T08:00:00.000Z");
    // A millisecond later fewer than 29 days are left: renewed.
    let later = at(Duration::days(1) + Duration::milliseconds(1));
    bot_link::resolve(&pool, &later, &token)
        .await
        .unwrap()
        .unwrap();
    let listed = bot_link::list(&pool, &now(), &sub).await.unwrap();
    assert_eq!(expires(&listed), "2027-01-09T08:00:00.001Z");
}

#[tokio::test]
async fn revoked_or_expired_links_are_never_renewed() {
    let (_d, pool) = pool().await;
    let sub = user(&pool, "owner").await;
    let token = link(&pool, &now(), &sub, "ext-1").await;
    bot_link::revoke_all_for_user(&pool, &sub).await.unwrap();
    assert!(
        bot_link::resolve(&pool, &at(Duration::days(20)), &token)
            .await
            .unwrap()
            .is_none()
    );
    let row: (String, Option<String>) =
        sqlx::query_as("SELECT expires_at, last_used_at FROM chat_link")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(row, ("2027-01-08T08:00:00.000Z".to_string(), None));

    let other = user(&pool, "other").await;
    let token = link(&pool, &now(), &other, "ext-2").await;
    assert!(
        bot_link::resolve(&pool, &at(Duration::days(31)), &token)
            .await
            .unwrap()
            .is_none()
    );
    let row: (String, Option<String>) =
        sqlx::query_as("SELECT expires_at, last_used_at FROM chat_link WHERE user_id = ?")
            .bind(&other)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(row, ("2027-01-08T08:00:00.000Z".to_string(), None));
}
