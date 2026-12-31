//! The daily retention sweep and one odd row (F's law, `core/tests/timed_jobs.rs`;
//! the sweep is no `JobDecl`, so it stands here). Each type with a rule gets one
//! odd row, older than every other, before a sound old row of every type: the
//! sweep has to take the sound ones, the texts of sent messages and the accounts
//! nobody used for long.
//!
//! [`OWES`] and [`KEEPS_ITSELF`] are what fails today. They may only get
//! shorter; a new type or rule with the fault is red.

use karb_core::clock::FixedClock;
use karb_core::config::Config;
use karb_server::app::build_app;
use sqlx::{AssertSqlSafe, SqlitePool};
use std::sync::Arc;

/// `(type, data)` of an odd row that stops the whole sweep, every day: what
/// comes after its type is kept longer than set. `t.data` is read with
/// `json_extract` in the type's own rule, which is an error for no JSON.
const OWES: [(&str, &str); 1] = [("channels_thread", "{cut off")];

/// An odd row that is itself never taken, and holds nobody else back.
const KEEPS_ITSELF: [(&str, &str); 4] = [
    // A booking goes by its start; one without a start has no such day.
    ("booking", "null"),
    ("booking", "[]"),
    ("booking", "5"),
    ("booking", r#"{"name": "x", "phone": "09120000009"}"#),
];

/// Orders are kept for good by this rule; `shop.order_retention` blanks them.
const NOT_BY_AGE: &str = "shop_order";

const ODD: [&str; 5] = [
    "{cut off",
    "null",
    "[]",
    "5",
    r#"{"name": "x", "phone": "09120000009"}"#,
];

async fn run(pool: &SqlitePool, sql: String) -> sqlx::Result<()> {
    sqlx::query(AssertSqlSafe(sql))
        .execute(pool)
        .await
        .map(drop)
}

async fn count(pool: &SqlitePool, sql: String) -> i64 {
    let n = sqlx::query_scalar(AssertSqlSafe(sql));
    n.fetch_one(pool).await.unwrap()
}

fn row(table: &str, id: &str, data: &str, day: &str) -> String {
    format!(
        "INSERT INTO {table} (id, data, version, search_key, created_at, updated_at)
         VALUES ('{id}', '{data}', 1, '', '{day}T00:00:00.000Z', '{day}T00:00:00.000Z')"
    )
}

#[tokio::test]
async fn one_odd_row_keeps_nobody_elses_data() {
    let dir = tempfile::tempdir().unwrap();
    let (_app, state) = build_app(Config::minimal(dir.path())).await.unwrap();
    let pool = &state.pool;
    let defs = state.modules.retained_entities();
    let clock = Arc::new(FixedClock("2026-12-31T09:00:00Z".parse().unwrap()));
    let settings = r#"{"key": "site", "blank_after_days": 60}"#;
    if cfg!(feature = "shop") {
        let set = row("shop_shop_settings", "set", settings, "2020-01-01");
        run(pool, set).await.unwrap();
    }
    let (mut stops, mut stays, mut tried) = (Vec::new(), Vec::new(), 0);
    for odd in &defs {
        for data in ODD {
            for def in &defs {
                run(pool, format!("DELETE FROM {}", def.table))
                    .await
                    .unwrap();
            }
            for table in ["outbox", "end_user"] {
                run(pool, format!("DELETE FROM {table}")).await.unwrap();
            }
            // Where an index reads the data, no such row can be.
            let put = run(pool, row(&odd.table, "odd", data, "2019-01-01")).await;
            if put.is_err() {
                assert_eq!(data, "{cut off", "{}", odd.type_);
                continue;
            }
            tried += 1;
            for def in &defs {
                let start = r#"{"start_at": "2020-01-01T00:00:00.000Z"}"#;
                let sound = row(&def.table, "sound", start, "2020-01-01");
                run(pool, sound).await.unwrap();
            }
            for sql in [
                "INSERT INTO outbox (id, channel, recipient, body, status, next_at, created_at)
                 VALUES ('o', 'sms', '09120000001', 'text', 'sent', '2020', '2020')",
                "INSERT INTO end_user (id, phone, created_at, last_seen_at)
                 VALUES ('u', '09120000001', '2020', '2020')",
            ] {
                run(pool, sql.to_owned()).await.unwrap();
            }
            let swept = karb_core::retention::sweep(pool, &defs, clock.clone()).await;
            let mut left = count(pool, "SELECT COUNT(*) FROM end_user".to_owned()).await;
            left += count(
                pool,
                "SELECT COUNT(*) FROM outbox WHERE body != ''".to_owned(),
            )
            .await;
            for def in defs.iter().filter(|d| d.type_ != NOT_BY_AGE) {
                let sound = format!("SELECT COUNT(*) FROM {} WHERE id = 'sound'", def.table);
                left += count(pool, sound).await;
            }
            let case = (odd.type_.clone(), data);
            assert_eq!(swept.is_err(), left > 0, "{case:?}: {swept:?}, {left} left");
            let itself = format!("SELECT COUNT(*) FROM {} WHERE id = 'odd'", odd.table);
            if swept.is_err() {
                stops.push(case);
            } else if odd.type_ != NOT_BY_AGE && count(pool, itself).await > 0 {
                stays.push(case);
            }
        }
    }
    assert!(tried > 0, "no type has a rule");
    let known = |list: &[(&str, &'static str)]| -> Vec<(String, &str)> {
        let here = |t: &str| defs.iter().any(|d| d.type_ == t);
        let list = list.iter().filter(|(t, _)| here(t));
        list.map(|(t, data)| ((*t).to_owned(), *data)).collect()
    };
    assert_eq!(stops, known(&OWES), "stop the whole sweep");
    assert_eq!(stays, known(&KEEPS_ITSELF), "are never taken");
}
