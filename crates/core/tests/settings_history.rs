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

/// A group that names two fields.
#[derive(Default, Serialize, Deserialize, JsonSchema)]
struct Kept {
    name: String,
    enabled: Vec<String>,
    on: bool,
}

impl SettingsGroup for Kept {
    const GROUP: &'static str = "made_up_kept";
    const LABEL: &'static str = "k";
    const AUDIT_VALUES: &'static [&'static str] = &["name", "enabled", "on"];
}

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
    registry.register::<Kept>();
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

async fn old_row(pool: &SqlitePool, group: &str, version: i64, value: &str) {
    sqlx::query(
        "INSERT INTO revisions (id, entity, entity_id, version, value, author, at)
         VALUES (?, 'settings', ?, ?, ?, 'a', '2026-01-01T00:00:00.000Z')",
    )
    .bind(format!("{group}-{version}"))
    .bind(group)
    .bind(version)
    .bind(value)
    .execute(pool)
    .await
    .unwrap();
}

async fn trigger(pool: &SqlitePool) -> Vec<String> {
    sqlx::query_scalar(
        "SELECT sql FROM sqlite_master WHERE type = 'trigger' AND tbl_name = 'revisions'
         ORDER BY name",
    )
    .fetch_all(pool)
    .await
    .unwrap()
}

#[tokio::test]
async fn an_old_sites_history_is_brought_to_the_rule() {
    let (store, pool, _dir) = open().await;
    let kept = "made_up_kept";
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
            kept,
            1,
            r#"{"name":"n","on":true,"unlisted":"09121110005"}"#,
        ),
        (kept, 2, r#"{"enabled":["a","b"]}"#),
        ("odd", 1, "09121110006 is no json"),
        ("odd", 2, r#""09121110007""#),
        ("odd", 3, "[]"),
        ("odd", 4, "{}"),
    ];
    for (group, version, value) in old {
        old_row(&pool, group, version, value).await;
    }
    let before = trigger(&pool).await;
    assert_eq!(store.clean_history().await.unwrap(), 7);

    for n in 1..=7 {
        let number = format!("0912111000{n}");
        assert_eq!(holding(&pool, &number).await, [""; 0], "{number}");
    }
    assert_eq!(history(&pool, "notify").await.len(), 3);
    assert_eq!(
        history(&pool, kept).await,
        [
            json!({"name": "n", "on": true, "unlisted": null}),
            json!({"enabled": ["a", "b"]})
        ]
    );
    assert_eq!(history(&pool, "odd").await, vec![json!({}); 4]);
    // Who and when stay, and the history is still append-only, its triggers as
    // they were.
    let who: (String, String) =
        sqlx::query_as("SELECT author, at FROM revisions WHERE id = 'notify-1'")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(who, ("a".into(), "2026-01-01T00:00:00.000Z".into()));
    assert_eq!(trigger(&pool).await, before);
    for sql in ["UPDATE revisions SET value = '{}'", "DELETE FROM revisions"] {
        let e = sqlx::query(sql).execute(&pool).await.unwrap_err();
        assert!(e.to_string().contains("append-only"), "{e}");
    }
    let verified = eventlog::verify(&pool).await.unwrap();
    assert_eq!(verified.first_bad_seq, None);

    // The next start writes nothing: the counter of the database's changes
    // does not move.
    let mut watch = pool.acquire().await.unwrap();
    let count = "PRAGMA data_version";
    let first: i64 = sqlx::query_scalar(count)
        .fetch_one(&mut *watch)
        .await
        .unwrap();
    assert_eq!(store.clean_history().await.unwrap(), 0);
    let second: i64 = sqlx::query_scalar(count)
        .fetch_one(&mut *watch)
        .await
        .unwrap();
    assert_eq!(first, second);
    drop(watch);

    // A way back writes values again (the schema is unchanged, so the version
    // before opens the database); the next start cleans them.
    old_row(&pool, "notify", 4, r#"{"sms_phone":"09121110008"}"#).await;
    assert_eq!(store.clean_history().await.unwrap(), 1);
    assert_eq!(holding(&pool, "09121110008").await, [""; 0]);
}

#[tokio::test]
async fn a_cleaning_stopped_half_way_leaves_the_rows_and_the_trigger() {
    let (store, pool, _dir) = open().await;
    for version in [1, 2] {
        old_row(&pool, "notify", version, r#"{"sms_phone":"09121110001"}"#).await;
    }
    let stop = "CREATE TRIGGER stop BEFORE UPDATE ON revisions WHEN old.id = 'notify-2'
                BEGIN SELECT RAISE(ABORT, 'stopped'); END";
    sqlx::raw_sql(stop).execute(&pool).await.unwrap();
    let before = trigger(&pool).await;
    store.clean_history().await.unwrap_err();
    assert_eq!(trigger(&pool).await, before);
    let number = json!({"sms_phone": "09121110001"});
    assert_eq!(history(&pool, "notify").await, vec![number; 2]);
}
