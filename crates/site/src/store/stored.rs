//! Every read of a stored page or post for the public side, on a connection or
//! a pool: nothing here knows the server.

use crate::{Post, newest_first};
use karb_core::site::Page;

/// The published page with this slug.
pub async fn published_page(pool: &sqlx::SqlitePool, slug: &str) -> anyhow::Result<Option<Page>> {
    let row: Option<(String,)> =
        sqlx::query_as("SELECT data FROM site_page WHERE json_extract(data, '$.slug') = ?")
            .bind(slug)
            .fetch_optional(pool)
            .await?;
    let Some((data,)) = row else { return Ok(None) };
    let v: serde_json::Value = serde_json::from_str(&data)?;
    Ok(Page::lenient(&v).filter(|p| p.published))
}

/// A stored page by id, published or not (the changeset preview of a
/// theme-only draft).
pub async fn page_by_id(pool: &sqlx::SqlitePool, id: &str) -> anyhow::Result<Option<Page>> {
    let row: Option<(String,)> = sqlx::query_as("SELECT data FROM site_page WHERE id = ?")
        .bind(id)
        .fetch_optional(pool)
        .await?;
    let Some((data,)) = row else { return Ok(None) };
    let v: serde_json::Value = serde_json::from_str(&data)?;
    Ok(Page::lenient(&v))
}

/// The business's own way to be reached, from its published pages: the
/// first phone in a contact block, else the contact page.
pub async fn contact(pool: &sqlx::SqlitePool) -> Option<String> {
    let rows: Vec<String> = sqlx::query_scalar(
        "SELECT data FROM site_page
         WHERE CASE WHEN json_valid(data) THEN json_type(data, '$.published') = 'true' ELSE 0 END
         ORDER BY created_at, id",
    )
    .fetch_all(pool)
    .await
    .unwrap_or_default();
    let pages: Vec<Page> = rows
        .iter()
        .filter_map(|d| Page::lenient(&serde_json::from_str(d).ok()?))
        .collect();
    let phone = pages
        .iter()
        .flat_map(|p| p.doc.blocks().filter(|b| b.type_ == "contact"))
        .flat_map(|b| [&b.props["mobile"], &b.props["phone"]])
        .filter_map(|v| v.as_str())
        .map(|v| {
            v.chars()
                .filter_map(|c| match c {
                    '+' => Some(c),
                    '۰'..='۹' => char::from_digit(u32::from(c) - u32::from('۰'), 10),
                    '٠'..='٩' => char::from_digit(u32::from(c) - u32::from('٠'), 10),
                    c => c.is_ascii_digit().then_some(c),
                })
                .collect::<String>()
        })
        .find(|v| !v.is_empty());
    match phone {
        Some(p) => Some(format!("tel:{p}")),
        None => pages
            .iter()
            .any(|p| p.slug == "contact")
            .then(|| "/contact".to_owned()),
    }
}

/// Valid when it starts `YYYY-MM-DD`; ISO-8601 strings then sort chronologically.
fn date_key(post: &Post) -> Option<&str> {
    let s = post.published_at.as_deref()?;
    let b = s.as_bytes();
    let ok = b.len() >= 10
        && b[..4].iter().all(u8::is_ascii_digit)
        && b[4] == b'-'
        && b[5..7].iter().all(u8::is_ascii_digit)
        && b[7] == b'-'
        && b[8..10].iter().all(u8::is_ascii_digit);
    ok.then_some(s)
}

/// Rows one query of [`newest_published_on`] reads.
const NEWEST_PAGE: i64 = 64;

/// At most `limit` published posts of the base language, newest first: the
/// first `limit` of [`published_posts_on`], read without the rest (the
/// posts block shows at most 12). A stored row that does not read as a post
/// is skipped, as there, and the next one takes its place.
pub async fn newest_published_on(
    conn: &mut sqlx::SqliteConnection,
    limit: usize,
) -> anyhow::Result<Vec<Post>> {
    let mut out = Vec::with_capacity(limit.min(16));
    let mut offset: i64 = 0;
    while out.len() < limit {
        let rows: Vec<(String,)> = sqlx::query_as(concat!(
            "SELECT data FROM (
                 SELECT p.rowid AS n, p.data,
                        json_extract(p.data, '$.published_at') AS at,
                        json_extract(p.data, '$.slug') AS slug
                 FROM site_post p
                 WHERE json_extract(p.data, '$.published') = 1
                   AND NOT EXISTS (SELECT 1 FROM record_language r WHERE r.target_id = p.id)
             )
             ORDER BY ",
            newest_first!(),
            ", n LIMIT ? OFFSET ?"
        ))
        .bind(NEWEST_PAGE)
        .bind(offset)
        .fetch_all(&mut *conn)
        .await?;
        let read = rows.len() as i64;
        offset += read;
        for (d,) in rows {
            match serde_json::from_str::<Post>(&d) {
                Ok(p) if p.published && out.len() < limit => out.push(p),
                Ok(_) => {}
                Err(e) => tracing::warn!(error = %e, "stored post unreadable; skipped"),
            }
        }
        if read < NEWEST_PAGE {
            break;
        }
    }
    Ok(out)
}

/// The published base-language post with this slug, as `/blog` lists it:
/// the first of [`published_posts_on`] whose slug is exactly `slug`, read
/// without the others.
pub async fn published_post_on(
    conn: &mut sqlx::SqliteConnection,
    slug: &str,
) -> anyhow::Result<Option<Post>> {
    let rows: Vec<(String,)> = sqlx::query_as(
        "SELECT p.data FROM site_post p
         WHERE json_extract(p.data, '$.slug') = ?
           AND NOT EXISTS (SELECT 1 FROM record_language r WHERE r.target_id = p.id)",
    )
    .bind(slug)
    .fetch_all(&mut *conn)
    .await?;
    let mut posts = parse_published(rows);
    posts.retain(|p| p.slug == slug);
    sort_newest(&mut posts);
    Ok(posts.into_iter().next())
}

fn parse_published(rows: Vec<(String,)>) -> Vec<Post> {
    rows.into_iter()
        .filter_map(|(d,)| match serde_json::from_str::<Post>(&d) {
            Ok(p) => Some(p),
            Err(e) => {
                tracing::warn!(error = %e, "stored post unreadable; skipped");
                None
            }
        })
        .filter(|p| p.published)
        .collect()
}

/// The published posts of the base language, newest first, on a given
/// connection (the public source `site.posts` reads them on the read-only
/// snapshot). A post written in a second language is not among them: it is
/// listed under its own language ([`crate::language::translated_posts_of`]).
pub async fn published_posts_on(conn: &mut sqlx::SqliteConnection) -> anyhow::Result<Vec<Post>> {
    let rows: Vec<(String,)> = sqlx::query_as(
        "SELECT p.data FROM site_post p
         WHERE NOT EXISTS (SELECT 1 FROM record_language r WHERE r.target_id = p.id)",
    )
    .fetch_all(&mut *conn)
    .await?;
    let mut posts = parse_published(rows);
    sort_newest(&mut posts);
    Ok(posts)
}

/// Newest first; missing or malformed dates last, then by slug.
pub fn sort_newest(posts: &mut [Post]) {
    posts.sort_by(|a, b| match (date_key(a), date_key(b)) {
        (Some(x), Some(y)) => y.cmp(x).then_with(|| a.slug.cmp(&b.slug)),
        (Some(_), None) => std::cmp::Ordering::Less,
        (None, Some(_)) => std::cmp::Ordering::Greater,
        (None, None) => a.slug.cmp(&b.slug),
    });
}
