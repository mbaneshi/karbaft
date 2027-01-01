//! A key a record's type does not have stays on the row through a save.

use karb_core::auth::create_user;
use karb_core::command::Commands;
use karb_core::ctx::Ctx;
use karb_core::db;
use karb_core::entity::{Entity, EntityDef, EntityStore, crud_commands};
use karb_core::events::Bus;
use karb_core::policy::RolePolicy;
use karb_core::sdk::Secret;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::SqlitePool;
use std::sync::Arc;

#[derive(Serialize, Deserialize, JsonSchema)]
struct Note {
    title: String,
    body: String,
}

impl Entity for Note {
    const TYPE: &'static str = "note";
    const LABEL: &'static str = "n";
    const LABEL_PLURAL: &'static str = "n";
    const TITLE_FIELD: &'static str = "title";
    const RETIRED: &'static [&'static str] = &["gone"];
}

/// One that refuses a key it does not have.
#[derive(Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct Strict {
    title: String,
}

impl Entity for Strict {
    const TYPE: &'static str = "strict";
    const LABEL: &'static str = "s";
    const LABEL_PLURAL: &'static str = "s";
    const TITLE_FIELD: &'static str = "title";
}

async fn setup<E: Entity>() -> (Commands, Ctx, SqlitePool, tempfile::TempDir) {
    let dir = tempfile::tempdir().unwrap();
    let pool = db::open(dir.path()).await.unwrap();
    let password = Secret::generate().text;
    let admin = create_user(&pool, "admin", &password, "admin")
        .await
        .unwrap();
    let def = Arc::new(EntityDef::of::<E>("test"));
    let store = EntityStore::new(pool.clone(), Bus::new());
    store.ensure_table(&def).await.unwrap();
    let mut commands = Commands::new(Arc::new(RolePolicy));
    for c in crud_commands(def.clone(), store) {
        commands.register_erased(c);
    }
    (commands, Ctx::system(admin), pool, dir)
}

async fn create(commands: &Commands, ctx: &Ctx, type_: &str, data: Value) -> String {
    let name = format!("{type_}.create");
    let out = commands
        .run(ctx, &name, json!({"data": data}))
        .await
        .unwrap();
    out["id"].as_str().unwrap().to_owned()
}

/// What a newer version would have written.
async fn put(pool: &SqlitePool, table: &str, key: &str, value: &str) {
    let sql = format!("UPDATE {table} SET data = json_set(data, '$.{key}', json(?))");
    sqlx::query(sqlx::AssertSqlSafe(sql))
        .bind(value)
        .execute(pool)
        .await
        .unwrap();
}

async fn text(pool: &SqlitePool, table: &str) -> Value {
    let sql = format!("SELECT data FROM {table}");
    let text: String = sqlx::query_scalar(sqlx::AssertSqlSafe(sql))
        .fetch_one(pool)
        .await
        .unwrap();
    serde_json::from_str(&text).unwrap()
}

#[tokio::test]
async fn a_save_keeps_the_stored_key_and_takes_none_that_comes_in() {
    let (commands, admin, pool, _dir) = setup::<Note>().await;
    let new = json!({"title": "a", "body": "b", "later": "sent"});
    let id = create(&commands, &admin, "note", new).await;
    assert_eq!(
        text(&pool, "test_note").await,
        json!({"title": "a", "body": "b"})
    );

    put(&pool, "test_note", "later", r#"{"marked":["7q"]}"#).await;
    put(&pool, "test_note", "gone", r#""old""#).await;
    let data = json!({"title": "c", "body": "b", "later": "sent", "other": 1});
    let input = json!({"id": id, "data": data, "version": 1});
    commands.run(&admin, "note.update", input).await.unwrap();
    assert_eq!(
        text(&pool, "test_note").await,
        json!({"title": "c", "body": "b", "later": {"marked": ["7q"]}})
    );

    // Neither its name nor its value is in an event.
    let events: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM event_log
         WHERE instr(concat(before, after, changed), '7q') OR instr(concat(before, after, changed), 'later')",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(events, 0);
}

#[tokio::test]
async fn a_type_that_refuses_unknown_keys_still_saves() {
    let (commands, admin, pool, _dir) = setup::<Strict>().await;
    let id = create(&commands, &admin, "strict", json!({"title": "a"})).await;
    put(&pool, "test_strict", "later", "7").await;
    // Sent back as read, as the dashboard does.
    let data = json!({"title": "b", "later": 7});
    let input = json!({"id": id, "data": data, "version": 1});
    commands.run(&admin, "strict.update", input).await.unwrap();
    assert_eq!(
        text(&pool, "test_strict").await,
        json!({"title": "b", "later": 7})
    );
}
