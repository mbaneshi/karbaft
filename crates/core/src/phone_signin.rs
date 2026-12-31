//! Dashboard users sign in with a code sent to their verified phone (#192).
//!
//! A user has at most one verified `users.phone` (normalized, unique). A
//! code is [`crate::otp::CODE_DIGITS`] digits, lives [`CODE_TTL_SECS`],
//! allows [`MAX_ATTEMPTS`] wrong tries and works once; only its hash is
//! stored (`user_code`). An unknown number gets no code, and checking a code
//! for it fails exactly like a number with no live code. Throttles and the
//! sending live in the server; this module keeps the state and the audit.
//!
//! **Audit (K6).** Every step is an event on entity `user` (`unknown` for a
//! number with no account): `user.code_requested`, `user.code_sent`,
//! `user.code_send_failed`, `user.code_wrong`, `user.code_burnt`,
//! `user.code_signed_in`, `user.phone_verified`, `user.phone_set`. An event
//! carries the last 3 digits of the number (`phone_end`) and never the code.

use crate::auth::{Actor, ActorKind};
use crate::clock::to_db;
use crate::ctx::Ctx;
use crate::eventlog::{self, NewEvent};
use crate::otp::{Judged, code_hash, new_code, phone_end};
use crate::settings::mobile_in;
use anyhow::anyhow;
use chrono::{DateTime, Duration, Utc};
use serde_json::{Value, json};
use sqlx::{SqliteConnection, SqlitePool};

pub use crate::otp::CodeError;

/// A code is valid this long after it is sent.
pub const CODE_TTL_SECS: i64 = 300;
/// Wrong tries per code; the last one burns it.
pub const MAX_ATTEMPTS: i64 = 5;

const DOMAIN: &str = "user-code";

/// What a code is for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Purpose {
    /// Signing in as the user who holds the phone.
    SignIn,
    /// A signed-in user proving they hold a phone before it is theirs.
    Verify,
}

impl Purpose {
    fn db(self) -> &'static str {
        match self {
            Purpose::SignIn => "sign_in",
            Purpose::Verify => "verify",
        }
    }
}

/// A code to send to `phone`; it lives only until the caller sends it.
pub struct Requested {
    pub user_id: String,
    pub phone: String,
    pub code: String,
}

impl std::fmt::Debug for Requested {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Requested")
            .field("user_id", &self.user_id)
            .field("code", &"<redacted>")
            .finish()
    }
}

async fn normalize(pool: &SqlitePool, raw: &str) -> Result<String, CodeError> {
    let mut conn = pool.acquire().await?;
    mobile_in(&mut conn, raw)
        .await?
        .ok_or(CodeError::InvalidPhone)
}

/// The user's verified phone, if any.
pub async fn phone_of(pool: &SqlitePool, user_id: &str) -> anyhow::Result<Option<String>> {
    Ok(
        sqlx::query_scalar::<_, Option<String>>("SELECT phone FROM users WHERE id = ?")
            .bind(user_id)
            .fetch_optional(pool)
            .await?
            .flatten(),
    )
}

/// The host CLI's break-glass (`karb user set-phone`): sets `username`'s
/// phone without a code. Refuses a number another user holds.
pub async fn set_phone(pool: &SqlitePool, username: &str, raw: &str) -> anyhow::Result<()> {
    let phone = normalize(pool, raw)
        .await
        .map_err(|_| anyhow!("not a mobile number this site accepts"))?;
    let mut tx = crate::db::begin_write_in(pool).await?;
    let id: Option<String> = sqlx::query_scalar("SELECT id FROM users WHERE username = ?")
        .bind(username)
        .fetch_optional(&mut *tx)
        .await?;
    let id = id.ok_or_else(|| anyhow!("no user named {username}"))?;
    store_phone(&mut tx, &id, &phone)
        .await?
        .map_err(|_| anyhow!("another user has this phone"))?;
    crate::user_code::drop_codes(&mut tx, &id).await?;
    let sys = Actor::system();
    event(
        &mut tx,
        &sys,
        &id,
        "user.phone_set",
        &phone,
        json!({}),
        crate::clock::now_utc(),
    )
    .await?;
    tx.commit().await?;
    Ok(())
}

/// Sets the phone unless another user has it (inner `Err`).
async fn store_phone(
    tx: &mut SqliteConnection,
    user_id: &str,
    phone: &str,
) -> anyhow::Result<Result<(), CodeError>> {
    if holder(tx, phone).await?.is_some_and(|h| h != user_id) {
        return Ok(Err(CodeError::PhoneTaken));
    }
    sqlx::query("UPDATE users SET phone = ? WHERE id = ?")
        .bind(phone)
        .bind(user_id)
        .execute(&mut *tx)
        .await?;
    Ok(Ok(()))
}

async fn holder(tx: &mut SqliteConnection, phone: &str) -> anyhow::Result<Option<String>> {
    Ok(sqlx::query_scalar("SELECT id FROM users WHERE phone = ?")
        .bind(phone)
        .fetch_optional(&mut *tx)
        .await?)
}

/// A sign-in code for the user holding `raw`, replacing any earlier one;
/// `None` (and no code stored) when no user holds it. Both outcomes are
/// audited (`user.code_requested`).
pub async fn request_sign_in(
    pool: &SqlitePool,
    raw: &str,
    now: DateTime<Utc>,
) -> Result<Option<Requested>, CodeError> {
    let phone = normalize(pool, raw).await?;
    let mut tx = crate::db::begin_write_in(pool).await?;
    // A switched-off user's number is answered like an unknown one.
    let user: Option<String> =
        sqlx::query_scalar("SELECT id FROM users WHERE phone = ? AND active = 1")
            .bind(&phone)
            .fetch_optional(&mut *tx)
            .await
            .map_err(anyhow::Error::from)?;
    let entity = user.as_deref().unwrap_or("unknown");
    let visitor = Actor::visitor(Vec::new());
    let after = json!({ "known": user.is_some() });
    event(
        &mut tx,
        &visitor,
        entity,
        "user.code_requested",
        &phone,
        after,
        now,
    )
    .await?;
    let out = match user {
        Some(user_id) => Some(store_code(&mut tx, Purpose::SignIn, &phone, &user_id, now).await?),
        None => None,
    };
    tx.commit().await?;
    Ok(out)
}

/// A code for the signed-in `user_id` to prove they hold `raw`. Refused
/// with `PhoneTaken` when another user holds it.
pub async fn request_verify(
    pool: &SqlitePool,
    user_id: &str,
    raw: &str,
    now: DateTime<Utc>,
) -> Result<Requested, CodeError> {
    request_verify_spending(pool, user_id, raw, None, now).await
}

/// Judges `code` against the verify code sent to the user's current phone,
/// without using it up; returns that phone.
pub async fn check_current(
    pool: &SqlitePool,
    user_id: &str,
    code: &str,
    now: DateTime<Utc>,
) -> Result<String, CodeError> {
    let phone = phone_of(pool, user_id).await?.ok_or(CodeError::NoCode)?;
    let only = Some(user_id);
    check(pool, Purpose::Verify, &phone, only, Some(code), now).await?;
    Ok(phone)
}

/// [`check_current`] that uses the code up: it proves one act.
pub async fn spend_current(
    pool: &SqlitePool,
    user_id: &str,
    code: &str,
    now: DateTime<Utc>,
) -> Result<(), CodeError> {
    let phone = check_current(pool, user_id, code, now).await?;
    let mut tx = crate::db::begin_write_in(pool).await?;
    let spent = sqlx::query("DELETE FROM user_code WHERE purpose = ? AND phone = ?")
        .bind(Purpose::Verify.db())
        .bind(&phone)
        .execute(&mut *tx)
        .await?;
    if spent.rows_affected() != 1 {
        return Err(CodeError::NoCode);
    }
    tx.commit().await?;
    Ok(())
}

/// [`request_verify`] that also uses up `spend`, a checked code of the
/// current phone, in the same write: a refused number leaves it usable.
pub async fn request_verify_spending(
    pool: &SqlitePool,
    user_id: &str,
    raw: &str,
    spend: Option<(&str, &str)>,
    now: DateTime<Utc>,
) -> Result<Requested, CodeError> {
    let phone = normalize(pool, raw).await?;
    let mut tx = crate::db::begin_write_in(pool).await?;
    if holder(&mut tx, &phone).await?.is_some_and(|h| h != user_id) {
        return Err(CodeError::PhoneTaken);
    }
    if let Some((current, code)) = spend {
        let used = sqlx::query(
            "DELETE FROM user_code WHERE purpose = 'verify' AND phone = ? AND user_id = ?
               AND code_hash = ?",
        )
        .bind(current)
        .bind(user_id)
        .bind(code_hash(DOMAIN, current, &crate::otp::ascii_code(code)))
        .execute(&mut *tx)
        .await
        .map_err(anyhow::Error::from)?
        .rows_affected();
        if used == 0 {
            return Err(CodeError::NoCode);
        }
    }
    let r = store_code(&mut tx, Purpose::Verify, &phone, user_id, now).await?;
    let after = json!({ "purpose": "verify" });
    event(
        &mut tx,
        &user(user_id),
        user_id,
        "user.code_requested",
        &phone,
        after,
        now,
    )
    .await?;
    tx.commit().await?;
    Ok(r)
}

async fn store_code(
    tx: &mut SqliteConnection,
    purpose: Purpose,
    phone: &str,
    user_id: &str,
    now: DateTime<Utc>,
) -> anyhow::Result<Requested> {
    let code = new_code();
    sqlx::query(
        "INSERT INTO user_code (purpose, phone, user_id, code_hash, sent_at, expires_at, attempts)
         VALUES (?, ?, ?, ?, ?, ?, 0)
         ON CONFLICT (purpose, phone) DO UPDATE SET user_id = excluded.user_id,
           code_hash = excluded.code_hash, sent_at = excluded.sent_at,
           expires_at = excluded.expires_at, attempts = 0",
    )
    .bind(purpose.db())
    .bind(phone)
    .bind(user_id)
    .bind(code_hash(DOMAIN, phone, &code))
    .bind(to_db(now))
    .bind(to_db(now + Duration::seconds(CODE_TTL_SECS)))
    .execute(&mut *tx)
    .await?;
    Ok(Requested {
        user_id: user_id.to_owned(),
        phone: phone.to_owned(),
        code,
    })
}

/// Records how a code went out: `channels` that took it (`sms`, `bale`),
/// or none, in which case the code is dropped (nobody can have it).
pub async fn delivered(
    pool: &SqlitePool,
    user_id: Option<&str>,
    phone: &str,
    purpose: Purpose,
    channels: &[&str],
    now: DateTime<Utc>,
) -> anyhow::Result<()> {
    let mut tx = crate::db::begin_write_in(pool).await?;
    if channels.is_empty() {
        sqlx::query("DELETE FROM user_code WHERE purpose = ? AND phone = ?")
            .bind(purpose.db())
            .bind(phone)
            .execute(&mut *tx)
            .await?;
    }
    let name = if channels.is_empty() {
        "user.code_send_failed"
    } else {
        "user.code_sent"
    };
    let after = json!({ "channels": channels, "purpose": purpose.db() });
    let visitor = Actor::visitor(Vec::new());
    let entity = user_id.unwrap_or("unknown");
    event(&mut tx, &visitor, entity, name, phone, after, now).await?;
    tx.commit().await?;
    Ok(())
}

/// Checks a sign-in code for `raw` and returns its user, **without using
/// it up**: the caller finishes with [`finish_sign_in`] (after a password,
/// for an operator) or counts a [`miss`]. A wrong code spends a try.
pub async fn check_sign_in(
    pool: &SqlitePool,
    raw: &str,
    code: &str,
    now: DateTime<Utc>,
) -> Result<String, CodeError> {
    let phone = normalize(pool, raw).await?;
    check(pool, Purpose::SignIn, &phone, None, Some(code), now).await
}

/// Counts one wrong try against the live sign-in code of `phone` (an
/// operator's wrong password); returns the error to show.
pub async fn miss(pool: &SqlitePool, phone: &str, user_id: &str, now: DateTime<Utc>) -> CodeError {
    match check(pool, Purpose::SignIn, phone, Some(user_id), None, now).await {
        Ok(_) => CodeError::NoCode,
        Err(e) => e,
    }
}

/// Uses up the checked sign-in code and starts a session; returns its
/// token. `NoCode` when the code went in the meantime (one use).
pub async fn finish_sign_in(
    pool: &SqlitePool,
    phone: &str,
    user_id: &str,
    two_factor: bool,
    now: DateTime<Utc>,
) -> Result<String, CodeError> {
    let mut tx = crate::db::begin_write_in(pool).await?;
    let used = sqlx::query(
        "DELETE FROM user_code WHERE purpose = 'sign_in' AND phone = ? AND user_id = ?
           AND expires_at > ?",
    )
    .bind(phone)
    .bind(user_id)
    .bind(to_db(now))
    .execute(&mut *tx)
    .await?
    .rows_affected();
    if used == 0 {
        return Err(CodeError::NoCode);
    }
    let token = crate::auth::start_session(&mut tx, user_id, now).await?;
    let after = json!({ "two_factor": two_factor });
    event(
        &mut tx,
        &user(user_id),
        user_id,
        "user.code_signed_in",
        phone,
        after,
        now,
    )
    .await?;
    tx.commit().await?;
    Ok(token)
}

/// What goes with a change of phone: the session that stays, and the text
/// the previous phone gets.
pub struct Change<'a> {
    pub keep_token: &'a str,
    pub notice: &'a str,
}

/// Checks the verify code `user_id` asked for and makes the phone theirs. A
/// new number ends their open codes, chat links and other sessions, and
/// queues the notice to the previous one, all in one write.
pub async fn confirm_verify(
    pool: &SqlitePool,
    user_id: &str,
    raw: &str,
    code: &str,
    change: Change<'_>,
    now: DateTime<Utc>,
) -> Result<(), CodeError> {
    let phone = normalize(pool, raw).await?;
    check(
        pool,
        Purpose::Verify,
        &phone,
        Some(user_id),
        Some(code),
        now,
    )
    .await?;
    let mut tx = crate::db::begin_write_in(pool).await?;
    let used =
        sqlx::query("DELETE FROM user_code WHERE purpose = 'verify' AND phone = ? AND user_id = ?")
            .bind(&phone)
            .bind(user_id)
            .execute(&mut *tx)
            .await?
            .rows_affected();
    if used == 0 {
        return Err(CodeError::NoCode);
    }
    let old: Option<String> = sqlx::query_scalar("SELECT phone FROM users WHERE id = ?")
        .bind(user_id)
        .fetch_one(&mut *tx)
        .await
        .map_err(anyhow::Error::from)?;
    store_phone(&mut tx, user_id, &phone).await??;
    if old.as_deref() != Some(phone.as_str()) {
        crate::auth::sign_out_elsewhere(&mut tx, user_id, change.keep_token).await?;
        if let Some(old) = old {
            let ctx = at(user(user_id), now);
            crate::outbox::enqueue(&mut tx, &ctx, "sms", &old, change.notice).await?;
        }
    }
    event(
        &mut tx,
        &user(user_id),
        user_id,
        "user.phone_verified",
        &phone,
        json!({}),
        now,
    )
    .await?;
    tx.commit().await?;
    Ok(())
}

/// Judges `code` (None: a miss) against the live code of `purpose` for
/// `phone`, limited to `only_user` when given. Right: the code's user.
async fn check(
    pool: &SqlitePool,
    purpose: Purpose,
    phone: &str,
    only_user: Option<&str>,
    code: Option<&str>,
    now: DateTime<Utc>,
) -> Result<String, CodeError> {
    let mut tx = crate::db::begin_write_in(pool).await?;
    let row: Option<(String, String, String, i64)> = sqlx::query_as(
        "SELECT user_id, code_hash, expires_at, attempts FROM user_code
          WHERE purpose = ? AND phone = ?",
    )
    .bind(purpose.db())
    .bind(phone)
    .fetch_optional(&mut *tx)
    .await?;
    let Some((user_id, hash, expires_at, attempts)) =
        row.filter(|r| only_user.is_none_or(|u| u == r.0))
    else {
        return Err(CodeError::NoCode);
    };
    let typed = match code {
        Some(c) => code_hash(DOMAIN, phone, &crate::otp::ascii_code(c)),
        None => String::new(),
    };
    let judged = crate::otp::judge(&hash, &expires_at, attempts, &typed, MAX_ATTEMPTS, now);
    let by = match purpose {
        Purpose::SignIn => Actor::visitor(Vec::new()),
        Purpose::Verify => user(&user_id),
    };
    let err = match judged {
        Judged::Right => return Ok(user_id),
        Judged::Wrong { attempts, left } => {
            sqlx::query("UPDATE user_code SET attempts = ? WHERE purpose = ? AND phone = ?")
                .bind(attempts)
                .bind(purpose.db())
                .bind(phone)
                .execute(&mut *tx)
                .await?;
            let after = json!({ "left": left, "purpose": purpose.db() });
            event(&mut tx, &by, &user_id, "user.code_wrong", phone, after, now).await?;
            CodeError::WrongCode { left }
        }
        Judged::Burnt | Judged::Expired => {
            sqlx::query("DELETE FROM user_code WHERE purpose = ? AND phone = ?")
                .bind(purpose.db())
                .bind(phone)
                .execute(&mut *tx)
                .await?;
            if judged == Judged::Expired {
                tx.commit().await?;
                return Err(CodeError::NoCode);
            }
            let after = json!({ "purpose": purpose.db() });
            event(&mut tx, &by, &user_id, "user.code_burnt", phone, after, now).await?;
            CodeError::Burnt
        }
    };
    tx.commit().await?;
    Err(err)
}

/// The Bale chats `user_id` has linked through the chat link (`bale:<id>`
/// external refs of live links): where a sign-in code may also go.
pub async fn bale_chats(
    pool: &SqlitePool,
    user_id: &str,
    now: DateTime<Utc>,
) -> anyhow::Result<Vec<String>> {
    let refs: Vec<String> = sqlx::query_scalar(
        "SELECT external_ref FROM chat_link WHERE user_id = ? AND revoked_at IS NULL
           AND expires_at > ? AND external_ref LIKE 'bale:%'",
    )
    .bind(user_id)
    .bind(to_db(now))
    .fetch_all(pool)
    .await?;
    Ok(refs
        .into_iter()
        .filter_map(|r| r.strip_prefix("bale:").map(str::to_owned))
        .filter(|id| !id.is_empty() && id.bytes().all(|b| b.is_ascii_digit() || b == b'-'))
        .collect())
}

/// Retention: expired codes go. Returns how many.
pub async fn sweep(pool: &SqlitePool, now: DateTime<Utc>) -> anyhow::Result<u64> {
    Ok(sqlx::query("DELETE FROM user_code WHERE expires_at <= ?")
        .bind(to_db(now))
        .execute(pool)
        .await?
        .rows_affected())
}

fn user(user_id: &str) -> Actor {
    Actor {
        sub: user_id.to_owned(),
        username: String::new(),
        perms: Vec::new(),
        kind: ActorKind::Human,
    }
}

fn at(actor: Actor, now: DateTime<Utc>) -> Ctx {
    Ctx {
        lang: None,
        actor,
        clock: std::sync::Arc::new(crate::clock::FixedClock(now)),
        ids: std::sync::Arc::new(crate::ids::UuidV7),
        cause: None,
    }
}

/// One audit event; `extra` gains `phone_end` (3 digits) and nothing else
/// of the number.
async fn event(
    tx: &mut SqliteConnection,
    by: &Actor,
    entity_id: &str,
    name: &str,
    phone: &str,
    mut extra: Value,
    now: DateTime<Utc>,
) -> anyhow::Result<()> {
    extra["phone_end"] = json!(phone_end(phone));
    let ctx = at(by.clone(), now);
    eventlog::append(
        tx,
        &ctx,
        None,
        NewEvent {
            entity_type: "user",
            entity_id,
            event: name,
            before: None,
            after: Some(extra),
            changed: None,
        },
    )
    .await?;
    Ok(())
}
