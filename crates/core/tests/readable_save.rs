//! The refusal where pages are written: create, update, their dry run, and what
//! was stored before (`UI_ENGINE.md` point 11).

use karb_core::auth::create_user;
use karb_core::command::{CommandError, Commands};
use karb_core::ctx::Ctx;
use karb_core::db;
use karb_core::document;
use karb_core::entity::EntityStore;
use karb_core::events::Bus;
use karb_core::module::{Capabilities, ModuleRegistry};
use karb_core::policy::RolePolicy;
use karb_core::settings::commands::UpdateSettings;
use karb_core::settings::{Registry, SettingsStore};
use karb_core::site::SiteModule;
use karb_core::site::theme::ThemeSettings;
use serde_json::{Value, json};
use std::sync::Arc;

struct T {
    _dir: tempfile::TempDir,
    pool: sqlx::SqlitePool,
    commands: Arc<Commands>,
    human: Ctx,
}

/// A password made once per test run, so no literal secret sits in the tests.
fn test_password() -> String {
    static PASSWORD: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    PASSWORD
        .get_or_init(|| {
            let nanos = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0);
            format!("pw-{}-{nanos}", std::process::id())
        })
        .clone()
}

async fn setup() -> T {
    // The page blocks live in their own crate since UI stage 5a (#706).
    karb_module_blocks::install();
    let dir = tempfile::tempdir().unwrap();
    let pool = db::open(dir.path()).await.unwrap();
    let admin = create_user(&pool, "admin", &test_password(), "admin")
        .await
        .unwrap();
    let policy = Arc::new(RolePolicy);
    let mut commands = Commands::new(policy.clone());
    let mut registry = Registry::new();
    registry.register::<ThemeSettings>();
    let modules = ModuleRegistry::build(
        vec![Box::new(SiteModule)],
        pool.clone(),
        &mut registry,
        &mut commands,
        &Capabilities::default(),
        Arc::new(karb_core::clock::SystemClock),
        Arc::new(karb_core::ids::UuidV7),
        Bus::new(),
    )
    .await
    .unwrap();
    let store = SettingsStore::new(pool.clone(), Arc::new(registry), Bus::new());
    commands.register(UpdateSettings::new(store.clone()));
    document::commands::register(
        &mut commands,
        document::commands::Deps {
            pool: pool.clone(),
            policy,
            entities: EntityStore::new(pool.clone(), Bus::new()),
            page: modules.entity("page"),
            settings: store,
        },
    );
    T {
        _dir: dir,
        pool,
        commands: Arc::new(commands),
        human: Ctx::system(admin),
    }
}

fn boxed(title: &str, veil: Option<&str>) -> Value {
    let mut blocks = vec![json!({"id": "hero", "type": "hero", "props": {"title": "سلام"}})];
    if let Some(veil) = veil {
        blocks.push(
            json!({"id": "picture", "type": "box", "props": {"backdrop": "/media/01A"},
            "style": {"surface": "inverse", "scrim": veil}, "children": []}),
        );
    }
    json!({"slug": "a", "title": title, "published": false, "doc": {"sections": [{"blocks": blocks}]}})
}

async fn run(t: &T, name: &str, input: Value) -> Result<Value, CommandError> {
    t.commands.run(&t.human, name, input).await
}

async fn save(t: &T, id: &str, data: Value, base: i64) -> Result<Value, CommandError> {
    run(
        t,
        "page.update",
        json!({"id": id, "version": base, "data": data}),
    )
    .await
}

fn offered<T: std::fmt::Debug>(r: Result<T, CommandError>) -> String {
    match r {
        Err(CommandError::Invalid(e)) if format!("{:?}", e.codes).contains("contrast.use.") => {
            format!("{:?}", e.codes)
        }
        other => panic!("not refused for its contrast: {other:?}"),
    }
}

async fn create(t: &T, data: Value) -> Result<String, CommandError> {
    let out = run(t, "page.create", json!({"data": data})).await?;
    Ok(out["id"].as_str().unwrap().to_owned())
}

/// The page as an older release left it: with the weak veil, written past the
/// commands.
async fn stored_before(t: &T) -> String {
    let id = create(t, boxed("a", Some("strong"))).await.unwrap();
    for sql in [
        "UPDATE site_page SET data = replace(data, '\"strong\"', '\"soft\"') WHERE id = ?",
        "UPDATE document_version SET body = replace(body, '\"strong\"', '\"soft\"') WHERE id = ?",
    ] {
        sqlx::query(sql).bind(&id).execute(&t.pool).await.unwrap();
    }
    id
}

#[tokio::test]
async fn a_new_unreadable_veil_is_not_saved_and_the_message_names_one_that_is() {
    let t = setup().await;
    let codes = offered(
        create(&t, boxed("a", Some("soft")))
            .await
            .map(Value::String),
    );
    assert!(
        codes.contains("/data/doc/sections/0/blocks/1/style/scrim"),
        "{codes}"
    );
    assert!(codes.contains("contrast.use.strong"), "{codes}");
    let id = create(&t, boxed("a", Some("strong"))).await.unwrap();
    offered(save(&t, &id, boxed("a", Some("soft")), 1).await);
    let dry = t
        .commands
        .dry_run(
            &t.human,
            "page.update",
            json!({"id": id, "version": 1, "data": boxed("a", Some("soft"))}),
        )
        .await;
    assert!(
        !matches!(dry, Ok(Some(_))),
        "the dry run let it through: {dry:?}"
    );
    let versions: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM document_version WHERE id = ?")
        .bind(&id)
        .fetch_one(&t.pool)
        .await
        .unwrap();
    assert_eq!(versions, 1, "a refused save wrote");
}

#[tokio::test]
async fn what_was_stored_is_saved_again_restored_and_put_back() {
    let t = setup().await;
    let id = stored_before(&t).await;
    save(&t, &id, boxed("new words", Some("soft")), 1)
        .await
        .expect("an unrelated change");
    save(&t, &id, boxed("new words", None), 2)
        .await
        .expect("removing the box");
    save(&t, &id, boxed("put back", Some("soft")), 3)
        .await
        .expect("putting it back");
    save(&t, &id, boxed("new words", None), 4).await.unwrap();
    run(
        &t,
        "document.revert",
        json!({"kind": "page", "id": id, "version": 2, "base": 5}),
    )
    .await
    .expect("a restore");
}
