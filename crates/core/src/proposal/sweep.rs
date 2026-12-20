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

/// One pass settles and blanks at most this many rows each; the next pass takes the rest.
pub const SWEEP_BATCH: i64 = 500;

impl Proposals {
    /// Settles pending proposals past their expiry, then blanks `summary`,
    /// `input` and `result` of rows settled more than [`BLANK_AFTER_DAYS`]
    /// ago, in one transaction under the decision lock (at most
    /// [`SWEEP_BATCH`] rows of each kind). A pending row is never blanked.
    /// When a decision holds the lock, the pass does nothing and returns
    /// `(0, 0)`, so a slow approved command never holds up the job that runs
    /// it; the next pass takes what is due.
    /// Returns `(expired, blanked)`; a row that turned out to be applied
    /// already is settled as approved and not counted as expired. One event
    /// notes a blanking pass that changed rows: a count.
    ///
    /// A single row cannot fail the pass on its own: the expiry reads only
    /// NOT NULL columns and parses no stored JSON. So a failure is the
    /// database's, the whole pass rolls back, and the next pass retries.
    pub async fn sweep(&self, ctx: &Ctx) -> anyhow::Result<(u64, u64)> {
        self.sweep_batch(ctx, SWEEP_BATCH).await
    }

    async fn sweep_batch(&self, ctx: &Ctx, batch: i64) -> anyhow::Result<(u64, u64)> {
        let Ok(_one_at_a_time) = self.decide_lock.try_lock() else {
            return Ok((0, 0));
        };
        let now = to_db(self.clock.now());
        let cutoff = to_db(self.clock.now() - Duration::days(BLANK_AFTER_DAYS));
        let mut tx = self.pool.begin_with("BEGIN IMMEDIATE").await?;
        let due: Vec<String> = sqlx::query_scalar(
            "SELECT id FROM proposal WHERE status = 'pending' AND expires_at <= ?
             ORDER BY expires_at, id LIMIT ?",
        )
        .bind(&now)
        .bind(batch)
        .fetch_all(&mut *tx)
        .await?;
        let mut expired = 0;
        for id in due {
            if self.expire_in(&mut tx, ctx, &id).await? == Some(ProposalStatus::Expired) {
                expired += 1;
            }
        }
        // An expiry does not set `decided_at`, so an expired row ages from its expiry.
        let blanked = sqlx::query(
            "UPDATE proposal SET summary = NULL, input = NULL, result = NULL
             WHERE id IN (
               SELECT id FROM proposal
               WHERE status != 'pending'
                 AND (summary IS NOT NULL OR input IS NOT NULL OR result IS NOT NULL)
                 AND (CASE status WHEN 'expired' THEN expires_at ELSE decided_at END) <= ?
               ORDER BY CASE status WHEN 'expired' THEN expires_at ELSE decided_at END, id
               LIMIT ?)",
        )
        .bind(&cutoff)
        .bind(batch)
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::auth::Actor;
    use crate::clock::FixedClock;
    use crate::ids::UuidV7;
    use chrono::{TimeZone, Utc};
    use std::sync::Arc;

    #[tokio::test]
    async fn sweep_takes_at_most_a_batch() {
        let dir = tempfile::tempdir().unwrap();
        let pool = crate::db::open(dir.path()).await.unwrap();
        let start = Utc.with_ymd_and_hms(2026, 12, 20, 9, 0, 0).unwrap();
        for n in 0..5 {
            // Oldest expiry first: n = 0 expires an hour after `start`, n = 4 five.
            sqlx::query(
                "INSERT INTO proposal (id, origin, key, command, input, content_hash, summary,
                                       provenance, effect_key, proposed_by, created_at, expires_at)
                 VALUES (?, 'o', ?, 'c', '{}', 'h', 's', 'trusted', ?, 'u', ?, ?)",
            )
            .bind(format!("p{n}"))
            .bind(format!("k{n}"))
            .bind(format!("e{n}"))
            .bind(to_db(start))
            .bind(to_db(start + Duration::hours(n + 1)))
            .execute(&pool)
            .await
            .unwrap();
        }
        let later = Utc.with_ymd_and_hms(2026, 12, 21, 9, 0, 0).unwrap();
        let props = Proposals::new(pool.clone(), Arc::new(FixedClock(later)));
        let ctx = Ctx {
            actor: Actor::system(),
            clock: Arc::new(FixedClock(later)),
            ids: Arc::new(UuidV7),
            cause: None,
            lang: None,
        };
        let expired = || async {
            sqlx::query_scalar::<_, String>(
                "SELECT id FROM proposal WHERE status = 'expired' ORDER BY id",
            )
            .fetch_all(&pool)
            .await
            .unwrap()
        };
        assert_eq!(props.sweep_batch(&ctx, 2).await.unwrap(), (2, 0));
        assert_eq!(expired().await, ["p0", "p1"]);
        assert_eq!(props.sweep_batch(&ctx, 2).await.unwrap(), (2, 0));
        assert_eq!(expired().await, ["p0", "p1", "p2", "p3"]);
        assert_eq!(props.sweep_batch(&ctx, 2).await.unwrap(), (1, 0));
    }
}
