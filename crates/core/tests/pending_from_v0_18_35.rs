//! A changeset that was waiting when a site ran v0.18.35 is still read and
//! decided by the code that runs after an upgrade, and the hash a waiting
//! proposal is compared with is still computed the same way.
//!
//! The row is written by hand in the form v0.18.35 stored it. It was compared
//! with a row the old program wrote (`scripts/old-rows`, branch
//! `claude/lane-f-old-rows`): same columns, same forms for NULL and text,
//! same time format and status words, `base` as `{page id: version}`, the
//! operations as `[{command, input}]`, `proposed_by` the signed-in person (a
//! changeset from the piece library's adopt is a person's act). One difference
//! is left: the old row's command is `page.change` with a `pin` operation on a
//! piece instance; here it is `page.change` with a `set` operation, because a
//! `pin` needs a saved piece library on the page. The text and ids are invented.
//!
//! Beside it: `crates/server/tests/pending_proposal_v0_18_35.rs` (a proposal
//! that the key door files). Other modules' proposals are not covered.

use karb_core::auth::create_user;
use karb_core::clock::SystemClock;
use karb_core::command::Commands;
use karb_core::ctx::Ctx;
use karb_core::db;
use karb_core::entity::EntityStore;
use karb_core::events::Bus;
use karb_core::ids::UuidV7;
use karb_core::module::{Capabilities, ModuleRegistry};
use karb_core::policy::RolePolicy;
use karb_core::proposal::content_hash;
use karb_core::settings::Registry;
use karb_core::site::SiteModule;
use karb_site::changeset::Changesets;
use serde_json::{Value, json};
use sqlx::SqlitePool;
use std::sync::Arc;

struct T {
    _dir: tempfile::TempDir,
    pool: SqlitePool,
    commands: Arc<Commands>,
    human: Ctx,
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
async fn setup() -> (T, Changesets) {
    karb_module_blocks::install();
    let dir = tempfile::tempdir().unwrap();
    let pool = db::open(dir.path()).await.unwrap();
    let admin = create_user(&pool, "admin", "pw-123456", "admin")
        .await
        .unwrap();
    let mut commands = Commands::new(Arc::new(RolePolicy));
    let modules = ModuleRegistry::build(
        vec![Box::new(SiteModule)],
        vec![],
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
    let commands = Arc::new(commands);
    changesets.bind(&commands);
    let human = Ctx::system(admin);
    let out = commands
        .run(&human, "page.create", json!({"data": home()}))
        .await
        .unwrap();
    let t = T {
        _dir: dir,
        pool,
        commands,
        human,
        page_id: out["id"].as_str().unwrap().to_owned(),
    };
    (t, changesets)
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
async fn a_changeset_waiting_under_v0_18_35_is_listed_and_approved() {
    let (t, changesets) = setup().await;
    let id = "01900000-0000-7000-8000-0000000000c1";
    let ops = json!([{
        "command": "page.change",
        "input": {"page_id": t.page_id, "version": 1,
                  "ops": [{"op": "set", "id": "hero", "props": {"title": "تیتر تازه"}}]}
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
    .bind(&t.human.actor.sub)
    .execute(&t.pool)
    .await
    .unwrap();

    let listed = changesets.list(Some("proposed")).await.unwrap();
    assert_eq!(listed.len(), 1, "the waiting changeset is read");
    let view = changesets.get(id).await.unwrap().unwrap();
    assert_eq!(view.ops.len(), 1);
    assert_eq!(view.ops[0].command, "page.change");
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
