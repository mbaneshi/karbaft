//! The four commands of the week plan (#388). What they do is the module's
//! (`karb_module_content::plan`). They are registered here because a module
//! has no way to log an event with its values, nor to ask whether the site
//! has a bot; with those two this file goes.

use async_trait::async_trait;
use karb_core::command::{Autonomy, Command, CommandError, Commands};
use karb_core::ctx::Ctx;
use karb_core::eventlog::{self, NewEvent};
use karb_core::module::ModuleRegistry;
use karb_module_content::plan::{AddInput, CancelInput, Change, MoveInput, Plan, WeekInput};
use serde_json::Value;
use sqlx::{SqliteConnection, SqlitePool};
use std::sync::Arc;

const PERMISSION: &str = "content:publish";

pub struct Parts {
    pub pool: SqlitePool,
    pub modules: Arc<ModuleRegistry>,
    pub tz: chrono_tz::Tz,
    /// Whether this site has a Bale bot to send with.
    pub bot: bool,
}

impl Parts {
    fn content_on(&self) -> Result<(), CommandError> {
        if self.modules.is_enabled("content") {
            Ok(())
        } else {
            Err(CommandError::ModuleDisabled)
        }
    }

    fn plan<'a>(&self, ctx: &Ctx, conn: &'a mut SqliteConnection) -> Plan<'a> {
        let today = ctx.clock.now().with_timezone(&self.tz).date_naive();
        Plan { conn, today }
    }
}

pub fn register(commands: &mut Commands, parts: Parts) {
    let parts = Arc::new(parts);
    commands.register(Add(parts.clone()));
    commands.register(Move(parts.clone()));
    commands.register(Cancel(parts.clone()));
    commands.register(Week(parts));
}

fn failed(e: sqlx::Error) -> CommandError {
    CommandError::Other(e.into())
}

/// Logs the change on its own transaction, commits and answers.
async fn finish(
    mut tx: karb_core::db::WriteTx,
    ctx: &Ctx,
    command: &str,
    c: Change,
) -> Result<Value, CommandError> {
    let fields = c.after.as_ref().or(c.before.as_ref());
    let changed = fields
        .and_then(Value::as_object)
        .map(|o| o.keys().cloned().collect());
    let event = NewEvent {
        entity_type: "content_plan",
        entity_id: &c.id,
        event: c.event,
        before: c.before,
        after: c.after,
        changed,
    };
    eventlog::append(&mut tx, ctx, Some(command), event)
        .await
        .map_err(CommandError::Other)?;
    tx.commit().await.map_err(failed)?;
    Ok(c.answer)
}

pub struct Add(Arc<Parts>);

#[async_trait]
impl Command for Add {
    const NAME: &'static str = "content.plan.add";
    const DESCRIPTION: &'static str = "Plan one post for one channel on one day. Nothing is sent: on that day it waits for a person. A post stands in the plan once per channel.";
    const PERMISSION: &'static str = PERMISSION;
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = AddInput;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, input: AddInput) -> Result<Value, CommandError> {
        self.0.content_on()?;
        let begun = karb_core::db::begin_write_in(&self.0.pool).await;
        let mut tx = begun.map_err(failed)?;
        let change = self.0.plan(ctx, &mut tx).add(ctx, &input).await?;
        finish(tx, ctx, Self::NAME, change).await
    }
}

pub struct Move(Arc<Parts>);

#[async_trait]
impl Command for Move {
    const NAME: &'static str = "content.plan.move";
    const DESCRIPTION: &'static str = "Move a planned post to another day, today or later.";
    const PERMISSION: &'static str = PERMISSION;
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = MoveInput;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, input: MoveInput) -> Result<Value, CommandError> {
        self.0.content_on()?;
        let begun = karb_core::db::begin_write_in(&self.0.pool).await;
        let mut tx = begun.map_err(failed)?;
        let change = self.0.plan(ctx, &mut tx).set_day(&input).await?;
        finish(tx, ctx, Self::NAME, change).await
    }
}

pub struct Cancel(Arc<Parts>);

#[async_trait]
impl Command for Cancel {
    const NAME: &'static str = "content.plan.cancel";
    const DESCRIPTION: &'static str =
        "Take a post out of the plan. The post and what was already sent stay.";
    const PERMISSION: &'static str = PERMISSION;
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = CancelInput;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, input: CancelInput) -> Result<Value, CommandError> {
        self.0.content_on()?;
        let begun = karb_core::db::begin_write_in(&self.0.pool).await;
        let mut tx = begun.map_err(failed)?;
        let change = self.0.plan(ctx, &mut tx).cancel(&input).await?;
        finish(tx, ctx, Self::NAME, change).await
    }
}

pub struct Week(Arc<Parts>);

#[async_trait]
impl Command for Week {
    const NAME: &'static str = "content.plan.week";
    const DESCRIPTION: &'static str = "One week of the plan, Saturday first, with what was missed and the posts that can be planned. People only.";
    const PERMISSION: &'static str = PERMISSION;
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = WeekInput;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, input: WeekInput) -> Result<Value, CommandError> {
        self.0.content_on()?;
        let mut conn = self.0.pool.acquire().await.map_err(failed)?;
        let mut plan = self.0.plan(ctx, &mut conn);
        plan.week(&input, self.0.bot).await
    }
}
