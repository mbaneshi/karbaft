//! The view a dashboard reply may carry, on a chat run. The two view tools
//! and their rules are the kernel's ([`karb_core::agent::answer`]); this file
//! keeps what a turn knows about them where a run can find it again. The
//! choices the caller offered are in the run's input, and what was shown and
//! how often a call was refused are worked out again from the journal's
//! earlier calls, so a run taken up again says what it said before.

use super::history;
use crate::journal::{StepKind, StepRecord, StepStatus};
use crate::run::RunRow;
use anyhow::Context as _;
use karb_core::agent::answer::{Answer, CATALOGUE, SHOW};
use karb_core::agent::{Choice, Choices};
use karb_core::capability::{Message, ToolCall};
use karb_core::site::node::Node;
use serde_json::{Value, json};
use sqlx::SqlitePool;
use std::collections::VecDeque;

/// The key of the choices in a chat run's input. A run without it was
/// offered no view tool.
pub(super) const INPUT: &str = "views";

/// Whether `name` is one of the two view tools.
pub(super) fn is_view(name: &str) -> bool {
    name == SHOW || name == CATALOGUE
}

/// Whether the run's caller can draw a view.
pub(super) fn offered(run: &RunRow) -> bool {
    run.input[INPUT].is_object()
}

/// The caller's choices as the run's input holds them.
pub(super) fn stored(choices: &Choices) -> Value {
    let map = choices.iter().map(|(filter, list)| {
        let list: Vec<Value> = list
            .iter()
            .map(|c| json!({"value": c.value, "label": c.label}))
            .collect();
        (filter.clone(), Value::Array(list))
    });
    Value::Object(map.collect())
}

fn choices(run: &RunRow) -> anyhow::Result<Option<Choices>> {
    let Some(map) = run.input[INPUT].as_object() else {
        return Ok(None);
    };
    let mut choices = Choices::new();
    for (filter, list) in map {
        let list = list
            .as_array()
            .context("stored view choices corrupt")?
            .iter()
            .map(|c| {
                let text = |k: &str| c[k].as_str().map(str::to_owned);
                Some(Choice {
                    value: text("value")?,
                    label: text("label")?,
                })
            })
            .collect::<Option<Vec<_>>>()
            .context("stored view choices corrupt")?;
        choices.insert(filter.clone(), list);
    }
    Ok(Some(choices))
}

/// The turn's view as it stands before any of its calls: `None` when the
/// run's caller cannot draw one. The base of a follow-up is the latest view
/// that still passes among the messages the run saw.
///
/// A view that cannot be read is left out: the model calls are paid by then,
/// and the text reply does not depend on it.
pub(super) async fn opened(pool: &SqlitePool, run: &RunRow, owner: &str) -> Option<Answer> {
    read_opened(pool, run, owner).await.unwrap_or_else(|_| {
        // No error text: it can quote what was stored.
        tracing::warn!(run = %run.id.0, "the turn's view could not be read");
        None
    })
}

async fn read_opened(
    pool: &SqlitePool,
    run: &RunRow,
    owner: &str,
) -> anyhow::Result<Option<Answer>> {
    let Some(choices) = choices(run)? else {
        return Ok(None);
    };
    let seen = run.input["history_seq"].as_i64().unwrap_or(0);
    let last = match run.input["conversation_id"].as_str() {
        Some(id) if seen > 0 => history::last_view(pool, owner, id, seen).await?,
        _ => None,
    };
    let last: Option<Node> = last.and_then(|view| serde_json::from_value(view).ok());
    Ok(Some(Answer::new(choices, last)))
}

/// Runs `calls`, in order, again on `answer`. Only a `view__show` call
/// changes what a turn knows.
pub(super) fn again<'a>(answer: &mut Answer, calls: impl IntoIterator<Item = &'a ToolCall>) {
    for call in calls.into_iter().filter(|c| c.name == SHOW) {
        answer.run(call);
    }
}

/// The calls the run's finished tool steps answered, in step order.
pub(super) fn answered(steps: &[StepRecord]) -> anyhow::Result<Vec<ToolCall>> {
    let mut pending = VecDeque::new();
    let mut answered = Vec::new();
    for s in steps {
        match (s.kind, s.status) {
            (StepKind::Model, StepStatus::Done) => {
                let output = s
                    .output
                    .clone()
                    .context("finished model step has no output")?;
                // No error text: it can quote the reply.
                let said: Message = serde_json::from_value(output)
                    .ok()
                    .context("stored model step corrupt")?;
                pending = said.tool_calls.into_iter().collect();
            }
            (StepKind::Tool, StepStatus::Done | StepStatus::Failed) => {
                answered.extend(pending.pop_front());
            }
            _ => {}
        }
    }
    Ok(answered)
}
