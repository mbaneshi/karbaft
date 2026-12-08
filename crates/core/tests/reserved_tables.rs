//! H0-16: no migration may create a table under a reserved name. The list
//! lives in `ground_core::reserved`.

use ground_core::{db, reserved};

#[test]
fn no_migration_creates_a_reserved_table() {
    let mut bad = Vec::new();
    let mut seen = 0;
    for m in db::MIGRATOR.iter() {
        for t in reserved::tables_created_by(m.sql.as_str()) {
            seen += 1;
            if let Err(why) = reserved::check_table(&t) {
                bad.push(format!(
                    "migration {} ({}): {why}",
                    m.version, m.description
                ));
            }
        }
    }
    assert!(
        seen > 10,
        "the scanner found only {seen} tables: it is broken"
    );
    assert!(bad.is_empty(), "reserved table names:\n{}", bad.join("\n"));
}

/// Belt and braces: the real schema, after every migration, has no
/// surprise table either (a table made some way the scanner cannot see).
#[tokio::test]
async fn the_migrated_schema_has_no_reserved_table() {
    let dir = tempfile::tempdir().unwrap();
    let pool = db::open(dir.path()).await.unwrap();
    let names: Vec<String> =
        sqlx::query_scalar("SELECT name FROM sqlite_master WHERE type = 'table'")
            .fetch_all(&pool)
            .await
            .unwrap();
    let bad: Vec<String> = names
        .iter()
        .filter(|n| !n.starts_with("sqlite_") && !n.starts_with("_sqlx_migrations"))
        .filter_map(|n| reserved::check_table(n).err())
        .collect();
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}
