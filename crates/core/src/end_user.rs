//! End users (#91): a site's own members, signed in with a code sent by SMS.
//! Engine capability (FD-24): neutral, no operator or customer named.
//!
//! **Separate from operators.** End users live in `end_user` and
//! `end_user_session`; nothing here touches `users`, `roles` or `sessions`,
//! so an end-user token can never resolve to an [`crate::auth::Actor`] with
//! permissions. The server keeps them on a separate cookie too.
//!
//! **The subject.** `end_user.id` is the opaque subject other capabilities
//! (file storage, plans and payments) key their rows by, as `subject_id TEXT`
//! with no foreign key. Get it from a session with [`session_subject`]; the
//! server wraps that in its `Subject` extractor.
//!
//! **Personal data (K6).** The phone number never enters the event log,
//! the logs or an audit value: events carry the subject id only. A code is
//! stored as a hash and lives [`CODE_TTL_SECS`] seconds.

use crate::clock::to_db;
use crate::ctx::Ctx;
use crate::entity::EntityDef;
use crate::eventlog::{self, NewEvent};
use crate::ids::IdGen;
use crate::otp::{Judged, new_code};
use crate::types::phone::{Country, local_mobile, normalize_international, normalize_ir_mobile};
use crate::{auth::Actor, auth::ActorKind, hash::Secret};
use chrono::{DateTime, Duration, Utc};
use serde::Serialize;
use serde_json::{Value, json};
use sqlx::{SqliteConnection, SqlitePool};
use std::sync::Arc;

/// A sign-in code is valid this long after it is sent.
pub const CODE_TTL_SECS: i64 = 180;
/// A new code for the same phone may be sent only after this long.
pub const RESEND_SECS: i64 = 60;
/// Wrong tries per code; the next wrong try burns the code.
pub const MAX_ATTEMPTS: i64 = 5;
/// Digits in a sign-in code.
pub const CODE_DIGITS: u32 = crate::otp::CODE_DIGITS;
/// An end-user session lasts this long.
pub const SESSION_DAYS: i64 = 30;
/// An account with no sign-in for this long is erased by the retention sweep.
pub const INACTIVE_DAYS: i64 = 365;

/// The event-log entity type of an end user.
pub const ENTITY_TYPE: &str = "end_user";

pub use crate::otp::CodeError;

/// A code issued for `phone` (normalized), to be sent by SMS by the caller.
pub struct Issued {
    pub phone: String,
    pub code: String,
}

/// A completed sign-in.
#[derive(Debug)]
pub struct SignedIn {
    /// The session token for the cookie (only its hash is stored).
    pub token: String,
    pub subject_id: String,
    /// True when this sign-in created the account.
    pub created: bool,
}

/// One account, as the dashboard lists it. The phone is here so the server
/// can decide what to show; the list API masks it.
#[derive(Debug, Clone, Serialize)]
pub struct EndUser {
    pub id: String,
    pub phone: String,
    pub created_at: String,
    pub last_seen_at: String,
    /// Sessions not yet expired.
    pub sessions: i64,
}

fn code_hash(phone: &str, code: &str) -> String {
    crate::otp::code_hash("end-user-code", phone, code)
}

/// The phone as the platform stores it, or `InvalidPhone`.
pub fn normalize(raw: &str) -> Result<String, CodeError> {
    normalize_in(raw, Country::Ir)
}

/// [`normalize`] under the site's country.
pub fn normalize_in(raw: &str, country: Country) -> Result<String, CodeError> {
    local_mobile(raw, country).ok_or(CodeError::InvalidPhone)
}

/// The actor a signed-in customer acts as: a visitor, so whatever refuses one
/// refuses them too, named in the event log by subject only (never the phone)
/// and holding `perms`, the right of the address they stand on.
pub fn actor(subject_id: &str, perms: Vec<String>) -> Actor {
    Actor {
        sub: format!("{}{subject_id}", crate::auth::CUSTOMER_SUB),
        username: String::new(),
        perms,
        kind: ActorKind::Visitor,
    }
}

/// Issues a fresh code for `raw_phone`, replacing any earlier one. Refused
/// within [`RESEND_SECS`] of the last code for the same phone. The caller
/// sends it; if sending fails it calls [`cancel_code`].
pub async fn issue_code(
    pool: &SqlitePool,
    raw_phone: &str,
    now: DateTime<Utc>,
) -> Result<Issued, CodeError> {
    let phone = normalize_in(
        raw_phone,
        crate::settings::country_in(&mut *pool.acquire().await?).await?,
    )?;
    let mut tx = crate::db::begin_write_in(pool).await?;
    let last: Option<String> =
        sqlx::query_scalar("SELECT sent_at FROM end_user_code WHERE phone = ?")
            .bind(&phone)
            .fetch_optional(&mut *tx)
            .await?;
    if let Some(sent) = last
        && let Ok(sent) = DateTime::parse_from_rfc3339(&sent)
    {
        let next = sent.with_timezone(&Utc) + Duration::seconds(RESEND_SECS);
        if next > now {
            return Err(CodeError::TooSoon {
                wait_secs: (next - now).num_seconds().max(1),
            });
        }
    }
    let code = new_code();
    sqlx::query(
        "INSERT INTO end_user_code (phone, code_hash, sent_at, expires_at, attempts)
         VALUES (?, ?, ?, ?, 0)
         ON CONFLICT (phone) DO UPDATE SET code_hash = excluded.code_hash,
           sent_at = excluded.sent_at, expires_at = excluded.expires_at, attempts = 0",
    )
    .bind(&phone)
    .bind(code_hash(&phone, &code))
    .bind(to_db(now))
    .bind(to_db(now + Duration::seconds(CODE_TTL_SECS)))
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(Issued { phone, code })
}

/// Drops the live code for a normalized `phone` (sending it failed).
pub async fn cancel_code(pool: &SqlitePool, phone: &str) -> anyhow::Result<()> {
    sqlx::query("DELETE FROM end_user_code WHERE phone = ?")
        .bind(phone)
        .execute(pool)
        .await?;
    Ok(())
}

/// Checks `code` for `raw_phone`. On success the code is used up, the
/// account is found or created (`end_user.created`, no phone in the event)
/// and a new session starts. A wrong code counts a try; past
/// [`MAX_ATTEMPTS`] the code is burnt.
pub async fn verify_code(
    pool: &SqlitePool,
    raw_phone: &str,
    code: &str,
    now: DateTime<Utc>,
    ids: &dyn IdGen,
) -> Result<SignedIn, CodeError> {
    let phone = normalize_in(
        raw_phone,
        crate::settings::country_in(&mut *pool.acquire().await?).await?,
    )?;
    let code = crate::otp::ascii_code(code);
    let mut tx = crate::db::begin_write_in(pool).await?;
    let row: Option<(String, String, i64)> =
        sqlx::query_as("SELECT code_hash, expires_at, attempts FROM end_user_code WHERE phone = ?")
            .bind(&phone)
            .fetch_optional(&mut *tx)
            .await?;
    let Some((hash, expires_at, attempts)) = row else {
        return Err(CodeError::NoCode);
    };
    let judged = crate::otp::judge(
        &hash,
        &expires_at,
        attempts,
        &code_hash(&phone, &code),
        MAX_ATTEMPTS,
        now,
    );
    match judged {
        Judged::Right => {}
        Judged::Wrong { attempts, left } => {
            sqlx::query("UPDATE end_user_code SET attempts = ? WHERE phone = ?")
                .bind(attempts)
                .bind(&phone)
                .execute(&mut *tx)
                .await?;
            tx.commit().await?;
            return Err(CodeError::WrongCode { left });
        }
        Judged::Expired | Judged::Burnt => {
            sqlx::query("DELETE FROM end_user_code WHERE phone = ?")
                .bind(&phone)
                .execute(&mut *tx)
                .await?;
            tx.commit().await?;
            return Err(if judged == Judged::Burnt {
                CodeError::Burnt
            } else {
                CodeError::NoCode
            });
        }
    }
    sqlx::query("DELETE FROM end_user_code WHERE phone = ?")
        .bind(&phone)
        .execute(&mut *tx)
        .await?;
    let existing: Option<String> = sqlx::query_scalar("SELECT id FROM end_user WHERE phone = ?")
        .bind(&phone)
        .fetch_optional(&mut *tx)
        .await?;
    let at = to_db(now);
    let (subject_id, created) = match existing {
        Some(id) => {
            sqlx::query("UPDATE end_user SET last_seen_at = ? WHERE id = ?")
                .bind(&at)
                .bind(&id)
                .execute(&mut *tx)
                .await?;
            (id, false)
        }
        None => {
            let id = ids.new_id();
            sqlx::query(
                "INSERT INTO end_user (id, phone, created_at, last_seen_at) VALUES (?, ?, ?, ?)",
            )
            .bind(&id)
            .bind(&phone)
            .bind(&at)
            .bind(&at)
            .execute(&mut *tx)
            .await?;
            // K1: the account and its event commit together; K6: no phone.
            event(
                &mut tx,
                &actor(&id, Vec::new()),
                now,
                None,
                &id,
                "end_user.created",
            )
            .await?;
            (id, true)
        }
    };
    let secret = Secret::generate();
    sqlx::query(
        "INSERT INTO end_user_session (token_hash, end_user_id, created_at, expires_at)
         VALUES (?, ?, ?, ?)",
    )
    .bind(&secret.hash)
    .bind(&subject_id)
    .bind(&at)
    .bind(to_db(now + Duration::days(SESSION_DAYS)))
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(SignedIn {
        token: secret.text,
        subject_id,
        created,
    })
}

/// **The subject seam.** The end user a session token belongs to, or None
/// for an unknown or expired token. Never an operator: admin tokens live in
/// another table.
pub async fn session_subject(
    pool: &SqlitePool,
    token: &str,
    now: DateTime<Utc>,
) -> anyhow::Result<Option<String>> {
    Ok(sqlx::query_scalar(
        "SELECT end_user_id FROM end_user_session WHERE token_hash = ? AND expires_at > ?",
    )
    .bind(Secret::hash_of(token))
    .bind(to_db(now))
    .fetch_optional(pool)
    .await?)
}

/// Ends one session (sign-out). Unknown tokens are fine.
pub async fn sign_out(pool: &SqlitePool, token: &str) -> anyhow::Result<()> {
    sqlx::query("DELETE FROM end_user_session WHERE token_hash = ?")
        .bind(Secret::hash_of(token))
        .execute(pool)
        .await?;
    Ok(())
}

/// One account by subject id.
pub async fn get(
    pool: &SqlitePool,
    subject_id: &str,
    now: DateTime<Utc>,
) -> anyhow::Result<Option<EndUser>> {
    let row: Option<(String, String, String, String, i64)> = sqlx::query_as(
        "SELECT u.id, u.phone, u.created_at, u.last_seen_at,
                (SELECT COUNT(*) FROM end_user_session s
                  WHERE s.end_user_id = u.id AND s.expires_at > ?)
           FROM end_user u WHERE u.id = ?",
    )
    .bind(to_db(now))
    .bind(subject_id)
    .fetch_optional(pool)
    .await?;
    Ok(
        row.map(|(id, phone, created_at, last_seen_at, sessions)| EndUser {
            id,
            phone,
            created_at,
            last_seen_at,
            sessions,
        }),
    )
}

/// Accounts newest first, `limit` per page, after the keyset `after` (an
/// id from the previous page). `phone` narrows the list: a whole number
/// finds that one account (it is normalized), exactly four digits find the
/// accounts whose number ends in them, anything else matches nothing.
/// Callers still never show the stored number: a last-4 search tells the
/// operator only that these accounts end in the digits they typed (K6).
pub async fn list(
    pool: &SqlitePool,
    after: Option<&str>,
    limit: i64,
    phone: Option<&str>,
    now: DateTime<Utc>,
) -> anyhow::Result<Vec<EndUser>> {
    let country = crate::settings::country_in(&mut *pool.acquire().await?).await?;
    // A number stored under another country is still findable.
    let typed = |p: &str| {
        local_mobile(p, country)
            .or_else(|| normalize_ir_mobile(p))
            .or_else(|| normalize_international(p))
    };
    let (phone, last4) = match phone {
        Some(p) => match (last_four(p), typed(p)) {
            (Some(l), _) => (None, Some(l)),
            (None, Some(p)) => (Some(p), None),
            (None, None) => return Ok(Vec::new()),
        },
        None => (None, None),
    };
    let rows: Vec<(String, String, String, String, i64)> = sqlx::query_as(
        "SELECT u.id, u.phone, u.created_at, u.last_seen_at,
                (SELECT COUNT(*) FROM end_user_session s
                  WHERE s.end_user_id = u.id AND s.expires_at > ?)
           FROM end_user u
          WHERE (? IS NULL OR u.id < ?) AND (? IS NULL OR u.phone = ?)
            AND (? IS NULL OR substr(u.phone, -4) = ?)
          ORDER BY u.id DESC LIMIT ?",
    )
    .bind(to_db(now))
    .bind(after)
    .bind(after)
    .bind(&phone)
    .bind(&phone)
    .bind(&last4)
    .bind(&last4)
    .bind(limit)
    .fetch_all(pool)
    .await?;
    Ok(rows
        .into_iter()
        .map(|(id, phone, created_at, last_seen_at, sessions)| EndUser {
            id,
            phone,
            created_at,
            last_seen_at,
            sessions,
        })
        .collect())
}

/// Exactly four digits (ASCII, Persian or Arabic-Indic), as ASCII: a
/// last-4 search. No other characters are allowed, spaces aside.
fn last_four(s: &str) -> Option<String> {
    let mut d = String::new();
    for c in s.trim().chars() {
        match c {
            '0'..='9' => d.push(c),
            '۰'..='۹' => d.push(char::from(b'0' + (c as u32 - '۰' as u32) as u8)),
            '٠'..='٩' => d.push(char::from(b'0' + (c as u32 - '٠' as u32) as u8)),
            _ => return None,
        }
    }
    (d.len() == 4).then_some(d)
}

/// Number of accounts.
pub async fn count(pool: &SqlitePool) -> anyhow::Result<i64> {
    Ok(sqlx::query_scalar("SELECT COUNT(*) FROM end_user")
        .fetch_one(pool)
        .await?)
}

/// The account's own data, for the person it belongs to (export on
/// request). Records `end_user.exported` (audit on export, no values).
pub async fn export(
    pool: &SqlitePool,
    defs: &[Arc<EntityDef>],
    subject_id: &str,
    now: DateTime<Utc>,
) -> anyhow::Result<Option<Value>> {
    let mut tx = crate::db::begin_write_in(pool).await?;
    let row: Option<(String, String, String)> =
        sqlx::query_as("SELECT phone, created_at, last_seen_at FROM end_user WHERE id = ?")
            .bind(subject_id)
            .fetch_optional(&mut *tx)
            .await?;
    let Some((phone, created_at, last_seen_at)) = row else {
        return Ok(None);
    };
    let sessions: Vec<(String, String)> = sqlx::query_as(
        "SELECT created_at, expires_at FROM end_user_session
          WHERE end_user_id = ? AND expires_at > ? ORDER BY created_at",
    )
    .bind(subject_id)
    .bind(to_db(now))
    .fetch_all(&mut *tx)
    .await?;
    let records = crate::customer_records::export_in(&mut tx, defs, subject_id).await?;
    // Takes the write lock before the event (eventlog::append's rule).
    sqlx::query("UPDATE end_user SET last_seen_at = last_seen_at WHERE id = ?")
        .bind(subject_id)
        .execute(&mut *tx)
        .await?;
    event(
        &mut tx,
        &actor(subject_id, Vec::new()),
        now,
        None,
        subject_id,
        "end_user.exported",
    )
    .await?;
    tx.commit().await?;
    Ok(Some(json!({
        "subject_id": subject_id,
        "phone": phone,
        "created_at": created_at,
        "last_seen_at": last_seen_at,
        "sessions": sessions
            .into_iter()
            .map(|(created_at, expires_at)| json!({"created_at": created_at, "expires_at": expires_at}))
            .collect::<Vec<_>>(),
        "records": records,
        "exported_at": to_db(now),
    })))
}

/// Erases an account: the row, every session and any live code for its
/// phone, with one `end_user.<event>` (`erased` on request, `purged` by
/// retention) naming the subject only. False when there was no account.
///
/// Records of a type with [`crate::customer::Customer`] go in the same
/// transaction (`defs` names them). Other rows kept under this subject are
/// their capability's to remove, by these two events.
pub async fn erase(
    pool: &SqlitePool,
    defs: &[Arc<EntityDef>],
    subject_id: &str,
    by: &Actor,
    now: DateTime<Utc>,
    cause: Option<&str>,
    event_name: &str,
) -> anyhow::Result<bool> {
    erase_unless(pool, defs, subject_id, by, now, cause, event_name, None).await
}

/// [`erase`]; with `idle`, only while the account is still unused since then
/// and owns nothing, asked on the write that erases it.
#[allow(clippy::too_many_arguments)]
async fn erase_unless(
    pool: &SqlitePool,
    defs: &[Arc<EntityDef>],
    subject_id: &str,
    by: &Actor,
    now: DateTime<Utc>,
    cause: Option<&str>,
    event_name: &str,
    idle: Option<DateTime<Utc>>,
) -> anyhow::Result<bool> {
    let mut tx = crate::db::begin_write_in(pool).await?;
    let phone: Option<String> = sqlx::query_scalar("SELECT phone FROM end_user WHERE id = ?")
        .bind(subject_id)
        .fetch_optional(&mut *tx)
        .await?;
    let Some(phone) = phone else {
        return Ok(false);
    };
    if let Some(since) = idle {
        let still: Option<i64> = sqlx::query_scalar(
            "SELECT 1 FROM end_user WHERE id = ? AND last_seen_at < ? AND id NOT IN
              (SELECT subject_id FROM storage_object WHERE state = 'ready')",
        )
        .bind(subject_id)
        .bind(to_db(since))
        .fetch_optional(&mut *tx)
        .await?;
        // An open matter waits for its own retention, then the account goes.
        if still.is_none() || crate::customer_records::holds(&mut tx, defs, subject_id).await? {
            return Ok(false);
        }
    }
    let records = ctx(by, now, cause);
    crate::customer_records::erase_in(&mut tx, &records, defs, subject_id, event_name).await?;
    sqlx::query("DELETE FROM end_user_code WHERE phone = ?")
        .bind(&phone)
        .execute(&mut *tx)
        .await?;
    sqlx::query("DELETE FROM end_user_session WHERE end_user_id = ?")
        .bind(subject_id)
        .execute(&mut *tx)
        .await?;
    sqlx::query("DELETE FROM end_user WHERE id = ?")
        .bind(subject_id)
        .execute(&mut *tx)
        .await?;
    event(&mut tx, by, now, cause, subject_id, event_name).await?;
    tx.commit().await?;
    Ok(true)
}

/// What one end-user retention pass removed.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Swept {
    pub accounts: u64,
    pub sessions: u64,
    pub codes: u64,
}

/// Retention (H0-4): expired codes and sessions go, and accounts with no
/// sign-in for [`INACTIVE_DAYS`] and no stored file are erased (`end_user.purged`).
pub async fn sweep(
    pool: &SqlitePool,
    defs: &[Arc<EntityDef>],
    now: DateTime<Utc>,
) -> anyhow::Result<Swept> {
    let mut out = Swept {
        codes: sqlx::query("DELETE FROM end_user_code WHERE expires_at <= ?")
            .bind(to_db(now))
            .execute(pool)
            .await?
            .rows_affected(),
        sessions: sqlx::query("DELETE FROM end_user_session WHERE expires_at <= ?")
            .bind(to_db(now))
            .execute(pool)
            .await?
            .rows_affected(),
        accounts: 0,
    };
    let stale: Vec<String> =
        sqlx::query_scalar("SELECT id FROM end_user WHERE last_seen_at < ? AND id NOT IN (SELECT subject_id FROM storage_object WHERE state = 'ready') ORDER BY id")
            .bind(to_db(now - Duration::days(INACTIVE_DAYS)))
            .fetch_all(pool)
            .await?;
    let since = now - Duration::days(INACTIVE_DAYS);
    for id in stale {
        let (by, why) = (Actor::system(), Some("retention"));
        if erase_unless(
            pool,
            defs,
            &id,
            &by,
            now,
            why,
            "end_user.purged",
            Some(since),
        )
        .await?
        {
            out.accounts += 1;
        }
    }
    Ok(out)
}

/// The context of what the kernel does to an account and its records.
fn ctx(by: &Actor, now: DateTime<Utc>, cause: Option<&str>) -> Ctx {
    Ctx {
        lang: None,
        actor: by.clone(),
        clock: Arc::new(crate::clock::FixedClock(now)),
        ids: Arc::new(crate::ids::UuidV7),
        cause: cause.map(str::to_owned),
    }
}

async fn event(
    tx: &mut SqliteConnection,
    by: &Actor,
    now: DateTime<Utc>,
    cause: Option<&str>,
    subject_id: &str,
    name: &str,
) -> anyhow::Result<()> {
    eventlog::append(
        tx,
        &ctx(by, now, cause),
        None,
        NewEvent {
            entity_type: ENTITY_TYPE,
            entity_id: subject_id,
            event: name,
            before: None,
            after: None,
            changed: None,
        },
    )
    .await?;
    Ok(())
}

/// A phone for screens that may hint at it: the last four digits only.
pub fn phone_hint(phone: &str) -> String {
    let tail: String = phone
        .chars()
        .rev()
        .take(4)
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect();
    format!("•••{tail}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hints_show_four_digits() {
        assert_eq!(phone_hint("09121234567"), "•••4567");
    }
}
