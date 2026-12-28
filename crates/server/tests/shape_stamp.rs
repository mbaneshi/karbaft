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
    }
}
