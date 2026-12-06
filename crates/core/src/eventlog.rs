//! The one append-only, hash-chained event log (ADR 0005).

use crate::ctx::Ctx;
use anyhow::Context;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use sqlx::{SqliteConnection, SqlitePool};

const GENESIS: &str = "0000000000000000000000000000000000000000000000000000000000000000";

pub struct NewEvent<'a> {
    pub entity_type: &'a str,
    pub entity_id: &'a str,
    pub event: &'a str,
    pub before: Option<Value>,
    pub after: Option<Value>,
}

pub struct Verify {
    pub rows: i64,
    pub first_bad_seq: Option<i64>,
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
}

fn hash_of(prev_hash: &str, f: &Fields<'_>) -> String {
    // `before` and `after` are hashed as the exact stored text (a JSON string,
    // or null for SQL NULL), never re-parsed, so any byte change is detected.
    // serde_json's Map is a BTreeMap here (no `preserve_order`), so keys
    // serialize sorted: the canonical form is stable.
    let canonical = json!({
        "seq": f.seq, "id": f.id, "at": f.at, "actor": f.actor,
        "actor_kind": f.actor_kind, "command": f.command,
        "entity_type": f.entity_type, "entity_id": f.entity_id, "event": f.event,
        "before": f.before, "after": f.after,
    });
    let digest = Sha256::digest(format!("{prev_hash}\n{canonical}").as_bytes());
    digest.iter().map(|b| format!("{b:02x}")).collect()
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
    };
    let before = e.before.map(|v| v.to_string());
    let after = e.after.map(|v| v.to_string());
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
        },
    );
    sqlx::query(
        "INSERT INTO event_log (seq, id, at, actor, actor_kind, command, entity_type, entity_id,
                                event, before, after, prev_hash, hash)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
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
);

/// Recomputes the whole chain in `seq` order and reports the first bad row.
pub async fn verify(pool: &SqlitePool) -> anyhow::Result<Verify> {
    let rows: Vec<Row> = sqlx::query_as(
        "SELECT seq, id, at, actor, actor_kind, command, entity_type, entity_id, event,
                before, after, prev_hash, hash
         FROM event_log ORDER BY seq",
    )
    .fetch_all(pool)
    .await?;
    let mut prev = GENESIS.to_owned();
    let mut first_bad_seq = None;
    for (i, r) in rows.iter().enumerate() {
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
            },
        );
        if r.0 != i as i64 + 1 || r.11 != prev || r.12 != expected {
            first_bad_seq = Some(r.0);
            break;
        }
        prev = r.12.clone();
    }
    Ok(Verify {
        rows: rows.len() as i64,
        first_bad_seq,
    })
}
