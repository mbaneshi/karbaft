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
        "UPDATE leads_lead SET data = data, version = version + 1 WHERE id = 'a'",
        "UPDATE leads_lead SET data = json_set(data, '$.status', 'won') WHERE id = 'a'",
        "DELETE FROM leads_lead WHERE id = 'a'",
        "INSERT INTO leads_lead (id, data, version, search_key, created_at, updated_at)
         VALUES ('a', '{}', 1, '', '', '') ON CONFLICT(id) DO UPDATE SET data = excluded.data",
        "INSERT OR REPLACE INTO leads_lead SELECT * FROM leads_lead WHERE id = 'a'",
        "UPDATE OR REPLACE leads_lead SET id = 'a' WHERE id = 'b'",
    ] {
        sqlx::query("DELETE FROM leads_lead")
            .execute(pool)
            .await
            .unwrap();
        for id in ["a", "b"] {
            sqlx::query(
                "INSERT INTO leads_lead (id, data, version, search_key, created_at, updated_at)
                 VALUES (?, '{}', 1, '', '', '')",
            )
            .bind(id)
            .execute(pool)
            .await
            .unwrap();
            sqlx::query("INSERT OR REPLACE INTO record_shape VALUES ('lead', ?, 1)")
                .bind(id)
                .execute(pool)
                .await
                .unwrap();
        }
        let shape = async |id| karb_core::shape_stamp::shape_of(pool, "lead", id).await;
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
    let data = "INSERT OR REPLACE INTO leads_lead
         (id, data, version, search_key, created_at, updated_at)
         VALUES ('a', '{}', 1, '', '', '')";
    let stamp = "INSERT OR REPLACE INTO record_shape VALUES ('lead', 'a', 2)";
    for (first, second, left) in [(stamp, data, 0), (data, stamp, 2)] {
        let mut tx = pool.begin().await.unwrap();
        sqlx::query(first).execute(&mut *tx).await.unwrap();
        sqlx::query(second).execute(&mut *tx).await.unwrap();
        tx.commit().await.unwrap();
        let shape = karb_core::shape_stamp::shape_of(pool, "lead", "a").await;
        assert_eq!(shape.unwrap(), left, "{first}");
    }
}
