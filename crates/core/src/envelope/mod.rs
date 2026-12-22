//! The envelope (#575, ADR 0575): what enters or leaves a business's space
//! gets, at the door, an identity, an origin, a trust level and a content
//! hash that nothing later changes, and a sensitivity label that what is
//! made from it can never loosen.
//!
//! Three commands: `envelope.admit` (in), `envelope.send` (out, delivered by
//! the outbox) and `envelope.accept_artifact` (a person accepts what a
//! processor derived). Events carry names and labels, never a payload.

mod admit;
mod artifact;
pub mod policy;
mod registry;
mod send;
mod sqlite;
mod types;

pub use admit::{Admitted, NewEnvelope, Payload, admit_in};
pub use artifact::NewArtifact;
pub use policy::{Policy, Route, ai_route, inherit};
pub use registry::{Channel, Receptor, Registry};
pub use types::*;

use crate::command::{CommandError, Commands, FieldErrors};
use crate::ctx::Ctx;
use crate::eventlog::{self, NewEvent};
use serde_json::json;
use sqlx::{SqliteConnection, SqlitePool};
use std::sync::Arc;

fn bad(pointer: &str, code: &str, message: impl Into<String>) -> CommandError {
    let mut e = FieldErrors::default();
    e.insert(pointer.to_owned(), code.to_owned(), message.into());
    CommandError::Invalid(e)
}

fn db(e: sqlx::Error) -> CommandError {
    CommandError::Other(e.into())
}

/// The event of an envelope: its type and labels, never its payload.
async fn log(
    conn: &mut SqliteConnection,
    ctx: &Ctx,
    command: &'static str,
    event: &str,
    e: &Envelope,
) -> Result<(), CommandError> {
    let after = json!({"type": e.type_, "state": e.state.as_str(), "trust": e.trust.as_str(),
                       "sensitivity": e.sensitivity.as_str()});
    let new = NewEvent {
        entity_type: "envelope",
        entity_id: &e.id,
        event,
        before: None,
        after: Some(after),
        changed: None,
    };
    eventlog::append(conn, ctx, Some(command), new).await?;
    Ok(())
}

/// A type id: 1 to 64 of `a-z`, `0-9`, `.`, `_`, `-`. It is written to the
/// event log, so it is never free text.
fn type_id_ok(s: &str) -> bool {
    (1..=64).contains(&s.len())
        && s.bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b"._-".contains(&b))
}

/// The envelope something is made from or answers. A quarantined one is
/// not a source of anything.
async fn source_in(
    conn: &mut SqliteConnection,
    pointer: &str,
    id: &str,
) -> Result<Envelope, CommandError> {
    sqlite::get_in(conn, id)
        .await?
        .filter(|e| e.state != State::Quarantined)
        .ok_or_else(|| bad(pointer, "envelope.unknown_parent", "no such envelope"))
}

fn policy_of(e: &Envelope) -> Policy {
    Policy {
        sensitivity: e.sensitivity,
        retention_until: e.retention_until,
        visibility: e.visibility,
        consent: e.consent_ref.clone(),
    }
}

/// The envelope store and its registry.
#[derive(Clone)]
pub struct Envelopes {
    pool: SqlitePool,
    registry: Arc<Registry>,
}

impl Envelopes {
    pub fn new(pool: SqlitePool, registry: Registry) -> Envelopes {
        Envelopes {
            pool,
            registry: Arc::new(registry),
        }
    }

    pub fn register_commands(&self, commands: &mut Commands) {
        commands.register(admit::Admit(self.clone()));
        commands.register(send::Send(self.clone()));
        commands.register(artifact::AcceptArtifact(self.clone()));
    }

    pub async fn get(&self, id: &str) -> anyhow::Result<Option<Envelope>> {
        sqlite::get_in(&mut *self.pool.acquire().await?, id).await
    }

    pub async fn artifact(&self, id: &str) -> anyhow::Result<Option<Artifact>> {
        sqlite::artifact_in(
            &mut *self.pool.acquire().await?,
            id,
            crate::clock::now_utc(),
        )
        .await
    }

    /// What this envelope points at: its parent, the message it answers,
    /// the record it is evidence for.
    pub async fn links(&self, from: &str) -> anyhow::Result<Vec<(String, Relation)>> {
        sqlite::links_in(&mut *self.pool.acquire().await?, from).await
    }
}

/// Blanks an envelope's payload inside the caller's transaction (its owner
/// deleted what it carried). Its labels stay.
pub async fn tombstone_in(
    conn: &mut SqliteConnection,
    ctx: &Ctx,
    command: &'static str,
    id: &str,
) -> Result<(), CommandError> {
    if sqlite::tombstone_in(conn, id).await?
        && let Some(e) = sqlite::get_in(conn, id).await?
    {
        log(conn, ctx, command, "envelope.tombstoned", &e).await?;
    }
    Ok(())
}
