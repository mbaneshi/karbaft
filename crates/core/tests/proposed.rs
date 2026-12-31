//! `Read::proposed`: the ids waiting for a decision on a command of one's own,
//! and nothing else of any input.

use karb_core::auth::{Actor, create_user};
use karb_core::clock::{Clock, FixedClock};
use karb_core::command::{Autonomy, Command, CommandError, Commands};
use karb_core::ctx::Ctx;
use karb_core::module::{Capabilities, Module, ModuleBuilder, ModuleRegistry};
use karb_core::module_db::Read;
use karb_core::proposal::{NewProposal, Proposals, Provenance};
use karb_core::sdk::NamedRead;
use karb_core::{db, policy::RolePolicy, settings::Registry};
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::{Value, json};
use std::sync::Arc;

#[derive(Deserialize, JsonSchema)]
struct Nothing {}

/// A command's name need not begin with its module's id.
struct Send;
struct Call;
struct Wave;

macro_rules! command {
    ($t:ty, $name:literal) => {
        #[async_trait::async_trait]
        impl Command for $t {
            const NAME: &'static str = $name;
            const DESCRIPTION: &'static str = "d";
            const PERMISSION: &'static str = "slip:write";
            const AUTONOMY: Autonomy = Autonomy::Ask;
            type Input = Nothing;
            type Output = Value;
            async fn execute(&self, _: &Ctx, _: Nothing) -> Result<Value, CommandError> {
                Ok(json!({}))
            }
        }
    };
}
command!(Send, "slip.send");
command!(Call, "slip.call");
command!(Wave, "flag.wave");

/// The owner, whose named read says what of its own waits.
struct Post;

impl Module for Post {
    fn manifest(&self) -> &'static str {
        "id = 'post'\nversion = '0.1.0'\nlabel = 'p'\nkernel = '>=0.0.1'"
    }
    fn register(&self, m: &mut ModuleBuilder) {
        m.command(Send);
        m.command(Call);
        m.named_read(
            NamedRead::new("post.waiting")
                .rows("slips")
                .gives(&["id"])
                .load(|read, _| {
                    Box::pin(async move {
                        let ids = read.proposed("slip.send").await?;
                        let slips: Vec<Value> = ids.iter().map(|id| json!({"id": id})).collect();
                        Ok(json!({"slips": slips}))
                    })
                }),
        );
    }
}

struct Desk;

impl Module for Desk {
    fn manifest(&self) -> &'static str {
        "id = 'desk'\nversion = '0.1.0'\nlabel = 'd'\nkernel = '>=0.0.1'\nasks = ['post.waiting']"
    }
    fn register(&self, m: &mut ModuleBuilder) {
        m.command(Wave);
    }
}

fn id(n: u8) -> String {
    format!("00000000-0000-7000-8000-0000000000{n:02}")
}

struct Site {
    _dir: tempfile::TempDir,
    pool: sqlx::SqlitePool,
    modules: ModuleRegistry,
    props: Proposals,
    ctx: Ctx,
}

impl Site {
    async fn new() -> Site {
        let dir = tempfile::tempdir().unwrap();
        let pool = db::open(dir.path()).await.unwrap();
        let owner: Actor = create_user(&pool, "owner", "pw-123456", "admin")
            .await
            .unwrap();
        // A day long past: expiry follows the site's clock, not the machine's.
        let clock: Arc<dyn Clock> = Arc::new(FixedClock("2001-03-04T05:06:07Z".parse().unwrap()));
        let modules = ModuleRegistry::build(
            vec![],
            vec![Box::new(Post), Box::new(Desk)],
            pool.clone(),
            &mut Registry::new(),
            &mut Commands::new(Arc::new(RolePolicy)),
            &Capabilities::default(),
            clock.clone(),
            Arc::new(karb_core::ids::UuidV7),
            karb_core::events::Bus::new(),
        )
        .await
        .unwrap();
        let props = Proposals::new(pool.clone(), clock);
        let ctx = Ctx::system(owner);
        Site {
            _dir: dir,
            pool,
            modules,
            props,
            ctx,
        }
    }

    async fn propose(&self, key: &str, command: &str, input: Value) -> String {
        let new = NewProposal {
            origin: "engine",
            key,
            command,
            input: &input,
            summary: "Dear Invented Person, call 09120000000",
            provenance: Provenance::Internal,
            effect_key: None,
            ttl: None,
        };
        self.props.propose(&self.ctx, new).await.unwrap()
    }

    async fn set(&self, proposal: &str, column: &str, value: &str) {
        let sql = format!("UPDATE proposal SET {column} = ? WHERE id = ?");
        sqlx::query(sqlx::AssertSqlSafe(sql))
            .bind(value)
            .bind(proposal)
            .execute(&self.pool)
            .await
            .unwrap();
    }

    async fn read(&self, module: &str) -> Read {
        self.modules.read(module, &self.pool).await.unwrap()
    }

    async fn proposed(&self, command: &str) -> Vec<String> {
        self.read("post").await.proposed(command).await.unwrap()
    }
}

fn refused(r: Result<Vec<String>, CommandError>) -> bool {
    matches!(r, Err(CommandError::Forbidden { .. }))
}

#[tokio::test]
async fn the_ids_of_the_open_proposals_each_once() {
    let s = Site::new().await;
    assert!(s.proposed("slip.send").await.is_empty());
    s.propose("b", "slip.send", json!({"id": id(2)})).await;
    s.propose("a", "slip.send", json!({"id": id(1)})).await;
    s.propose("c", "slip.send", json!({"id": id(1), "body": "again"}))
        .await;
    assert_eq!(s.proposed("slip.send").await, [id(1), id(2)]);
}

/// An input may write an id in capitals; a record never does.
#[tokio::test]
async fn an_id_comes_back_as_a_record_writes_it() {
    let s = Site::new().await;
    let id = "0192f0ab-cdef-7000-8000-00000000abcd";
    s.propose("a", "slip.send", json!({"id": id.to_uppercase()}))
        .await;
    s.propose("b", "slip.send", json!({"id": id})).await;
    assert_eq!(s.proposed("slip.send").await, [id]);
}

#[tokio::test]
async fn decided_and_expired_ones_are_not_open() {
    let s = Site::new().await;
    for (n, status) in [(1, "approved"), (2, "rejected"), (3, "expired")] {
        let p = s.propose(status, "slip.send", json!({"id": id(n)})).await;
        s.set(&p, "status", status).await;
    }
    // Past its time, and nothing has settled the row yet.
    let late = s.propose("late", "slip.send", json!({"id": id(4)})).await;
    s.set(&late, "expires_at", "2001-03-04T05:06:07.000Z").await;
    let open = s.propose("open", "slip.send", json!({"id": id(5)})).await;
    s.set(&open, "expires_at", "2001-03-04T05:06:07.001Z").await;
    assert_eq!(s.proposed("slip.send").await, [id(5)]);
}

#[tokio::test]
async fn another_commands_proposals_are_not_returned() {
    let s = Site::new().await;
    s.propose("a", "slip.send", json!({"id": id(1)})).await;
    s.propose("b", "slip.call", json!({"id": id(2)})).await;
    s.propose("c", "flag.wave", json!({"id": id(3)})).await;
    assert_eq!(s.proposed("slip.send").await, [id(1)]);
    assert_eq!(s.proposed("slip.call").await, [id(2)]);
}

#[tokio::test]
async fn another_modules_command_is_refused() {
    let s = Site::new().await;
    s.propose("a", "slip.send", json!({"id": id(1)})).await;
    assert!(refused(s.read("desk").await.proposed("slip.send").await));
    assert!(refused(s.read("post").await.proposed("flag.wave").await));
    assert!(refused(s.read("post").await.proposed("no.such").await));
    assert!(refused(s.read("nobody").await.proposed("slip.send").await));
    let mut bare = Read::begin(&s.pool).await.unwrap();
    assert!(refused(bare.proposed("slip.send").await));
}

#[tokio::test]
async fn an_owners_named_read_says_it_and_the_asker_stays_refused() {
    let s = Site::new().await;
    s.propose("a", "slip.send", json!({"id": id(1)})).await;
    let mut read = s.read("desk").await;
    let got = read.ask("post.waiting", json!({})).await.unwrap().unwrap();
    assert_eq!(got, json!({"slips": [{"id": id(1)}]}));
    assert!(refused(read.proposed("slip.send").await));
}

#[tokio::test]
async fn nothing_but_an_id_leaves_an_input() {
    let s = Site::new().await;
    let text = "Invented Person 09120000000";
    for (key, input) in [
        ("text", json!({"id": text, "body": text})),
        ("number", json!({"id": 9120000000_u64})),
        ("object", json!({"id": {"name": text}})),
        ("list", json!({"id": [id(9)]})),
        ("none", json!({"body": text})),
        ("bare", json!(text)),
        ("deeper", json!({"data": {"id": id(8)}})),
        ("good", json!({"id": id(1), "body": text})),
    ] {
        s.propose(key, "slip.send", input).await;
    }
    assert_eq!(s.proposed("slip.send").await, [id(1)]);
}
