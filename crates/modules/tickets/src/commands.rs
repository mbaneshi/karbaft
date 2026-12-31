//! The four things staff do to a ticket. Their right is not `ticket:write`,
//! which rewrites the whole record, what the customer wrote too.
//! Each takes the version the person saw, as `ticket.update` does: on a ticket
//! that has moved since, it is refused and nothing changes.

use crate::record::{By, REPLIES_MAX, Reply, State, Ticket};
use karb_core::sdk::{
    Autonomy, Command, CommandError, Ctx, Db, FieldErrors, Value, async_trait, json, to_db,
};
use schemars::JsonSchema;
use serde::Deserialize;

const PERMISSION: &str = "tickets:answer";

#[derive(Deserialize, JsonSchema)]
pub struct AnswerIn {
    pub id: String,
    /// The version of the ticket the person saw.
    pub version: i64,
    #[schemars(length(min = 1, max = 4000))]
    pub text: String,
}

#[derive(Deserialize, JsonSchema)]
pub struct IdIn {
    pub id: String,
    /// The version of the ticket the person saw.
    pub version: i64,
}

fn invalid(code: &str, message: &str) -> CommandError {
    CommandError::Invalid(FieldErrors::root(code, message.to_owned()))
}

/// Reads ticket `id` at version `seen`, lets `change` edit it, and writes it
/// if it changed.
async fn edit(
    db: &Db,
    command: &str,
    ctx: &Ctx,
    (id, seen): (&str, i64),
    change: impl FnOnce(&mut Ticket) -> Result<(), CommandError> + Send,
) -> Result<Value, CommandError> {
    let mut tx = db.write(command).await?;
    let row = tx.records().get("ticket", id).await?;
    let row = row.ok_or(CommandError::EntityNotFound)?;
    let version = row["version"].as_i64().unwrap_or_default();
    if version != seen {
        return Err(CommandError::EntityConflict { current: version });
    }
    let mut ticket: Ticket = serde_json::from_value(row["data"].clone())
        .map_err(|_| invalid("ticket.unreadable", "این تیکت خوانده نشد."))?;
    let before = ticket.clone();
    change(&mut ticket)?;
    let status = ticket.status;
    let version = if ticket == before {
        version
    } else {
        let data = serde_json::to_value(&ticket).map_err(|e| CommandError::Other(e.into()))?;
        tx.update(ctx, "ticket", id, data, version).await?
    };
    tx.commit().await?;
    Ok(json!({"id": id, "version": version, "status": status}))
}

/// Adds the staff's reply and leaves the ticket in `state`.
fn say(ticket: &mut Ticket, ctx: &Ctx, text: &str, state: State) -> Result<(), CommandError> {
    let last = ticket.replies.last();
    let repeat = last.is_some_and(|r| r.by == By::Staff && r.text == text);
    if repeat && ticket.status == state {
        return Ok(());
    }
    if ticket.replies.len() >= REPLIES_MAX {
        return Err(invalid(
            "ticket.full",
            "این تیکت پر شده است؛ تیکت تازه باز کنید.",
        ));
    }
    ticket.replies.push(Reply {
        at: to_db(ctx.clock.now()),
        by: By::Staff,
        text: text.to_owned(),
    });
    ticket.status = state;
    Ok(())
}

macro_rules! command {
    ($(#[$doc:meta])* $type:ident, $name:literal, $description:literal, $input:ty,
     |$ctx:ident, $i:ident, $t:ident| $change:expr) => {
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
                edit(&self.db, Self::NAME, $ctx, (&$i.id, $i.version), |$t: &mut Ticket| $change).await
            }
        }
    };
}

command!(
    Answer,
    "tickets.answer",
    "Answer a ticket.",
    AnswerIn,
    |ctx, i, t| say(t, ctx, &i.text, State::Answered)
);

command!(
    Ask,
    "tickets.ask",
    "Ask the customer for something a ticket needs.",
    AnswerIn,
    |ctx, i, t| say(t, ctx, &i.text, State::Asked)
);

command!(
    Resolve,
    "tickets.resolve",
    "Mark a ticket resolved.",
    IdIn,
    |_ctx, i, t| {
        t.status = State::Resolved;
        Ok(())
    }
);

command!(
    Reopen,
    "tickets.reopen",
    "Open a resolved ticket again.",
    IdIn,
    |_ctx, i, t| {
        if t.status == State::Resolved {
            t.status = State::Open;
        }
        Ok(())
    }
);
