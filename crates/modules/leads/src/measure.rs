//! What a goal reads about leads: the first answers each lead got, and two
//! reads that give numbers and lead ids only (never a name, a phone or a
//! text).
//!
//! One row of `leads_answer` per answered lead, with two answers kept apart:
//! - `person_at`: the first time a person changed the lead after it was
//!   new ([`record_person`]). What it records is that a person moved the
//!   lead; nothing checks that a call or a message really happened.
//! - `message_at` and `outbox_id`: the follow-up's message was queued
//!   ([`record_message`]), so its delivery can be read later.
//!
//! A message counts as an answer in time only when it was queued before the
//! lead's deadline and the outbox later says it was delivered. The outbox
//! keeps that a message arrived, not when, so "in time" for a message means
//! approved and queued in time, and confirmed delivered since. A person's
//! answer in time counts whatever became of a message.

use crate::Lead;
use karb_core::sdk::{
    ActorKind, Autonomy, Command, CommandError, Ctx, Db, Entity, FieldErrors, SqliteConnection,
    Value, async_trait, json, outbox, sqlx,
};
use schemars::JsonSchema;
use serde::Deserialize;

/// The first answers of each lead. No personal data: the lead's id, when,
/// and the outbox id of the follow-up's message. `skip_next` marks the one
/// update the follow-up itself makes, so the approving person's save of it
/// is not taken for that person's own answer.
pub(crate) const SETUP: &str = "
    CREATE TABLE IF NOT EXISTS leads_answer (
        lead TEXT PRIMARY KEY,
        person_at TEXT,
        message_at TEXT,
        outbox_id TEXT,
        skip_next INTEGER NOT NULL DEFAULT 0
    );";

const PERMISSION: &str = "lead:count";

fn other(e: impl Into<karb_core::sdk::anyhow::Error>) -> CommandError {
    CommandError::Other(e.into())
}

/// A person answered: a person's change of the lead once it is out of
/// `new`, the first such change only. Not the follow-up's own update.
pub(crate) async fn record_person(
    tx: &mut SqliteConnection,
    ctx: &Ctx,
    id: &str,
    data: &Value,
) -> karb_core::sdk::anyhow::Result<()> {
    // The follow-up's own update: clear its mark, record nothing.
    let skipped =
        sqlx::query("UPDATE leads_answer SET skip_next = 0 WHERE lead = ? AND skip_next = 1")
            .bind(id)
            .execute(&mut *tx)
            .await?
            .rows_affected();
    let answered = data.get("status").and_then(Value::as_str) != Some("new");
    if skipped > 0 || !answered || ctx.actor.kind != ActorKind::Human {
        return Ok(());
    }
    sqlx::query(
        "INSERT INTO leads_answer (lead, person_at) VALUES (?, ?)
         ON CONFLICT (lead) DO UPDATE SET person_at = COALESCE(person_at, excluded.person_at)",
    )
    .bind(id)
    .bind(ctx.clock.now().to_rfc3339())
    .execute(&mut *tx)
    .await?;
    Ok(())
}

/// The follow-up's message was queued, as `outbox_id`. Written just before
/// the follow-up marks the lead, with the mark that its update is its own.
pub(crate) async fn record_message(
    tx: &mut SqliteConnection,
    ctx: &Ctx,
    id: &str,
    outbox_id: &str,
) -> Result<(), CommandError> {
    sqlx::query(
        "INSERT INTO leads_answer (lead, message_at, outbox_id, skip_next) VALUES (?, ?, ?, 1)
         ON CONFLICT (lead) DO UPDATE SET
           message_at = COALESCE(message_at, excluded.message_at),
           outbox_id = COALESCE(outbox_id, excluded.outbox_id),
           skip_next = 1",
    )
    .bind(id)
    .bind(ctx.clock.now().to_rfc3339())
    .bind(outbox_id)
    .execute(&mut *tx)
    .await
    .map_err(other)?;
    Ok(())
}

/// The lead is gone: so are its answers.
pub(crate) async fn forget(
    tx: &mut SqliteConnection,
    id: &str,
) -> karb_core::sdk::anyhow::Result<()> {
    sqlx::query("DELETE FROM leads_answer WHERE lead = ?")
        .bind(id)
        .execute(&mut *tx)
        .await?;
    Ok(())
}

fn no_visitors(ctx: &Ctx) -> Result<(), CommandError> {
    if ctx.actor.kind == ActorKind::Visitor {
        return Err(CommandError::Forbidden {
            reason: "not for visitors".into(),
        });
    }
    Ok(())
}

/// A time span and the hours a lead may wait.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SpanInput {
    /// Leads created at or after this time (RFC 3339).
    pub from: String,
    /// Leads created before this time (RFC 3339).
    pub to: String,
    /// The hours from a lead's arrival to its deadline.
    #[schemars(range(min = 1, max = 720))]
    pub param: u32,
}

/// A lead row and its answer, as stored.
type LeadRow = (
    String,
    String,
    Option<String>,
    Option<String>,
    Option<String>,
    Option<String>,
);

/// One lead as the reads see it: when it came, its status, its answers.
struct Row {
    id: String,
    created: chrono::DateTime<chrono::Utc>,
    new: bool,
    person_at: Option<chrono::DateTime<chrono::Utc>>,
    message: Option<(chrono::DateTime<chrono::Utc>, String)>,
}

impl Row {
    fn answered(&self) -> bool {
        self.person_at.is_some() || self.message.is_some()
    }
}

fn time(s: &str) -> Result<chrono::DateTime<chrono::Utc>, CommandError> {
    chrono::DateTime::parse_from_rfc3339(s)
        .map(|t| t.with_timezone(&chrono::Utc))
        .map_err(|_| {
            CommandError::Invalid(FieldErrors::root(
                "format",
                "a time is not in RFC 3339".to_owned(),
            ))
        })
}

async fn rows(conn: &mut SqliteConnection, from: &str, to: &str) -> Result<Vec<Row>, CommandError> {
    let from = time(from)?;
    let to = time(to)?;
    let found: Vec<LeadRow> = sqlx::query_as(
        "SELECT l.id, l.created_at, json_extract(l.data, '$.status'),
                a.person_at, a.message_at, a.outbox_id
         FROM leads_lead l LEFT JOIN leads_answer a ON a.lead = l.id
         WHERE julianday(l.created_at) >= julianday(?)
           AND julianday(l.created_at) < julianday(?)
         ORDER BY l.created_at, l.id",
    )
    .bind(from.to_rfc3339())
    .bind(to.to_rfc3339())
    .fetch_all(&mut *conn)
    .await
    .map_err(other)?;
    let mut out = Vec::with_capacity(found.len());
    for (id, created, status, person_at, message_at, outbox_id) in found {
        let message = match (message_at, outbox_id) {
            (Some(at), Some(outbox_id)) => Some((time(&at)?, outbox_id)),
            _ => None,
        };
        out.push(Row {
            id,
            created: time(&created)?,
            new: status.as_deref() == Some("new"),
            person_at: person_at.as_deref().map(time).transpose()?,
            message,
        });
    }
    Ok(out)
}

/// The share of leads that got a first answer in time: `hit` (answered in
/// time), `miss` (deadline passed without one), `open` (still inside its
/// window, counted on neither side), and how each was answered.
pub struct AnsweredWithin {
    pub(crate) db: Db,
}

#[async_trait]
impl Command for AnsweredWithin {
    const NAME: &'static str = "lead.answered_within";
    const DESCRIPTION: &'static str = "System only (for the goals job), counts only: of the leads created in a span, how many got a first answer within `param` hours (a person's answer, or a follow-up message queued in time and confirmed delivered), how many missed it, and how many are still inside their window. Names no lead and no person.";
    const PERMISSION: &'static str = PERMISSION;
    const AUTONOMY: Autonomy = Autonomy::Never;
    fn reads(&self) -> bool {
        true
    }
    type Input = SpanInput;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, input: SpanInput) -> Result<Value, CommandError> {
        no_visitors(ctx)?;
        let now = ctx.clock.now();
        let wait = chrono::Duration::hours(i64::from(input.param));
        let mut read = self.db.read().await?;
        let rows = rows(read.conn(), &input.from, &input.to).await?;
        let ids: Vec<String> = rows
            .iter()
            .filter_map(|r| r.message.as_ref().map(|m| m.1.clone()))
            .collect();
        let progress = outbox::progress(read.conn(), &ids).await.map_err(other)?;
        let (mut hit, mut miss, mut open) = (0, 0, 0);
        let (mut person, mut delivered, mut unconfirmed, mut undelivered, mut late) =
            (0, 0, 0, 0, 0);
        for r in &rows {
            let deadline = r.created + wait;
            let stage = r
                .message
                .as_ref()
                .and_then(|(_, id)| progress.get(id))
                .map(|p| p.stage);
            let message_in_time = matches!(
                (&r.message, stage),
                (Some((at, _)), Some(outbox::Stage::Delivered)) if *at <= deadline
            );
            match stage {
                Some(outbox::Stage::Undelivered | outbox::Stage::Failed) => undelivered += 1,
                Some(outbox::Stage::Delivered) => {}
                Some(_) => unconfirmed += 1,
                None => {}
            }
            // A person's answer in time counts first, whatever became of a
            // message; then a message delivered.
            let in_time = if r.person_at.is_some_and(|at| at <= deadline) {
                person += 1;
                Some(true)
            } else if message_in_time {
                delivered += 1;
                Some(true)
            } else if r.person_at.is_some() || matches!(stage, Some(outbox::Stage::Delivered)) {
                late += 1;
                Some(false)
            } else {
                None
            };
            match in_time {
                Some(true) => hit += 1,
                Some(false) => miss += 1,
                None if now > deadline => miss += 1,
                None => open += 1,
            }
        }
        Ok(json!({
            "hit": hit, "miss": miss, "open": open,
            "detail": {
                "by_person": person, "message_delivered": delivered,
                "message_unconfirmed": unconfirmed, "message_undelivered": undelivered,
                "answered_late": late, "leads": rows.len(),
            }
        }))
    }
}

/// The span, the hours a lead may wait, and how long before its deadline a
/// lead counts as at risk.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct AtRiskInput {
    pub from: String,
    pub to: String,
    #[schemars(range(min = 1, max = 720))]
    pub param: u32,
    /// A lead is at risk this many hours before its deadline, or less.
    #[schemars(range(min = 1, max = 720))]
    pub before: u32,
}

/// The leads still unanswered whose deadline is ahead and near, each as the
/// input of `lead.followup.due`, the one step that may help them. Ids only.
pub struct AtRisk {
    pub(crate) db: Db,
}

#[async_trait]
impl Command for AtRisk {
    const NAME: &'static str = "lead.at_risk";
    const DESCRIPTION: &'static str = "System only (for the goals job), ids only: the leads created in a span that nobody has answered, whose deadline (`param` hours after arrival) is still ahead and at most `before` hours away. Each comes as the input the follow-up's due step takes. Names no person.";
    const PERMISSION: &'static str = PERMISSION;
    const AUTONOMY: Autonomy = Autonomy::Never;
    fn reads(&self) -> bool {
        true
    }
    type Input = AtRiskInput;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, input: AtRiskInput) -> Result<Value, CommandError> {
        no_visitors(ctx)?;
        let now = ctx.clock.now();
        let wait = chrono::Duration::hours(i64::from(input.param));
        let before = chrono::Duration::hours(i64::from(input.before));
        let mut read = self.db.read().await?;
        let rows = rows(read.conn(), &input.from, &input.to).await?;
        let at = now.to_rfc3339();
        let acts: Vec<Value> = rows
            .iter()
            .filter(|r| r.new && !r.answered())
            .filter(|r| {
                let deadline = r.created + wait;
                deadline > now && deadline - now <= before
            })
            .map(|r| {
                json!({"entity_type": Lead::TYPE, "entity_id": r.id,
                       "event": "goal.at_risk", "at": at})
            })
            .collect();
        Ok(json!({ "acts": acts }))
    }
}
