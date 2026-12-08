//! K6 (H0-2, H0-3): personal values never enter the append-only event log.
//!
//! `deploy/deploy.sh` refuses a build with the `leads` module for a public
//! host while this file is missing: it is the proof the privacy chain's
//! first two links exist. Keep it focused on what a person would leak.

use ground_core::auth::create_user;
use ground_core::command::Commands;
use ground_core::ctx::Ctx;
use ground_core::db;
use ground_core::entity::{Entity, EntityDef, EntityStore, crud_commands};
use ground_core::eventlog;
use ground_core::events::Bus;
use ground_core::notify::NotifySettings;
use ground_core::policy::RolePolicy;
use ground_core::settings::commands::UpdateSettings;
use ground_core::settings::{Registry, SettingsStore};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::sync::Arc;

/// Shaped like a lead: every field is personal, and none is listed.
#[derive(Serialize, Deserialize, JsonSchema)]
struct Person {
    name: String,
    #[schemars(extend("x-type" = "phone"))]
    phone: String,
    #[serde(default)]
    message: String,
}

impl Entity for Person {
    const TYPE: &'static str = "person";
    const LABEL: &'static str = "شخص";
    const LABEL_PLURAL: &'static str = "اشخاص";
    const TITLE_FIELD: &'static str = "name";
    const RETENTION_DAYS: Option<u32> = Some(30);
}

const SECRETS: [&str; 5] = ["مریم", "رضایی", "9123456789", "9351112233", "5551234"];

#[tokio::test]
async fn no_personal_value_reaches_the_event_log() {
    let dir = tempfile::tempdir().unwrap();
    let pool = db::open(dir.path()).await.unwrap();
    let admin = Ctx::system(
        create_user(&pool, "admin", "pw-123456", "admin")
            .await
            .unwrap(),
    );
    let def = Arc::new(EntityDef::of::<Person>("test"));
    let store = EntityStore::new(pool.clone(), Bus::new());
    store.ensure_table(&def).await.unwrap();
    let mut registry = Registry::new();
    registry.register::<NotifySettings>();
    let mut commands = Commands::new(Arc::new(RolePolicy));
    for c in crud_commands(def.clone(), store.clone()) {
        commands.register_erased(c);
    }
    commands.register(UpdateSettings::new(SettingsStore::new(
        pool.clone(),
        Arc::new(registry),
        Bus::new(),
    )));

    let out = commands
        .run(
            &admin,
            "person.create",
            json!({"data": {"name": "مریم", "phone": "+98 912 345 6789", "message": "سلام"}}),
        )
        .await
        .unwrap();
    let id = out["id"].as_str().unwrap().to_owned();
    commands
        .run(
            &admin,
            "person.update",
            json!({"id": id, "data": {"name": "مریم رضایی", "phone": "09351112233",
                   "message": "سلام"}, "version": 1}),
        )
        .await
        .unwrap();
    commands
        .run(&admin, "person.delete", json!({"id": id, "version": 2}))
        .await
        .unwrap();
    commands
        .run(
            &admin,
            "settings.update",
            json!({"group": "notify", "version": 0, "value": {"bale_chat_id": "5551234"}}),
        )
        .await
        .unwrap();

    let rows: Vec<(String, String)> = sqlx::query_as(
        "SELECT event, coalesce(before,'') || '|' || coalesce(after,'') || '|' || coalesce(changed,'')
         FROM event_log WHERE entity_type != 'user' ORDER BY seq",
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    assert_eq!(rows.len(), 4);
    for (event, text) in &rows {
        for secret in SECRETS {
            assert!(!text.contains(secret), "{event} leaks {secret}: {text}");
        }
    }
    // What changed is still auditable, by name.
    assert!(rows[1].1.ends_with(r#"["name","phone"]"#), "{}", rows[1].1);
    assert_eq!(eventlog::verify(&pool).await.unwrap().first_bad_seq, None);
}
