//! The bounded post reads in a second language give exactly what the
//! whole-list reads gave, on the same data.

mod common;

use common::{as_json, mixed, pool, post, put};
use karb_core::text::Lang;
use karb_site::Post;
use karb_site::language::{translated_newest_on, translated_posts_where};
use serde_json::json;

/// Every post of `lang` on a given connection: the reading the posts block
/// used before it read only what it shows, kept as the yardstick of its tests.
async fn translated_posts_on(conn: &mut sqlx::SqliteConnection, lang: Lang) -> Vec<Post> {
    translated_posts_where(conn, lang, None).await
}

#[tokio::test]
async fn one_post_in_a_second_language_is_the_one_the_whole_list_gave() {
    let (_d, pool) = pool().await;
    let mut slugs = mixed(&pool).await;
    // Written in English; a base post translated (published); one with a
    // translation not yet published; one with none.
    put(
        &pool,
        "e01",
        post("own-en", json!("2026-12-03T00:00:00.000Z"), true),
    )
    .await;
    sqlx::query("INSERT INTO record_language (target_id, lang) VALUES ('e01', 'en')")
        .execute(&pool)
        .await
        .unwrap();
    for (target, published) in [("p01", 1), ("p02", 0)] {
        let fields = json!({"title": {"text": "Title", "source_hash": "x"},
                            "body": {"text": "Body", "source_hash": "y"}});
        sqlx::query(
            "INSERT INTO translation (target_type, target_id, lang, data, published, updated_at, updated_by)
             VALUES ('post', ?, 'en', ?, ?, '2026-12-01T00:00:00.000Z', 'k')",
        )
        .bind(target)
        .bind(fields.to_string())
        .bind(published)
        .execute(&pool)
        .await
        .unwrap();
    }
    slugs.push("own-en".to_owned());
    let mut conn = pool.acquire().await.unwrap();
    let all = translated_posts_on(&mut conn, Lang::En).await;
    assert!(
        all.iter().any(|p| p.slug == "a" && p.title == "Title"),
        "the fixture translates"
    );
    for slug in &slugs {
        let old = all.iter().find(|p| &p.slug == slug).cloned();
        let new = translated_posts_where(&mut conn, Lang::En, Some(slug))
            .await
            .into_iter()
            .find(|p| &p.slug == slug);
        assert_eq!(as_json(&new), as_json(&old), "slug {slug:?}");
    }
}

#[tokio::test]
async fn the_newest_n_in_a_second_language_are_the_first_n_of_its_list() {
    let (_d, pool) = pool().await;
    mixed(&pool).await;
    for n in 0..150 {
        let id = format!("q{n:03}");
        put(
            &pool,
            &id,
            post(
                &format!("s{n:03}"),
                json!(format!("2026-11-{:02}", 1 + n % 28)),
                n % 10 != 3,
            ),
        )
        .await;
        // Every third written in English, every fifth translated, the rest
        // only in the base language (not shown in English).
        if n % 3 == 0 {
            sqlx::query("INSERT INTO record_language (target_id, lang) VALUES (?, 'en')")
                .bind(&id)
                .execute(&pool)
                .await
                .unwrap();
        } else if n % 5 == 0 {
            let fields = json!({"title": {"text": format!("T{n}"), "source_hash": "x"}});
            sqlx::query(
                "INSERT INTO translation (target_type, target_id, lang, data, published, updated_at, updated_by)
                 VALUES ('post', ?, 'en', ?, 1, '2026-12-01T00:00:00.000Z', 'k')",
            )
            .bind(&id)
            .bind(fields.to_string())
            .execute(&pool)
            .await
            .unwrap();
        }
    }
    let mut conn = pool.acquire().await.unwrap();
    let all = translated_posts_on(&mut conn, Lang::En).await;
    assert!(all.len() > 64, "more than one page: {}", all.len());
    for limit in [0, 1, 3, 12, 64, 65, 500] {
        let old: Vec<Post> = all.iter().take(limit).cloned().collect();
        let new = translated_newest_on(&mut conn, Lang::En, limit).await;
        assert_eq!(
            serde_json::to_value(&new).unwrap(),
            serde_json::to_value(&old).unwrap(),
            "limit {limit}"
        );
    }
}

/// Few posts in the second language among many: the block still finds
/// them, and only them, without reading the others.
#[tokio::test]
async fn a_few_translated_among_many_are_found() {
    let (_d, pool) = pool().await;
    for n in 0..150 {
        put(
            &pool,
            &format!("m{n:03}"),
            post(
                &format!("m{n:03}"),
                json!(format!("2026-10-{:02}", 1 + n % 28)),
                true,
            ),
        )
        .await;
    }
    for target in ["m010", "m140"] {
        let fields = json!({"title": {"text": "T", "source_hash": "x"}});
        sqlx::query(
            "INSERT INTO translation (target_type, target_id, lang, data, published, updated_at, updated_by)
             VALUES ('post', ?, 'en', ?, 1, '2026-12-01T00:00:00.000Z', 'k')",
        )
        .bind(target)
        .bind(fields.to_string())
        .execute(&pool)
        .await
        .unwrap();
    }
    let mut conn = pool.acquire().await.unwrap();
    let all = translated_posts_on(&mut conn, Lang::En).await;
    assert_eq!(all.len(), 2);
    let new = translated_newest_on(&mut conn, Lang::En, 3).await;
    assert_eq!(
        serde_json::to_value(&new).unwrap(),
        serde_json::to_value(&all).unwrap()
    );
}
