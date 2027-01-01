//! Test kit for modules (feature `testkit`): one call builds a throwaway
//! site, a fresh SQLite database in a temp folder with every migration, the
//! given modules registered and enabled, and an owner user, and returns a
//! [`TestSite`] that runs commands and reads entities.
//!
//! ```ignore
//! let site = TestSite::new(vec![Box::new(Leads)]).await;
//! let id = site.create("lead", json!({"name": "مریم", "phone": "09123456789", "page": "home"})).await?;
//! assert_eq!(site.get("lead", &id).await.unwrap()["data"]["status"], "new");
//! ```
//!
//! A module's dev-dependency enables it:
//! `karb-core = { path = "../../core", features = ["testkit"] }`.

use crate::auth::{Actor, create_user};
use crate::capability::Capabilities;
use crate::clock::FixedClock;
use crate::command::{CommandError, Commands};
use crate::ctx::Ctx;
use crate::entity::{EntityDef, EntityStore};
use crate::events::Bus;
use crate::ids::UuidV7;
use crate::inbox_item::InboxSource;
use crate::jobs::{JobDecl, Jobs, Lane};
use crate::module::{Module, ModuleRegistry};
use crate::policy::RolePolicy;
use crate::settings::Registry;
use chrono::{DateTime, Utc};
use serde_json::{Value, json};
use sqlx::SqlitePool;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

pub use sqlx::SqlitePool as Pool;

/// SQLite's steps so far; see [`TestSite::count_steps`].
#[derive(Default)]
pub struct Steps(Arc<AtomicU64>);

impl Steps {
    /// The steps since the last time, or since the counting began.
    pub fn taken(&self) -> u64 {
        self.0.swap(0, Ordering::Relaxed)
    }
}

/// A throwaway site; the database is deleted when it drops.
pub struct TestSite {
    _dir: tempfile::TempDir,
    pool: SqlitePool,
    commands: Arc<Commands>,
    registry: ModuleRegistry,
    store: EntityStore,
    owner: Actor,
}

impl TestSite {
    /// A read as `module`'s own page or command gets one.
    pub async fn read_as(&self, module: &str) -> crate::module_db::Read {
        let read = self.registry.read(module, &self.pool).await;
        read.expect("a read begins")
    }

    /// Panics on any setup failure (a broken module fails its tests loudly).
    pub async fn new(modules: Vec<Box<dyn Module>>) -> TestSite {
        TestSite::try_new(modules).await.expect("test site builds")
    }

    /// Like [`TestSite::new`], returning the error instead (e.g. to test
    /// that a bad declaration stops the boot).
    pub async fn try_new(modules: Vec<Box<dyn Module>>) -> anyhow::Result<TestSite> {
        let dir = tempfile::tempdir()?;
        let pool = crate::db::open(dir.path()).await?;
        // A write begun by the task that holds the write turn is a fault the
        // tests must see (#608), not 5 s of waiting.
        crate::db::tune_write_queue(&pool, crate::db::TURN_WAIT, true);
        let owner = create_user(&pool, "owner", "owner-password", "admin").await?;
        let bus = Bus::new();
        let mut commands = Commands::new(Arc::new(RolePolicy));
        let registry = ModuleRegistry::build(
            vec![],
            modules,
            pool.clone(),
            &mut Registry::new(),
            &mut commands,
            &Capabilities::default(),
            Arc::new(crate::clock::SystemClock),
            Arc::new(crate::ids::UuidV7),
            bus.clone(),
        )
        .await?;
        registry.check_customers()?;
        // `subscription.scan`, as the server registers it.
        crate::subscription::Subscriptions::new(pool.clone(), registry.subscriptions())?
            .register_commands(&mut commands);
        Ok(TestSite {
            _dir: dir,
            store: EntityStore::new(pool.clone(), bus),
            pool,
            commands: Arc::new(commands),
            registry,
            owner,
        })
    }

    /// Runs every run-once job due by `by`, lane by lane, oldest first, as the
    /// server's runner does, with the clock at `by`. Returns how many ran.
    /// Test-only: the sdk has no such pass, so a module's test shows its job
    /// ran at its time, and not after a cancel, as the server would.
    pub async fn run_once_due_by(&self, by: DateTime<Utc>) -> anyhow::Result<usize> {
        let jobs = Jobs::new(
            self.pool.clone(),
            Arc::new(FixedClock(by)),
            Arc::new(UuidV7),
            self.commands.clone(),
            self.registry.jobs(),
        )?;
        let mut ran = 0;
        for lane in Lane::ALL {
            ran += jobs.run_once_due(lane).await?;
        }
        Ok(ran)
    }

    /// Every job the registered modules declare, as `(module, job)`.
    pub fn jobs(&self) -> Vec<(String, JobDecl)> {
        self.registry.jobs()
    }

    /// Every subscription the registered modules declare, as `(module, subscription)`.
    pub fn subscriptions(&self) -> Vec<(String, crate::subscription::SubscriptionDecl)> {
        self.registry.subscriptions()
    }

    /// Every inbox source the registered modules declare.
    pub fn inbox_sources(&self) -> Vec<Arc<dyn InboxSource>> {
        self.registry.inbox_sources()
    }

    /// The site owner (role `admin`: every permission).
    pub fn owner(&self) -> &Actor {
        &self.owner
    }

    /// An anonymous visitor holding the intake permissions of the enabled
    /// modules, as the public form route does.
    pub fn visitor(&self) -> Actor {
        Actor::visitor(self.registry.intake_perms())
    }

    /// The owner's AI agent (writes need approval: `Ask` commands fail with
    /// `NeedsApproval`).
    pub fn agent(&self) -> Actor {
        Actor::agent_for(&self.owner)
    }

    /// Runs a command as the owner.
    pub async fn run(&self, command: &str, input: Value) -> Result<Value, CommandError> {
        self.run_as(&self.owner, command, input).await
    }

    /// Runs a command as `actor`, through the full pipeline (policy,
    /// autonomy, module enablement, validation).
    pub async fn run_as(
        &self,
        actor: &Actor,
        command: &str,
        input: Value,
    ) -> Result<Value, CommandError> {
        self.commands
            .run(&Ctx::system(actor.clone()), command, input)
            .await
    }

    /// Runs a command as the owner, who confirms what the door asks.
    pub async fn confirm(&self, command: &str, input: Value) -> Result<Value, CommandError> {
        let ctx = Ctx::system(self.owner.clone());
        match self.commands.run(&ctx, command, input.clone()).await {
            Err(CommandError::ConfirmationNeeded { confirm, .. }) => {
                let confirm = Some(confirm.as_str());
                self.commands
                    .run_confirmed(&ctx, command, input, confirm)
                    .await
            }
            other => other,
        }
    }

    /// Like [`TestSite::run_as`], with the clock frozen at `now`.
    pub async fn run_at(
        &self,
        actor: &Actor,
        command: &str,
        input: Value,
        now: chrono::DateTime<chrono::Utc>,
    ) -> Result<Value, CommandError> {
        let ctx = Ctx {
            clock: Arc::new(crate::clock::FixedClock(now)),
            ..Ctx::system(actor.clone())
        };
        self.commands.run(&ctx, command, input).await
    }

    /// `<type>.create` as the owner; returns the new id.
    pub async fn create(&self, type_: &str, data: Value) -> Result<String, CommandError> {
        let out = self
            .run(&format!("{type_}.create"), json!({ "data": data }))
            .await?;
        Ok(out["id"].as_str().unwrap_or_default().to_owned())
    }

    /// `{id, version, data, updated_at}`, or `None`.
    pub async fn get(&self, type_: &str, id: &str) -> Option<Value> {
        self.store
            .get(&self.def(type_), id)
            .await
            .expect("entity read")
    }

    /// Every row of a type, newest first (up to 200).
    pub async fn list(&self, type_: &str) -> Vec<Value> {
        let out = self
            .store
            .list(&self.def(type_), None, None, 200)
            .await
            .expect("entity list");
        out["items"].as_array().cloned().unwrap_or_default()
    }

    /// The registered declaration of an entity type; panics if unknown.
    pub fn def(&self, type_: &str) -> Arc<EntityDef> {
        self.registry
            .entity(type_)
            .unwrap_or_else(|| panic!("no entity type {type_:?} registered"))
    }

    /// `[{name, permission, autonomy, ...}]` of every registered command.
    pub fn commands(&self) -> Value {
        self.commands.list()
    }

    /// Turns a module on or off, as the owner would.
    pub async fn set_enabled(&self, module: &str, enabled: bool) {
        self.run(
            "modules.set_enabled",
            json!({"module": module, "enabled": enabled}),
        )
        .await
        .expect("modules.set_enabled");
    }

    /// Links the owner's Bale chat, so `notify::owner` queues messages.
    pub async fn link_owner_chat(&self, chat_id: &str) {
        let value = json!({ "bale_chat_id": chat_id }).to_string();
        sqlx::query(
            r#"INSERT INTO settings ("group", value, version, updated_by, updated_at)
               VALUES ('notify', ?, 1, 'system', '2026-01-01T00:00:00.000Z')
               ON CONFLICT("group") DO UPDATE SET value = excluded.value"#,
        )
        .bind(value)
        .execute(&self.pool)
        .await
        .expect("link owner chat");
    }

    /// The `(channel, recipient, text)` of every queued outbox message, oldest first.
    pub async fn outbox(&self) -> Vec<(String, String, String)> {
        sqlx::query_as("SELECT channel, recipient, body FROM outbox ORDER BY rowid")
            .fetch_all(&self.pool)
            .await
            .expect("outbox read")
    }

    /// `(event, after)` logged for one entity row, oldest first: the event
    /// name (`<type>.<verb>`) and the logged payload as JSON text, if any.
    pub async fn events(&self, id: &str) -> Vec<(String, Option<String>)> {
        sqlx::query_as("SELECT event, after FROM event_log WHERE entity_id = ? ORDER BY seq")
            .bind(id)
            .fetch_all(&self.pool)
            .await
            .expect("event log read")
    }

    /// The site's own time zone, as its config would set it at start.
    pub async fn set_zone(&self, zone: chrono_tz::Tz) {
        crate::settings::store_zone(&self.pool, zone).await.unwrap();
    }

    /// Every record type of the registered modules.
    pub fn types(&self) -> Vec<Arc<EntityDef>> {
        let types = self.registry.parts().flat_map(|m| m.entities.iter());
        types.cloned().collect()
    }

    /// The question the retention sweep asks of a type; `?1` is the cutoff.
    pub fn retention_sql(&self, def: &EntityDef) -> String {
        crate::retention::candidates_sql(def)
    }

    /// Counts the steps SQLite takes from here on, on every connection:
    /// what a query costs, whatever machine it runs on.
    pub async fn count_steps(&self) -> Steps {
        let steps = Steps::default();
        let mut open = Vec::new();
        // All at once, so that each is another one.
        for _ in 0..self.pool.options().get_max_connections() {
            open.push(self.pool.acquire().await.expect("a connection"));
        }
        for conn in &mut open {
            let count = steps.0.clone();
            let mut handle = conn.lock_handle().await.expect("the connection's handle");
            handle.set_progress_handler(1, move || {
                count.fetch_add(1, Ordering::Relaxed);
                true
            });
        }
        steps
    }

    /// The database, for reads the helpers above do not cover.
    pub fn pool(&self) -> &SqlitePool {
        &self.pool
    }
}
