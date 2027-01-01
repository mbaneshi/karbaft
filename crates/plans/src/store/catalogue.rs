//! The catalogue's one write.

use super::db;
use super::read::{PLAN_COLUMNS, PlanRow};
use crate::{Plan, SavePlanInput, plan_payload};
use async_trait::async_trait;
use karb_core::clock::to_db;
use karb_core::command::{Autonomy, Command, CommandError, FieldErrors};
use karb_core::ctx::Ctx;
use karb_core::db::begin_write_in;
use karb_core::eventlog::{self, NewEvent};
use serde_json::json;
use sqlx::SqlitePool;

// ------------------------------------------------------------- commands

/// `plans.save`: create a plan (no `id`) or edit one (`id` and `version`).
/// Edits never change what was already bought. Agents may not run it:
/// prices are money.
pub struct SavePlan {
    pool: SqlitePool,
}

impl SavePlan {
    pub fn new(pool: SqlitePool) -> SavePlan {
        SavePlan { pool }
    }
}

#[async_trait]
impl Command for SavePlan {
    const NAME: &'static str = "plans.save";
    const DESCRIPTION: &'static str =
        "Create or edit a plan end users can buy (price, duration, quotas).";
    const PERMISSION: &'static str = "plans:write";
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = SavePlanInput;
    type Output = Plan;

    /// Why here: the plans' own table, under the command's own name.
    async fn execute(&self, ctx: &Ctx, input: SavePlanInput) -> Result<Plan, CommandError> {
        input.validate()?;
        let now = to_db(ctx.clock.now());
        let mut tx = begin_write_in(&self.pool).await.map_err(db)?;
        let taken: Option<String> =
            sqlx::query_scalar("SELECT id FROM plan WHERE slug = ? AND id IS NOT ?")
                .bind(&input.slug)
                .bind(&input.id)
                .fetch_optional(&mut *tx)
                .await
                .map_err(db)?;
        if taken.is_some() {
            let mut e = FieldErrors::default();
            e.insert(
                "/slug".into(),
                "taken".into(),
                "another plan has this slug".into(),
            );
            return Err(CommandError::Invalid(e));
        }
        let quotas = input.quotas.to_db();
        let (id, event, before) = match &input.id {
            None => {
                let id = ctx.ids.new_id();
                sqlx::query(
                    "INSERT INTO plan (id, slug, name, description, price_rial, duration_days,
                                       quotas, active, position, version, created_at, updated_at)
                     VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, 1, ?, ?)",
                )
                .bind(&id)
                .bind(&input.slug)
                .bind(input.name.trim())
                .bind(input.description.trim())
                .bind(input.price_rial)
                .bind(input.duration_days)
                .bind(&quotas)
                .bind(input.active)
                .bind(input.position)
                .bind(&now)
                .bind(&now)
                .execute(&mut *tx)
                .await
                .map_err(db)?;
                (id, "plan.created", None)
            }
            Some(id) => {
                let current: Option<PlanRow> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
                    "SELECT {PLAN_COLUMNS} FROM plan WHERE id = ?"
                )))
                .bind(id)
                .fetch_optional(&mut *tx)
                .await
                .map_err(db)?;
                let current = current.ok_or(CommandError::EntityNotFound)?;
                if input.version != Some(current.version) {
                    return Err(CommandError::EntityConflict {
                        current: current.version,
                    });
                }
                sqlx::query(
                    "UPDATE plan SET slug = ?, name = ?, description = ?, price_rial = ?,
                         duration_days = ?, quotas = ?, active = ?, position = ?,
                         version = version + 1, updated_at = ?
                     WHERE id = ? AND version = ?",
                )
                .bind(&input.slug)
                .bind(input.name.trim())
                .bind(input.description.trim())
                .bind(input.price_rial)
                .bind(input.duration_days)
                .bind(&quotas)
                .bind(input.active)
                .bind(input.position)
                .bind(&now)
                .bind(id)
                .bind(current.version)
                .execute(&mut *tx)
                .await
                .map_err(db)?;
                let before = Plan::from(current);
                (
                    id.clone(),
                    "plan.updated",
                    Some(json!({
                        "slug": before.slug,
                        "name": before.name,
                        "price_rial": before.price_rial,
                        "duration_days": before.duration_days,
                        "quotas": before.quotas,
                        "active": before.active,
                        "position": before.position,
                    })),
                )
            }
        };
        let after = plan_payload(&input);
        let changed = before.as_ref().map(|b| {
            after
                .as_object()
                .expect("object")
                .iter()
                .filter(|(k, v)| b.get(k.as_str()) != Some(v))
                .map(|(k, _)| k.clone())
                .collect()
        });
        eventlog::append(
            &mut tx,
            ctx,
            Some(Self::NAME),
            NewEvent {
                entity_type: "plan",
                entity_id: &id,
                event,
                before,
                after: Some(after),
                changed,
            },
        )
        .await?;
        let saved: PlanRow = sqlx::query_as(sqlx::AssertSqlSafe(format!(
            "SELECT {PLAN_COLUMNS} FROM plan WHERE id = ?"
        )))
        .bind(&id)
        .fetch_one(&mut *tx)
        .await
        .map_err(db)?;
        tx.commit().await.map_err(db)?;
        Ok(saved.into())
    }
}
