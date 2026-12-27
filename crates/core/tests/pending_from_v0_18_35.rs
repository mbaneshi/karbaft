//! A proposal and a changeset that were waiting when a site ran v0.18.35 must
//! still be read and decided by the code that runs after an upgrade.
//!
//! Both are written here by hand, row by row, in the form v0.18.35 stored
//! them (`Proposals::propose` and `Changesets::propose` at tag `v0.18.35`;
//! neither store's code nor its migrations differ from today's in the columns
//! or the JSON they keep). The command names, the input shapes and the
//! `content_hash` recipe are the promise: a command renamed, an input that no
//! longer reads, or a changed hash fails here before it strands a person's
//! waiting decision. When a shape has to change on purpose, the row below is
//! not edited: the old form is read by the new code, or the change waits for
//! a migration of stored rows.
//!
//! What this does not cover: the commands here are the kernel's own
//! (`page.set_block`). A waiting proposal for a module's command (a CRM
//! draft, a booking) needs that module compiled in and would be a row in the
//! server crate's tests; nothing here says such rows still read.
//!
//! Invented data only.

use karb_core::auth::{Actor, ActorKind, create_user};
use karb_core::changeset::Changesets;
use karb_core::clock::SystemClock;
use karb_core::command::Commands;
use karb_core::ctx::Ctx;
use karb_core::db;
use karb_core::entity::EntityStore;
use karb_core::events::Bus;
use karb_core::ids::UuidV7;
use karb_core::module::{Capabilities, ModuleRegistry};
use karb_core::policy::RolePolicy;
use karb_core::proposal::{ProposalStatus, Proposals, content_hash};
use karb_core::settings::Registry;
use karb_core::site::SiteModule;
use serde_json::{Value, json};
use sqlx::SqlitePool;
use std::sync::Arc;

struct T {
    _dir: tempfile::TempDir,
    pool: SqlitePool,
    commands: Arc<Commands>,
    human: Ctx,
    agent: Actor,
    page_id: String,
}

fn home() -> Value {
    karb_module_blocks::install();
    json!({
        "slug": "home", "title": "خانه", "published": true,
        "doc": {"sections": [
            {"blocks": [{"id": "hero", "type": "hero", "props": {"title": "تیتر قدیمی"}}]},
        ]}
    })
}

/// A site with one page, and the stores that decide waiting work, bound to
/// the command registry as the server binds them.
async fn setup() -> (T, Proposals, Changesets) {
    karb_module_blocks::install();
    let dir = tempfile::tempdir().unwrap();
    let pool = db::open(dir.path()).await.unwrap();
    let admin = create_user(&pool, "admin", "pw-123456", "admin")
        .await
        .unwrap();
    let mut commands = Commands::new(Arc::new(RolePolicy));
    let modules = ModuleRegistry::build(
        vec![Box::new(SiteModule)],
        pool.clone(),
        &mut Registry::new(),
        &mut commands,
        &Capabilities::default(),
        Arc::new(SystemClock),
        Arc::new(UuidV7),
        Bus::new(),
    )
    .await
    .unwrap();
    let changesets = Changesets::new(
        EntityStore::new(pool.clone(), Bus::new()),
        modules.entity("page"),
    );
    changesets.register_commands(&mut commands);
    let proposals = Proposals::new(pool.clone(), Arc::new(SystemClock));
    proposals.register_commands(&mut commands);
    let commands = Arc::new(commands);
    changesets.bind(&commands);
    proposals.bind(&commands);
    let human = Ctx::system(admin);
    let out = commands
        .run(&human, "page.create", json!({"data": home()}))
        .await
        .unwrap();
    let agent = Actor {
        sub: "agent:golden-owner".into(),
        username: "agent".into(),
        perms: vec!["*:*".into()],
        kind: ActorKind::Agent,
    };
    let t = T {
        _dir: dir,
        pool,
        commands,
        human,
        agent,
        page_id: out["id"].as_str().unwrap().to_owned(),
    };
    (t, proposals, changesets)
}

async fn hero_title(t: &T) -> String {
    let data: String = sqlx::query_scalar("SELECT data FROM site_page WHERE id = ?")
        .bind(&t.page_id)
        .fetch_one(&t.pool)
        .await
        .unwrap();
    let data: Value = serde_json::from_str(&data).unwrap();
    data["doc"]["sections"][0]["blocks"][0]["props"]["title"]
        .as_str()
        .unwrap()
        .to_owned()
}

/// The recipe of `content_hash`, on a fixed command and input: SHA-256 of the
/// canonical JSON (keys sorted at every depth, no spaces) of
/// `{"tool": command, "input": input}` (`proposal.rs` at v0.18.35: `canonical`,
/// `canonical_hash`, `content_hash`). The value below was computed outside
/// Rust with that recipe; the same recipe reproduces the value that
/// `canonical_hash_ignores_key_order_and_matches_the_engine_value`
/// (`tests/proposal.rs`, present at v0.18.35, made by the Rust code) holds for
/// a nested object with a null, a float and Persian text. A proposal waiting
/// across an upgrade is compared against this hash, so it must not move.
#[test]
fn content_hash_keeps_its_recipe() {
    let input = json!({"page_id": "01900000-0000-7000-8000-0000000000b1", "version": 1,
                       "block_id": "hero", "props": {"title": "تیتر قدیمی"}});
    assert_eq!(
        content_hash("page.set_block", &input),
        "533a356183cccd0e6a7a41158e1c1e3ff85bdef5ed0c4fe61140b3892fa99b8b"
    );
}

#[tokio::test]
async fn a_proposal_waiting_under_v0_18_35_is_listed_and_decided() {
    let (t, proposals, _) = setup().await;
    let id = "01900000-0000-7000-8000-0000000000d1";
    let input = json!({"page_id": t.page_id, "version": 1, "block_id": "hero",
                       "props": {"title": "تیتر تازه"}});
    sqlx::query(
        "INSERT INTO proposal
         (id, origin, key, command, input, content_hash, summary, provenance, effect_key,
          proposed_by, status, created_at, expires_at)
         VALUES (?, 'assistant', 'golden-key-1', 'page.set_block', ?, ?, ?, 'trusted', ?,
                 ?, 'pending', '2026-12-25T10:00:00.000Z', '2099-01-01T00:00:00.000Z')",
    )
    .bind(id)
    .bind(input.to_string())
    .bind(content_hash("page.set_block", &input))
    .bind("تیتر صفحهٔ اصلی را عوض کن")
    .bind(format!("proposal:{id}"))
    .bind(&t.agent.sub)
    .execute(&t.pool)
    .await
    .unwrap();

    let waiting = proposals.pending(None).await.unwrap();
    assert_eq!(waiting.len(), 1, "the waiting proposal is read");
    assert_eq!(waiting[0].id, id);
    assert_eq!(waiting[0].command, "page.set_block");
    assert_eq!(waiting[0].input, input);
    assert_eq!(proposals.status(id).await.unwrap(), ProposalStatus::Pending);
    assert_eq!(hero_title(&t).await, "تیتر قدیمی", "nothing ran yet");

    let decided = proposals.decide(&t.human, id, true).await.unwrap();
    assert_eq!(decided["status"], "approved");
    assert_eq!(
        proposals.status(id).await.unwrap(),
        ProposalStatus::Approved
    );
    assert_eq!(
        hero_title(&t).await,
        "تیتر تازه",
        "its command ran as written"
    );
}

#[tokio::test]
async fn a_changeset_waiting_under_v0_18_35_is_listed_and_approved() {
    let (t, _, changesets) = setup().await;
    let id = "01900000-0000-7000-8000-0000000000c1";
    let ops = json!([{
        "command": "page.set_block",
        "input": {"page_id": t.page_id, "version": 1, "block_id": "hero",
                  "props": {"title": "تیتر تازه"}}
    }]);
    let base = json!({ t.page_id.clone(): 1 });
    sqlx::query(
        "INSERT INTO changeset (id, status, summary, ops, base, proposed_by, conversation_id,
                                created_at)
         VALUES (?, 'proposed', ?, ?, ?, ?, NULL, '2026-12-25T10:00:00.000Z')",
    )
    .bind(id)
    .bind("تیتر تازه")
    .bind(ops.to_string())
    .bind(base.to_string())
    .bind(&t.agent.sub)
    .execute(&t.pool)
    .await
    .unwrap();

    let listed = changesets.list(Some("proposed")).await.unwrap();
    assert_eq!(listed.len(), 1, "the waiting changeset is read");
    let view = changesets.get(id).await.unwrap().unwrap();
    assert_eq!(view.ops.len(), 1);
    assert_eq!(view.ops[0].command, "page.set_block");
    assert_eq!(view.changes.len(), 1, "its preview is still simulated");
    assert_eq!(hero_title(&t).await, "تیتر قدیمی", "nothing ran yet");

    let out = t
        .commands
        .run(&t.human, "changeset.approve", json!({"id": id}))
        .await
        .unwrap();
    assert_eq!(out["status"], "applied");
    assert_eq!(hero_title(&t).await, "تیتر تازه", "its op ran as written");
}
