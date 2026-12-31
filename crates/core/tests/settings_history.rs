//! #603: the settings' history (`revisions`) keeps a value only for the fields
//! the group's `AUDIT_VALUES` names. On made-up sites only.

use karb_core::{
    auth::Actor,
    ctx::Ctx,
    db, eventlog,
    events::Bus,
    notify::NotifySettings,
    sdk::SettingsGroup,
    settings::{Registry, SettingsStore},
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::{AssertSqlSafe, SqlitePool};
use std::sync::Arc;

const UPGRADE: &str = include_str!("../migrations/20261231170000_settings_history_values.sql");

/// A group nobody said anything about: it holds a person's field.
#[derive(Default, Serialize, Deserialize, JsonSchema)]
struct Contact {
    mobile: String,
}

impl SettingsGroup for Contact {
    const GROUP: &'static str = "made_up_contact";
    const LABEL: &'static str = "m";
}

/// Every table that has a text holding `needle`.
async fn holding(pool: &SqlitePool, needle: &str) -> Vec<String> {
    let tables: Vec<String> =
        sqlx::query_scalar("SELECT name FROM sqlite_master WHERE type = 'table'")
            .fetch_all(pool)
            .await
            .unwrap();
    let mut out = Vec::new();
    for table in tables {
        let columns: Vec<String> = sqlx::query_scalar("SELECT name FROM pragma_table_info(?)")
            .bind(&table)
            .fetch_all(pool)
            .await
            .unwrap();
        for column in columns {
            let sql = format!(
                "SELECT COUNT(*) FROM \"{table}\" WHERE instr(CAST(\"{column}\" AS TEXT), ?) > 0"
            );
            let n: i64 = sqlx::query_scalar(AssertSqlSafe(sql))
                .bind(needle)
                .fetch_one(pool)
                .await
                .unwrap_or(0);
            if n > 0 {
                out.push(format!("{table}.{column}"));
            }
        }
    }
    out
}

async fn open() -> (SettingsStore, SqlitePool, tempfile::TempDir) {
    let dir = tempfile::tempdir().unwrap();
    let pool = db::open(dir.path()).await.unwrap();
    let mut registry = Registry::new();
    registry.register::<NotifySettings>();
    registry.register::<Contact>();
    let store = SettingsStore::new(pool.clone(), Arc::new(registry), Bus::default());
    (store, pool, dir)
}

async fn history(pool: &SqlitePool, group: &str) -> Vec<Value> {
    let rows: Vec<String> =
        sqlx::query_scalar("SELECT value FROM revisions WHERE entity_id = ? ORDER BY version")
            .bind(group)
            .fetch_all(pool)
            .await
            .unwrap();
    rows.iter()
        .map(|t| serde_json::from_str(t).unwrap())
        .collect()
}

#[tokio::test]
async fn a_replaced_number_stays_in_no_table() {
    let (store, pool, _dir) = open().await;
    let ctx = Ctx::system(Actor::system());
    for (group, field) in [("notify", "sms_phone"), ("made_up_contact", "mobile")] {
        for (version, number) in [(0, "09121110001"), (1, "09121110002")] {
            let mut tx = pool.begin().await.unwrap();
            let value = json!({ field: number });
            store
                .put_in_tx(&mut tx, &ctx, None, group, value, version)
                .await
                .unwrap();
            tx.commit().await.unwrap();
        }
        assert_eq!(history(&pool, group).await.len(), 2, "{group}: rows stay");
        for row in history(&pool, group).await {
            assert_eq!(row[field], Value::Null, "{group}: the name, no value");
            assert!(row.as_object().unwrap().contains_key(field), "{group}");
        }
        assert_eq!(holding(&pool, "09121110001").await, [""; 0], "{group}");
    }
}

#[tokio::test]
async fn an_old_sites_history_is_brought_to_the_rule() {
    let (_store, pool, _dir) = open().await;
    // Rows as an older program wrote them, and odd ones.
    let old = [
        (
            "notify",
            1,
            r#"{"bale_chat_id":"1","sms_phone":"09121110001"}"#,
        ),
        (
            "notify",
            2,
            r#"{"bale_chat_id":null,"sms_phone":"09121110002"}"#,
        ),
        (
            "notify",
            3,
            r#"{"sms_phone":"09121110003","gone":{"a":"09121110004"}}"#,
        ),
        (
            "site",
            1,
            r#"{"name":"n","show_tagline":true,"unlisted":"09121110005"}"#,
        ),
        ("layout", 1, r#"{"enabled":["a","b"]}"#),
        ("odd", 1, "09121110006 is no json"),
        ("odd", 2, r#""09121110007""#),
        ("odd", 3, "[]"),
        ("odd", 4, "{}"),
    ];
    for (group, version, value) in old {
        sqlx::query(
            "INSERT INTO revisions (id, entity, entity_id, version, value, author, at)
             VALUES (?, 'settings', ?, ?, ?, 'a', '2026-01-01T00:00:00.000Z')",
        )
        .bind(format!("{group}-{version}"))
        .bind(group)
        .bind(version)
        .bind(value)
        .execute(&pool)
        .await
        .unwrap();
    }
    // The upgrade, run again over those rows.
    sqlx::raw_sql(UPGRADE).execute(&pool).await.unwrap();

    for n in 1..=7 {
        let number = format!("0912111000{n}");
        assert_eq!(holding(&pool, &number).await, [""; 0], "{number}");
    }
    assert_eq!(history(&pool, "notify").await.len(), 3);
    assert_eq!(
        history(&pool, "site").await,
        [json!({"name": "n", "show_tagline": true, "unlisted": null})]
    );
    assert_eq!(
        history(&pool, "layout").await,
        [json!({"enabled": ["a", "b"]})]
    );
    assert_eq!(history(&pool, "odd").await, vec![json!({}); 4]);
    // Who and when stay, and the history is still append-only.
    let who: (String, String) =
        sqlx::query_as("SELECT author, at FROM revisions WHERE id = 'notify-1'")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(who, ("a".into(), "2026-01-01T00:00:00.000Z".into()));
    for sql in ["UPDATE revisions SET value = '{}'", "DELETE FROM revisions"] {
        let e = sqlx::query(sql).execute(&pool).await.unwrap_err();
        assert!(e.to_string().contains("append-only"), "{e}");
    }
    let verified = eventlog::verify(&pool).await.unwrap();
    assert_eq!(verified.first_bad_seq, None);
}
