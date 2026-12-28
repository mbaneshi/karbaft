//! The door for a change: only an agent acting for a person, only a proposal,
//! never a run, and whose name it carries comes from the actor.

use async_trait::async_trait;
use karb_core::auth::{Actor, create_user};
use karb_core::change::Changes;
use karb_core::clock::SystemClock;
use karb_core::command::{Autonomy, Command, CommandError, Commands};
use karb_core::ctx::Ctx;
use karb_core::db;
use karb_core::entity::{Entity, EntityDef, EntityStore};
use karb_core::events::Bus;
use karb_core::policy::RolePolicy;
use karb_core::proposal::{Proposals, Provenance, Why};
use karb_core::staff::ensure_role;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::SqlitePool;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

macro_rules! record {
    ($name:ident, $type:literal) => {
        #[derive(Serialize, Deserialize, JsonSchema)]
        struct $name {
            title: String,
        }
        impl Entity for $name {
            const TYPE: &'static str = $type;
            const LABEL: &'static str = "یادداشت";
            const LABEL_PLURAL: &'static str = "یادداشت‌ها";
            const TITLE_FIELD: &'static str = "title";
            const AGENT_PROPOSES: bool = true;
        }
    };
}
record!(Note, "note");
record!(Tip, "tip");

#[derive(Deserialize, JsonSchema)]
struct Anything {}

/// An update of its own type, which waits for a person or runs by itself.
struct Update<const AUTO: bool>(Arc<AtomicUsize>);

#[async_trait]
impl<const AUTO: bool> Command for Update<AUTO> {
    const NAME: &'static str = if AUTO { "tip.update" } else { "note.update" };
    const DESCRIPTION: &'static str = "changes a record";
    const PERMISSION: &'static str = "note:write";
    const AUTONOMY: Autonomy = if AUTO { Autonomy::Auto } else { Autonomy::Ask };
    type Input = Anything;
    type Output = Value;
    async fn dry_run(&self, _: &Ctx, _: Anything) -> Result<Option<Value>, CommandError> {
        Ok(Some(json!({})))
    }
    async fn execute(&self, _: &Ctx, _: Anything) -> Result<Value, CommandError> {
        self.0.fetch_add(1, Ordering::SeqCst);
        Ok(json!({}))
    }
}

struct T {
    _dir: tempfile::TempDir,
    /// The proposals hold it weakly.
    _commands: Arc<Commands>,
    pool: SqlitePool,
    door: Changes,
    owner: Actor,
    ran: Arc<AtomicUsize>,
}

async fn setup() -> T {
    let dir = tempfile::tempdir().unwrap();
    let pool = db::open(dir.path()).await.unwrap();
    let owner = create_user(&pool, "owner", "pw-123456", "admin")
        .await
        .unwrap();
    let props = Proposals::new(pool.clone(), Arc::new(SystemClock));
    let ran = Arc::new(AtomicUsize::new(0));
    let mut commands = Commands::new(Arc::new(RolePolicy));
    commands.register(Update::<false>(ran.clone()));
    commands.register(Update::<true>(ran.clone()));
    let commands = Arc::new(commands);
    props.bind(&commands);
    let types = vec![
        Arc::new(EntityDef::of::<Note>("test")),
        Arc::new(EntityDef::of::<Tip>("test")),
    ];
    let store = EntityStore::new(pool.clone(), Bus::new());
    let door = Changes::new(props, store, types);
    T {
        _dir: dir,
        _commands: commands,
        pool,
        door,
        owner,
        ran,
    }
}

impl T {
    async fn file(&self, actor: Actor, command: &str, sent: Value) -> Result<String, CommandError> {
        let why = Why {
            origin: "mcp",
            key: "k1",
            summary: "یک تغییر",
            provenance: Provenance::Untrusted,
        };
        self.door
            .propose(&Ctx::system(actor), command, &sent, why)
            .await
    }

    async fn proposers(&self) -> Vec<String> {
        sqlx::query_scalar("SELECT proposed_by FROM proposal")
            .fetch_all(&self.pool)
            .await
            .unwrap()
    }

    async fn refused(&self, actor: Actor, command: &str) {
        let got = self.file(actor, command, json!({})).await;
        assert!(
            matches!(got, Err(CommandError::Forbidden { .. })),
            "{got:?}"
        );
        assert!(self.proposers().await.is_empty());
        assert_eq!(self.ran.load(Ordering::SeqCst), 0);
    }
}

/// Refused for who asks, not only for what would happen next.
async fn not_an_agent(t: &T, actor: Actor, command: &str) {
    let got = t.file(actor.clone(), command, json!({})).await;
    let Err(CommandError::Forbidden { reason }) = got else {
        panic!("{got:?}");
    };
    assert_eq!(reason, "only an agent acting for a person proposes here");
    t.refused(actor, command).await;
}

#[tokio::test]
async fn a_person_does_not_file_here() {
    let t = setup().await;
    not_an_agent(&t, t.owner.clone(), "note.update").await;
    not_an_agent(&t, t.owner.clone(), "tip.update").await;
}

#[tokio::test]
async fn a_job_does_not_file_here() {
    let t = setup().await;
    not_an_agent(&t, Actor::job(&["note:write"]), "note.update").await;
}

#[tokio::test]
async fn a_command_that_would_run_is_not_run() {
    let t = setup().await;
    t.refused(Actor::agent_for(&t.owner), "tip.update").await;
}

/// The name is the actor's: nothing sent changes it, a name nobody has is
/// refused, and an agent holds no more than its person does now.
#[tokio::test]
async fn nobody_names_another_owner() {
    let t = setup().await;
    let mut nobody = Actor::agent_for(&t.owner);
    nobody.sub = "agent:someone-else".to_owned();
    t.refused(nobody, "note.update").await;

    ensure_role(&t.pool, "reader", &["note:read".to_owned()])
        .await
        .unwrap();
    let plain = create_user(&t.pool, "helper", "pw-123456", "reader")
        .await
        .unwrap();
    let mut more_than_theirs = Actor::agent_for(&plain);
    more_than_theirs.perms = vec!["*:*".to_owned()];
    t.refused(more_than_theirs, "note.update").await;

    let agent = Actor::agent_for(&t.owner);
    let sent = json!({"proposed_by": "agent:someone-else", "owner": "someone-else"});
    t.file(agent.clone(), "note.update", sent).await.unwrap();
    assert_eq!(t.proposers().await, [agent.sub]);
    assert_eq!(t.ran.load(Ordering::SeqCst), 0);
}
