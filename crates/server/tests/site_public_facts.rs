//! `site()` behind a built server: the address it was handed, and the same ready
//! languages the public side serves.

use karb_core::config::Config;
use karb_core::sdk::Read;
use karb_server::app::build_app;

#[tokio::test]
async fn the_site_says_its_address_and_the_languages_the_server_serves() {
    let dir = tempfile::tempdir().unwrap();
    let config = Config::minimal(dir.path());
    let address = config.base_url.to_string();
    let (_app, state) = build_app(config).await.unwrap();
    let site = async || {
        Read::begin(&state.pool)
            .await
            .unwrap()
            .site()
            .await
            .unwrap()
    };
    let run = async |sql: &str| {
        sqlx::query(sqlx::AssertSqlSafe(sql))
            .execute(&state.pool)
            .await
            .unwrap();
    };

    let s = site().await;
    assert_eq!(
        (s.address.as_deref(), s.sample),
        (Some(address.as_str()), false)
    );
    assert!(s.languages.is_empty());

    run(r#"INSERT OR REPLACE INTO settings ("group", value, version)
           VALUES ('languages', '{"base":"fa","enabled":["en","ar"]}', 1)"#)
    .await;
    run(
        r#"INSERT OR IGNORE INTO site_page (id, version, data, search_key, created_at, updated_at)
           VALUES ('h', 1, '{"slug":"home","published":true}', '', '', '')"#,
    )
    .await;
    run("INSERT INTO translation
         (target_type, target_id, lang, data, published, updated_at, updated_by)
         SELECT t.type, t.id, 'en', '{}', 1, '', ''
         FROM (SELECT 'page' AS type, id FROM site_page
               WHERE json_extract(data, '$.slug') = 'home'
               UNION ALL SELECT 'settings', 'site'
               UNION ALL SELECT 'settings', 'chrome') t")
    .await;
    let served = karb_server::language::available(&state).await.1;
    assert_eq!(served.len(), 1);
    assert_eq!(site().await.languages, served);
}
