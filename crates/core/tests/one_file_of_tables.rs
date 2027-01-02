//! The kernel's tables stand in one file until the lock (step 13 of
//! `docs/foundation/PROGRESS.md`), and a program that carries it opens no
//! database made from another text: it says so and touches nothing.

use karb_core::db;
use sqlx::SqlitePool;
use sqlx::sqlite::SqliteConnectOptions;
use std::path::Path;

#[test]
fn one_file_makes_them() {
    let made: Vec<_> = db::MIGRATOR.iter().map(|m| m.version).collect();
    assert_eq!(
        made.len(),
        1,
        "{made:?}: until the lock a changed or new kernel table is written into the one file"
    );
}

/// The site's database, as a plain file: nothing is made or checked.
async fn raw(dir: &Path) -> SqlitePool {
    let options = SqliteConnectOptions::new().filename(dir.join(db::DB_FILE));
    SqlitePool::connect_with(options).await.unwrap()
}

#[tokio::test]
async fn a_database_of_another_text_is_not_opened() {
    for (made_by, sql) in [
        (
            "an older program, from its forty files",
            "UPDATE _sqlx_migrations SET version = 1",
        ),
        (
            "an earlier text of this file",
            "UPDATE _sqlx_migrations SET checksum = x'00'",
        ),
    ] {
        let dir = tempfile::tempdir().unwrap();
        db::open(dir.path()).await.unwrap().close().await;
        // The same program opens it again.
        db::open(dir.path()).await.unwrap().close().await;

        let pool = raw(dir.path()).await;
        sqlx::query(sql).execute(&pool).await.unwrap();
        let rows = "SELECT group_concat(version || ':' || hex(checksum)) FROM _sqlx_migrations";
        let before: String = sqlx::query_scalar(rows).fetch_one(&pool).await.unwrap();
        pool.close().await;

        assert!(db::open(dir.path()).await.is_err(), "made by {made_by}");

        let pool = raw(dir.path()).await;
        let after: String = sqlx::query_scalar(rows).fetch_one(&pool).await.unwrap();
        assert_eq!(before, after, "made by {made_by}");
        pool.close().await;
    }
}
