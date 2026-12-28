//! A site's currency (ADR 0609, money per site, step M1): it is fixed when the
//! site is made, the first command with a config on a new database writes the
//! row, and after that the stored row always wins.

use karb_core::db;
use karb_core::money::Currency::{self, EUR, IRR};
use karb_core::settings::{CurrencyNote, currency_in, store_currency};
use sqlx::SqlitePool;

async fn site() -> (tempfile::TempDir, SqlitePool) {
    let dir = tempfile::tempdir().unwrap();
    let pool = db::open(dir.path()).await.unwrap();
    (dir, pool)
}

async fn read(pool: &SqlitePool) -> Currency {
    let mut conn = pool.acquire().await.unwrap();
    currency_in(&mut conn).await.unwrap()
}

async fn rows(pool: &SqlitePool) -> i64 {
    sqlx::query_scalar(r#"SELECT COUNT(*) FROM settings WHERE "group" = 'currency'"#)
        .fetch_one(pool)
        .await
        .unwrap()
}

/// A site that has been used before the row existed: it has a user.
async fn used(pool: &SqlitePool) {
    sqlx::query(
        "INSERT INTO users (id, username, password_hash, created_at) \
         VALUES ('u1', 'owner', 'x', '2026-12-01T00:00:00.000Z')",
    )
    .execute(pool)
    .await
    .unwrap();
}

#[tokio::test]
async fn a_new_site_without_the_key_is_fixed_as_rial() {
    let (_d, pool) = site().await;
    assert_eq!(read(&pool).await, IRR, "no row reads as rial");
    assert_eq!(
        store_currency(&pool, None).await.unwrap(),
        CurrencyNote::Written(IRR)
    );
    assert_eq!(read(&pool).await, IRR);
    assert_eq!(rows(&pool).await, 1);
}

#[tokio::test]
async fn a_new_site_takes_the_configs_currency_once() {
    let (_d, pool) = site().await;
    assert_eq!(
        store_currency(&pool, Some(EUR)).await.unwrap(),
        CurrencyNote::Written(EUR)
    );
    assert_eq!(read(&pool).await, EUR);
    // Every later start with the same key says nothing.
    assert_eq!(
        store_currency(&pool, Some(EUR)).await.unwrap(),
        CurrencyNote::Unchanged
    );
}

#[tokio::test]
async fn the_stored_currency_always_wins() {
    let (_d, pool) = site().await;
    store_currency(&pool, Some(EUR)).await.unwrap();
    assert_eq!(
        store_currency(&pool, Some(IRR)).await.unwrap(),
        CurrencyNote::KeptStored {
            stored: EUR,
            wanted: Some(IRR)
        }
    );
    assert_eq!(read(&pool).await, EUR);
    assert_eq!(rows(&pool).await, 1);
}

#[tokio::test]
async fn a_missing_key_keeps_a_euro_site_and_is_reported_but_never_deletes() {
    let (_d, pool) = site().await;
    store_currency(&pool, Some(EUR)).await.unwrap();
    assert_eq!(
        store_currency(&pool, None).await.unwrap(),
        CurrencyNote::KeptStored {
            stored: EUR,
            wanted: None
        }
    );
    assert_eq!(read(&pool).await, EUR);
    assert_eq!(rows(&pool).await, 1);
}

#[tokio::test]
async fn a_rial_site_needs_no_key_and_says_nothing_without_one() {
    let (_d, pool) = site().await;
    store_currency(&pool, None).await.unwrap();
    assert_eq!(
        store_currency(&pool, None).await.unwrap(),
        CurrencyNote::Unchanged
    );
    assert_eq!(
        store_currency(&pool, Some(IRR)).await.unwrap(),
        CurrencyNote::Unchanged
    );
}

#[tokio::test]
async fn a_site_from_before_the_row_stays_rial_and_gets_no_row() {
    let (_d, pool) = site().await;
    used(&pool).await;
    // Three starts with a key that asks for euro: reported each time.
    for _ in 0..3 {
        assert_eq!(
            store_currency(&pool, Some(EUR)).await.unwrap(),
            CurrencyNote::KeptStored {
                stored: IRR,
                wanted: Some(EUR)
            }
        );
        assert_eq!(read(&pool).await, IRR);
        assert_eq!(rows(&pool).await, 0, "nothing is written");
    }
}

#[tokio::test]
async fn a_site_from_before_the_row_without_a_key_says_and_writes_nothing() {
    let (_d, pool) = site().await;
    used(&pool).await;
    for wanted in [None, Some(IRR)] {
        assert_eq!(
            store_currency(&pool, wanted).await.unwrap(),
            CurrencyNote::Unchanged
        );
    }
    assert_eq!(rows(&pool).await, 0);
}
