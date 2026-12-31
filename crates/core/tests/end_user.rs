//! #91: end-user SMS-code sign-in in the core: codes (expiry, tries,
//! resend), sessions apart from admin, export, erasure, retention, and no
//! phone number in the event log.

use chrono::{DateTime, Duration, TimeZone, Utc};
use karb_core::auth::{self, Actor};
use karb_core::end_user::{self, CodeError};
use karb_core::ids::UuidV7;
use karb_core::{db, eventlog, retention};
use sqlx::SqlitePool;
use std::sync::Arc;

const PHONE: &str = "09121234567";

fn t0() -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 12, 8, 9, 0, 0).unwrap()
}

async fn pool() -> (tempfile::TempDir, SqlitePool) {
    let dir = tempfile::tempdir().unwrap();
    let pool = db::open(dir.path()).await.unwrap();
    (dir, pool)
}

async fn sign_in(pool: &SqlitePool, phone: &str, at: DateTime<Utc>) -> end_user::SignedIn {
    let issued = end_user::issue_code(pool, phone, at).await.unwrap();
    end_user::verify_code(pool, phone, &issued.code, at, &UuidV7)
        .await
        .unwrap()
}

fn wrong(code: &str) -> String {
    let n: u32 = code.parse().unwrap();
    format!("{:06}", (n + 1) % 1_000_000)
}

#[tokio::test]
async fn phones_are_normalized_and_others_refused() {
    let (_d, pool) = pool().await;
    for raw in [
        "+989121234567",
        "00989121234567",
        "۰۹۱۲۱۲۳۴۵۶۷",
        "912 123 4567",
    ] {
        assert_eq!(end_user::normalize(raw).unwrap(), PHONE, "{raw}");
    }
    for bad in ["02112345678", "0912", "abc", "", "+1 555 123 4567"] {
        assert!(matches!(
            end_user::issue_code(&pool, bad, t0()).await,
            Err(CodeError::InvalidPhone)
        ));
    }
    // One account however the number is written.
    let a = sign_in(&pool, "+989121234567", t0()).await;
    let b = sign_in(&pool, "۰۹۱۲۱۲۳۴۵۶۷", t0() + Duration::minutes(2)).await;
    assert!(a.created && !b.created);
    assert_eq!(a.subject_id, b.subject_id);
}

#[tokio::test]
async fn a_code_signs_in_once_and_creates_the_account() {
    let (_d, pool) = pool().await;
    let issued = end_user::issue_code(&pool, PHONE, t0()).await.unwrap();
    assert_eq!(issued.code.len(), 6);
    // Only a hash is stored.
    let stored: String = sqlx::query_scalar("SELECT code_hash FROM end_user_code")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert!(!stored.contains(&issued.code));
    // Persian digits are fine.
    let fa: String = issued
        .code
        .chars()
        .map(|c| char::from_u32('۰' as u32 + c.to_digit(10).unwrap()).unwrap())
        .collect();
    let s = end_user::verify_code(&pool, PHONE, &fa, t0(), &UuidV7)
        .await
        .unwrap();
    assert!(s.created);
    assert_eq!(
        end_user::session_subject(&pool, &s.token, t0())
            .await
            .unwrap()
            .as_deref(),
        Some(s.subject_id.as_str())
    );
    // Used up.
    assert!(matches!(
        end_user::verify_code(&pool, PHONE, &issued.code, t0(), &UuidV7).await,
        Err(CodeError::NoCode)
    ));
}

#[tokio::test]
async fn codes_expire() {
    let (_d, pool) = pool().await;
    let issued = end_user::issue_code(&pool, PHONE, t0()).await.unwrap();
    let late = t0() + Duration::seconds(end_user::CODE_TTL_SECS);
    assert!(matches!(
        end_user::verify_code(&pool, PHONE, &issued.code, late, &UuidV7).await,
        Err(CodeError::NoCode)
    ));
    let left: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM end_user_code")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(left, 0, "an expired code is removed when tried");
}

#[tokio::test]
async fn wrong_codes_burn_the_code_after_the_limit() {
    let (_d, pool) = pool().await;
    let issued = end_user::issue_code(&pool, PHONE, t0()).await.unwrap();
    let bad = wrong(&issued.code);
    for i in 1..end_user::MAX_ATTEMPTS {
        match end_user::verify_code(&pool, PHONE, &bad, t0(), &UuidV7).await {
            Err(CodeError::WrongCode { left }) => assert_eq!(left, end_user::MAX_ATTEMPTS - i),
            other => panic!("try {i}: {other:?}"),
        }
    }
    assert!(matches!(
        end_user::verify_code(&pool, PHONE, &bad, t0(), &UuidV7).await,
        Err(CodeError::Burnt)
    ));
    // Even the right code is now useless.
    assert!(matches!(
        end_user::verify_code(&pool, PHONE, &issued.code, t0(), &UuidV7).await,
        Err(CodeError::NoCode)
    ));
    let users: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM end_user")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(users, 0);
}

#[tokio::test]
async fn a_new_code_waits_for_the_resend_gap_and_replaces_the_old_one() {
    let (_d, pool) = pool().await;
    let first = end_user::issue_code(&pool, PHONE, t0()).await.unwrap();
    match end_user::issue_code(&pool, PHONE, t0() + Duration::seconds(10)).await {
        Err(CodeError::TooSoon { wait_secs }) => assert_eq!(wait_secs, 50),
        other => panic!("{:?}", other.map(|i| i.phone)),
    }
    // Another phone is not held up.
    end_user::issue_code(&pool, "09351112233", t0())
        .await
        .unwrap();
    let later = t0() + Duration::seconds(end_user::RESEND_SECS);
    let second = end_user::issue_code(&pool, PHONE, later).await.unwrap();
    if first.code != second.code {
        assert!(matches!(
            end_user::verify_code(&pool, PHONE, &first.code, later, &UuidV7).await,
            Err(CodeError::WrongCode { .. })
        ));
    }
    end_user::verify_code(&pool, PHONE, &second.code, later, &UuidV7)
        .await
        .unwrap();
}

#[tokio::test]
async fn end_user_sessions_are_not_admin_sessions_and_end() {
    let (_d, pool) = pool().await;
    auth::create_user(&pool, "owner", "pw-123456", "admin")
        .await
        .unwrap();
    let admin_token = auth::login(&pool, "owner", "pw-123456").await.unwrap();
    let s = sign_in(&pool, PHONE, t0()).await;
    // An end-user token is no admin session, and an admin token no subject.
    assert!(auth::session_user(&pool, &s.token).await.unwrap().is_none());
    assert!(
        end_user::session_subject(&pool, &admin_token, t0())
            .await
            .unwrap()
            .is_none()
    );
    // Sessions expire, and sign-out ends one.
    let expiry = t0() + Duration::days(end_user::SESSION_DAYS);
    assert!(
        end_user::session_subject(&pool, &s.token, expiry)
            .await
            .unwrap()
            .is_none()
    );
    end_user::sign_out(&pool, &s.token).await.unwrap();
    assert!(
        end_user::session_subject(&pool, &s.token, t0())
            .await
            .unwrap()
            .is_none()
    );
}

async fn events(pool: &SqlitePool) -> Vec<(String, String, String, Option<String>)> {
    sqlx::query_as(
        "SELECT event, entity_id, actor, after FROM event_log WHERE entity_type = 'end_user' ORDER BY seq",
    )
    .fetch_all(pool)
    .await
    .unwrap()
}

#[tokio::test]
async fn export_and_erasure_are_audited_without_the_phone() {
    let (_d, pool) = pool().await;
    let s = sign_in(&pool, PHONE, t0()).await;
    let data = end_user::export(&pool, &[], &s.subject_id, t0())
        .await
        .unwrap()
        .unwrap();
    assert_eq!(data["phone"], PHONE);
    assert_eq!(data["subject_id"], s.subject_id.as_str());
    assert_eq!(data["sessions"].as_array().unwrap().len(), 1);

    // A live code for the phone goes too.
    end_user::issue_code(&pool, PHONE, t0() + Duration::minutes(5))
        .await
        .unwrap();
    let me = end_user::actor(&s.subject_id, Vec::new());
    assert!(
        end_user::erase(
            &pool,
            &[],
            &s.subject_id,
            &me,
            t0(),
            None,
            "end_user.erased"
        )
        .await
        .unwrap()
    );
    assert!(
        !end_user::erase(
            &pool,
            &[],
            &s.subject_id,
            &me,
            t0(),
            None,
            "end_user.erased"
        )
        .await
        .unwrap()
    );
    for table in ["end_user", "end_user_session", "end_user_code"] {
        let n: i64 =
            sqlx::query_scalar(sqlx::AssertSqlSafe(format!("SELECT COUNT(*) FROM {table}")))
                .fetch_one(&pool)
                .await
                .unwrap();
        assert_eq!(n, 0, "{table}");
    }
    assert!(
        end_user::session_subject(&pool, &s.token, t0())
            .await
            .unwrap()
            .is_none()
    );

    let ev = events(&pool).await;
    let names: Vec<&str> = ev.iter().map(|e| e.0.as_str()).collect();
    assert_eq!(
        names,
        ["end_user.created", "end_user.exported", "end_user.erased"]
    );
    assert!(ev.iter().all(|e| e.1 == s.subject_id && e.3.is_none()));
    assert_eq!(ev[0].2, format!("end_user:{}", s.subject_id));
    // K6: the number appears nowhere in the log, in any spelling.
    let dump: Vec<String> = sqlx::query_scalar(
        "SELECT COALESCE(actor,'') || COALESCE(entity_id,'') || COALESCE(before,'') || COALESCE(after,'') || COALESCE(changed,'') || COALESCE(cause,'') FROM event_log",
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    assert!(dump.iter().all(|r| !r.contains("1234567")), "{dump:?}");
    assert_eq!(eventlog::verify(&pool).await.unwrap().first_bad_seq, None);
}

#[tokio::test]
async fn retention_removes_expired_codes_sessions_and_idle_accounts() {
    let (_d, pool) = pool().await;
    let old = sign_in(&pool, PHONE, t0()).await;
    let fresh_at = t0() + Duration::days(end_user::INACTIVE_DAYS);
    let fresh = sign_in(&pool, "09351112233", fresh_at).await;
    end_user::issue_code(&pool, "09190000000", fresh_at)
        .await
        .unwrap();

    let now = fresh_at + Duration::days(1);
    let clock = Arc::new(karb_core::clock::FixedClock(now));
    let report = retention::sweep(&pool, &[], clock).await.unwrap();
    assert_eq!(report.end_users.accounts, 1);
    assert_eq!(report.end_users.codes, 1);
    // The old account's session expired long ago; the fresh one is live.
    assert_eq!(report.end_users.sessions, 1);
    assert!(
        end_user::get(&pool, &old.subject_id, now)
            .await
            .unwrap()
            .is_none()
    );
    assert!(
        end_user::session_subject(&pool, &fresh.token, now)
            .await
            .unwrap()
            .is_some()
    );
    let purged: Vec<(String, Option<String>)> =
        sqlx::query_as("SELECT event, cause FROM event_log WHERE entity_id = ? ORDER BY seq")
            .bind(&old.subject_id)
            .fetch_all(&pool)
            .await
            .unwrap();
    assert_eq!(
        purged.last().unwrap(),
        &("end_user.purged".to_owned(), Some("retention".to_owned()))
    );
    let _ = Actor::system();
}

#[tokio::test]
async fn the_list_pages_newest_first_and_finds_one_number() {
    let (_d, pool) = pool().await;
    let mut ids = Vec::new();
    for i in 0..3 {
        let s = sign_in(
            &pool,
            &format!("0912000000{i}"),
            t0() + Duration::minutes(i),
        )
        .await;
        ids.push(s.subject_id);
    }
    let page = end_user::list(&pool, None, 2, None, t0()).await.unwrap();
    assert_eq!(page.len(), 2);
    assert_eq!(page[0].id, ids[2]);
    let rest = end_user::list(&pool, Some(&page[1].id), 2, None, t0())
        .await
        .unwrap();
    assert_eq!(rest.len(), 1);
    assert_eq!(rest[0].id, ids[0]);
    let one = end_user::list(&pool, None, 10, Some("+989120000001"), t0())
        .await
        .unwrap();
    assert_eq!(one.len(), 1);
    assert_eq!(one[0].id, ids[1]);
    assert!(
        end_user::list(&pool, None, 10, Some("nonsense"), t0())
            .await
            .unwrap()
            .is_empty()
    );
    assert_eq!(end_user::count(&pool).await.unwrap(), 3);
}

#[tokio::test]
async fn the_list_finds_accounts_by_the_last_four_digits() {
    let (_d, pool) = pool().await;
    let a = sign_in(&pool, "09121234567", t0()).await.subject_id;
    let b = sign_in(&pool, "09354564567", t0() + Duration::minutes(1))
        .await
        .subject_id;
    sign_in(&pool, "09120000001", t0() + Duration::minutes(2)).await;
    let ids = |v: Vec<end_user::EndUser>| v.into_iter().map(|u| u.id).collect::<Vec<_>>();
    // Newest first; Persian digits too.
    for q in ["4567", "۴۵۶۷", " 4567 "] {
        let found = end_user::list(&pool, None, 10, Some(q), t0())
            .await
            .unwrap();
        assert_eq!(ids(found), [b.clone(), a.clone()], "{q:?}");
    }
    assert!(
        end_user::list(&pool, None, 10, Some("9999"), t0())
            .await
            .unwrap()
            .is_empty()
    );
    // Three or five digits are neither a whole number nor a last-4 search.
    for q in ["567", "34567", "45a7"] {
        assert!(
            end_user::list(&pool, None, 10, Some(q), t0())
                .await
                .unwrap()
                .is_empty(),
            "{q:?}"
        );
    }
}
