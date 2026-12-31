//! `read.site()`: the four rows read at once say what the single readers say.

use karb_core::db;
use karb_core::money::Currency;
use karb_core::sdk::{Lang, Read, Site};
use karb_core::settings::{
    base_lang_in, country_in, currency_in, messages_go_out, store_country, zone_in,
};
use karb_core::types::phone::Country;
use sqlx::SqlitePool;

async fn fresh() -> (SqlitePool, tempfile::TempDir) {
    let dir = tempfile::tempdir().unwrap();
    (db::open(dir.path()).await.unwrap(), dir)
}

/// A row as given, damaged ones included.
async fn written(pool: &SqlitePool, group: &str, value: &str) {
    sqlx::query(r#"INSERT OR REPLACE INTO settings ("group", value, version) VALUES (?, ?, 1)"#)
        .bind(group)
        .bind(value)
        .execute(pool)
        .await
        .unwrap();
}

async fn site(pool: &SqlitePool) -> Site {
    Read::begin(pool).await.unwrap().site().await.unwrap()
}

async fn same_as_the_single_readers(pool: &SqlitePool) -> Site {
    let s = site(pool).await;
    let c = &mut pool.acquire().await.unwrap();
    assert_eq!(s.country().unwrap(), country_in(c).await.unwrap());
    assert_eq!(s.currency, currency_in(c).await.unwrap());
    assert_eq!(s.zone().unwrap(), zone_in(c).await.unwrap());
    assert_eq!(s.lang, base_lang_in(c).await.unwrap());
    assert_eq!(s.messages, messages_go_out(c).await.unwrap());
    s
}

#[tokio::test]
async fn with_no_row_the_site_is_iran() {
    let (pool, _dir) = fresh().await;
    let s = same_as_the_single_readers(&pool).await;
    assert_eq!(
        (
            s.country().unwrap(),
            s.currency,
            s.zone().unwrap(),
            s.lang,
            s.messages
        ),
        (
            Country::Ir,
            Currency::IRR,
            chrono_tz::Asia::Tehran,
            Lang::Fa,
            true
        )
    );
    assert_eq!(
        s.mobile("9121234567").unwrap().as_deref(),
        Some("09121234567")
    );
    assert!(s.ensure_rial().is_ok());
}

#[tokio::test]
async fn stored_rows_are_read() {
    let (pool, _dir) = fresh().await;
    store_country(&pool, Country::Pt, false).await.unwrap();
    written(&pool, "currency", r#"{"code":"EUR"}"#).await;
    written(&pool, "timezone", r#"{"name":"Europe/Lisbon"}"#).await;
    written(&pool, "languages", r#"{"base":"pt","enabled":[]}"#).await;
    let s = same_as_the_single_readers(&pool).await;
    assert_eq!(
        (s.zone().unwrap(), s.lang, s.messages),
        (chrono_tz::Europe::Lisbon, Lang::Pt, false)
    );
    assert_eq!(
        s.mobile("912345678").unwrap().as_deref(),
        Some("+351912345678")
    );
    assert!(s.ensure_rial().is_err());
}

#[tokio::test]
async fn damaged_values_are_read_as_before() {
    let (pool, _dir) = fresh().await;
    written(&pool, "currency", "not json").await;
    written(&pool, "timezone", r#"{"name":"Nowhere/Else"}"#).await;
    written(&pool, "languages", r#"{"base":"xx"}"#).await;
    same_as_the_single_readers(&pool).await;
}

#[tokio::test]
async fn a_broken_fact_fails_only_who_asks_for_it() {
    for (group, value) in [
        ("country", r#"{"code":"DE"}"#),
        ("country", "not json"),
        ("timezone", "not json"),
    ] {
        let (pool, _dir) = fresh().await;
        written(&pool, group, value).await;
        written(&pool, "languages", r#"{"base":"pt"}"#).await;
        let s = site(&pool).await;
        assert_eq!(s.lang, Lang::Pt, "{group}: {value}");
        assert_eq!(s.country().is_err(), group == "country");
        assert_eq!(s.mobile("09121234567").is_err(), group == "country");
        assert_eq!(s.zone().is_err(), group == "timezone");
    }
}
