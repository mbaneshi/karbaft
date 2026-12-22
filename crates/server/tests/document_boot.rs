//! Stage 7 (#725), Review Focus 5: a site upgraded with pages and a theme
//! already saved gets one starting version for each at boot, and a second
//! boot adds none.

use karb_core::config::Config;
use karb_server::app::build_app;

async fn count(pool: &sqlx::SqlitePool, kind: &str) -> Vec<(String, i64)> {
    sqlx::query_as("SELECT id, version FROM document_version WHERE kind = ? ORDER BY id")
        .bind(kind)
        .fetch_all(pool)
        .await
        .unwrap()
}

#[tokio::test]
async fn boot_gives_old_pages_and_the_theme_one_version_once() {
    let dir = tempfile::tempdir().unwrap();
    // A site from before stage 7: rows saved, no documents.
    let pool = karb_core::db::open(dir.path()).await.unwrap();
    let now = "2026-12-01T00:00:00.000Z";
    let page = serde_json::json!({"slug": "old", "title": "قدیمی", "published": true,
        "doc": {"sections": [{"blocks": [
            {"id": "hero", "type": "hero", "props": {"title": "سلام"}}]}]}});
    sqlx::query(
        "INSERT INTO site_page (id, data, version, search_key, created_at, updated_at)
         VALUES ('old-page', ?, 6, 'قدیمی', ?, ?)",
    )
    .bind(page.to_string())
    .bind(now)
    .bind(now)
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query(
        r#"INSERT INTO settings ("group", value, version, updated_by, updated_at)
           VALUES ('theme', ?, 2, 'system', ?)"#,
    )
    .bind(serde_json::to_string(&karb_core::site::theme::ThemeSettings::default()).unwrap())
    .bind(now)
    .execute(&pool)
    .await
    .unwrap();
    pool.close().await;

    let (_app, state) = build_app(Config::minimal(dir.path())).await.unwrap();
    let pages = count(&state.pool, "page").await;
    assert!(pages.contains(&("old-page".to_owned(), 6)), "{pages:?}");
    assert_eq!(
        count(&state.pool, "settings:theme").await,
        [("theme".to_owned(), 2)]
    );
    let total: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM document_version")
        .fetch_one(&state.pool)
        .await
        .unwrap();
    drop(state);

    let (_app, again) = build_app(Config::minimal(dir.path())).await.unwrap();
    let after: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM document_version")
        .fetch_one(&again.pool)
        .await
        .unwrap();
    assert_eq!(after, total, "a second boot writes no version");
    assert_eq!(
        count(&again.pool, "page")
            .await
            .iter()
            .filter(|(id, _)| id == "old-page")
            .count(),
        1
    );
}
