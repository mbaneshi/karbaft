//! The bounded post reads give exactly what the whole-list reads gave, on
//! the same data: one post by slug, and the newest N for the posts block.
//! The same in a second language is in the server's `public/tests.rs`.

mod common;

use common::{as_json, mixed, pool, post, put};
use karb_site::Post;
use karb_site::stored::{newest_published_on, published_post_on, published_posts_on};
use serde_json::json;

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
