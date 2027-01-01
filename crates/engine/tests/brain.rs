//! The brain is a settings group: what its form refuses.

use karb_core::auth::create_user;
use karb_core::command::{CommandError, Commands};
use karb_core::ctx::Ctx;
use karb_core::db;
use karb_core::events::Bus;
use karb_core::policy::RolePolicy;
use karb_core::settings::commands::UpdateSettings;
use karb_core::settings::{Registry, SettingsStore};
use karb_engine::agent::Brain;
use serde_json::{Value, json};
use std::sync::Arc;

struct T {
    _dir: tempfile::TempDir,
    pool: sqlx::SqlitePool,
    settings: Arc<Registry>,
    admin: Ctx,
}

async fn setup() -> T {
    let dir = tempfile::tempdir().unwrap();
    let pool = db::open(dir.path()).await.unwrap();
    let admin = create_user(&pool, "admin", "pw-123456", "admin")
        .await
        .unwrap();
    let mut settings = Registry::new();
    settings.register::<Brain>();
    T {
        _dir: dir,
        pool,
        settings: Arc::new(settings),
        admin: Ctx::system(admin),
    }
}

#[tokio::test]
async fn brain_rejects_31_services() {
    let t = setup().await;
    let store = SettingsStore::new(t.pool.clone(), t.settings.clone(), Bus::new());
    let mut commands = Commands::new(Arc::new(RolePolicy));
    commands.register(UpdateSettings::new(store));
    let services: Vec<Value> = (0..31).map(|i| json!({"name": format!("s{i}")})).collect();
    let v = json!({"name": "", "industry": "", "services": services, "area": "",
        "hours": "", "tone": "", "audience": "", "faqs": []});
    match commands
        .run(
            &t.admin,
            "settings.update",
            json!({"group": "brain", "value": v, "version": 0}),
        )
        .await
    {
        Err(CommandError::Invalid(e)) => {
            assert_eq!(
                e.codes.get("/services").map(String::as_str),
                Some("maxItems")
            )
        }
        other => panic!("expected Invalid, got {other:?}"),
    }
}
