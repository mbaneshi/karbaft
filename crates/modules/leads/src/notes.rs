//! Follow-up notes on a request: what was said or agreed, when, and by whom.
//!
//! A note is personal data. It lives in the module's own table, the event log
//! records only that one was added (never its text), and it goes with its
//! lead on erase, delete and the retention purge (`Lead::on_deleted`).

use crate::Lead;
use karb_core::sdk::{
    ActorKind, Audit, Autonomy, Command, CommandError, Ctx, Db, Entity, FieldErrors,
    SqliteConnection, async_trait, sqlx,
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// The longest note, in characters.
pub const MAX_NOTE: usize = 1000;

pub(crate) const SETUP: &str = "
    CREATE TABLE IF NOT EXISTS leads_note (
        id INTEGER PRIMARY KEY AUTOINCREMENT,
        lead TEXT NOT NULL,
        body TEXT NOT NULL,
        author TEXT NOT NULL,
        author_name TEXT NOT NULL,
        at TEXT NOT NULL
    );
    CREATE INDEX IF NOT EXISTS leads_note_lead ON leads_note (lead, id);";

fn other(e: impl Into<karb_core::sdk::anyhow::Error>) -> CommandError {
    CommandError::Other(e.into())
}

/// Notes are read and written by people and the system only: not by a
/// visitor, and not by the assistant, which must not see what was said.
fn people_only(ctx: &Ctx, name: &str) -> Result<(), CommandError> {
    if matches!(ctx.actor.kind, ActorKind::Visitor | ActorKind::Agent) {
        return Err(CommandError::Forbidden {
            reason: format!("only a person may run {name}"),
        });
    }
    Ok(())
}

async fn exists(conn: &mut SqliteConnection, lead: &str) -> Result<(), CommandError> {
    let found: Option<i64> = sqlx::query_scalar("SELECT 1 FROM leads_lead WHERE id = ?")
        .bind(lead)
        .fetch_optional(conn)
        .await
        .map_err(other)?;
    found.map(|_| ()).ok_or(CommandError::EntityNotFound)
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct AddInput {
    /// The request's id.
    pub lead: String,
    /// What was said or agreed, 1 to 1000 characters.
    pub note: String,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct Note {
    pub note: String,
    /// The name of the person who wrote it.
    pub by: String,
    /// RFC 3339 UTC.
    pub at: String,
}

pub struct Add {
    pub(crate) db: Db,
}

#[async_trait]
impl Command for Add {
    const NAME: &'static str = "lead.note.add";
    const DESCRIPTION: &'static str = "Record a follow-up note on a visitor's request: what was said or agreed. It is kept with the writer's name and the time, and erased with the request. People only.";
    const PERMISSION: &'static str = "lead:write";
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = AddInput;
    type Output = Note;

    async fn execute(&self, ctx: &Ctx, input: AddInput) -> Result<Note, CommandError> {
        people_only(ctx, Self::NAME)?;
        let note = input.note.trim();
        if note.is_empty() || note.chars().count() > MAX_NOTE {
            let mut e = FieldErrors::default();
            e.insert(
                "/note".to_owned(),
                "length".to_owned(),
                format!("a note is 1 to {MAX_NOTE} characters"),
            );
            return Err(CommandError::Invalid(e));
        }
        let out = Note {
            note: note.to_owned(),
            by: ctx.actor.username.clone(),
            at: ctx.clock.now().to_rfc3339(),
        };
        let mut tx = self.db.write(Self::NAME).await?;
        exists(tx.conn(), &input.lead).await?;
        sqlx::query(
            "INSERT INTO leads_note (lead, body, author, author_name, at) VALUES (?, ?, ?, ?, ?)",
        )
        .bind(&input.lead)
        .bind(&out.note)
        .bind(&ctx.actor.sub)
        .bind(&out.by)
        .bind(&out.at)
        .execute(tx.conn())
        .await
        .map_err(other)?;
        // That a note was added, never its text.
        tx.audit(
            ctx,
            Audit {
                entity_type: Lead::TYPE,
                entity_id: &input.lead,
                event: "lead.note_added",
                changed: &[],
            },
        )
        .await?;
        tx.commit().await?;
        Ok(out)
    }
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct ListInput {
    pub lead: String,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct Notes {
    /// Newest first.
    pub notes: Vec<Note>,
}

pub struct List {
    pub(crate) db: Db,
}

#[async_trait]
impl Command for List {
    const NAME: &'static str = "lead.note.list";
    const DESCRIPTION: &'static str =
        "The follow-up notes on one request, newest first. Read only, people only.";
    const PERMISSION: &'static str = "lead:read";
    const AUTONOMY: Autonomy = Autonomy::Auto;
    type Input = ListInput;
    type Output = Notes;

    async fn execute(&self, ctx: &Ctx, input: ListInput) -> Result<Notes, CommandError> {
        people_only(ctx, Self::NAME)?;
        let mut read = self.db.read().await?;
        exists(read.conn(), &input.lead).await?;
        let rows: Vec<(String, String, String)> = sqlx::query_as(
            "SELECT body, author_name, at FROM leads_note WHERE lead = ? ORDER BY id DESC",
        )
        .bind(&input.lead)
        .fetch_all(read.conn())
        .await
        .map_err(other)?;
        Ok(Notes {
            notes: rows
                .into_iter()
                .map(|(note, by, at)| Note { note, by, at })
                .collect(),
        })
    }
}
