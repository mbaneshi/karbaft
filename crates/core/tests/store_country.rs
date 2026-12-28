//! The country a site runs in, as it is copied from the config into the
//! database: the chosen one is what is stored and read, and one this program
//! does not know is refused, never read as another.

use karb_core::config::Config;
use karb_core::db;
use karb_core::settings::{country_in, messages_go_out, store_country};
use karb_core::types::phone::Country;
use sqlx::SqlitePool;

async fn site() -> (SqlitePool, tempfile::TempDir) {
    let dir = tempfile::tempdir().unwrap();
    (db::open(dir.path()).await.unwrap(), dir)
}

async fn row(pool: &SqlitePool) -> Option<String> {
    sqlx::query_scalar(r#"SELECT value FROM settings WHERE "group" = 'country'"#)
        .fetch_optional(pool)
        .await
        .unwrap()
}

/// A row as no program of ours writes it.
async fn written(pool: &SqlitePool, value: &str) {
    sqlx::query(
        r#"INSERT OR REPLACE INTO settings ("group", value, version) VALUES ('country', ?, 1)"#,
    )
    .bind(value)
    .execute(pool)
    .await
    .unwrap();
}

async fn read(pool: &SqlitePool) -> anyhow::Result<Country> {
    country_in(&mut pool.acquire().await.unwrap()).await
}

#[tokio::test]
async fn iran_stores_no_row() {
    let (pool, _dir) = site().await;
    store_country(&pool, Country::Pt, false).await.unwrap();
    store_country(&pool, Country::Ir, false).await.unwrap();
    assert_eq!(row(&pool).await, None);
    assert_eq!(read(&pool).await.unwrap(), Country::Ir);
}

#[tokio::test]
async fn portugal_stores_the_same_bytes_as_before() {
    let (pool, _dir) = site().await;
    store_country(&pool, Country::Pt, false).await.unwrap();
    assert_eq!(
        row(&pool).await.as_deref(),
        Some(r#"{"code":"PT","sms":false}"#)
    );
    assert_eq!(read(&pool).await.unwrap(), Country::Pt);
}

#[tokio::test]
async fn a_third_country_is_refused_not_read_as_iran() {
    let (pool, _dir) = site().await;
    written(&pool, r#"{"code":"DE","sms":true}"#).await;
    let said = format!("{:#}", read(&pool).await.unwrap_err());
    assert!(
        said.contains("stored country") && said.contains("`DE`"),
        "{said}"
    );
}

#[tokio::test]
async fn an_unknown_or_unreadable_country_is_refused() {
    let (pool, _dir) = site().await;
    for value in [
        r#"{"code":"pt"}"#,
        r#"{"code":""}"#,
        r#"{"sms":true}"#,
        "PT",
    ] {
        written(&pool, value).await;
        assert!(read(&pool).await.is_err(), "{value}");
    }
    written(&pool, "PT").await;
    let out = messages_go_out(&mut pool.acquire().await.unwrap()).await;
    assert!(
        !out.unwrap(),
        "a row nobody can read must not send messages"
    );
}

#[test]
fn the_config_refuses_a_country_it_does_not_know() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("karb.toml");
    let data = dir.path().display();
    std::fs::write(&file, format!("data_dir = \"{data}\"\ncountry = \"DE\"\n")).unwrap();
    let said = format!("{:#}", Config::load(&file).unwrap_err());
    assert!(said.contains("`DE`") && said.contains("`PT`"), "{said}");
}
