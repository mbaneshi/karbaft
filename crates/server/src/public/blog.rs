//! The routes of the home page, the pages, the blog and the theme's static files.

use super::*;
use crate::{
    app::AppState,
    language::{self},
};
use axum::{
    extract::{Path, Query, State},
    http::{HeaderMap, Method, StatusCode, Uri, header},
    response::{IntoResponse, Response},
};
use karb_core::site::Post;
use karb_visits::analytics::Visit;
use minijinja::{Value, context, value::Serde};

pub(super) async fn home(
    State(state): State<AppState>,
    Query(q): Query<PageQuery>,
    visit: Visit,
) -> Response {
    counted(&state, &visit, home_inner(&state, q).await)
}

/// Counts the view when the response is a 200, then returns it.
pub(crate) fn counted(state: &AppState, visit: &Visit, res: Response) -> Response {
    crate::api::visits::count(state, visit, res.status());
    res
}

async fn home_inner(state: &AppState, q: PageQuery) -> Response {
    let state = state.clone();
    match load_page(&state, "home").await {
        Ok(Some(page)) => {
            let form = q.form_state();
            return render_page(&state, &page, &form, false, None).await;
        }
        Ok(None) => {}
        Err(e) => return server_error(&state, "home page lookup", &e),
    }
    let (site, theme) = base_ctx(&state).await;
    match state.renderer.render("home.html", context! { site, theme }) {
        Ok(html) => ok_html(html),
        Err(e) => server_error(&state, "home.html", &e),
    }
}

pub(super) async fn page_by_slug(
    State(state): State<AppState>,
    Path(slug): Path<String>,
    Query(q): Query<PageQuery>,
    visit: Visit,
    uri: Uri,
) -> Response {
    if let Some(lang) = language::parse(&slug)
        && language::claims(&state, lang).await
    {
        let res = lang_inner(&state, lang, "home", q).await;
        return counted(&state, &visit, res);
    }
    let res = match load_page(&state, &slug).await {
        Ok(Some(page)) => {
            let form = q.form_state();
            render_page(&state, &page, &form, false, None).await
        }
        Ok(None) => not_found(&state).await,
        Err(e) => server_error(&state, "page lookup", &e),
    };
    let res = old_address_or(&state, &uri, res).await;
    counted(&state, &visit, res)
}

/// `/{lang}/{slug}`: a page in a second language. Any other two-segment
/// address is what the router's fallback has always made of it.
pub(super) async fn lang_page(
    State(state): State<AppState>,
    Path((code, slug)): Path<(String, String)>,
    Query(q): Query<PageQuery>,
    visit: Visit,
    method: Method,
    uri: Uri,
) -> Response {
    let Some(lang) = language::parse(&code) else {
        return fallback(State(state), method, uri).await;
    };
    let res = lang_inner(&state, lang, &slug, q).await;
    let res = old_address_or(&state, &uri, res).await;
    counted(&state, &visit, res)
}

async fn lang_inner(
    state: &AppState,
    lang: karb_core::text::Lang,
    slug: &str,
    q: PageQuery,
) -> Response {
    let to_base = |code: StatusCode| {
        let to = if slug == "home" {
            "/".to_owned()
        } else {
            format!("/{slug}")
        };
        (code, [(header::LOCATION, to)]).into_response()
    };
    let Some(pl) = language::for_lang(state, lang, Some(slug)).await else {
        if language::plain_slug(slug) && language::retired(state, lang).await {
            return to_base(StatusCode::MOVED_PERMANENTLY);
        }
        return not_found(state).await;
    };
    if !language::plain_slug(slug) {
        return not_found_in(state, &pl.without_head()).await;
    }
    match language::translated_page(state, lang, slug).await {
        Some(page) => {
            render_page_in(state, &page, &q.form_state(), false, None, None, false, &pl).await
        }
        // A page with no translation yet: the base page, not a dead link.
        None if matches!(load_page(state, slug).await, Ok(Some(_))) => to_base(StatusCode::FOUND),
        None => not_found_in(state, &pl.without_head()).await,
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

/// Whether the blog has anything to show (the automatic menu links to it
/// only then). If the lookup fails the link stays, as it always was.
pub(super) async fn has_published_post(state: &AppState) -> bool {
    let found: Result<bool, sqlx::Error> = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM site_post p WHERE json_extract(p.data, '$.published') = 1
            AND NOT EXISTS (SELECT 1 FROM record_language r WHERE r.target_id = p.id))",
    )
    .fetch_one(&state.pool)
    .await;
    found.unwrap_or_else(|e| {
        tracing::warn!(error = %e, "published-post lookup failed");
        true
    })
}

/// The order of `/blog` in SQL, the same as [`sort_newest`].
pub(crate) use karb_core::newest_first;

/// Rows one query of [`newest_published_on`] reads.
const NEWEST_PAGE: i64 = 64;

/// At most `limit` published posts of the base language, newest first: the
/// first `limit` of [`published_posts_on`], read without the rest (the
/// posts block shows at most 12). A stored row that does not read as a post
/// is skipped, as there, and the next one takes its place.
pub(crate) async fn newest_published_on(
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
pub(crate) async fn published_post_on(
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

async fn published_posts(state: &AppState) -> anyhow::Result<Vec<Post>> {
    let mut conn = state.pool.acquire().await?;
    published_posts_on(&mut conn).await
}

/// The published posts of the base language, newest first, on a given
/// connection (the public source `site.posts` reads them on the read-only
/// snapshot). A post written in a second language is not among them: it is
/// listed under its own language (`language::translated_posts_of`).
pub(crate) async fn published_posts_on(
    conn: &mut sqlx::SqliteConnection,
) -> anyhow::Result<Vec<Post>> {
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
pub(crate) fn sort_newest(posts: &mut [Post]) {
    posts.sort_by(|a, b| match (date_key(a), date_key(b)) {
        (Some(x), Some(y)) => y.cmp(x).then_with(|| a.slug.cmp(&b.slug)),
        (Some(_), None) => std::cmp::Ordering::Less,
        (None, Some(_)) => std::cmp::Ordering::Greater,
        (None, None) => a.slug.cmp(&b.slug),
    });
}

pub(super) async fn blog(State(state): State<AppState>, visit: Visit) -> Response {
    counted(&state, &visit, blog_inner(&state).await)
}

async fn blog_inner(state: &AppState) -> Response {
    let state = state.clone();
    let posts = match published_posts(&state).await {
        Ok(p) => p,
        Err(e) => return server_error(&state, "blog lookup", &e),
    };
    let pl = language::for_base_of(&state, language::Subject::Blog).await;
    let (site, theme) = base_ctx_in(&state, None, None, &pl).await;
    match state.renderer.render(
        "blog.html",
        context! { site, theme, posts => Value::from(Serde(&posts)) },
    ) {
        Ok(html) => ok_html(html),
        Err(e) => server_error(&state, "blog.html", &e),
    }
}

pub(super) async fn blog_post(
    State(state): State<AppState>,
    Path(slug): Path<String>,
    visit: Visit,
    uri: Uri,
) -> Response {
    let res = blog_post_inner(&state, slug).await;
    let res = old_address_or(&state, &uri, res).await;
    counted(&state, &visit, res)
}

pub(super) async fn blog_post_inner(state: &AppState, slug: String) -> Response {
    let state = state.clone();
    let found = match state.pool.acquire().await {
        Ok(mut conn) => published_post_on(&mut conn, &slug).await,
        Err(e) => Err(e.into()),
    };
    let post = match found {
        Ok(Some(p)) => p,
        Ok(None) => return not_found(&state).await,
        Err(e) => return server_error(&state, "post lookup", &e),
    };
    let pl = language::for_base_of(&state, language::Subject::Post(&slug)).await;
    let (site, theme) = base_ctx_in(&state, None, None, &pl).await;
    match state.renderer.render(
        "post.html",
        context! { site, theme, post => Value::from(Serde(&post)) },
    ) {
        Ok(html) => ok_html(html),
        Err(e) => server_error(&state, "post.html", &e),
    }
}

/// `/{lang}/blog`: the translated posts of a second language.
pub(super) async fn lang_blog(
    State(state): State<AppState>,
    Path(code): Path<String>,
    visit: Visit,
    method: Method,
    uri: Uri,
) -> Response {
    let Some(lang) = language::parse(&code) else {
        return fallback(State(state), method, uri).await;
    };
    let res = lang_blog_inner(&state, lang, None).await;
    counted(&state, &visit, res)
}

/// `/{lang}/blog/{slug}`: one translated post.
pub(super) async fn lang_blog_post(
    State(state): State<AppState>,
    Path((code, slug)): Path<(String, String)>,
    visit: Visit,
    method: Method,
    uri: Uri,
) -> Response {
    let Some(lang) = language::parse(&code) else {
        return fallback(State(state), method, uri).await;
    };
    let res = lang_blog_inner(&state, lang, Some(&slug)).await;
    let res = old_address_or(&state, &uri, res).await;
    counted(&state, &visit, res)
}

async fn lang_blog_inner(
    state: &AppState,
    lang: karb_core::text::Lang,
    slug: Option<&str>,
) -> Response {
    let subject = match slug {
        Some(s) => language::Subject::Post(s),
        None => language::Subject::Blog,
    };
    let Some(pl) = language::for_lang_of(state, lang, subject).await else {
        if language::retired(state, lang).await {
            let to = slug.map_or("/blog".to_owned(), |s| format!("/blog/{s}"));
            return (StatusCode::MOVED_PERMANENTLY, [(header::LOCATION, to)]).into_response();
        }
        return not_found(state).await;
    };
    // One post: only that slug is read and translated.
    let posts = language::translated_posts_of(state, lang, slug).await;
    let (site, theme) = base_ctx_in(state, None, None, &pl).await;
    let (template, ctx) = match slug {
        None => (
            "blog.html",
            context! { site, theme, posts => Value::from(Serde(&posts)) },
        ),
        Some(s) => match posts.into_iter().find(|p| p.slug == s) {
            Some(post) => (
                "post.html",
                context! { site, theme, post => Value::from(Serde(&post)) },
            ),
            None => return not_found_in(state, &pl.without_head()).await,
        },
    };
    match state.renderer.render(template, ctx) {
        Ok(html) => ok_html(html),
        Err(e) => server_error(state, template, &e),
    }
}

/// Theme files are cached by browsers for a day and revalidated by content
/// hash after that, so moving between pages never re-downloads the font
/// (which made the text jump from the fallback font on every click).
pub(super) async fn static_file(
    State(state): State<AppState>,
    Path(path): Path<String>,
    headers: HeaderMap,
) -> Response {
    let Some((bytes, mime)) = state.renderer.static_file(&path) else {
        return StatusCode::NOT_FOUND.into_response();
    };
    let etag = static_etag(&bytes);
    let fresh = headers
        .get(header::IF_NONE_MATCH)
        .and_then(|v| v.to_str().ok())
        .is_some_and(|v| v.split(',').any(|t| t.trim() == etag));
    let common = [
        (header::CACHE_CONTROL, STATIC_CACHE.to_owned()),
        (header::ETAG, etag),
        (header::X_CONTENT_TYPE_OPTIONS, "nosniff".to_owned()),
    ];
    if fresh {
        return (StatusCode::NOT_MODIFIED, common).into_response();
    }
    (common, [(header::CONTENT_TYPE, mime)], bytes).into_response()
}

const STATIC_CACHE: &str = "public, max-age=86400";

pub(crate) fn static_etag(bytes: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    let d = Sha256::digest(bytes);
    let hex: String = d[..12].iter().map(|b| format!("{b:02x}")).collect();
    format!("\"{hex}\"")
}

#[cfg(test)]
mod posts_bounded_tests {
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
            "a", "b", "c", "d", "e", "f", "future", "draft", "Hello", "hello", "HELLO", "كتاب",
            "کتاب", "broken", "missing", "",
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
}
