//! #192: dashboard users sign in with a code sent to a verified phone.
//! Codes: 6 digits, 5 minutes, 5 wrong tries then burnt, used once. An
//! unknown number gets no code and the same outcome as a known one. Every
//! step is an audit event with the last 3 digits of the number only.

use chrono::{DateTime, Duration, TimeZone, Utc};
use karb_core::auth::{self, create_user, session_user};
use karb_core::db;
use karb_core::phone_signin::{self as ps, CodeError, Purpose};
use sqlx::SqlitePool;

const PHONE: &str = "09121234567";

fn t0() -> DateTime<Utc> {
    Utc::now()
        .with_timezone(&Utc)
        .date_naive()
        .and_hms_opt(9, 0, 0)
        .map(|d| Utc.from_utc_datetime(&d))
        .unwrap()
}

async fn site() -> (tempfile::TempDir, SqlitePool, String) {
    let dir = tempfile::tempdir().unwrap();
    let pool = db::open(dir.path()).await.unwrap();
    let user = create_user(&pool, "owner", "unknown-to-anyone-1", "admin")
        .await
        .unwrap();
    (dir, pool, user.sub)
}

fn wrong(code: &str) -> String {
    let n: u32 = code.parse().unwrap();
    format!("{:06}", (n + 1) % 1_000_000)
}

async fn events(pool: &SqlitePool) -> Vec<(String, String, Option<String>)> {
    sqlx::query_as("SELECT event, entity_id, after FROM event_log ORDER BY seq")
        .fetch_all(pool)
        .await
        .unwrap()
}

#[tokio::test]
async fn set_phone_is_normalized_unique_and_audited() {
    let (_d, pool, sub) = site().await;
    ps::set_phone(&pool, "owner", "+98 912 123 4567")
        .await
        .unwrap();
    assert_eq!(
        ps::phone_of(&pool, &sub).await.unwrap().as_deref(),
        Some(PHONE)
    );
    assert!(ps::set_phone(&pool, "owner", "021-1234").await.is_err());
    create_user(&pool, "editor", "unknown-to-anyone-2", "admin")
        .await
        .unwrap();
    let taken = ps::set_phone(&pool, "editor", "۰۹۱۲۱۲۳۴۵۶۷").await;
    assert!(taken.is_err(), "one phone, one user");
    assert!(ps::set_phone(&pool, "nobody", PHONE).await.is_err());
    let ev = events(&pool).await;
    let set = ev
        .iter()
        .find(|e| e.0 == "user.phone_set")
        .expect("audited");
    assert_eq!(set.1, sub);
    let after = set.2.clone().unwrap();
    assert!(after.contains("\"567\""), "{after}");
    assert!(!after.contains("1234567"), "{after}");
}

#[tokio::test]
async fn a_code_signs_in_once() {
    let (_d, pool, sub) = site().await;
    ps::set_phone(&pool, "owner", PHONE).await.unwrap();
    let r = ps::request_sign_in(&pool, "۰۹۱۲ ۱۲۳ ۴۵۶۷", t0())
        .await
        .unwrap()
        .expect("a known number gets a code");
    assert_eq!(r.phone, PHONE);
    assert_eq!(r.user_id, sub);
    assert_eq!(r.code.len(), 6);
    assert!(r.code.bytes().all(|b| b.is_ascii_digit()));

    // Persian digits are fine for the code too.
    let fa: String = r
        .code
        .chars()
        .map(|c| char::from_u32('۰' as u32 + c.to_digit(10).unwrap()).unwrap())
        .collect();
    let who = ps::check_sign_in(&pool, PHONE, &fa, t0()).await.unwrap();
    assert_eq!(who, sub);
    let token = ps::finish_sign_in(&pool, PHONE, &who, false, t0())
        .await
        .unwrap();
    let user = session_user(&pool, &token)
        .await
        .unwrap()
        .expect("a session");
    assert_eq!(user.sub, sub);

    // Used up.
    let again = ps::check_sign_in(&pool, PHONE, &r.code, t0()).await;
    assert!(matches!(again, Err(CodeError::NoCode)), "{again:?}");
}

#[tokio::test]
async fn an_unknown_number_gets_no_code_and_no_hint() {
    let (_d, pool, _sub) = site().await;
    let r = ps::request_sign_in(&pool, PHONE, t0()).await.unwrap();
    assert!(r.is_none());
    let rows: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM user_code")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(rows, 0);
    // Checking a code for it looks like any number with no live code.
    let c = ps::check_sign_in(&pool, PHONE, "123456", t0()).await;
    assert!(matches!(c, Err(CodeError::NoCode)), "{c:?}");
    let bad = ps::request_sign_in(&pool, "0212345678", t0()).await;
    assert!(matches!(bad, Err(CodeError::InvalidPhone)));
    // Audited, without the number.
    let ev = events(&pool).await;
    let req = ev
        .iter()
        .find(|e| e.0 == "user.code_requested")
        .expect("audited");
    assert_eq!(req.1, "unknown");
    assert!(!req.2.clone().unwrap().contains("9121234567"));
}

#[tokio::test]
async fn codes_expire_after_five_minutes() {
    let (_d, pool, _sub) = site().await;
    ps::set_phone(&pool, "owner", PHONE).await.unwrap();
    let r = ps::request_sign_in(&pool, PHONE, t0())
        .await
        .unwrap()
        .unwrap();
    let late = t0() + Duration::seconds(ps::CODE_TTL_SECS);
    assert_eq!(ps::CODE_TTL_SECS, 300);
    let c = ps::check_sign_in(&pool, PHONE, &r.code, late).await;
    assert!(matches!(c, Err(CodeError::NoCode)), "{c:?}");
    let r = ps::request_sign_in(&pool, PHONE, t0())
        .await
        .unwrap()
        .unwrap();
    let in_time = t0() + Duration::seconds(ps::CODE_TTL_SECS - 1);
    ps::check_sign_in(&pool, PHONE, &r.code, in_time)
        .await
        .unwrap();
}

#[tokio::test]
async fn five_wrong_tries_burn_the_code() {
    let (_d, pool, _sub) = site().await;
    ps::set_phone(&pool, "owner", PHONE).await.unwrap();
    let r = ps::request_sign_in(&pool, PHONE, t0())
        .await
        .unwrap()
        .unwrap();
    for left in (1..5).rev() {
        let c = ps::check_sign_in(&pool, PHONE, &wrong(&r.code), t0()).await;
        assert!(
            matches!(c, Err(CodeError::WrongCode { left: l }) if l == left),
            "{c:?}"
        );
    }
    let c = ps::check_sign_in(&pool, PHONE, &wrong(&r.code), t0()).await;
    assert!(matches!(c, Err(CodeError::Burnt)), "{c:?}");
    // The right code is gone too.
    let c = ps::check_sign_in(&pool, PHONE, &r.code, t0()).await;
    assert!(matches!(c, Err(CodeError::NoCode)), "{c:?}");
    let names: Vec<String> = events(&pool).await.into_iter().map(|e| e.0).collect();
    assert_eq!(
        names.iter().filter(|n| *n == "user.code_wrong").count(),
        4,
        "{names:?}"
    );
    assert!(names.contains(&"user.code_burnt".to_owned()), "{names:?}");
}

#[tokio::test]
async fn a_miss_counts_as_a_wrong_try() {
    // An operator's wrong password spends a try on the code.
    let (_d, pool, sub) = site().await;
    ps::set_phone(&pool, "owner", PHONE).await.unwrap();
    let r = ps::request_sign_in(&pool, PHONE, t0())
        .await
        .unwrap()
        .unwrap();
    let e = ps::miss(&pool, PHONE, &sub, t0()).await;
    assert!(matches!(e, CodeError::WrongCode { left: 4 }), "{e:?}");
    // The code still works afterwards.
    ps::check_sign_in(&pool, PHONE, &r.code, t0())
        .await
        .unwrap();
}

#[tokio::test]
async fn a_new_code_replaces_the_old_one() {
    let (_d, pool, _sub) = site().await;
    ps::set_phone(&pool, "owner", PHONE).await.unwrap();
    let a = ps::request_sign_in(&pool, PHONE, t0())
        .await
        .unwrap()
        .unwrap();
    let mut b = ps::request_sign_in(&pool, PHONE, t0())
        .await
        .unwrap()
        .unwrap();
    while b.code == a.code {
        b = ps::request_sign_in(&pool, PHONE, t0())
            .await
            .unwrap()
            .unwrap();
    }
    let c = ps::check_sign_in(&pool, PHONE, &a.code, t0()).await;
    assert!(matches!(c, Err(CodeError::WrongCode { .. })), "{c:?}");
    ps::check_sign_in(&pool, PHONE, &b.code, t0())
        .await
        .unwrap();
}

#[tokio::test]
async fn a_dropped_code_cannot_sign_in() {
    let (_d, pool, sub) = site().await;
    ps::set_phone(&pool, "owner", PHONE).await.unwrap();
    let r = ps::request_sign_in(&pool, PHONE, t0())
        .await
        .unwrap()
        .unwrap();
    ps::delivered(&pool, Some(&sub), PHONE, Purpose::SignIn, &[], t0())
        .await
        .unwrap();
    let c = ps::check_sign_in(&pool, PHONE, &r.code, t0()).await;
    assert!(
        matches!(c, Err(CodeError::NoCode)),
        "nothing went out: {c:?}"
    );
}

#[tokio::test]
async fn verifying_a_phone_needs_its_code_and_a_free_number() {
    let (_d, pool, sub) = site().await;
    let r = ps::request_verify(&pool, &sub, PHONE, t0()).await.unwrap();
    assert_eq!(r.phone, PHONE);
    // A verify code never signs anyone in.
    let c = ps::check_sign_in(&pool, PHONE, &r.code, t0()).await;
    assert!(matches!(c, Err(CodeError::NoCode)), "{c:?}");
    let w = ps::confirm_verify(&pool, &sub, PHONE, &wrong(&r.code), none(), t0()).await;
    assert!(matches!(w, Err(CodeError::WrongCode { left: 4 })), "{w:?}");
    ps::confirm_verify(&pool, &sub, PHONE, &r.code, none(), t0())
        .await
        .unwrap();
    assert_eq!(
        ps::phone_of(&pool, &sub).await.unwrap().as_deref(),
        Some(PHONE)
    );
    assert!(
        events(&pool)
            .await
            .iter()
            .any(|e| e.0 == "user.phone_verified" && e.1 == sub)
    );

    // Another user cannot take it.
    let other = create_user(&pool, "editor", "unknown-to-anyone-2", "admin")
        .await
        .unwrap();
    let t = ps::request_verify(&pool, &other.sub, PHONE, t0()).await;
    assert!(matches!(t, Err(CodeError::PhoneTaken)), "{t:?}");
    // Nor can one user confirm a code sent for another.
    let r = ps::request_verify(&pool, &other.sub, "09351112233", t0())
        .await
        .unwrap();
    let x = ps::confirm_verify(&pool, &sub, "09351112233", &r.code, none(), t0()).await;
    assert!(matches!(x, Err(CodeError::NoCode)), "{x:?}");
}

#[tokio::test]
async fn no_code_and_no_whole_number_reach_the_event_log() {
    let (_d, pool, sub) = site().await;
    ps::set_phone(&pool, "owner", PHONE).await.unwrap();
    let r = ps::request_sign_in(&pool, PHONE, t0())
        .await
        .unwrap()
        .unwrap();
    ps::delivered(&pool, Some(&sub), PHONE, Purpose::SignIn, &["sms"], t0())
        .await
        .unwrap();
    let _ = ps::check_sign_in(&pool, PHONE, &wrong(&r.code), t0()).await;
    ps::check_sign_in(&pool, PHONE, &r.code, t0())
        .await
        .unwrap();
    ps::finish_sign_in(&pool, PHONE, &sub, true, t0())
        .await
        .unwrap();
    let all: Vec<String> = sqlx::query_scalar(
        "SELECT event || ' ' || COALESCE(after, '') || ' ' || entity_id FROM event_log",
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    for e in &all {
        assert!(!e.contains(&r.code), "code leaked: {e}");
        assert!(!e.contains("1234567"), "number leaked: {e}");
    }
    let names: Vec<&str> = all.iter().map(|e| e.split(' ').next().unwrap()).collect();
    for want in [
        "user.code_requested",
        "user.code_sent",
        "user.code_wrong",
        "user.code_signed_in",
    ] {
        assert!(names.contains(&want), "{want} missing: {names:?}");
    }
    assert!(eventlog_ok(&pool).await);
}

async fn eventlog_ok(pool: &SqlitePool) -> bool {
    karb_core::eventlog::verify(pool)
        .await
        .unwrap()
        .first_bad_seq
        .is_none()
}

#[tokio::test]
async fn password_check_by_user_id() {
    let (_d, pool, sub) = site().await;
    let gate = auth::PasswordGate::new(1, std::time::Duration::from_secs(5));
    assert!(
        gate.check_password(&pool, &sub, "unknown-to-anyone-1")
            .await
            .unwrap()
    );
    assert!(!gate.check_password(&pool, &sub, "nope").await.unwrap());
    assert!(!gate.check_password(&pool, "no-such", "x").await.unwrap());
}

#[tokio::test]
async fn the_sweep_drops_expired_codes() {
    let (_d, pool, _sub) = site().await;
    ps::set_phone(&pool, "owner", PHONE).await.unwrap();
    ps::request_sign_in(&pool, PHONE, t0())
        .await
        .unwrap()
        .unwrap();
    assert_eq!(ps::sweep(&pool, t0()).await.unwrap(), 0);
    let later = t0() + Duration::seconds(ps::CODE_TTL_SECS);
    assert_eq!(ps::sweep(&pool, later).await.unwrap(), 1);
}

fn none() -> ps::Change<'static> {
    ps::Change {
        keep_token: "",
        notice: "",
    }
}
