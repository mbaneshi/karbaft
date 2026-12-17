//! Rebuilding a run's conversation from its journal, and the text the model
//! sees for each settled step. Pure: no stores, no I/O.

use super::Claimed;
use crate::journal::{StepKind, StepRecord, StepStatus};
use crate::policy::GateDecision;
use anyhow::Context as _;
use karb_core::agent::tools::command_name;
use karb_core::capability::{AiUsage, Message, ToolCall};
use serde_json::{Value, json};
use std::collections::VecDeque;

// `error.type` of failed steps. A failed tool step's kind is also how replay
// tells the model what happened; command errors use `CommandError::code`.
pub(super) const DENIED: &str = "policy.denied";
pub(super) const REJECTED: &str = "approval.rejected";
pub(super) const EXPIRED: &str = "approval.expired";
pub(super) const CHANGED: &str = "approval.content_changed";
pub(super) const BAD_ARGUMENTS: &str = "tool.invalid_arguments";
pub(super) const OVER_BUDGET: &str = "budget.denied";
pub(super) const INSUFFICIENT_FUNDS: &str = "wallet.insufficient_funds";
pub(super) const PROVIDER_FAILED: &str = "provider.failed";
pub(super) const PROVIDER_UNAVAILABLE: &str = "provider.unavailable";

/// The run as its journal tells it.
pub(super) struct Replay {
    pub(super) messages: Vec<Message>,
    /// The last model reply's tool calls without a finished or failed step.
    pub(super) pending: VecDeque<ToolCall>,
    /// Model steps finished or failed: each one used a turn.
    pub(super) model_turns: i64,
    /// The last step is a tool step still `started` (parked, held or cut off).
    pub(super) open_tool_step: bool,
    /// The last model reply called no tool: it is the final answer.
    pub(super) answered: bool,
}

/// Rebuilds the conversation from the journal: the prompt, then every
/// finished model reply and every settled tool result, in step order.
pub(super) fn replay(steps: &[StepRecord], c: &Claimed) -> anyhow::Result<Replay> {
    let mut messages = vec![
        Message::system(&system_prompt(&c.run.role)),
        Message::user(&c.prompt),
    ];
    let mut pending = VecDeque::new();
    let mut model_turns = 0;
    let mut answered = false;
    for s in steps {
        match (s.kind, s.status) {
            (StepKind::Model, StepStatus::Done) => {
                let said: Message = serde_json::from_value(
                    s.output
                        .clone()
                        .context("finished model step has no output")?,
                )?;
                pending = said.tool_calls.iter().cloned().collect();
                answered = pending.is_empty();
                model_turns += 1;
                messages.push(said);
            }
            // A model call that failed (an outage the run waited out) still
            // used a turn.
            (StepKind::Model, StepStatus::Failed) => model_turns += 1,
            (StepKind::Tool, StepStatus::Done | StepStatus::Failed) => {
                let call = pending
                    .pop_front()
                    .context("tool step without a pending tool call")?;
                let result = tool_result(s, &call, c);
                messages.push(Message::tool(&call.id, &result));
            }
            // A model call cut off before `finish` is begun again with the
            // same request; an open tool step is the front pending call.
            _ => {}
        }
    }
    let open_tool_step = steps
        .last()
        .is_some_and(|s| s.kind == StepKind::Tool && s.status == StepStatus::Started);
    Ok(Replay {
        messages,
        pending,
        model_turns,
        open_tool_step,
        answered,
    })
}

/// What the model is told about a settled tool step.
pub(super) fn tool_result(s: &StepRecord, call: &ToolCall, c: &Claimed) -> String {
    if s.status == StepStatus::Done {
        return s.output.as_ref().map(Value::to_string).unwrap_or_default();
    }
    let error = match s.attrs["error.type"].as_str().unwrap_or("internal") {
        DENIED => match c.gate(&command_name(&call.name)) {
            GateDecision::Deny { reason } => format!("denied by policy: {reason}"),
            _ => "denied by policy".to_owned(),
        },
        REJECTED => "a human rejected this action; it was not run".to_owned(),
        EXPIRED => "the approval expired before a human decided; the action was not run".to_owned(),
        CHANGED => {
            "refused: the action's content changed after it was approved; it was not run".to_owned()
        }
        BAD_ARGUMENTS => "arguments must be a JSON object".to_owned(),
        code => format!("the tool failed: {code}"),
    };
    json!({ "error": error }).to_string()
}

/// The model's raw arguments as a JSON object, or `None`.
pub(super) fn tool_input(raw: &str) -> Option<Value> {
    if raw.trim().is_empty() {
        return Some(json!({}));
    }
    match serde_json::from_str(raw) {
        Ok(v @ Value::Object(_)) => Some(v),
        _ => None,
    }
}

pub(super) fn system_prompt(role: &str) -> String {
    format!(
        "You are the `{role}` agent. Act only through the tools you are given. \
         When the task is done, give your final answer without calling a tool."
    )
}

/// OTel GenAI attributes of a model step. Never prompt or reply text.
pub(super) fn gen_ai_attrs(usage: Option<&AiUsage>) -> Value {
    match usage {
        Some(u) => json!({
            "gen_ai.system": u.provider,
            "gen_ai.response.model": u.model,
            "gen_ai.usage.input_tokens": u.prompt_tokens,
            "gen_ai.usage.output_tokens": u.completion_tokens,
        }),
        None => json!({}),
    }
}
