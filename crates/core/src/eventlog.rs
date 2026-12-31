//! The one append-only, hash-chained event log (ADR 0005).

use crate::ctx::Ctx;
use anyhow::Context;
use serde::Serialize;
use serde_json::Value;
use sqlx::{SqliteConnection, SqliteExecutor, SqlitePool};

pub const GENESIS: &str = "0000000000000000000000000000000000000000000000000000000000000000";

pub struct NewEvent<'a> {
    pub entity_type: &'a str,
    pub entity_id: &'a str,
    pub event: &'a str,
    pub before: Option<Value>,
    pub after: Option<Value>,
    /// Names of the top-level fields this event changed; never values (H0-3).
    pub changed: Option<Vec<String>>,
}

/// The safe event form of a write (K6, H0-2/H0-3): `before` and `after`
/// keep only the `allow`ed keys, and `changed` lists the names of the
/// top-level fields that changed (create: fields set to a non-null value;
/// update: fields whose value differs; delete: none). Never any values.
pub fn safe_payload(
    allow: &[impl AsRef<str>],
    before: Option<Value>,
    after: Option<Value>,
) -> (Option<Value>, Option<Value>, Option<Vec<String>>) {
    let changed = match (&before, &after) {
        (_, None) => None,
        (b, Some(a)) => {
            let empty = serde_json::Map::new();
            let b = b.as_ref().and_then(Value::as_object).unwrap_or(&empty);
            let a = a.as_object().unwrap_or(&empty);
            let mut names: Vec<String> = a
                .keys()
                .chain(b.keys())
                .filter(|k| {
                    let (old, new) = (b.get(*k), a.get(*k));
                    old.filter(|v| !v.is_null()) != new.filter(|v| !v.is_null())
                })
                .cloned()
                .collect();
            names.sort();
            names.dedup();
            Some(names)
        }
    };
    let keep = |v: Option<Value>| {
        v.map(|d| match d {
            Value::Object(o) => Value::Object(
                o.into_iter()
                    .filter(|(k, _)| allow.iter().any(|a| a.as_ref() == k))
                    .collect(),
            ),
            _ => Value::Object(Default::default()),
        })
    };
    (keep(before), keep(after), changed)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Verify {
    pub rows: i64,
    pub first_bad_seq: Option<i64>,
    /// `seq` and hash of the last row (None for an empty log): the value to
    /// anchor outside the database file.
    pub head: Option<(i64, String)>,
}

/// Fields of one row, as hashed.
struct Fields<'a> {
    seq: i64,
    id: &'a str,
    at: &'a str,
    actor: Option<&'a str>,
    actor_kind: Option<&'a str>,
    command: Option<&'a str>,
    entity_type: &'a str,
    entity_id: &'a str,
    event: &'a str,
    before: Option<&'a str>,
    after: Option<&'a str>,
    cause: Option<&'a str>,
    changed: Option<&'a str>,
}

/// The canonical form that gets hashed. Fields are declared in byte-wise
/// alphabetical order, which is the order the chain has always used, so the
/// output does not depend on serde_json's map implementation (`preserve_order`).
/// `cause` and `changed` (H0-3) are left out when null, so rows written
/// before they existed hash exactly as they always did (M6).
#[derive(Serialize)]
struct Canonical<'a> {
    actor: Option<&'a str>,
    actor_kind: Option<&'a str>,
    after: Option<&'a str>,
    at: &'a str,
    before: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    cause: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    changed: Option<&'a str>,
    command: Option<&'a str>,
    entity_id: &'a str,
    entity_type: &'a str,
    event: &'a str,
    id: &'a str,
    seq: i64,
}

fn hash_of(prev_hash: &str, f: &Fields<'_>) -> String {
    // `before` and `after` are hashed as the exact stored text (a JSON string,
    // or null for SQL NULL), never re-parsed, so any byte change is detected.
    let canonical = serde_json::to_string(&Canonical {
        actor: f.actor,
        actor_kind: f.actor_kind,
        after: f.after,
        at: f.at,
        before: f.before,
        cause: f.cause,
        changed: f.changed,
        command: f.command,
        entity_id: f.entity_id,
        entity_type: f.entity_type,
        event: f.event,
        id: f.id,
        seq: f.seq,
    })
    .expect("canonical form serializes");
    crate::hash::sha256_hex(format!("{prev_hash}\n{canonical}").as_bytes())
}

/// The entity of an event written under `cause`, named `event` when one is
/// given; `None` when nothing was committed under it.
pub async fn caused(
    pool: &SqlitePool,
    cause: &str,
    event: Option<&str>,
) -> sqlx::Result<Option<String>> {
    sqlx::query_scalar(
        "SELECT entity_id FROM event_log
         WHERE cause = ?1 AND (?2 IS NULL OR event = ?2) LIMIT 1",
    )
    .bind(cause)
    .bind(event)
    .fetch_optional(pool)
    .await
}

/// Whether an `event` was committed under a cause that starts with `prefix`.
/// A range, so the index on `cause` is used.
pub async fn caused_under(
    db: impl SqliteExecutor<'_>,
    prefix: &str,
    event: &str,
) -> sqlx::Result<bool> {
    sqlx::query_scalar(CAUSED_UNDER)
        .bind(prefix)
        .bind(format!("{prefix}\u{10FFFF}"))
        .bind(event)
        .fetch_one(db)
        .await
}

const CAUSED_UNDER: &str = "SELECT EXISTS (SELECT 1 FROM event_log
                                           WHERE cause >= ?1 AND cause < ?2 AND event = ?3)";

/// Whether an event of `entity` with the id `id` was logged at `since` or
/// later. Asked inside the write that would log the next one.
pub async fn logged_since(
    conn: &mut SqliteConnection,
    entity: &str,
    id: &str,
    since: &str,
) -> sqlx::Result<bool> {
    sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM event_log
                        WHERE entity_type = ?1 AND entity_id = ?2 AND at >= ?3)",
    )
    .bind(entity)
    .bind(id)
    .bind(since)
    .fetch_one(conn)
    .await
}

/// Appends one event and returns its `seq`.
///
/// Must run inside a transaction that **already holds SQLite's write lock**
/// (i.e. after a write in the same transaction), otherwise two writers could
/// read the same last hash and fork the chain.
pub async fn append(
    tx: &mut SqliteConnection,
    ctx: &Ctx,
    command: Option<&str>,
    e: NewEvent<'_>,
) -> anyhow::Result<i64> {
    let last: Option<(i64, String)> =
        sqlx::query_as("SELECT seq, hash FROM event_log ORDER BY seq DESC LIMIT 1")
            .fetch_optional(&mut *tx)
            .await?;
    let (seq, prev_hash) = match last {
        Some((s, h)) => (s + 1, h),
        None => (1, GENESIS.to_owned()),
    };
    let id = ctx.ids.new_id();
    let at = crate::clock::to_db(ctx.clock.now());
    let kind = match ctx.actor.kind {
        crate::auth::ActorKind::Human => "human",
        crate::auth::ActorKind::Agent => "agent",
        crate::auth::ActorKind::System => "system",
        crate::auth::ActorKind::Visitor => "visitor",
    };
    let before = e.before.map(|v| v.to_string());
    let after = e.after.map(|v| v.to_string());
    let changed = e
        .changed
        .map(|c| serde_json::to_string(&c).expect("names serialize"));
    let cause = ctx.cause.as_deref();
    let hash = hash_of(
        &prev_hash,
        &Fields {
            seq,
            id: &id,
            at: &at,
            actor: Some(&ctx.actor.sub),
            actor_kind: Some(kind),
            command,
            entity_type: e.entity_type,
            entity_id: e.entity_id,
            event: e.event,
            before: before.as_deref(),
            after: after.as_deref(),
            cause,
            changed: changed.as_deref(),
        },
    );
    sqlx::query(
        "INSERT INTO event_log (seq, id, at, actor, actor_kind, command, entity_type, entity_id,
                                event, before, after, prev_hash, hash, cause, changed)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(seq)
    .bind(&id)
    .bind(&at)
    .bind(&ctx.actor.sub)
    .bind(kind)
    .bind(command)
    .bind(e.entity_type)
    .bind(e.entity_id)
    .bind(e.event)
    .bind(&before)
    .bind(&after)
    .bind(&prev_hash)
    .bind(&hash)
    .bind(cause)
    .bind(&changed)
    .execute(&mut *tx)
    .await
    .context("appending to event_log")?;
    Ok(seq)
}

type Row = (
    i64,
    String,
    String,
    Option<String>,
    Option<String>,
    Option<String>,
    String,
    String,
    String,
    Option<String>,
    Option<String>,
    String,
    String,
    Option<String>,
    Option<String>,
);

/// Rows [`verify`] reads at a time: its memory stays the same whatever the
/// length of the log (#740).
pub const VERIFY_PAGE: i64 = 500;

/// Recomputes the whole chain in `seq` order and reports the first bad row.
pub async fn verify(pool: &SqlitePool) -> anyhow::Result<Verify> {
    verify_in_pages(pool, VERIFY_PAGE).await
}

/// [`verify`], reading `page` rows at a time and carrying the previous hash
/// from page to page. One read transaction, so the verdict is about one
/// state of the log, as a single read gave it.
pub async fn verify_in_pages(pool: &SqlitePool, page: i64) -> anyhow::Result<Verify> {
    anyhow::ensure!(page > 0, "a page holds at least one row");
    let mut tx = pool.begin().await?;
    let mut prev = GENESIS.to_owned();
    // The next row number to read from; `None` once past the largest.
    let (mut seen, mut from) = (0_i64, Some(i64::MIN));
    let (mut head, mut first_bad_seq) = (None, None);
    'pages: while let Some(start) = from {
        let rows: Vec<Row> = sqlx::query_as(
            "SELECT seq, id, at, actor, actor_kind, command, entity_type, entity_id, event,
                    before, after, prev_hash, hash, cause, changed
             FROM event_log WHERE seq >= ? ORDER BY seq LIMIT ?",
        )
        .bind(start)
        .bind(page)
        .fetch_all(&mut *tx)
        .await?;
        let full = rows.len() as i64 == page;
        for r in rows {
            seen += 1;
            from = r.0.checked_add(1);
            let expected = hash_of(
                &prev,
                &Fields {
                    seq: r.0,
                    id: &r.1,
                    at: &r.2,
                    actor: r.3.as_deref(),
                    actor_kind: r.4.as_deref(),
                    command: r.5.as_deref(),
                    entity_type: &r.6,
                    entity_id: &r.7,
                    event: &r.8,
                    before: r.9.as_deref(),
                    after: r.10.as_deref(),
                    cause: r.13.as_deref(),
                    changed: r.14.as_deref(),
                },
            );
            if r.0 != seen || r.11 != prev || r.12 != expected {
                first_bad_seq = Some(r.0);
                break 'pages;
            }
            head = Some((r.0, r.12.clone()));
            prev = r.12;
        }
        if !full {
            break;
        }
    }
    // Past a bad row nothing is hashed: the count and the head are read on
    // their own, in the same transaction.
    let rows = if first_bad_seq.is_some() {
        head = sqlx::query_as("SELECT seq, hash FROM event_log ORDER BY seq DESC LIMIT 1")
            .fetch_optional(&mut *tx)
            .await?;
        sqlx::query_scalar("SELECT COUNT(*) FROM event_log")
            .fetch_one(&mut *tx)
            .await?
    } else {
        seen
    };
    tx.rollback().await?;
    Ok(Verify {
        rows,
        first_bad_seq,
        head,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixed() -> Fields<'static> {
        Fields {
            seq: 7,
            id: "01900000-0000-7000-8000-000000000001",
            at: "2026-01-01T00:00:00.000Z",
            actor: Some("user-1"),
            actor_kind: Some("human"),
            command: Some("settings.update"),
            entity_type: "settings",
            entity_id: "site",
            event: "updated",
            before: Some(r#"{"name":"قبل"}"#),
            after: Some(r#"{"name":"بعد"}"#),
            cause: None,
            changed: None,
        }
    }

    /// Pins the canonical form: any change to it silently invalidates every
    /// stored chain, so this value must never be edited to make a test pass.
    #[test]
    fn golden_hash_is_stable() {
        assert_eq!(
            hash_of(GENESIS, &fixed()),
            "780966c55d42666689f2b8e510420e4b41eef2b73e5e3901d0bc3d8dac1d7f98"
        );
    }

    #[test]
    fn null_fields_hash_as_json_null() {
        let mut f = fixed();
        f.actor = None;
        f.before = None;
        assert_ne!(hash_of(GENESIS, &f), hash_of(GENESIS, &fixed()));
    }

    #[tokio::test]
    async fn a_range_of_causes_is_found_by_the_index() {
        let dir = tempfile::tempdir().unwrap();
        let pool = crate::db::open(dir.path()).await.unwrap();
        let plan: Vec<(i64, i64, i64, String)> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
            "EXPLAIN QUERY PLAN {CAUSED_UNDER}"
        )))
        .bind("a")
        .bind("b")
        .bind("made")
        .fetch_all(&pool)
        .await
        .unwrap();
        assert!(
            plan.iter().any(|row| row.3.contains("event_log_cause")),
            "{plan:?}"
        );
    }
}
