//! The sweep: settles proposals past their expiry and blanks the text of old
//! settled ones. A job runs it; nothing else calls it.

use super::{ProposalStatus, Proposals};
use crate::clock::to_db;
use crate::command::{Autonomy, Command, CommandError, Commands};
use crate::ctx::Ctx;
use crate::eventlog::{self, NewEvent};
use async_trait::async_trait;
use chrono::Duration;
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::{Value, json};

/// A settled proposal keeps its text this long, then the sweep blanks it.
pub const BLANK_AFTER_DAYS: i64 = 30;

impl Proposals {
    /// Settles every pending proposal past its expiry (each under the
    /// decision lock, through `expire`), then blanks `summary`, `input` and
    /// `result` of rows settled more than [`BLANK_AFTER_DAYS`] ago. A pending
    /// row is never blanked. Returns `(expired, blanked)`; a row that turned
    /// out to be applied already is settled as approved and not counted as
    /// expired. One event notes a blanking pass that changed rows: a count.
    pub async fn sweep(&self, ctx: &Ctx) -> anyhow::Result<(u64, u64)> {
        let now = to_db(self.clock.now());
        let due: Vec<String> = sqlx::query_scalar(
            "SELECT id FROM proposal WHERE status = 'pending' AND expires_at <= ?
             ORDER BY expires_at, id",
        )
        .bind(&now)
        .fetch_all(&self.pool)
        .await?;
        let mut expired = 0;
        for id in due {
            if self.expire(ctx, &id).await? == ProposalStatus::Expired {
                expired += 1;
            }
        }
        let cutoff = to_db(self.clock.now() - Duration::days(BLANK_AFTER_DAYS));
        let mut tx = self.pool.begin_with("BEGIN IMMEDIATE").await?;
        // An expiry does not set `decided_at`, so an expired row ages from its expiry.
        let blanked = sqlx::query(
            "UPDATE proposal SET summary = NULL, input = NULL, result = NULL
             WHERE status != 'pending'
               AND (summary IS NOT NULL OR input IS NOT NULL OR result IS NOT NULL)
               AND (CASE status WHEN 'expired' THEN expires_at ELSE decided_at END) <= ?",
        )
        .bind(&cutoff)
        .execute(&mut *tx)
        .await?
        .rows_affected();
        if blanked > 0 {
            eventlog::append(
                &mut tx,
                ctx,
                Some(SweepProposals::NAME),
                NewEvent {
                    entity_type: "proposal",
                    entity_id: "sweep",
                    event: "proposal.blanked",
                    before: None,
                    after: Some(json!({ "count": blanked })),
                    changed: None,
                },
            )
            .await?;
        }
        tx.commit().await?;
        Ok((expired, blanked))
    }

    pub(super) fn register_sweep(&self, commands: &mut Commands) {
        commands.register(SweepProposals(self.clone()));
    }
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SweepInput {}

struct SweepProposals(Proposals);

#[async_trait]
impl Command for SweepProposals {
    const NAME: &'static str = "proposal.sweep";
    const DESCRIPTION: &'static str =
        "Settles proposals past their expiry and blanks the text of old settled ones.";
    const PERMISSION: &'static str = "proposal:system";
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = SweepInput;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, _: SweepInput) -> Result<Value, CommandError> {
        let (expired, blanked) = self.0.sweep(ctx).await?;
        Ok(json!({ "expired": expired, "blanked": blanked }))
    }
}
