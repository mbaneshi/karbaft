//! What stage each deal was moved from and to, when, and by whom.
//!
//! Recorded from the day this code first boots on a site, in the deal's own
//! write transaction, by the deal record's hooks. Nothing earlier is
//! reconstructed: a deal that existed then only has its present stage noted
//! (`crm_stage_seen`), which is not a transition. `crm_stage_since` says when
//! recording began, so that a reader can tell "none recorded" from "not
//! recorded yet".

use crate::Opportunity;
use karb_core::sdk::to_db;
use karb_core::sdk::{
    ActorKind, Autonomy, Column, Command, CommandError, Ctx, Db, Entity, Read, RecordHook,
    SideTable, SqliteConnection, Value, anyhow, async_trait, json, sqlx,
};
use schemars::JsonSchema;
use serde::Deserialize;

pub const SETUP: &str = "
    CREATE TABLE IF NOT EXISTS crm_stage_seen (
        opportunity_id TEXT PRIMARY KEY,
        stage TEXT NOT NULL
    );
    CREATE TABLE IF NOT EXISTS crm_stage_change (
        id INTEGER PRIMARY KEY,
        opportunity_id TEXT NOT NULL,
        from_stage TEXT,
        to_stage TEXT NOT NULL,
        at TEXT NOT NULL,
        actor TEXT NOT NULL,
        actor_kind TEXT NOT NULL
    );
    CREATE TABLE IF NOT EXISTS crm_stage_since (id INTEGER PRIMARY KEY, at TEXT NOT NULL);
    INSERT OR IGNORE INTO crm_stage_since (id, at)
        VALUES (1, strftime('%Y-%m-%dT%H:%M:%fZ', 'now'));
    INSERT OR IGNORE INTO crm_stage_seen (opportunity_id, stage)
        SELECT id, COALESCE(json_extract(data, '$.stage'), 'discovered')
        FROM crm_crm_opportunity WHERE true;
";

fn kind(k: &ActorKind) -> &'static str {
    match k {
        ActorKind::Human => "human",
        ActorKind::Agent => "agent",
        ActorKind::System => "system",
        ActorKind::Visitor => "visitor",
    }
}

/// Records the deal's stage if it is not the one last seen. A deal seen for
/// the first time was just created: its `from` is null.
pub(crate) async fn record(
    hook: &mut RecordHook<'_>,
    ctx: &Ctx,
    id: &str,
    data: &Value,
) -> anyhow::Result<()> {
    let to = data["stage"].as_str().unwrap_or("discovered");
    let seen = hook.row(&seen_table(), id).await?;
    let from = seen.as_ref().map(|row| &row["stage"]);
    if from.is_some_and(|stage| stage == to) {
        return Ok(());
    }
    let change = [
        ("opportunity_id", json!(id)),
        ("from_stage", json!(from)),
        ("to_stage", json!(to)),
        ("at", json!(to_db(ctx.clock.now()))),
        ("actor", json!(ctx.actor.sub)),
        ("actor_kind", json!(kind(&ctx.actor.kind))),
    ];
    hook.append(&change_table(), &change).await?;
    let now = [("stage", json!(to))];
    let written = match seen {
        Some(_) => hook.set_row(&seen_table(), id, &now).await?,
        None => hook.add_row(&seen_table(), id, &now).await?,
    };
    anyhow::ensure!(written, "the stage a deal was last seen in was not written");
    Ok(())
}

const STAGE: Column = Column::Machine {
    max: 64,
    made_by: "One of the program's own stages.",
};

/// The changes, numbered by the database in the order they came. [`SETUP`]
/// makes the table first, here and below.
pub(crate) fn change_table() -> SideTable {
    SideTable::new("crm_stage_change")
        .counted("id")
        .required("opportunity_id", Column::Id)
        .optional("from_stage", STAGE)
        .required("to_stage", STAGE)
        .required("at", Column::Moment)
        .required(
            "actor",
            Column::Machine {
                max: 200,
                made_by: "The kernel's id of who acted.",
            },
        )
        .required(
            "actor_kind",
            Column::Word(&["human", "agent", "system", "visitor"]),
        )
        .kept_for_ever("not for ever: a deal's changes go with it, by its hook ([`forget`])")
}

/// The stage a deal was last seen in.
pub(crate) fn seen_table() -> SideTable {
    SideTable::new("crm_stage_seen")
        .key("opportunity_id", Column::Id)
        .required("stage", STAGE)
        .goes_with(Opportunity::TYPE)
}

/// A deleted or erased deal takes its history with it; what it was last seen
/// in goes by itself ([`seen_table`]).
pub(crate) async fn forget(conn: &mut SqliteConnection, id: &str) -> anyhow::Result<()> {
    sqlx::query("DELETE FROM crm_stage_change WHERE opportunity_id = ?")
        .bind(id)
        .execute(conn)
        .await?;
    Ok(())
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct StageHistoryInput {}

pub struct StageHistory {
    pub(crate) db: Db,
}

#[async_trait]
impl Command for StageHistory {
    const NAME: &'static str = "crm.stage_history";
    const DESCRIPTION: &'static str = "The recorded stage changes of sales opportunities, oldest first, and the date recording began. Changes before that date were not recorded.";
    const PERMISSION: &'static str = "crm_opportunity:read";
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = StageHistoryInput;
    type Output = Value;

    async fn execute(&self, _ctx: &Ctx, _input: StageHistoryInput) -> Result<Value, CommandError> {
        let mut read = self.db.read().await?;
        let (since, changes) = recorded(&mut read).await?;
        Ok(json!({ "since": since, "changes": changes }))
    }
}

/// When recording began, and every recorded change, oldest first.
pub(crate) async fn recorded(read: &mut Read) -> Result<(String, Vec<Value>), CommandError> {
    let conn = read.conn();
    type Row = (String, Option<String>, String, String, String, String);
    let other = |e: sqlx::Error| CommandError::Other(e.into());
    let (since,): (String,) = sqlx::query_as("SELECT at FROM crm_stage_since WHERE id = 1")
        .fetch_one(&mut *conn)
        .await
        .map_err(other)?;
    let rows: Vec<Row> = sqlx::query_as(
        "SELECT opportunity_id, from_stage, to_stage, at, actor, actor_kind
             FROM crm_stage_change ORDER BY id",
    )
    .fetch_all(conn)
    .await
    .map_err(other)?;
    let changes: Vec<Value> = rows
        .into_iter()
        .map(|(opportunity, from, to, at, actor, actor_kind)| {
            json!({ "opportunity": opportunity, "from": from, "to": to, "at": at,
                        "actor": actor, "actor_kind": actor_kind })
        })
        .collect();
    Ok((since, changes))
}
