//! The bounded post reads give exactly what the whole-list reads gave, on
//! the same data: one post by slug (base language and a second language),
//! and the newest N for the posts block.

use crate::language::{translated_newest_on, translated_posts_on, translated_posts_where};
use crate::public::{newest_published_on, published_post_on, published_posts_on};
use karb_core::config::Config;
use karb_core::module::{Capabilities, Module};
use karb_core::site::{Post, SiteModule};
use karb_core::text::Lang;
use serde_json::{Value, json};
use sqlx::SqlitePool;

async fn pool() -> (tempfile::TempDir, SqlitePool) {
    let dir = tempfile::tempdir().unwrap();
    let modules: Vec<Box<dyn Module>> = vec![Box::new(SiteModule)];
    let state = crate::app::build_state(
        Config::minimal(dir.path()),
        modules,
        Capabilities::default(),
    )
    .await
    .unwrap();
    (dir, state.pool.clone())
}

async fn put(pool: &SqlitePool, id: &str, data: Value) {
    sqlx::query(
        "INSERT INTO site_post (id, data, version, search_key, created_at, updated_at)
         VALUES (?, ?, 1, '', '2026-12-01T00:00:00.000Z', '2026-12-01T00:00:00.000Z')",
    )
    .bind(id)
    .bind(data.to_string())
    .execute(pool)
    .await
    .unwrap();
}

fn post(slug: &str, at: Value, published: bool) -> Value {
    json!({"slug": slug, "title": format!("عنوان {slug}"), "body": format!("متن {slug}"),
           "published": published, "published_at": at})
}

/// Posts that test the order and the lookups: equal dates, a bare day, an
/// invalid, empty and missing date, a future date, a draft, slugs that
/// differ in case and in Arabic and Persian letters, and a row that does
/// not read as a post. (Two posts cannot share a slug: the table's unique
/// index refuses it.)
async fn mixed(pool: &SqlitePool) -> Vec<String> {
    let rows = [
        ("p01", post("a", json!("2026-12-10T08:00:00.000Z"), true)),
        ("p02", post("b", json!("2026-12-10T08:00:00.000Z"), true)),
        ("p03", post("c", json!("2026-12-09"), true)),
        ("p04", post("d", json!("soon"), true)),
        ("p05", post("e", json!(""), true)),
        ("p06", post("f", Value::Null, true)),
        (
            "p07",
            post("future", json!("2099-01-01T00:00:00.000Z"), true),
        ),
        (
            "p08",
            post("draft", json!("2026-12-11T00:00:00.000Z"), false),
        ),
        (
            "p09",
            post("Hello", json!("2026-12-08T00:00:00.000Z"), true),
        ),
        (
            "p10",
            post("hello", json!("2026-12-07T00:00:00.000Z"), true),
        ),
        ("p11", post("كتاب", json!("2026-12-06T00:00:00.000Z"), true)),
        ("p12", post("کتاب", json!("2026-12-05T00:00:00.000Z"), true)),
        ("p15", json!({"slug": "broken", "published": true})),
    ];
    for (id, data) in rows {
        put(pool, id, data).await;
    }
    [
        "a", "b", "c", "d", "e", "f", "future", "draft", "Hello", "hello", "HELLO", "كتاب", "کتاب",
        "broken", "missing", "",
    ]
    .map(str::to_owned)
    .to_vec()
}

fn as_json(p: &Option<Post>) -> Value {
    serde_json::to_value(p).unwrap()
}

#[tokio::test]
async fn one_post_by_slug_is_the_one_the_whole_list_gave() {
    let (_d, pool) = pool().await;
    let slugs = mixed(&pool).await;
    let mut conn = pool.acquire().await.unwrap();
    let all = published_posts_on(&mut conn).await.unwrap();
    for slug in &slugs {
        let old = all.iter().find(|p| &p.slug == slug).cloned();
        let new = published_post_on(&mut conn, slug).await.unwrap();
        assert_eq!(as_json(&new), as_json(&old), "slug {slug:?}");
    }
}

#[tokio::test]
async fn the_newest_n_are_the_first_n_of_the_whole_list() {
    let (_d, pool) = pool().await;
    mixed(&pool).await;
    // More than one page of rows, with drafts and unreadable rows between.
    for n in 0..150 {
        let id = format!("q{n:03}");
        let data = match n % 10 {
            3 => post(
                &format!("draft{n}"),
                json!("2026-11-01T00:00:00.000Z"),
                false,
            ),
            7 => json!({"slug": format!("bad{n}"), "published": true}),
            _ => post(
                &format!("s{n:03}"),
                json!(format!("2026-11-{:02}", 1 + n % 28)),
                true,
            ),
        };
        put(&pool, &id, data).await;
    }
    let mut conn = pool.acquire().await.unwrap();
    let all = published_posts_on(&mut conn).await.unwrap();
    for limit in [0, 1, 2, 3, 5, 12, 63, 64, 65, 130, 500] {
        let old: Vec<Post> = all.iter().take(limit).cloned().collect();
        let new = newest_published_on(&mut conn, limit).await.unwrap();
        assert_eq!(
            serde_json::to_value(&new).unwrap(),
            serde_json::to_value(&old).unwrap(),
            "limit {limit}"
        );
    }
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
