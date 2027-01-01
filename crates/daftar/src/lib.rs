//! Daftar, the data dashboard's engine (spec
//! `docs/superpowers/specs/2026-12-08-three-boxes-dashboard-kit-design.md`,
//! Part 4 and rulings 1–5).
//!
//! - [`catalogue`]: every table from `sqlite_schema` + `pragma table_info`,
//!   joined with the entity registry, classified and masked (ruling 1).
//! - [`browse`]: keyset-paged rows, sort, typed filters, search; one row;
//!   reveal of one masked cell; CSV export.
//! - [`history`]: a row's past versions from `revisions` and the event log
//!   (ruling 5), masked by the same rules.
//! - [`query`]: the owner's read-only query box (ruling 3).
//! - [`put`]: the operator's emergency edit, CLI only.
//!
//! Daftar never writes business data over HTTP: entities are edited
//! through their own commands (ruling 4). Masked and hidden cells never
//! carry a value in anything this module returns, except an audited
//! reveal or export (and the query box, which is owner-only and audited).

pub mod browse;
pub mod catalogue;
pub mod history;
pub mod open;
mod part;
pub mod put;
pub mod query;
pub mod types;
mod value;

pub use catalogue::{TableSpec, catalogue};
pub use part::{Daftar, Host, tables_of};

use karb_core::auth::{Actor, ActorKind};
use karb_core::ctx::Ctx;
use karb_core::eventlog::{self, NewEvent};
use serde_json::Value;
use sqlx::SqlitePool;

/// The `entity_type` of every Daftar event (`data.revealed`,
/// `data.exported`, `data.queried`, `data.put`).
pub const EVENT_ENTITY: &str = "data";

#[derive(Debug, thiserror::Error)]
pub enum DaftarError {
    #[error("unknown table")]
    TableNotFound,
    #[error("row not found")]
    RowNotFound,
    /// A bad request field: `(pointer, code, message)`.
    #[error("invalid {pointer}: {message}")]
    Invalid {
        pointer: String,
        code: String,
        message: String,
    },
    /// Refused whatever the permissions (agents, hidden columns).
    #[error("forbidden: {0}")]
    Forbidden(String),
    /// The asker does not hold the right the table needs.
    #[error("no right to this table")]
    NoRight,
    /// The query box accepts one `SELECT`, `WITH` or `EXPLAIN` statement.
    #[error("query rejected: {0}")]
    QueryRejected(String),
    /// A join written without `ON`.
    #[error("write the join condition with ON, as in ON a.x = b.x")]
    QueryJoin,
    #[error("query took longer than the limit")]
    QueryTimeout,
    /// SQLite refused the statement (syntax, unknown table, …).
    #[error("query failed: {0}")]
    QueryFailed(String),
    #[error(transparent)]
    Other(#[from] anyhow::Error),
}

impl DaftarError {
    pub(crate) fn invalid(pointer: &str, code: &str, message: impl Into<String>) -> DaftarError {
        DaftarError::Invalid {
            pointer: pointer.to_owned(),
            code: code.to_owned(),
            message: message.into(),
        }
    }
}

impl From<sqlx::Error> for DaftarError {
    fn from(e: sqlx::Error) -> Self {
        DaftarError::Other(e.into())
    }
}

/// Ruling 2: reveal, export and the query box belong to a person. Agents
/// (and visitors, and the kernel itself) are refused whatever their
/// permissions; the caller checks the permission itself.
pub fn owner_only(actor: &Actor) -> Result<(), DaftarError> {
    match actor.kind {
        ActorKind::Human => Ok(()),
        ActorKind::Agent => Err(DaftarError::Forbidden(
            "agents may not reveal, export or query data".to_owned(),
        )),
        ActorKind::Visitor | ActorKind::System => Err(DaftarError::Forbidden(
            "only a person may reveal, export or query data".to_owned(),
        )),
    }
}

/// Appends one Daftar event in its own transaction and returns its `seq`.
/// `after` holds names and counts only, never a cell value.
pub(crate) async fn record(
    pool: &SqlitePool,
    ctx: &Ctx,
    command: &str,
    entity_id: &str,
    event: &str,
    after: Value,
) -> anyhow::Result<i64> {
    // IMMEDIATE takes the write lock up front, so the chain cannot fork.
    let mut tx = karb_core::db::begin_write_in(pool).await?;
    let seq = eventlog::append(
        &mut tx,
        ctx,
        Some(command),
        NewEvent {
            entity_type: EVENT_ENTITY,
            entity_id,
            event,
            before: None,
            after: Some(after),
            changed: None,
        },
    )
    .await?;
    tx.commit().await?;
    Ok(seq)
}
