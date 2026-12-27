//! A goal's readings, kept by this module: the goals job asks through these
//! two commands, so no other crate names `goals_reading`. Numbers only.

use karb_core::sdk::{
    ActorKind, Audit, Autonomy, Command, CommandError, Ctx, Db, Value, async_trait, json, sqlx,
};
use schemars::JsonSchema;
use serde::Deserialize;

/// The right of the goals job to keep and read its own readings.
pub const PERM: &str = "goal:system";

fn system_only(ctx: &Ctx) -> Result<(), CommandError> {
    if ctx.actor.kind == ActorKind::System {
        return Ok(());
    }
    Err(CommandError::Forbidden {
        reason: "only the goals job".into(),
    })
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RecordInput {
    pub goal: String,
    /// The period's start (RFC 3339), as the job's window gives it.
    pub period: String,
    /// The local day (`YYYY-MM-DD`), or `final` once the period is settled.
    pub day: String,
    pub hit: i64,
    pub miss: i64,
    pub open: i64,
}

/// Keeps one reading. A reading that did not change writes nothing, so the
/// event log grows only when a goal's number moves.
pub struct Record {
    pub(crate) db: Db,
}

#[async_trait]
impl Command for Record {
    const NAME: &'static str = "goal.record";
    const DESCRIPTION: &'static str =
        "System only (the goals job): keeps a goal's reading for a period and day. Numbers only.";
    const PERMISSION: &'static str = PERM;
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = RecordInput;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, i: RecordInput) -> Result<Value, CommandError> {
        system_only(ctx)?;
        let mut tx = self.db.write(Self::NAME).await?;
        let changed = sqlx::query(
            "INSERT INTO goals_reading (goal, period, day, hit, miss, open)
             VALUES (?, ?, ?, ?, ?, ?)
             ON CONFLICT (goal, period, day) DO UPDATE SET
               hit = excluded.hit, miss = excluded.miss, open = excluded.open
             WHERE hit != excluded.hit OR miss != excluded.miss OR open != excluded.open",
        )
        .bind(&i.goal)
        .bind(&i.period)
        .bind(&i.day)
        .bind(i.hit)
        .bind(i.miss)
        .bind(i.open)
        .execute(tx.conn())
        .await
        .map_err(|e| CommandError::Other(e.into()))?
        .rows_affected()
            > 0;
        if changed {
            tx.audit(
                ctx,
                Audit {
                    entity_type: "goal",
                    entity_id: &i.goal,
                    event: "goal.read",
                    changed: &["hit", "miss", "open"],
                },
            )
            .await?;
        }
        tx.commit().await?;
        Ok(json!({ "changed": changed }))
    }
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SettledInput {
    pub goal: String,
    pub period: String,
}

/// Whether a period of a goal has its final reading.
pub struct Settled {
    pub(crate) db: Db,
}

#[async_trait]
impl Command for Settled {
    const NAME: &'static str = "goal.settled";
    const DESCRIPTION: &'static str =
        "System only (the goals job): whether a goal's period has its final reading.";
    const PERMISSION: &'static str = PERM;
    const AUTONOMY: Autonomy = Autonomy::Never;
    fn reads(&self) -> bool {
        true
    }
    type Input = SettledInput;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, i: SettledInput) -> Result<Value, CommandError> {
        system_only(ctx)?;
        let mut read = self.db.read().await?;
        let settled: bool = sqlx::query_scalar(
            "SELECT EXISTS (SELECT 1 FROM goals_reading
                            WHERE goal = ? AND period = ? AND day = 'final')",
        )
        .bind(&i.goal)
        .bind(&i.period)
        .fetch_one(read.conn())
        .await
        .map_err(|e| CommandError::Other(e.into()))?;
        Ok(json!({ "settled": settled }))
    }
}
