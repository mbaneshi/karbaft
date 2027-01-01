//! A translation of the `site` and `chrome` groups is checked against the
//! group's default and schema: the same answers with a saved row, without one,
//! and over a broken one.

use karb_core::auth::create_user;
use karb_core::command::{CommandError, Commands};
use karb_core::ctx::Ctx;
use karb_core::db;
use karb_core::events::Bus;
use karb_core::module::{Capabilities, ModuleRegistry};
use karb_core::policy::RolePolicy;
use karb_core::settings::{Registry, SettingsGroup, SettingsStore};
use karb_core::text::Lang;
use karb_pages::settings::chrome::ChromeSettings;
use karb_pages::settings::site::SiteSettings;
use karb_site::SiteModule;
use karb_site::translation::{SetTranslation, base_fields};
use serde_json::{Value, json};
use std::sync::Arc;

struct T {
    _dir: tempfile::TempDir,
    pool: sqlx::SqlitePool,
    store: SettingsStore,
    commands: Commands,
    ctx: Ctx,
}

async fn setup() -> T {
    karb_module_blocks::install();
    let dir = tempfile::tempdir().unwrap();
    let pool = db::open(dir.path()).await.unwrap();
    let admin = create_user(&pool, "admin", "a-long-password-for-tests", "admin")
        .await
        .unwrap();
    let mut commands = Commands::new(Arc::new(RolePolicy));
    let mut registry = Registry::new();
    registry.register::<SiteSettings>();
    registry.register::<ChromeSettings>();
    ModuleRegistry::build(
        vec![Box::new(SiteModule)],
        vec![],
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
    commands.register(SetTranslation::new(pool.clone()));
    save(&pool, "languages", &json!({"enabled": ["en"]}).to_string()).await;
    let ctx = Ctx::system(admin);
    T {
        _dir: dir,
        pool,
        store,
        commands,
        ctx,
    }
}

async fn save(pool: &sqlx::SqlitePool, group: &str, value: &str) {
    sqlx::query(
        r#"INSERT OR REPLACE INTO settings ("group", value, version, updated_at, updated_by)
           VALUES (?, ?, 1, '2026-01-01T00:00:00.000Z', 'test')"#,
    )
    .bind(group)
    .bind(value)
    .execute(pool)
    .await
    .unwrap();
}

impl T {
    async fn base(&self, id: &str) -> Result<Vec<(String, String)>, CommandError> {
        let mut conn = self.pool.acquire().await.unwrap();
        base_fields(&mut conn, "settings", id).await
    }

    /// `translation.set`, and what it says when it refuses.
    async fn set(&self, id: &str, path: &str, text: &str) -> String {
        let input = json!({"target_type": "settings", "target_id": id, "lang": Lang::En,
                           "fields": {path: text}});
        let done = self.commands.run(&self.ctx, "translation.set", input).await;
        match done {
            Ok(_) => "ok".to_owned(),
            Err(CommandError::Invalid(e)) => e.messages.values().next().unwrap().clone(),
            Err(e) => format!("other: {e}"),
        }
    }
}

fn stored<G: SettingsGroup>(change: impl FnOnce(&mut Value)) -> String {
    let mut v = serde_json::to_value(G::default()).unwrap();
    change(&mut v);
    v.to_string()
}

const TOO_LONG: usize = 300;

#[tokio::test]
async fn without_a_saved_row_the_group_is_its_default() {
    let t = setup().await;
    // The same default as the settings store answers.
    for (group, default) in [
        (
            "site",
            serde_json::to_value(SiteSettings::default()).unwrap(),
        ),
        (
            "chrome",
            serde_json::to_value(ChromeSettings::default()).unwrap(),
        ),
    ] {
        assert_eq!(t.store.get(group).await.unwrap().0, default, "{group}");
    }
    let name = SiteSettings::default().name;
    assert_eq!(t.base("site").await.unwrap(), vec![("name".into(), name)]);
    assert_eq!(t.base("chrome").await.unwrap(), vec![]);
    assert_eq!(
        t.set("site", "name", &"x".repeat(TOO_LONG)).await,
        format!(
            "the translated text does not fit: /name: \"{}\" is longer than 120 characters",
            "x".repeat(TOO_LONG)
        )
    );
}

#[tokio::test]
async fn a_saved_row_is_checked_against_the_schema() {
    let t = setup().await;
    save(
        &t.pool,
        "site",
        &stored::<SiteSettings>(|v| v["tagline"] = json!("شعار")),
    )
    .await;
    let menu = json!([{"label": "خانه", "href": "/"}]);
    save(
        &t.pool,
        "chrome",
        &stored::<ChromeSettings>(|v| v["menu"] = menu),
    )
    .await;
    assert_eq!(t.base("site").await.unwrap().len(), 2);
    assert_eq!(t.base("chrome").await.unwrap().len(), 1);
    assert_eq!(
        t.set("site", "tagline", &"x".repeat(TOO_LONG)).await,
        format!(
            "the translated text does not fit: /tagline: \"{}\" is longer than 200 characters",
            "x".repeat(TOO_LONG)
        )
    );
    let path = t.base("chrome").await.unwrap()[0].0.clone();
    assert_eq!(
        t.set("chrome", &path, &"y".repeat(TOO_LONG)).await,
        format!(
            "the translated text does not fit: /menu/0/label: \"{}\" is longer than 40 characters",
            "y".repeat(TOO_LONG)
        )
    );
    assert_eq!(t.set("chrome", &path, "Home").await, "ok");
}

#[tokio::test]
async fn a_broken_saved_value_is_not_the_translators_and_unreadable_json_fails() {
    let t = setup().await;
    // Already too long in the base language: a fine translation still passes.
    let long = "z".repeat(TOO_LONG);
    save(
        &t.pool,
        "site",
        &stored::<SiteSettings>(|v| v["tagline"] = json!(long)),
    )
    .await;
    assert_eq!(t.set("site", "name", "My site").await, "ok");
    save(&t.pool, "site", "{not json").await;
    assert!(t.base("site").await.is_err());
    assert!(
        t.set("site", "name", "My site")
            .await
            .starts_with("other: ")
    );
}
