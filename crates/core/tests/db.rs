use ground_core::{config::Config, db, ids};
use std::path::Path;

#[tokio::test]
async fn open_creates_db_and_runs_migrations() {
    let dir = tempfile::tempdir().unwrap();
    let pool = db::open(dir.path()).await.unwrap();
    let admins: i64 = sqlx::query_scalar("SELECT count(*) FROM roles WHERE name = 'admin'")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(admins, 1);
    let mode: String = sqlx::query_scalar("PRAGMA journal_mode")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(mode, "wal");
}

#[tokio::test]
async fn open_is_idempotent() {
    let dir = tempfile::tempdir().unwrap();
    db::open(dir.path()).await.unwrap().close().await;
    db::open(dir.path()).await.unwrap();
}

#[test]
fn config_loads_toml() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("site.toml");
    std::fs::write(
        &path,
        "data_dir=\"/tmp/x\"\nbind=\"127.0.0.1:8080\"\nbase_url=\"https://example.ir/\"\n",
    )
    .unwrap();
    let c = Config::load(&path).unwrap();
    assert_eq!(c.data_dir, Path::new("/tmp/x"));
    assert_eq!(c.bind.to_string(), "127.0.0.1:8080");
    assert_eq!(c.base_url.as_str(), "https://example.ir/");
    assert!(c.key_file.is_none());
}

#[test]
fn ids_are_v7_and_sortable() {
    let a = ids::new_id();
    std::thread::sleep(std::time::Duration::from_millis(2));
    let b = ids::new_id();
    assert_eq!(uuid::Uuid::parse_str(&a).unwrap().get_version_num(), 7);
    assert_eq!(uuid::Uuid::parse_str(&b).unwrap().get_version_num(), 7);
    assert!(a < b);
}
