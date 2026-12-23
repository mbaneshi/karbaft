//! The seam for a second kind of run (issue #834). The runner keeps one
//! loop; a [`RunKind`] says, for the runs of its kind, what the model is
//! offered and told first, which calls the kind answers itself, and what
//! happens once the run is over.
//!
//! The default kind, [`crate::run::RUN_KIND`], has no `RunKind`: workflow and
//! agent runs.

use crate::journal::StepRecord;
use crate::run::RunRow;
use async_trait::async_trait;
use karb_core::capability::{AiGate, Message, ToolCall, ToolSpec};
use karb_core::ctx::Ctx;
use serde_json::Value;

/// A chat kind must be [`RunKind::interactive`]: the tick never claims a chat
/// run, so one left waiting would never be worked again.
#[async_trait]
pub trait RunKind: Send + Sync {
    /// Tools offered for this run, fixed at claim time.
    async fn tools(&self, ctx: &Ctx, run: &RunRow) -> anyhow::Result<Vec<ToolSpec>>;
    /// Every message before the run's own steps: the system message, the
    /// prior history and what was just asked. A resumed run must get the
    /// same messages.
    async fn opening(&self, run: &RunRow) -> anyhow::Result<Vec<Message>>;
    /// A call this kind answers itself (read or draft), as the model will see
    /// it; `None` = the governed command path. It must have no effect: a
    /// resumed step asks again. Asked only about offered tools. It must
    /// answer every call that writes: a failed or paused chat run frees its
    /// key, so a retry would run a directly run command again. An answer with
    /// an `error` key is shown to the sender as a failed step.
    async fn handle(
        &self,
        ctx: &Ctx,
        run: &RunRow,
        call: &ToolCall,
        earlier: &[StepRecord],
    ) -> anyhow::Result<Option<Value>>;
    /// Once, when the model answered or the turns ran out. `said` is what
    /// the run added after its opening: the model's replies and the tool
    /// results, in order. A crash asks again with the same `step_no`, so it
    /// must be idempotent by it.
    async fn settle(
        &self,
        ctx: &Ctx,
        run: &RunRow,
        step_no: i64,
        end: Ending,
        said: &[Message],
    ) -> anyhow::Result<Value>;
    /// True: never wait; an outcome that would wait ends the run instead.
    fn interactive(&self) -> bool;
    /// False: the engine's money limits (per run, per day, per month) and its
    /// one-at-a-time lock on model calls leave this kind alone; the wallet
    /// and the run's turns still hold it.
    fn capped(&self) -> bool;
    /// The gate this run calls through (None: the engine's routed gate).
    fn gate(&self) -> Option<AiGate>;
    /// The conversation id written on each model call's telemetry row.
    fn conversation_id(&self, run: &RunRow) -> String;
    /// Permissions the run's actor holds beyond its role's tools, each only
    /// when the owner holds it (what the kind's own reads need).
    fn grants(&self) -> Vec<String> {
        Vec::new()
    }
    /// A finished tool step's stored output as the model reads it.
    fn shown(&self, output: &Value) -> String {
        output.to_string()
    }
}

/// Why a run is being settled.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ending {
    Answered,
    OutOfTurns,
}

impl Ending {
    pub(super) fn as_str(self) -> &'static str {
        match self {
            Ending::Answered => "answered",
            Ending::OutOfTurns => "out_of_turns",
        }
    }
}

/// How an inline run ended.
#[derive(Clone, PartialEq)]
pub enum Halted {
    /// Settled: what `settle` returned.
    Done(Value),
    /// A control switch stopped the run.
    Paused,
    AiOff,
    NoLocalModel,
    /// The model refused a picture the turn carried.
    PictureUnreadable,
    Unavailable,
    OverBudget,
    InsufficientFunds {
        needed_rial: i64,
        available_rial: i64,
    },
}

/// The variant only for `Done`: its value can hold the model's reply.
impl std::fmt::Debug for Halted {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Halted::Done(_) => f.write_str("Done(..)"),
            Halted::Paused => f.write_str("Paused"),
            Halted::AiOff => f.write_str("AiOff"),
            Halted::NoLocalModel => f.write_str("NoLocalModel"),
            Halted::PictureUnreadable => f.write_str("PictureUnreadable"),
            Halted::Unavailable => f.write_str("Unavailable"),
            Halted::OverBudget => f.write_str("OverBudget"),
            Halted::InsufficientFunds {
                needed_rial,
                available_rial,
            } => write!(
                f,
                "InsufficientFunds {{ needed_rial: {needed_rial}, available_rial: {available_rial} }}"
            ),
        }
    }
}
