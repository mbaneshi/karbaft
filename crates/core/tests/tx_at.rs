//! `Tx::at` and `Tx::cancel_key`: a command's own one-off job, with its write.

use async_trait::async_trait;
use karb_core::command::{Autonomy, Command, CommandError, Commands};
use karb_core::ctx::Ctx;
use karb_core::jobs::{Lane, Once};
use karb_core::module::{Capabilities, Module, ModuleBuilder, ModuleRegistry};
use karb_core::module_db::Db;
use karb_core::policy::RolePolicy;
use karb_core::settings::Registry;
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::{Value, json};
use sqlx::SqlitePool;
use std::sync::Arc;

#[derive(Deserialize, JsonSchema)]
struct PlanIn {
    command: String,
    #[serde(default)]
    cancel: bool,
}

struct Plan {
    db: Db,
}

#[async_trait]
impl Command for Plan {
    const NAME: &'static str = "probe.plan";
    const DESCRIPTION: &'static str = "Asks for a job, or takes it back.";
    const PERMISSION: &'static str = "probe:plan";
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = PlanIn;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, input: PlanIn) -> Result<Value, CommandError> {
        let mut tx = self.db.write(Self::NAME).await?;
        let out = if input.cancel {
            json!(tx.cancel_key(ctx, "probe:1").await?)
        } else {
            let once = Once {
                key: "probe:1",
                command: &input.command,
                input: &json!({"command": "probe.plan"}),
                perms: &["probe:plan"],
                at: ctx.clock.now(),
                lane: Lane::Default,
                attempts: 1,
            };
            json!(tx.at(ctx, once).await?)
        };
        tx.commit().await?;
        Ok(out)
    }
}

struct Probe;

impl Module for Probe {
    fn manifest(&self) -> &'static str {
        "id = \"probe\"\nversion = \"0.1.0\"\nlabel = \"x\"\nkernel = \">=0.1\"\n"
    }
    fn register(&self, m: &mut ModuleBuilder) {
        m.command_with(|db| Plan { db });
    }
}

async fn site() -> (Commands, SqlitePool, Ctx, tempfile::TempDir) {
    let dir = tempfile::tempdir().unwrap();
    let pool = karb_core::db::open(dir.path()).await.unwrap();
    let password = format!("{:?}", std::time::SystemTime::now());
    let owner = karb_core::auth::create_user(&pool, "owner", &password, "admin")
        .await
        .unwrap();
    let mut commands = Commands::new(Arc::new(RolePolicy));
    ModuleRegistry::build(
        vec![],
        vec![Box::new(Probe)],
        pool.clone(),
        &mut Registry::new(),
        &mut commands,
        &Capabilities::default(),
        Arc::new(karb_core::clock::SystemClock),
        Arc::new(karb_core::ids::UuidV7),
        karb_core::events::Bus::new(),
    )
    .await
    .unwrap();
    (commands, pool, Ctx::system(owner), dir)
}

async fn jobs(pool: &SqlitePool) -> Vec<(String, String)> {
    sqlx::query_as("SELECT module, status FROM job_once")
        .fetch_all(pool)
        .await
        .unwrap()
}

#[tokio::test]
async fn a_commands_job_is_its_modules_and_committed_with_its_event() {
    let (commands, pool, ctx, _dir) = site().await;
    let plan = json!({"command": "probe.plan"});
    let first = commands.run(&ctx, "probe.plan", plan.clone()).await;
    // Again: the same job, and nothing written.
    let again = commands.run(&ctx, "probe.plan", plan).await;
    assert_eq!(first.unwrap(), again.unwrap());
    assert_eq!(jobs(&pool).await, [("probe".into(), "pending".into())]);
    let cancel = json!({"command": "probe.plan", "cancel": true});
    let took = commands.run(&ctx, "probe.plan", cancel.clone()).await;
    assert_eq!(took.unwrap(), json!(true));
    let none = commands.run(&ctx, "probe.plan", cancel).await;
    assert_eq!(none.unwrap(), json!(false));
    assert_eq!(jobs(&pool).await, [("probe".into(), "cancelled".into())]);
}

#[tokio::test]
async fn another_modules_command_is_refused() {
    let (commands, pool, ctx, _dir) = site().await;
    let other = json!({"command": "modules.set_enabled"});
    assert!(commands.run(&ctx, "probe.plan", other).await.is_err());
    assert!(jobs(&pool).await.is_empty());
}
