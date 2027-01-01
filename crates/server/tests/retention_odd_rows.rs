//! The daily retention sweep and one odd row (F's law, `core/tests/timed_jobs.rs`;
//! the sweep is no `JobDecl`, so it stands here). Each type with a rule gets one
//! odd row, older than every other, before a sound old row of every type: the
//! sweep has to take the sound ones, the texts of sent messages and the accounts
//! nobody used for long.
//!
//! [`KEEPS_ITSELF`] is what stays for good today. It may only get shorter.

use karb_core::clock::FixedClock;
use karb_core::config::Config;
use karb_server::app::build_app;
use sqlx::{AssertSqlSafe, SqlitePool};
use std::sync::Arc;

/// An odd row that is itself never taken, and holds nobody else back.
const KEEPS_ITSELF: [(&str, &str); 5] = [
    // A booking goes by its start; one without a start has no such day.
    ("booking", "null"),
    ("booking", "[]"),
    ("booking", "5"),
    ("booking", r#"{"name": "x", "phone": "09120000009"}"#),
    // Its rule reads the data, so nobody can say that its time has come.
    ("channels_thread", "{cut off"),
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
    let (mut stays, mut tried) = (Vec::new(), 0);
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
            assert!(
                swept.is_ok() && left == 0,
                "{case:?}: {swept:?}, {left} left"
            );
            let itself = format!("SELECT COUNT(*) FROM {} WHERE id = 'odd'", odd.table);
            if odd.type_ != NOT_BY_AGE && count(pool, itself).await > 0 {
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
    assert_eq!(stays, known(&KEEPS_ITSELF), "are never taken");
}

/// `karb retention-count` says what would go and takes nothing.
#[tokio::test]
async fn counting_what_would_go_removes_nothing() {
    let dir = tempfile::tempdir().unwrap();
    // No background tasks: the site's own clean-up would race the rows below.
    let config = Config::minimal(dir.path());
    let modules = karb_server::app::modules(&config);
    let state = karb_server::app::build_state(config, modules, Default::default());
    let state = state.await.unwrap();
    let pool = &state.pool;
    let defs = state.modules.retained_entities();
    let def = defs.iter().find(|d| d.type_ == "lead");
    let table = def.expect("a type with a rule").table.clone();
    let old = row(&table, "old", "{}", "2020-01-01");
    run(pool, old).await.unwrap();
    let odd = row(&table, "odd", "{cut off", "2020-01-01");
    run(pool, odd).await.unwrap();
    let told = karb_server::app::count_due(Config::minimal(dir.path())).await;
    let told = told.unwrap();
    // A request goes by its age, whatever it holds.
    assert!(told.contains("  2  records past their time"), "{told}");
    let rows = format!("SELECT COUNT(*) FROM {table}");
    assert_eq!(count(pool, rows).await, 2);
    assert!(count_folders(dir.path()).is_empty());
}

/// The folders a count has in the data folder.
fn count_folders(data_dir: &std::path::Path) -> Vec<std::path::PathBuf> {
    let entries = std::fs::read_dir(data_dir).unwrap();
    let paths = entries.map(|e| e.unwrap().path());
    let count =
        |p: &std::path::PathBuf| p.is_dir() && p.to_string_lossy().contains(".retention-count-");
    paths.filter(count).collect()
}

/// Two counts at once each have a folder of their own: neither says 0 because
/// the other took its copy away.
#[tokio::test]
async fn two_counts_at_once_both_count() {
    let dir = tempfile::tempdir().unwrap();
    let config = Config::minimal(dir.path());
    let modules = karb_server::app::modules(&config);
    let state = karb_server::app::build_state(config, modules, Default::default());
    let state = state.await.unwrap();
    let defs = state.modules.retained_entities();
    let def = defs.iter().find(|d| d.type_ == "lead");
    let table = def.expect("a type with a rule").table.clone();
    let old = row(&table, "old", "{}", "2020-01-01");
    run(&state.pool, old).await.unwrap();
    let count_due = || karb_server::app::count_due(Config::minimal(dir.path()));
    let (one, two) = tokio::join!(count_due(), count_due());
    for told in [one.unwrap(), two.unwrap()] {
        assert!(told.contains("  1  records past their time"), "{told}");
    }
    assert!(count_folders(dir.path()).is_empty());
}

/// A killed count leaves its copy: the next start of the site removes it, and
/// leaves the folder of a count that is still running.
#[tokio::test]
async fn a_start_removes_the_copy_a_killed_count_left() {
    let dir = tempfile::tempdir().unwrap();
    let (held, room) = karb_server::app::count_room(dir.path()).unwrap();
    std::fs::write(room.join("karb.db"), "people").unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = std::fs::metadata(&room).unwrap().permissions().mode();
        assert_eq!(mode & 0o777, 0o700);
    }
    let first = build_app(Config::minimal(dir.path())).await.unwrap();
    assert!(room.join("karb.db").exists(), "a running count's copy");
    drop(first);
    // Killed: nobody holds it any more.
    drop(held);
    let _second = build_app(Config::minimal(dir.path())).await.unwrap();
    assert!(count_folders(dir.path()).is_empty());
}

/// Run as another user it could leave files the site can't open: it refuses.
/// Only root can give a file away, so elsewhere there is nothing to try.
#[cfg(target_os = "linux")]
#[tokio::test]
async fn the_count_refuses_another_user_than_the_databases() {
    let dir = tempfile::tempdir().unwrap();
    let config = Config::minimal(dir.path());
    let modules = karb_server::app::modules(&config);
    let state = karb_server::app::build_state(config, modules, Default::default());
    state.await.unwrap().pool.close().await;
    let db = dir.path().join(karb_core::db::DB_FILE);
    if std::os::unix::fs::chown(db, Some(12345), None).is_err() {
        return;
    }
    let told = karb_server::app::count_due(Config::minimal(dir.path())).await;
    let told = told.unwrap_err().to_string();
    assert!(told.contains("user id 12345"), "{told}");
    assert!(count_folders(dir.path()).is_empty());
}
