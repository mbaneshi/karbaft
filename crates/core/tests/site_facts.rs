//! `read.site()`: the four rows read at once say what the single readers say.

use karb_core::money::Currency;
use karb_core::sdk::{Lang, Read, Site};
use karb_core::settings::{
    base_lang_in, country_in, currency_in, messages_go_out, store_country, zone_in,
};
use karb_core::types::phone::Country;
use karb_core::{db, hand_over};
use karb_pages::settings::site::SiteSettings;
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

async fn publish(pool: &SqlitePool, target_type: &str, target_id: &str, lang: &str, on: bool) {
    sqlx::query(
        "INSERT OR REPLACE INTO translation
         (target_type, target_id, lang, data, published, updated_at, updated_by)
         VALUES (?, ?, ?, '{}', ?, '', '')",
    )
    .bind(target_type)
    .bind(target_id)
    .bind(lang)
    .bind(on)
    .execute(pool)
    .await
    .unwrap();
}

#[tokio::test]
async fn name_address_sample_and_ready_languages() {
    let (pool, _dir) = fresh().await;
    let (other, _other_dir) = fresh().await;
    let s = site(&pool).await;
    assert_eq!((s.name, s.address, s.sample), (None, None, false));
    assert!(s.languages.is_empty());

    let unwritten = serde_json::json!({"name": SiteSettings::default().name}).to_string();
    for name in [r#"{"name":"  "}"#, &unwritten, "broken"] {
        written(&pool, "site", name).await;
        assert_eq!(site(&pool).await.name, None, "{name}");
    }
    written(&pool, "site", r#"{"name":" Shop "}"#).await;
    hand_over(&pool, "https://shop.example/", true)
        .await
        .unwrap();
    let s = site(&pool).await;
    assert_eq!(s.name.as_deref(), Some("Shop"));
    assert_eq!(s.address.as_deref(), Some("https://shop.example/"));
    assert!(s.sample);
    assert_eq!(site(&other).await.address, None, "another site's address");

    written(&pool, "languages", r#"{"base":"fa","enabled":["en","ar"]}"#).await;
    sqlx::query(
        "INSERT INTO site_page (id, version, data, search_key, created_at, updated_at)
                 VALUES ('h', 1, '{\"slug\":\"home\",\"published\":true}', '', '', '')",
    )
    .execute(&pool)
    .await
    .unwrap();
    for lang in ["en", "ar"] {
        publish(&pool, "page", "h", lang, true).await;
        publish(&pool, "settings", "site", lang, true).await;
        publish(&pool, "settings", "chrome", lang, lang == "en").await;
    }
    assert_eq!(site(&pool).await.languages, [Lang::En]);
}

/// A base language nobody knows, or translations that cannot be read: the site
/// has no second language then, and the other facts are still told.
#[tokio::test]
async fn what_cannot_be_read_of_the_languages_leaves_none() {
    let (pool, _dir) = fresh().await;
    written(&pool, "languages", r#"{"base":"fa","enabled":["en"]}"#).await;
    written(&pool, "currency", r#"{"code":"EUR"}"#).await;
    sqlx::query(
        r#"INSERT INTO site_page (id, version, data, search_key, created_at, updated_at)
           VALUES ('h1', 1, '{"slug":"home","published":true}', '', '', '')"#,
    )
    .execute(&pool)
    .await
    .unwrap();
    for (target_type, id) in [("page", "h1"), ("settings", "site"), ("settings", "chrome")] {
        publish(&pool, target_type, id, "en", true).await;
    }
    assert_eq!(site(&pool).await.languages, [Lang::En]);

    written(&pool, "languages", r#"{"base":"xx","enabled":["en"]}"#).await;
    let s = site(&pool).await;
    assert_eq!((s.lang, s.languages), (Lang::Fa, vec![]));

    written(&pool, "languages", r#"{"base":"fa","enabled":["en"]}"#).await;
    sqlx::query("ALTER TABLE translation RENAME TO gone")
        .execute(&pool)
        .await
        .unwrap();
    let s = site(&pool).await;
    assert_eq!((s.currency, s.languages), (Currency::EUR, vec![]));
}

/// The kernel reads one field of the pages program's `site` group, the name:
/// the two agree on it and on nothing else.
#[tokio::test]
async fn the_name_of_the_site_group_as_the_program_stores_it_is_read() {
    let (pool, _dir) = fresh().await;
    let stored = SiteSettings {
        name: "Shop".into(),
        ..SiteSettings::default()
    };
    written(&pool, "site", &serde_json::to_string(&stored).unwrap()).await;
    assert_eq!(site(&pool).await.name.as_deref(), Some("Shop"));
}
