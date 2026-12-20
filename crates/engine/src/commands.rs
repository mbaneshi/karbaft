//! The engine's human-facing commands, registered in one place:
//! approvals (`engine.approval.*`, aliases over the kernel's proposals),
//! control switches (`engine.pause_*`, `engine.hold_outbox`) and the daily cap raise (`engine.budget.raise_today`).
//! Every one is `Autonomy::Never`: no agent can call it.
//!
//! What phase A deliberately leaves out:
//! - (a) engine model calls take no wallet hold yet (core's hold lives in `agent/turn.rs`);
//! - (b) the owner identity and real alert delivery are wired in a later phase;
//! - (c) the USD cost model is provisional: a call with no reported cost (or
//!   before an exchange rate is known) is booked at the flat
//!   `estimate_per_call_usd`, which under-counts whenever the call cost more.

use crate::approval::{ApprovalStore, register_approval_commands};
use crate::budget::BudgetGuard;
use crate::control::{Control, register_control_commands};
use async_trait::async_trait;
use karb_core::command::{Autonomy, Command, CommandError, Commands};
use karb_core::ctx::Ctx;
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::{Value, json};

/// Largest single raise, so a typo cannot overflow the micro-dollar sums.
const MAX_RAISE_USD: f64 = 1_000_000.0;

/// Registers every `engine.*` command on the shared registry.
pub fn register_engine_commands(
    commands: &mut Commands,
    approvals: ApprovalStore,
    control: Control,
    budgets: BudgetGuard,
) {
    register_approval_commands(commands, approvals);
    register_control_commands(commands, control);
    commands.register(RaiseToday(budgets));
}

#[derive(Deserialize, JsonSchema)]
pub struct RaiseTodayInput {
    /// `"global"` for the global day cap, or an agent role.
    pub scope_key: String,
    /// USD to add to today's cap (Tehran day).
    pub usd: f64,
}

struct RaiseToday(BudgetGuard);

#[async_trait]
impl Command for RaiseToday {
    const NAME: &'static str = "engine.budget.raise_today";
    const DESCRIPTION: &'static str =
        "Raises today's spending cap for one agent role, or for all agents (\"global\").";
    const PERMISSION: &'static str = "engine:budget";
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = RaiseTodayInput;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, input: RaiseTodayInput) -> Result<Value, CommandError> {
        if !(input.usd > 0.0 && input.usd <= MAX_RAISE_USD) {
            return Err(CommandError::Other(anyhow::anyhow!(
                "a cap raise must be more than 0 and at most {MAX_RAISE_USD} USD"
            )));
        }
        let usd_micros = (input.usd * 1_000_000.0).round() as i64;
        self.0
            .raise_today(ctx, &input.scope_key, usd_micros)
            .await?;
        Ok(json!({"scope_key": input.scope_key, "raised_usd_micros": usd_micros}))
    }
}
