//! The four things staff do to a ticket. Each reads the ticket and writes it
//! in one transaction; the same input twice changes nothing the second time.

use crate::record::{By, LINES_MAX, Note, Reply, State, Ticket};
use karb_core::sdk::{
    Autonomy, Command, CommandError, Ctx, Db, FieldErrors, Value, async_trait, json, to_db,
};
use schemars::JsonSchema;
use serde::Deserialize;

const PERMISSION: &str = "ticket:write";

#[derive(Deserialize, JsonSchema)]
pub struct AnswerIn {
    pub id: String,
    #[schemars(length(min = 1, max = 4000))]
    pub text: String,
    /// True when the answer asks for something: the ticket then waits.
    #[serde(default)]
    pub waiting: bool,
}

#[derive(Deserialize, JsonSchema)]
pub struct NoteIn {
    pub id: String,
    #[schemars(length(min = 1, max = 4000))]
    pub text: String,
}

#[derive(Deserialize, JsonSchema)]
pub struct IdIn {
    pub id: String,
}

fn invalid(code: &str, message: &str) -> CommandError {
    CommandError::Invalid(FieldErrors::root(code, message.to_owned()))
}

/// Reads ticket `id`, lets `change` edit it, and writes it if it changed.
async fn edit(
    db: &Db,
    command: &str,
    ctx: &Ctx,
    id: &str,
    change: impl FnOnce(&mut Ticket) -> Result<(), CommandError> + Send,
) -> Result<Value, CommandError> {
    let mut tx = db.write(command).await?;
    let row = tx.records().get("ticket", id).await?;
    let row = row.ok_or(CommandError::EntityNotFound)?;
    let version = row["version"].as_i64().unwrap_or_default();
    let mut ticket: Ticket = serde_json::from_value(row["data"].clone())
        .map_err(|_| invalid("ticket.unreadable", "این تیکت خوانده نشد."))?;
    let before = ticket.clone();
    change(&mut ticket)?;
    let state = ticket.state;
    let version = if ticket == before {
        version
    } else {
        let data = serde_json::to_value(&ticket).map_err(|e| CommandError::Other(e.into()))?;
        tx.update(ctx, "ticket", id, data, version).await?
    };
    tx.commit().await?;
    Ok(json!({"id": id, "version": version, "state": state}))
}

fn room(used: usize) -> Result<(), CommandError> {
    if used < LINES_MAX {
        return Ok(());
    }
    Err(invalid(
        "ticket.full",
        "این تیکت پر شده است؛ تیکت تازه باز کنید.",
    ))
}

macro_rules! command {
    ($(#[$doc:meta])* $type:ident, $name:literal, $description:literal, $input:ty,
     |$ctx:ident, $i:ident, $t:ident| $change:block) => {
        $(#[$doc])*
        pub struct $type {
            pub db: Db,
        }

        #[async_trait]
        impl Command for $type {
            const NAME: &'static str = $name;
            const DESCRIPTION: &'static str = $description;
            const PERMISSION: &'static str = PERMISSION;
            const AUTONOMY: Autonomy = Autonomy::Ask;
            type Input = $input;
            type Output = Value;

            async fn execute(&self, $ctx: &Ctx, $i: $input) -> Result<Value, CommandError> {
                edit(&self.db, Self::NAME, $ctx, &$i.id, |$t: &mut Ticket| $change).await
            }
        }
    };
}

command!(
    Answer,
    "tickets.answer",
    "Answer a ticket; with `waiting`, ask the customer for something.",
    AnswerIn,
    |ctx, i, t| {
        let state = if i.waiting {
            State::Waiting
        } else {
            State::Answered
        };
        let said = t.replies.last();
        if said.is_some_and(|r| r.by == By::Staff && r.text == i.text) && t.state == state {
            return Ok(());
        }
        room(t.replies.len())?;
        t.replies.push(Reply {
            at: to_db(ctx.clock.now()),
            by: By::Staff,
            text: i.text.clone(),
        });
        t.state = state;
        Ok(())
    }
);

command!(
    AddNote,
    "tickets.note",
    "Write a note on a ticket that the customer is never shown.",
    NoteIn,
    |ctx, i, t| {
        if t.notes.last().is_some_and(|n| n.text == i.text) {
            return Ok(());
        }
        room(t.notes.len())?;
        t.notes.push(Note {
            at: to_db(ctx.clock.now()),
            text: i.text.clone(),
        });
        Ok(())
    }
);

command!(
    Resolve,
    "tickets.resolve",
    "Mark a ticket resolved.",
    IdIn,
    |_ctx, i, t| {
        t.state = State::Resolved;
        Ok(())
    }
);

command!(
    Reopen,
    "tickets.reopen",
    "Open a resolved ticket again.",
    IdIn,
    |_ctx, i, t| {
        if t.state == State::Resolved {
            t.state = State::Open;
        }
        Ok(())
    }
);
