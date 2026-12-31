//! What a running turn is doing, read from its journal for the person who
//! sent it: kinds, statuses and the names of the assistant's own tools.
//! Never an argument, an output or any other text.

use super::{ASSISTANT_ROLE, Assistant};
use crate::journal::{StepKind, StepRecord, StepStatus};
use karb_core::clock::to_db;
use karb_core::command_tools::command_name;
use serde::Serialize;
use sqlx::Row as _;
use std::collections::VecDeque;

/// Where the turn is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum TurnState {
    /// Behind an earlier turn of the same conversation.
    Waiting,
    Working,
    Done,
    Failed,
    /// A kill switch or the removal of its sender ended it.
    Stopped,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct TurnStep {
    /// `model`, `tool` or `filing`.
    pub kind: &'static str,
    /// A tool step's command, when the assistant offers it and the turn has
    /// not ended (an ended turn keeps no text).
    pub tool: Option<String>,
    /// `running`, `done` or `failed`.
    pub status: &'static str,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct TurnProgress {
    pub state: TurnState,
    /// Oldest first.
    pub steps: Vec<TurnStep>,
}

/// `known` is every command the assistant offers: a name outside it is text
/// the model wrote.
fn steps(journal: &[StepRecord], known: &[String]) -> Vec<TurnStep> {
    // The names the last reply asked for, not yet taken by a step.
    let mut asked: VecDeque<Option<String>> = VecDeque::new();
    let mut shown = Vec::new();
    for s in journal {
        let status = match s.status {
            StepStatus::Started => "running",
            // Answered with a refusal or a failure.
            StepStatus::Done if !s.attrs["error.type"].is_null() => "failed",
            StepStatus::Done => "done",
            StepStatus::Failed => "failed",
        };
        let (kind, tool) = match s.kind {
            StepKind::Model => {
                let calls = s.output.as_ref().and_then(|o| o["tool_calls"].as_array());
                asked = calls
                    .into_iter()
                    .flatten()
                    .map(|call| {
                        let name = command_name(call["name"].as_str()?);
                        known
                            .iter()
                            .any(|k| command_name(k) == name)
                            .then_some(name)
                    })
                    .collect();
                ("model", None)
            }
            StepKind::Tool => ("tool", asked.pop_front().flatten()),
            StepKind::Handoff => ("filing", None),
            // A chat turn never waits for a person.
            StepKind::Wait => continue,
        };
        shown.push(TurnStep { kind, tool, status });
    }
    shown
}

impl Assistant {
    /// The turn `owner_sub` marked `turn_ref` ([`Assistant::chat_marked`]),
    /// the newest of them; `None` when that person has none.
    pub async fn turn_progress(
        &self,
        owner_sub: &str,
        turn_ref: &str,
    ) -> anyhow::Result<Option<TurnProgress>> {
        let inner = &self.inner;
        let Some(run) = sqlx::query(
            "SELECT id, status, COALESCE(lease_expires_at <= ?3, 0) AS lapsed,
                    json_extract(input, '$.history_seq') IS NULL AS queued
             FROM engine_run
             WHERE kind = 'chat' AND owner_sub = ?1
               AND json_extract(input, '$.turn_ref') = ?2
             ORDER BY created_at DESC, id DESC LIMIT 1",
        )
        .bind(owner_sub)
        .bind(turn_ref)
        .bind(to_db(inner.clock.now()))
        .fetch_optional(inner.pool())
        .await?
        else {
            return Ok(None);
        };
        let state = match run.try_get::<String, _>("status")?.as_str() {
            "done" => TurnState::Done,
            "cancelled" => TurnState::Stopped,
            // Its worker is gone: nothing more will happen for this request.
            "running" if run.try_get("lapsed")? => TurnState::Failed,
            "running" if run.try_get("queued")? => TurnState::Waiting,
            "running" => TurnState::Working,
            _ => TurnState::Failed,
        };
        let id = crate::run::RunId(run.try_get("id")?);
        let journal = inner.journal().steps(&id).await?;
        let known = inner
            .config
            .agents
            .get(ASSISTANT_ROLE)
            .map_or(&[][..], |a| &a.tools);
        let mut steps = steps(&journal, known);
        // Nothing runs in a turn that has ended.
        if matches!(state, TurnState::Failed | TurnState::Stopped) {
            for step in steps.iter_mut().filter(|s| s.status == "running") {
                step.status = "failed";
            }
        }
        Ok(Some(TurnProgress { state, steps }))
    }
}
