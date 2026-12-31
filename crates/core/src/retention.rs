//! H0-4: the retention sweep (K6, M7, FD-11).
//!
//! Best effort, no forensic-erasure claim (O3): rows past their retention
//! are deleted, `secure_delete` (set in [`crate::db::open`]) zeroes the
//! freed pages, and a `wal_checkpoint(TRUNCATE)` empties the WAL. Backups
//! and copies made before the sweep are out of its reach (D3 rotation).

use crate::auth::Actor;
use crate::clock::{Clock, to_db};
use crate::command_error::CommandError;
use crate::ctx::Ctx;
use crate::entity::{EntityDef, EntityStore};
use crate::events::Bus;
use crate::ids::UuidV7;
use chrono::Duration;
use sqlx::{AssertSqlSafe, SqlitePool};
use std::sync::Arc;

/// FD-11: agent chats are kept 90 days (the constant lives in `bot_link`, which
/// also ends chat links by it).
pub use crate::bot_link::AGENT_MESSAGE_DAYS;
/// FD-11: decided changesets are kept 365 days; open ones until decided.
pub const CHANGESET_DAYS: i64 = 365;
/// FD-25: Bazdid's daily visit paths are kept 30 days; their aggregates stay.
pub const VISIT_SESSION_DAYS: i64 = 30;

/// S3a-7: finished run-once jobs (`done`, `cancelled`, `failed`) are kept
/// 30 days; their input may name a customer. Pending and running rows stay.
pub const JOB_ONCE_DAYS: i64 = 30;

/// Telemetry (`ai_invocation`) is kept 400 days. The table's delete trigger
/// uses the same number: change both together.
pub const AI_INVOCATION_DAYS: i64 = 400;

/// What one sweep removed.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Report {
    /// Entity rows past `RETENTION_DAYS` (event `<type>.purged`, no payload).
    pub purged: u64,
    /// Rows left out because of what they hold, each named in the log.
    pub left_out: u64,
    /// The types of which nothing went, though something was due.
    pub failed: Vec<String>,
    pub agent_messages: u64,
    /// Bot replay rows past [`AGENT_MESSAGE_DAYS`].
    pub bot_turns: u64,
    /// Telemetry rows past [`AI_INVOCATION_DAYS`].
    pub ai_invocations: u64,
    pub changesets: u64,
    /// Delivered or failed outbox rows whose message text was emptied.
    pub outbox_bodies: u64,
    /// Finished outbox rows past `outbox::RETRY_DAYS` whose recipient was
    /// emptied.
    pub outbox_recipients: u64,
    /// Bazdid `visit_session` rows past [`VISIT_SESSION_DAYS`].
    pub visit_sessions: u64,
    /// Records of an erased account that were still there, and records whose
    /// account is missing and never was erased (kept).
    pub customer_records: u64,
    pub customer_unowned: u64,
    /// End-user codes, sessions and inactive accounts (#91).
    pub end_users: crate::end_user::Swept,
    /// Stale chat-link codes and ended links.
    pub chat_links: crate::bot_link::Swept,
    /// Expired dashboard sign-in codes (#192).
    pub user_codes: u64,
    /// Finished run-once jobs past [`JOB_ONCE_DAYS`].
    pub run_once_jobs: u64,
    /// Document versions past the keep rule (`document::prune`).
    pub document_versions: u64,
    /// Inbound provider events: bodies emptied and rows deleted (`inbound::sweep`).
    pub inbound: crate::inbound::Swept,
}

/// The ids an entity's retention rule selects, oldest first; `?1` is the cutoff.
pub(crate) fn candidates_sql(def: &EntityDef) -> String {
    rows_sql(def, &when_due(def, false))
}

/// When a row `t` is due, `?1` the cutoff: its age and its type's rule.
/// `readable`: the rule asked only of a row that is JSON.
fn when_due(def: &EntityDef, readable: bool) -> String {
    let age = "t.created_at < ?1";
    match def.retention_where.as_deref() {
        None => age.to_owned(),
        Some(rule) if readable => {
            format!("{age} AND CASE WHEN json_valid(t.data) THEN ({rule}) ELSE 0 END")
        }
        Some(rule) => format!("{age} AND ({rule})"),
    }
}

fn rows_sql(def: &EntityDef, when: &str) -> String {
    let table = &def.table;
    format!("SELECT t.id FROM {table} t WHERE {when} ORDER BY t.created_at")
}

async fn ids(pool: &SqlitePool, sql: String, cutoff: &str) -> sqlx::Result<Vec<String>> {
    sqlx::query_scalar(AssertSqlSafe(sql))
        .bind(cutoff)
        .fetch_all(pool)
        .await
}

/// SQLite's plain error (1): the statement met something it can't work with,
/// as data that is no JSON. A full disk, a broken file or a lock has a number
/// of its own.
fn is_the_rules(e: &sqlx::Error) -> bool {
    matches!(e, sqlx::Error::Database(e) if e.code().as_deref() == Some("1"))
}

/// What is due of one type.
struct Due {
    ids: Vec<String>,
    /// How many rows are left out.
    left: u64,
    /// What was asked of each, to be asked again when it is deleted.
    when: String,
}

/// What is due, and how many rows are left out. One row whose data is
/// no JSON fails the whole statement when the rule reads the data; only then
/// is it asked again of the others alone. Such a row stays: nobody can say
/// that its time has come.
async fn due(pool: &SqlitePool, def: &EntityDef, cutoff: &str) -> sqlx::Result<Due> {
    let when = when_due(def, false);
    let e = match ids(pool, rows_sql(def, &when), cutoff).await {
        Err(e) if is_the_rules(&e) => e,
        done => {
            let (ids, left) = (done?, 0);
            return Ok(Due { ids, left, when });
        }
    };
    let when = when_due(def, true);
    let due = match ids(pool, rows_sql(def, &when), cutoff).await {
        Err(e) if is_the_rules(&e) => {
            tracing::warn!(entity = %def.type_, error = %e, "retention: the type's rule fails");
            let (ids, left) = (Vec::new(), 1);
            return Ok(Due { ids, left, when });
        }
        done => done?,
    };
    let odd = "t.created_at < ?1 AND NOT json_valid(t.data)";
    let odd = ids(pool, rows_sql(def, odd), cutoff).await?;
    for id in &odd {
        tracing::warn!(entity = %def.type_, %id, error = %e, "left out of the retention sweep");
    }
    let (ids, left) = (due, odd.len() as u64);
    Ok(Due { ids, left, when })
}

/// Runs one sweep over `defs` (entities without a retention rule are
/// skipped) and the kernel's own tables, then truncates the WAL.
///
/// A row that can't be judged or removed because of what it holds is left out,
/// counted and named in the log, and the others go on; one that somebody wrote
/// meanwhile, so that it is no longer due, stays; a type of which nothing
/// went stands in [`Report::failed`]. The database's own error ends the sweep.
pub async fn sweep(
    pool: &SqlitePool,
    defs: &[Arc<EntityDef>],
    clock: Arc<dyn Clock>,
) -> anyhow::Result<Report> {
    let now = clock.now();
    let ctx = Ctx {
        lang: None,
        actor: Actor::system(),
        clock,
        ids: Arc::new(UuidV7),
        cause: Some("retention".to_owned()),
    };
    // The bus is local: purged rows are private records, nothing public
    // re-renders when they go.
    let store = EntityStore::new(pool.clone(), Bus::new());
    let mut report = Report::default();

    for def in defs {
        let Some(days) = def.retention_days else {
            continue;
        };
        let cutoff = to_db(now - Duration::days(i64::from(days)));
        let Due {
            ids,
            mut left,
            when,
        } = due(pool, def, &cutoff).await?;
        let mut went = 0;
        for id in ids {
            // Somebody may have written the row since: so the same question
            // again, in the write that deletes it.
            let when = (when.as_str(), cutoff.as_str());
            let gone = store.remove_if(&ctx, def, &id, "purged", "retention.sweep", when);
            match gone.await.map_err(CommandError::Other) {
                Ok(gone) => {
                    went += 1;
                    report.purged += u64::from(gone);
                }
                Err(e) => {
                    // Asked again of one row, the rule may meet what it could
                    // read a moment ago: that is the row's too.
                    let unread = matches!(&e, CommandError::Other(e)
                        if e.downcast_ref().is_some_and(is_the_rules));
                    let of_the_rule = || unread.then(|| "its rule fails".to_owned());
                    let Some(reason) = e.row_fault().or_else(of_the_rule) else {
                        return Err(e.into());
                    };
                    tracing::warn!(entity = %def.type_, %id, %reason, "left out of the retention sweep");
                    left += 1;
                }
            }
        }
        report.left_out += left;
        if left > 0 && went == 0 {
            report.failed.push(def.type_.clone());
        }
    }

    report.agent_messages = sqlx::query("DELETE FROM agent_message WHERE at < ?")
        .bind(to_db(now - Duration::days(AGENT_MESSAGE_DAYS)))
        .execute(pool)
        .await?
        .rows_affected();
    report.bot_turns = sqlx::query("DELETE FROM bot_turn WHERE at < ?")
        .bind(to_db(now - Duration::days(AGENT_MESSAGE_DAYS)))
        .execute(pool)
        .await?
        .rows_affected();
    report.changesets =
        sqlx::query("DELETE FROM changeset WHERE status != 'proposed' AND decided_at < ?")
            .bind(to_db(now - Duration::days(CHANGESET_DAYS)))
            .execute(pool)
            .await?
            .rows_affected();
    // A pending message still has to be delivered; after that the text
    // (it can name the lead) has no further use, except that a failed one
    // stays retryable for `outbox::RETRY_DAYS` (H0-9).
    report.outbox_bodies = sqlx::query(
        "UPDATE outbox SET body = '' WHERE body != ''
           AND (status = 'sent' OR (status = 'failed' AND created_at < ?))",
    )
    .bind(to_db(now - Duration::days(crate::outbox::RETRY_DAYS)))
    .execute(pool)
    .await?
    .rows_affected();
    report.outbox_recipients = crate::outbox::forget_recipients(pool, now).await?;

    report.visit_sessions = sqlx::query("DELETE FROM visit_session WHERE last_at < ?")
        .bind(to_db(now - Duration::days(VISIT_SESSION_DAYS)))
        .execute(pool)
        .await?
        .rows_affected();

    report.run_once_jobs = sqlx::query(
        "DELETE FROM job_once WHERE status IN ('done', 'cancelled', 'failed') AND finished_at < ?",
    )
    .bind(to_db(now - Duration::days(JOB_ONCE_DAYS)))
    .execute(pool)
    .await?
    .rows_affected();

    report.inbound = crate::inbound::sweep(pool, now).await?;
    (report.customer_records, report.customer_unowned) =
        crate::customer_records::sweep(pool, defs, &ctx).await?;
    report.end_users = crate::end_user::sweep(pool, defs, now).await?;
    report.chat_links = crate::bot_link::sweep(pool, now).await?;
    report.user_codes = crate::phone_signin::sweep(pool, now).await?;
    let mut tx = crate::db::begin_write_in(pool).await?;
    report.document_versions = crate::document::prune(&mut tx, now).await?;
    tx.commit().await?;
    // Last: the table's append-only trigger aborts a delete of rows younger
    // than SQLite's own 400 days, which only an injected clock running ahead
    // of the real one can ask for. Running last, that abort cannot skip the
    // other sweeps.
    report.ai_invocations = sqlx::query("DELETE FROM ai_invocation WHERE at < ?")
        .bind(to_db(now - Duration::days(AI_INVOCATION_DAYS)))
        .execute(pool)
        .await?
        .rows_affected();

    // Copies the zeroed pages into the main file and empties the WAL.
    sqlx::query("PRAGMA wal_checkpoint(TRUNCATE)")
        .execute(pool)
        .await?;
    Ok(report)
}
