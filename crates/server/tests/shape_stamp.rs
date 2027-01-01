//! The stamp of a record's shape, on a site's own tables.

use karb_core::config::Config;
use karb_server::app::build_app;

/// A stamp never outlives a write of the record's data, whoever writes it and
/// however: the statements here know nothing of stamps.
#[tokio::test]
async fn no_write_of_a_record_leaves_its_stamp() {
    let dir = tempfile::tempdir().unwrap();
    let (_, state) = build_app(Config::minimal(dir.path())).await.unwrap();
    let pool = &state.pool;
    for case in [
        "UPDATE site_page SET data = data, version = version + 1 WHERE id = 'a'",
        "UPDATE site_page SET data = json_set(data, '$.status', 'won') WHERE id = 'a'",
        "DELETE FROM site_page WHERE id = 'a'",
        "INSERT INTO site_page (id, data, version, search_key, created_at, updated_at)
         VALUES ('a', '{}', 1, '', '', '') ON CONFLICT(id) DO UPDATE SET data = excluded.data",
        "INSERT OR REPLACE INTO site_page SELECT * FROM site_page WHERE id = 'a'",
        "UPDATE OR REPLACE site_page SET id = 'a' WHERE id = 'b'",
    ] {
        sqlx::query("DELETE FROM site_page")
            .execute(pool)
            .await
            .unwrap();
        for id in ["a", "b"] {
            sqlx::query(
                "INSERT INTO site_page (id, data, version, search_key, created_at, updated_at)
                 VALUES (?, '{}', 1, '', '', '')",
            )
            .bind(id)
            .execute(pool)
            .await
            .unwrap();
            sqlx::query("INSERT OR REPLACE INTO record_shape VALUES ('page', ?, 1)")
                .bind(id)
                .execute(pool)
                .await
                .unwrap();
        }
        let shape = async |id| karb_core::shape_stamp::shape_of(pool, "page", id).await;
        assert_eq!(shape("a").await.unwrap(), 1);
        sqlx::query(case).execute(pool).await.unwrap();
        assert_eq!(shape("a").await.unwrap(), 0, "{case}");
        // The move onto 'a' also leaves nothing under the id it came from.
        let left = u32::from(!case.starts_with("UPDATE OR REPLACE"));
        assert_eq!(shape("b").await.unwrap(), left, "{case}");
    }
}

/// A stamp is written after the record's data, in the same transaction:
/// written before it, the write of the data removes it.
#[tokio::test]
async fn a_stamp_written_before_the_data_does_not_stay() {
    let dir = tempfile::tempdir().unwrap();
    let (_, state) = build_app(Config::minimal(dir.path())).await.unwrap();
    let pool = &state.pool;
    let data = "INSERT OR REPLACE INTO site_page
         (id, data, version, search_key, created_at, updated_at)
         VALUES ('a', '{}', 1, '', '', '')";
    let stamp = "INSERT OR REPLACE INTO record_shape VALUES ('page', 'a', 2)";
    for (first, second, left) in [(stamp, data, 0), (data, stamp, 2)] {
        let mut tx = pool.begin().await.unwrap();
        sqlx::query(first).execute(&mut *tx).await.unwrap();
        sqlx::query(second).execute(&mut *tx).await.unwrap();
        tx.commit().await.unwrap();
        let shape = karb_core::shape_stamp::shape_of(pool, "page", "a").await;
        assert_eq!(shape.unwrap(), left, "{first}");
    }
}

/// A site from before the stamps, or one that got only some of the triggers,
/// has them all after a start.
#[tokio::test]
async fn a_start_makes_the_triggers_that_are_missing() {
    let dir = tempfile::tempdir().unwrap();
    let names = async |pool| -> Vec<String> {
        sqlx::query_scalar(
            "SELECT name FROM sqlite_master WHERE type = 'trigger' AND name GLOB '*_shape_*_1'
             ORDER BY name",
        )
        .fetch_all(pool)
        .await
        .unwrap()
    };
    let (_, state) = build_app(Config::minimal(dir.path())).await.unwrap();
    let all = names(&state.pool).await;
    let modules = state.modules.list();
    let types = modules.as_array().unwrap().iter();
    let types = types.map(|m| m["entities"].as_array().unwrap().len());
    assert_eq!(all.len(), 3 * types.sum::<usize>(), "three per record type");
    assert!(all.len() > 4);
    for left in [0, 4] {
        for name in &all[left..] {
            sqlx::query(sqlx::AssertSqlSafe(format!(
                "DROP TRIGGER IF EXISTS {name}"
            )))
            .execute(&state.pool)
            .await
            .unwrap();
        }
        assert_eq!(names(&state.pool).await, all[..left]);
        let _again = build_app(Config::minimal(dir.path())).await.unwrap();
        assert_eq!(names(&state.pool).await, all, "{left} were left");
    }
}

/// The table was dropped by hand and the triggers stayed: every write of a
/// record fails then, a module's own at the start too. A start makes it again.
#[tokio::test]
async fn a_start_makes_the_table_again_when_only_the_triggers_are_left() {
    let dir = tempfile::tempdir().unwrap();
    let (_, state) = build_app(Config::minimal(dir.path())).await.unwrap();
    sqlx::query("DROP TABLE record_shape")
        .execute(&state.pool)
        .await
        .unwrap();
    let _again = build_app(Config::minimal(dir.path())).await.unwrap();
    let shape = karb_core::shape_stamp::shape_of(&state.pool, "page", "a").await;
    assert_eq!(shape.unwrap(), 0);
}
