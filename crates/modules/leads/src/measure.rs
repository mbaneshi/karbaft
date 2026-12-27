//! What a goal reads about leads: the first answer each lead got, and two
//! reads that give numbers and lead ids only (never a name, a phone or a
//! text).
//!
//! A first answer is one row of `leads_answer`, written once:
//! - `person`: a person moved the lead out of `new` ([`record_person`]);
//! - `message`: the follow-up's message was queued ([`record_message`]),
//!   with its outbox id, so delivery can be read later.
//!
//! A message counts as an answer in time only when it was queued before the
//! lead's deadline and the outbox later says it was delivered. The outbox
//! keeps that a message arrived, not when, so "in time" for a message means
//! approved and queued in time, and confirmed delivered since.

use crate::Lead;
use karb_core::sdk::{
    ActorKind, Autonomy, Command, CommandError, Ctx, Db, Entity, FieldErrors, SqliteConnection,
    Value, async_trait, json, outbox, sqlx,
};
use schemars::JsonSchema;
use serde::Deserialize;

/// The first answer of each lead. No personal data: the lead's id, when,
/// how, and the outbox id of the message when it was one.
pub(crate) const SETUP: &str = "
    CREATE TABLE IF NOT EXISTS leads_answer (
        lead TEXT PRIMARY KEY,
        at TEXT NOT NULL,
        how TEXT NOT NULL CHECK (how IN ('person', 'message')),
        outbox_id TEXT
    );";

const PERMISSION: &str = "lead:count";

fn other(e: impl Into<karb_core::sdk::anyhow::Error>) -> CommandError {
    CommandError::Other(e.into())
}

/// A person answered: the first time a person moves a lead out of `new`.
/// Kept only when the lead had no answer yet.
pub(crate) async fn record_person(
    tx: &mut SqliteConnection,
    ctx: &Ctx,
    id: &str,
    data: &Value,
) -> karb_core::sdk::anyhow::Result<()> {
    let answered = data.get("status").and_then(Value::as_str) != Some("new");
    if !answered || ctx.actor.kind != ActorKind::Human {
        return Ok(());
    }
    sqlx::query("INSERT OR IGNORE INTO leads_answer (lead, at, how) VALUES (?, ?, 'person')")
        .bind(id)
        .bind(ctx.clock.now().to_rfc3339())
        .execute(&mut *tx)
        .await?;
    Ok(())
}

/// The follow-up's message was queued, as `outbox_id`. Written before the
/// lead is marked, so the approving person's update is not taken for a
/// person's own answer.
pub(crate) async fn record_message(
    tx: &mut SqliteConnection,
    ctx: &Ctx,
    id: &str,
    outbox_id: &str,
) -> Result<(), CommandError> {
    sqlx::query(
        "INSERT OR IGNORE INTO leads_answer (lead, at, how, outbox_id)
         VALUES (?, ?, 'message', ?)",
    )
    .bind(id)
    .bind(ctx.clock.now().to_rfc3339())
    .bind(outbox_id)
    .execute(&mut *tx)
    .await
    .map_err(other)?;
    Ok(())
}

/// The lead is gone: so is its answer.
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

/// One lead as the reads see it: when it came, its status, its answer.
struct Row {
    id: String,
    created: chrono::DateTime<chrono::Utc>,
    new: bool,
    answer: Option<(chrono::DateTime<chrono::Utc>, String, Option<String>)>,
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
                    a.at, a.how, a.outbox_id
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
    for (id, created, status, at, how, outbox_id) in found {
        let created = time(&created)?;
        let answer = match (at, how) {
            (Some(at), Some(how)) => Some((time(&at)?, how, outbox_id)),
            _ => None,
        };
        out.push(Row {
            id,
            created,
            new: status.as_deref() == Some("new"),
            answer,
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
            .filter_map(|r| r.answer.as_ref().and_then(|a| a.2.clone()))
            .collect();
        let progress = outbox::progress(read.conn(), &ids).await.map_err(other)?;
        let (mut hit, mut miss, mut open) = (0, 0, 0);
        let (mut person, mut delivered, mut unconfirmed, mut undelivered, mut late) =
            (0, 0, 0, 0, 0);
        for r in &rows {
            let deadline = r.created + wait;
            let in_time = match &r.answer {
                Some((at, how, _)) if how == "person" => {
                    if *at <= deadline {
                        person += 1;
                        Some(true)
                    } else {
                        late += 1;
                        Some(false)
                    }
                }
                Some((at, _, outbox_id)) => {
                    let stage = outbox_id
                        .as_ref()
                        .and_then(|id| progress.get(id))
                        .map(|p| p.stage);
                    match stage {
                        Some(outbox::Stage::Delivered) if *at <= deadline => {
                            delivered += 1;
                            Some(true)
                        }
                        Some(outbox::Stage::Delivered) => {
                            late += 1;
                            Some(false)
                        }
                        Some(outbox::Stage::Undelivered | outbox::Stage::Failed) => {
                            undelivered += 1;
                            None
                        }
                        _ => {
                            unconfirmed += 1;
                            None
                        }
                    }
                }
                None => None,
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
            .filter(|r| r.new && r.answer.is_none())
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
