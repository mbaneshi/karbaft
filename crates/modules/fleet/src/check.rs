//! `fleet.demo.check`: the control room's check of the public demos, run by
//! the module's job. Each listed demo is asked for its front page every ten
//! minutes: a GET with a short time limit, no redirect followed, a bounded
//! read; what makes it ready are the front-page rules ([`crate::inspect`]).
//!
//! A page that breaks one of these rules puts the demo down at once, as does
//! an address that may no longer be listed (without any request). No answer,
//! a slow one or a front page of another status counts towards three in a
//! row. The row records the codes of what failed ([`crate::demo_code`]).

use crate::demo::{CHECK_CAUSE, CheckResult, Demo, DemoRow, code, own_host};
use crate::front::{Verdict, inspect};
use crate::settings::ControlRoomSettings;
use crate::sql::prospect::made_for_a_prospect;
use crate::{CHECK_EVERY_SECS, Room};
use chrono::{DateTime, SecondsFormat, Utc};
use karb_core::sdk::{
    Autonomy, Caller, Command, CommandError, Ctx, Db, Entity, Find, Value, async_trait, json,
};
use schemars::JsonSchema;
use serde::Deserialize;

/// Failures in a row that put a demo down.
const DOWN_AFTER: u32 = 3;

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Nothing {}

pub struct Check {
    pub(crate) db: Db,
    /// `None` anywhere but a control room: there is nothing to check.
    pub(crate) room: Option<Room>,
}

fn due(row: &DemoRow, now: DateTime<Utc>) -> bool {
    row.current_check().is_none_or(|c| {
        DateTime::parse_from_rfc3339(&c.checked_at).map_or(true, |at| {
            (now - at.to_utc()).num_seconds() >= CHECK_EVERY_SECS
        })
    })
}

/// The host a listed row may send a visitor to, by today's rules, or the
/// code of the rule that says no.
type Listable = Result<String, &'static str>;

impl Check {
    /// Every listed demo that is due, with what the rules say of its address.
    async fn due_demos(
        &self,
        now: DateTime<Utc>,
    ) -> Result<Vec<(DemoRow, Listable)>, CommandError> {
        let mut read = self.db.read().await?;
        let settings: ControlRoomSettings = read.settings().await?;
        let zone = settings.provision_zone.unwrap_or_default();
        let listed = Find::all().eq("listed", true).order_by("trade");
        let rows = read.records().find(Demo::TYPE, &listed).await?;
        let mut out = Vec::new();
        for row in rows.iter().filter_map(DemoRow::parse) {
            if !due(&row, now) {
                continue;
            }
            let host = match own_host(&row.data.address, &zone).map(str::to_owned) {
                None => Err(code::ADDRESS),
                Some(host) => match made_for_a_prospect(&mut read, &host).await {
                    Ok(false) => Ok(host),
                    Ok(true) => Err(code::PROSPECT),
                    Err(e) => {
                        tracing::warn!(demo = %row.id, error = %e.code(), "demo check: rules not read");
                        continue;
                    }
                },
            };
            out.push((row, host));
        }
        Ok(out)
    }

    async fn save(
        &self,
        ctx: &Ctx,
        row: &DemoRow,
        verdict: Verdict,
        now: DateTime<Utc>,
    ) -> Result<(), CommandError> {
        let last = row.current_check();
        let (result, failures) = if verdict.codes.is_empty() {
            (CheckResult::Up, 0)
        } else if verdict.at_once {
            (CheckResult::Down, DOWN_AFTER)
        } else {
            let failures = last.map_or(0, |c| c.failures).saturating_add(1);
            let result = if failures >= DOWN_AFTER {
                CheckResult::Down
            } else {
                match last {
                    Some(c) if c.up => CheckResult::Up,
                    // Not up before: what it was, unless the address is new.
                    Some(_) => row.data.check_result,
                    None => CheckResult::Never,
                }
            };
            (result, failures)
        };
        let advice = verdict.codes.iter().map(|c| code::advice(c));
        let advice = advice.collect::<Vec<_>>().join("\n");

        let mut tx = self.db.write(Self::NAME).await?;
        let stored = tx.records().get(Demo::TYPE, &row.id).await?;
        let mut data = stored.ok_or(CommandError::EntityNotFound)?["data"].take();
        data["check_result"] = json!(result);
        data["failed"] = json!(verdict.codes.join(" "));
        data["advice"] = json!(advice);
        data["failures"] = json!(failures);
        data["checked_at"] = json!(now.to_rfc3339_opts(SecondsFormat::Millis, true));
        // The record's rules let the check write a demo that no longer passes.
        let ctx = Ctx {
            cause: Some(CHECK_CAUSE.to_owned()),
            ..ctx.clone()
        };
        tx.update(&ctx, Demo::TYPE, &row.id, data, row.version)
            .await?;
        tx.commit().await?;
        Ok(())
    }
}

#[async_trait]
impl Command for Check {
    const NAME: &'static str = "fleet.demo.check";
    const DESCRIPTION: &'static str = "Check the listed demos that are due.";
    const PERMISSION: &'static str = "fleet_demo:write";
    const AUTONOMY: Autonomy = Autonomy::Never;
    const CALLERS: &'static [Caller] = Caller::JOBS;
    type Input = Nothing;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, _: Nothing) -> Result<Value, CommandError> {
        let now = ctx.clock.now();
        let mut checked = 0;
        let Some(room) = &self.room else {
            return Ok(json!({ "checked": checked }));
        };
        // Each demo's result is its own write; one that fails stops no other.
        for (row, host) in self.due_demos(now).await? {
            let verdict = match host {
                Ok(host) => inspect(room.probe.as_ref(), &host, &room.sample).await,
                Err(code) => Verdict::broken(code),
            };
            match self.save(ctx, &row, verdict, now).await {
                Ok(()) => checked += 1,
                Err(e) => {
                    tracing::warn!(demo = %row.id, error = %e.code(), "demo check: result not saved");
                }
            }
        }
        Ok(json!({ "checked": checked }))
    }
}
