//! Every query of the envelope tables: the SQLite adapter. Each function
//! joins the caller's transaction.

use super::types::*;
use crate::clock::to_db;
use chrono::{DateTime, Utc};
use serde_json::Value;
use sqlx::{Row, SqliteConnection, sqlite::SqliteRow};

fn time(s: String) -> anyhow::Result<DateTime<Utc>> {
    Ok(DateTime::parse_from_rfc3339(&s)?.with_timezone(&Utc))
}

fn json(s: Option<String>) -> anyhow::Result<Option<Value>> {
    Ok(s.map(|s| serde_json::from_str(&s)).transpose()?)
}

fn text(v: &Option<Value>) -> Option<String> {
    v.as_ref().map(Value::to_string)
}

pub(super) async fn insert_in(conn: &mut SqliteConnection, e: &Envelope) -> anyhow::Result<()> {
    sqlx::query(
        "INSERT INTO envelope (id, direction, type, type_version, source, dedupe_key,
            principal_kind, principal_id, occurred_at, received_at, subject, trust, sensitivity,
            retention_until, visibility, consent_ref, licence, payload_kind, inline, blob_id,
            content_hash, mime, size, caused_by, run_id, state)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(&e.id)
    .bind(e.direction.as_str())
    .bind(&e.type_)
    .bind(e.type_version)
    .bind(&e.source)
    .bind(&e.dedupe_key)
    .bind(e.principal_kind.as_str())
    .bind(&e.principal_id)
    .bind(to_db(e.occurred_at))
    .bind(to_db(e.received_at))
    .bind(&e.subject)
    .bind(e.trust.as_str())
    .bind(e.sensitivity.as_str())
    .bind(e.retention_until.map(to_db))
    .bind(e.visibility.as_str())
    .bind(&e.consent_ref)
    .bind(&e.licence)
    .bind(e.payload_kind.as_str())
    .bind(text(&e.inline))
    .bind(&e.blob_id)
    .bind(&e.content_hash)
    .bind(&e.mime)
    .bind(e.size)
    .bind(&e.caused_by)
    .bind(&e.run_id)
    .bind(e.state.as_str())
    .execute(conn)
    .await?;
    Ok(())
}

fn envelope(r: SqliteRow) -> anyhow::Result<Envelope> {
    let stored = State::parse(r.try_get("state")?)?;
    // An outbound envelope's delivery state is its outbox row's.
    let state = match r.try_get::<Option<&str>, _>("delivery")? {
        Some("sent") if stored == State::Admitted => State::Delivered,
        Some("failed") if stored == State::Admitted => State::Failed,
        _ => stored,
    };
    Ok(Envelope {
        id: r.try_get("id")?,
        direction: Direction::parse(r.try_get("direction")?)?,
        type_: r.try_get("type")?,
        type_version: r.try_get("type_version")?,
        source: r.try_get("source")?,
        dedupe_key: r.try_get("dedupe_key")?,
        principal_kind: PrincipalKind::parse(r.try_get("principal_kind")?)?,
        principal_id: r.try_get("principal_id")?,
        occurred_at: time(r.try_get("occurred_at")?)?,
        received_at: time(r.try_get("received_at")?)?,
        subject: r.try_get("subject")?,
        trust: Trust::parse(r.try_get("trust")?)?,
        sensitivity: Sensitivity::parse(r.try_get("sensitivity")?)?,
        retention_until: r
            .try_get::<Option<String>, _>("retention_until")?
            .map(time)
            .transpose()?,
        visibility: Visibility::parse(r.try_get("visibility")?)?,
        consent_ref: r.try_get("consent_ref")?,
        licence: r.try_get("licence")?,
        payload_kind: PayloadKind::parse(r.try_get("payload_kind")?)?,
        inline: json(r.try_get("inline")?)?,
        blob_id: r.try_get("blob_id")?,
        content_hash: r.try_get("content_hash")?,
        mime: r.try_get("mime")?,
        size: r.try_get("size")?,
        caused_by: r.try_get("caused_by")?,
        run_id: r.try_get("run_id")?,
        state,
    })
}

pub(super) async fn get_in(
    conn: &mut SqliteConnection,
    id: &str,
) -> anyhow::Result<Option<Envelope>> {
    sqlx::query(
        "SELECT e.*, (SELECT o.status FROM outbox o WHERE o.envelope_id = e.id) AS delivery
         FROM envelope e WHERE e.id = ?",
    )
    .bind(id)
    .fetch_optional(conn)
    .await?
    .map(envelope)
    .transpose()
}

/// The envelope a source already admitted under this key: its id and state.
pub(super) async fn by_key_in(
    conn: &mut SqliteConnection,
    source: &str,
    key: &str,
) -> anyhow::Result<Option<(String, String)>> {
    Ok(
        sqlx::query_as("SELECT id, state FROM envelope WHERE source = ? AND dedupe_key = ?")
            .bind(source)
            .bind(key)
            .fetch_optional(conn)
            .await?,
    )
}

pub(super) async fn set_state_in(
    conn: &mut SqliteConnection,
    id: &str,
    from: State,
    to: State,
) -> anyhow::Result<()> {
    sqlx::query("UPDATE envelope SET state = ? WHERE id = ? AND state = ?")
        .bind(to.as_str())
        .bind(id)
        .bind(from.as_str())
        .execute(conn)
        .await?;
    Ok(())
}

/// Blanks the payload and what was derived from it; the labels stay, so
/// what was made from it keeps its policy.
pub(super) async fn tombstone_in(conn: &mut SqliteConnection, id: &str) -> anyhow::Result<bool> {
    let n = sqlx::query(
        "UPDATE envelope SET state = 'tombstoned', inline = NULL, subject = NULL,
            content_hash = CASE WHEN payload_kind = 'inline' THEN NULL ELSE content_hash END
         WHERE id = ? AND state != 'tombstoned'",
    )
    .bind(id)
    .execute(&mut *conn)
    .await?
    .rows_affected();
    sqlx::query("UPDATE envelope_artifact SET content = NULL WHERE envelope_id = ?")
        .bind(id)
        .execute(&mut *conn)
        .await?;
    // What it was to deliver goes too: a message not yet sent is not sent.
    sqlx::query(
        "UPDATE outbox SET body = '', recipient = '',
            status = CASE WHEN status = 'pending' THEN 'failed' ELSE status END
         WHERE envelope_id = ?",
    )
    .bind(id)
    .execute(conn)
    .await?;
    Ok(n > 0)
}

pub(super) async fn link_in(
    conn: &mut SqliteConnection,
    from: &str,
    to: &str,
    relation: Relation,
    at: DateTime<Utc>,
) -> anyhow::Result<()> {
    sqlx::query(
        "INSERT OR IGNORE INTO envelope_link (from_id, to_id, relation, created_at)
         VALUES (?, ?, ?, ?)",
    )
    .bind(from)
    .bind(to)
    .bind(relation.as_str())
    .bind(to_db(at))
    .execute(conn)
    .await?;
    Ok(())
}

/// What `from` points at, oldest link first.
pub(super) async fn links_in(
    conn: &mut SqliteConnection,
    from: &str,
) -> anyhow::Result<Vec<(String, Relation)>> {
    let rows: Vec<(String, String)> = sqlx::query_as(
        "SELECT to_id, relation FROM envelope_link WHERE from_id = ? ORDER BY created_at, to_id",
    )
    .bind(from)
    .fetch_all(conn)
    .await?;
    rows.into_iter()
        .map(|(to, r)| Ok((to, Relation::parse(&r)?)))
        .collect()
}

pub(super) async fn insert_artifact_in(
    conn: &mut SqliteConnection,
    a: &Artifact,
    by: &str,
    at: DateTime<Utc>,
) -> anyhow::Result<()> {
    sqlx::query(
        "INSERT INTO envelope_artifact (id, envelope_id, kind, processor, processor_version,
            model, language, confidence, content, content_hash, sensitivity, retention_until,
            status, created_by, created_at)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, 'proposed', ?, ?)",
    )
    .bind(&a.id)
    .bind(&a.envelope_id)
    .bind(a.kind.as_str())
    .bind(&a.processor)
    .bind(&a.processor_version)
    .bind(&a.model)
    .bind(&a.language)
    .bind(a.confidence)
    .bind(text(&a.content))
    .bind(&a.content_hash)
    .bind(a.sensitivity.as_str())
    .bind(a.retention_until.map(to_db))
    .bind(by)
    .bind(to_db(at))
    .execute(conn)
    .await?;
    Ok(())
}

/// An artifact whose acceptance a person rejected, or left to expire (swept
/// or not), reads as `rejected`: the proposal store holds that decision.
pub(super) async fn artifact_in(
    conn: &mut SqliteConnection,
    id: &str,
    now: DateTime<Utc>,
) -> anyhow::Result<Option<Artifact>> {
    let Some(r) = sqlx::query(
        "SELECT a.*, EXISTS (SELECT 1 FROM proposal p WHERE p.origin = 'envelope'
                AND p.key = a.id AND (p.status IN ('rejected', 'expired')
                    OR (p.status = 'pending' AND p.expires_at <= ?))) AS refused
         FROM envelope_artifact a WHERE a.id = ?",
    )
    .bind(to_db(now))
    .bind(id)
    .fetch_optional(conn)
    .await?
    else {
        return Ok(None);
    };
    let stored = ArtifactStatus::parse(r.try_get("status")?)?;
    let refused: bool = r.try_get("refused")?;
    Ok(Some(Artifact {
        id: r.try_get("id")?,
        envelope_id: r.try_get("envelope_id")?,
        kind: ArtifactKind::parse(r.try_get("kind")?)?,
        processor: r.try_get("processor")?,
        processor_version: r.try_get("processor_version")?,
        model: r.try_get("model")?,
        language: r.try_get("language")?,
        confidence: r.try_get("confidence")?,
        content: json(r.try_get("content")?)?,
        content_hash: r.try_get("content_hash")?,
        sensitivity: Sensitivity::parse(r.try_get("sensitivity")?)?,
        retention_until: r
            .try_get::<Option<String>, _>("retention_until")?
            .map(time)
            .transpose()?,
        status: if refused && stored == ArtifactStatus::Proposed {
            ArtifactStatus::Rejected
        } else {
            stored
        },
    }))
}

/// Accepts `a` and supersedes the artifact it replaces. Returns the id of
/// the one superseded.
pub(super) async fn accept_in(
    conn: &mut SqliteConnection,
    a: &Artifact,
) -> anyhow::Result<Option<String>> {
    let old: Option<String> = sqlx::query_scalar(
        "UPDATE envelope_artifact SET status = 'superseded'
         WHERE envelope_id = ? AND kind = ? AND processor = ? AND status = 'accepted'
         RETURNING id",
    )
    .bind(&a.envelope_id)
    .bind(a.kind.as_str())
    .bind(&a.processor)
    .fetch_optional(&mut *conn)
    .await?;
    sqlx::query("UPDATE envelope_artifact SET status = 'accepted' WHERE id = ?")
        .bind(&a.id)
        .execute(conn)
        .await?;
    Ok(old)
}

/// Marks a proposed artifact whose acceptance could not be asked for.
pub(super) async fn reject_in(conn: &mut SqliteConnection, id: &str) -> anyhow::Result<()> {
    sqlx::query(
        "UPDATE envelope_artifact SET status = 'rejected', content = NULL
         WHERE id = ? AND status = 'proposed'",
    )
    .bind(id)
    .execute(conn)
    .await?;
    Ok(())
}
