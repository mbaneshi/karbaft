//! The week plan's four commands (#388); what they do is `karb_module_content::plan`.
//! Here because a module can't log an event with its values, nor ask whether the
//! site has a bot. They register as the content module's own, which switches them.

use async_trait::async_trait;
use karb_core::command::{Autonomy, Command, CommandError};
use karb_core::{ctx::Ctx, eventlog, eventlog::NewEvent, module::Module, module::ModuleBuilder};
use karb_module_content::Content;
use karb_module_content::plan::{AddInput, CancelInput, Change, MoveInput, Plan, WeekInput};
use serde_json::Value;
use sqlx::{SqliteConnection, SqlitePool};

const PERMISSION: &str = "content:publish";

/// The content module with the week plan's commands beside its own.
#[derive(Clone)]
pub struct Parts {
    pub pool: SqlitePool,
    pub tz: chrono_tz::Tz,
    /// Whether this site has a Bale bot to send with.
    pub bot: bool,
}

impl Parts {
    fn plan<'a>(&self, ctx: &Ctx, conn: &'a mut SqliteConnection) -> Plan<'a> {
        let today = ctx.clock.now().with_timezone(&self.tz).date_naive();
        Plan { conn, today }
    }
}

impl Module for Parts {
    fn manifest(&self) -> &'static str {
        Content.manifest()
    }

    fn register(&self, m: &mut ModuleBuilder) {
        Content.register(m);
        m.command(Add(self.clone()));
        m.command(Move(self.clone()));
        m.command(Cancel(self.clone()));
        m.command(Week(self.clone()));
    }
}

/// `modules` with the plan in the content module, before they are built.
pub fn register(mut modules: Vec<Box<dyn Module>>, parts: Parts) -> Vec<Box<dyn Module>> {
    for m in modules
        .iter_mut()
        .filter(|m| m.manifest() == Content.manifest())
    {
        *m = Box::new(parts.clone());
    }
    modules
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
    eventlog::append(&mut tx, ctx, Some(command), event).await?;
    tx.commit().await.map_err(failed)?;
    Ok(c.answer)
}

pub struct Add(Parts);

#[async_trait]
impl Command for Add {
    const NAME: &'static str = "content.plan.add";
    const DESCRIPTION: &'static str = "Plan one post for one channel on one day. Nothing is sent: on that day it waits for a person. A post stands in the plan once per channel.";
    const PERMISSION: &'static str = PERMISSION;
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = AddInput;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, input: AddInput) -> Result<Value, CommandError> {
        let begun = karb_core::db::begin_write_in(&self.0.pool).await;
        let mut tx = begun.map_err(failed)?;
        let change = self.0.plan(ctx, &mut tx).add(ctx, &input).await?;
        finish(tx, ctx, Self::NAME, change).await
    }
}

pub struct Move(Parts);

#[async_trait]
impl Command for Move {
    const NAME: &'static str = "content.plan.move";
    const DESCRIPTION: &'static str = "Move a planned post to another day, today or later.";
    const PERMISSION: &'static str = PERMISSION;
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = MoveInput;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, input: MoveInput) -> Result<Value, CommandError> {
        let begun = karb_core::db::begin_write_in(&self.0.pool).await;
        let mut tx = begun.map_err(failed)?;
        let change = self.0.plan(ctx, &mut tx).set_day(&input).await?;
        finish(tx, ctx, Self::NAME, change).await
    }
}

pub struct Cancel(Parts);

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
        let begun = karb_core::db::begin_write_in(&self.0.pool).await;
        let mut tx = begun.map_err(failed)?;
        let change = self.0.plan(ctx, &mut tx).cancel(&input).await?;
        finish(tx, ctx, Self::NAME, change).await
    }
}

pub struct Week(Parts);

#[async_trait]
impl Command for Week {
    const NAME: &'static str = "content.plan.week";
    const DESCRIPTION: &'static str = "One week of the plan, Saturday first, with what was missed and the posts that can be planned. People only.";
    const PERMISSION: &'static str = PERMISSION;
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = WeekInput;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, input: WeekInput) -> Result<Value, CommandError> {
        let mut conn = self.0.pool.acquire().await.map_err(failed)?;
        self.0.plan(ctx, &mut conn).week(&input, self.0.bot).await
    }
}
