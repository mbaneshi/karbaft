//! The two writes of a rule, each a command and a function the pass calls
//! (`pass.rs`). Both are safe to run again and again: a task
//! is found by its key, a finished one is never reopened, and nothing is
//! logged when nothing changed.

use crate::{About, Kind, State, WorkTask};
use karb_core::sdk::{Autonomy, Command, CommandError, Ctx, Db, Find, Tx, async_trait};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Held by the rules job, by no role.
pub const RULE_PERMISSION: &str = "work:system";

fn other(e: impl Into<karb_core::sdk::anyhow::Error>) -> CommandError {
    CommandError::Other(e.into())
}

/// The task with this key, as stored: id, row version, data.
async fn find(tx: &mut Tx, key: &str) -> Result<Option<(String, i64, WorkTask)>, CommandError> {
    let keyed = Find::all().eq("key", key).limit(1);
    let row = tx.records().find("work_task", &keyed).await?;
    let row = row.into_iter().next().map(|mut row| {
        let data = serde_json::from_value(row["data"].take()).map_err(other)?;
        let id = row["id"].as_str().unwrap_or_default().to_owned();
        let version = row["version"].as_i64().unwrap_or_default();
        Ok((id, version, data))
    });
    row.transpose()
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct EnsureInput {
    pub rule: String,
    #[schemars(length(min = 1, max = 80))]
    pub key: String,
    pub title: String,
    pub kind: Kind,
    pub due: String,
    pub about: About,
    pub about_id: String,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct Changed {
    /// How many tasks were made, rewritten or closed.
    pub changed: u32,
}

/// `work.ensure`: the open task of this rule and thing exists and reads so.
pub struct Ensure {
    pub db: Db,
}

#[async_trait]
impl Command for Ensure {
    const NAME: &'static str = "work.ensure";
    const DESCRIPTION: &'static str = "Make or refresh the task a rule keeps for one thing";
    const PERMISSION: &'static str = RULE_PERMISSION;
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = EnsureInput;
    type Output = Changed;

    async fn execute(&self, ctx: &Ctx, input: EnsureInput) -> Result<Changed, CommandError> {
        let changed = ensure(&self.db, ctx, input).await?;
        Ok(Changed { changed })
    }
}

/// What `work.ensure` does, logged under its name; how many tasks changed.
pub(crate) async fn ensure(db: &Db, ctx: &Ctx, input: EnsureInput) -> Result<u32, CommandError> {
    let mut tx = db.write(Ensure::NAME).await?;
    let changed = match find(&mut tx, &input.key).await? {
        None => {
            let task = WorkTask {
                title: input.title,
                kind: input.kind,
                due: input.due,
                assignee: String::new(),
                state: State::Open,
                about: input.about,
                about_id: input.about_id,
                rule: input.rule,
                key: input.key,
            };
            let data = serde_json::to_value(task).map_err(other)?;
            tx.create(ctx, "work_task", data).await?;
            1
        }
        Some((id, version, mut task)) if task.state == State::Open && task.title != input.title => {
            task.title = input.title;
            let data = serde_json::to_value(task).map_err(other)?;
            tx.update(ctx, "work_task", &id, data, version).await?;
            1
        }
        Some(_) => 0,
    };
    tx.commit().await?;
    Ok(changed)
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CloseInput {
    pub key: String,
    /// `done` when the thing was dealt with, `dropped` when it is gone.
    pub state: State,
}

/// `work.close`: the rule's open task for one thing is over.
pub struct Close {
    pub db: Db,
}

#[async_trait]
impl Command for Close {
    const NAME: &'static str = "work.close";
    const DESCRIPTION: &'static str = "Close the task a rule kept for one thing";
    const PERMISSION: &'static str = RULE_PERMISSION;
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = CloseInput;
    type Output = Changed;

    async fn execute(&self, ctx: &Ctx, input: CloseInput) -> Result<Changed, CommandError> {
        let changed = close(&self.db, ctx, input).await?;
        Ok(Changed { changed })
    }
}

/// What `work.close` does, logged under its name; how many tasks changed.
pub(crate) async fn close(db: &Db, ctx: &Ctx, input: CloseInput) -> Result<u32, CommandError> {
    let mut tx = db.write(Close::NAME).await?;
    let changed = match find(&mut tx, &input.key).await? {
        Some((id, version, mut task)) if task.state == State::Open => {
            task.state = input.state;
            let data = serde_json::to_value(task).map_err(other)?;
            tx.update(ctx, "work_task", &id, data, version).await?;
            1
        }
        _ => 0,
    };
    tx.commit().await?;
    Ok(changed)
}
