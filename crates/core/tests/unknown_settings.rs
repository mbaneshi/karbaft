//! A key a settings group's type does not have stays on the row through a
//! save, and a type that refuses one still reads.

use karb_core::auth::create_user;
use karb_core::ctx::Ctx;
use karb_core::sdk::Secret;
use karb_core::settings::{Registry, SettingsStore};
use karb_core::{db, sdk::SettingsGroup};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

#[derive(Default, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct Strict {
    name: String,
}

impl SettingsGroup for Strict {
    const GROUP: &'static str = "made_up_strict";
    const LABEL: &'static str = "s";
    const RETIRED: &'static [&'static str] = &["gone"];
}

#[tokio::test]
async fn a_save_keeps_the_stored_key_and_the_type_still_reads() {
    let dir = tempfile::tempdir().unwrap();
    let pool = db::open(dir.path()).await.unwrap();
    let password = Secret::generate().text;
    let admin = create_user(&pool, "admin", &password, "admin")
        .await
        .unwrap();
    let ctx = Ctx::system(admin);
    let mut registry = Registry::new();
    registry.register::<Strict>();
    let store = SettingsStore::new(pool.clone(), registry.into(), karb_core::events::Bus::new());
    let put = async |value: Value, version| {
        let mut tx = pool.begin_with("BEGIN IMMEDIATE").await.unwrap();
        let out = store.put_in_tx(&mut tx, &ctx, None, "made_up_strict", value, version);
        out.await.unwrap();
        tx.commit().await.unwrap();
    };
    put(json!({"name": "a"}), 0).await;
    // What a newer version would have written.
    sqlx::query(
        r#"UPDATE settings SET value = json_set(value, '$.later', 'mark-a', '$.gone', 'mark-b')
           WHERE "group" = 'made_up_strict'"#,
    )
    .execute(&pool)
    .await
    .unwrap();
    assert!(store.get_typed::<Strict>().await.is_ok());

    // Sent back as read, as the dashboard does.
    let (read, version) = store.get("made_up_strict").await.unwrap();
    let mut read = read;
    read["name"] = json!("b");
    put(read, version).await;
    let row: String =
        sqlx::query_scalar(r#"SELECT value FROM settings WHERE "group" = 'made_up_strict'"#)
            .fetch_one(&pool)
            .await
            .unwrap();
    let row: Value = serde_json::from_str(&row).unwrap();
    assert_eq!(row, json!({"name": "b", "later": "mark-a"}));
    assert_eq!(store.get_typed::<Strict>().await.unwrap().name, "b");

    let held: i64 = sqlx::query_scalar(
        "SELECT (SELECT COUNT(*) FROM revisions WHERE instr(value, 'mark-'))
              + (SELECT COUNT(*) FROM event_log
                 WHERE instr(concat(before, after, changed), 'mark-'))",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(held, 0);

    // No field this type has: not a newer version's row, so not read as the
    // defaults.
    sqlx::query(r#"UPDATE settings SET value = '{"x":1}' WHERE "group" = 'made_up_strict'"#)
        .execute(&pool)
        .await
        .unwrap();
    assert!(store.get_typed::<Strict>().await.is_err());
}
