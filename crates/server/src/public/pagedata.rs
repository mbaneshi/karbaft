//! The published pages and the not-found page.

use super::*;

pub(crate) async fn not_found(state: &AppState) -> Response {
    not_found_in(state, &language::for_base(state, None).await).await
}

pub(super) async fn not_found_in(state: &AppState, pl: &PageLang) -> Response {
    let (site, theme) = base_ctx_in(state, None, None, pl).await;
    match state
        .renderer
        .render("not_found.html", context! { site, theme })
    {
        Ok(html) => (StatusCode::NOT_FOUND, Html(html)).into_response(),
        Err(e) => server_error(state, "not_found.html", &e),
    }
}

/// Published pages for the site menu (`site.nav_pages`): every page but the
/// home page and the privacy notice (which the footer links), oldest first.
///
/// This runs for every public page, the 404 page included, so the database
/// picks the slug, title and published flag out of each row. Loading the
/// pages whole here made a site with long pages parse all of its content
/// (tens of megabytes) for every visitor. The rules are those of
/// `Page::lenient`: a slug that is text, a title that is text or else empty,
/// published only when it is `true`; a row that is not JSON is skipped.
pub(crate) async fn nav_pages(state: &AppState) -> Vec<Value> {
    menu_pages(published_pages(state).await)
}

pub(super) fn menu_pages(published: Vec<(String, String)>) -> Vec<Value> {
    published
        .into_iter()
        .filter(|(slug, _)| slug != "home" && slug != "privacy")
        .map(|(slug, title)| context! { slug => slug, title => title })
        .collect()
}

/// Whether the privacy notice is published, so a link to it leads somewhere.
pub(super) async fn privacy_published(state: &AppState) -> bool {
    sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM site_page
         WHERE CASE WHEN json_valid(data)
                    THEN json_extract(data, '$.slug') = 'privacy'
                         AND json_type(data, '$.published') = 'true'
                    ELSE 0 END)",
    )
    .fetch_one(&state.pool)
    .await
    .unwrap_or(false)
}

/// The business's own way to be reached, from its published pages: the
/// first phone in a contact block, else the contact page.
pub(crate) async fn business_contact(state: &AppState) -> Option<String> {
    let rows: Vec<String> = sqlx::query_scalar(
        "SELECT data FROM site_page
         WHERE CASE WHEN json_valid(data) THEN json_type(data, '$.published') = 'true' ELSE 0 END
         ORDER BY created_at, id",
    )
    .fetch_all(&state.pool)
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

/// Every published page, `(slug, title)`, oldest first.
pub(super) async fn published_pages(state: &AppState) -> Vec<(String, String)> {
    let rows: Vec<(String, String)> = match sqlx::query_as(
        "SELECT json_extract(data, '$.slug'),
                CASE WHEN json_type(data, '$.title') = 'text'
                     THEN json_extract(data, '$.title') ELSE '' END
         FROM site_page
         WHERE CASE WHEN json_valid(data)
                    THEN json_type(data, '$.slug') = 'text'
                         AND json_type(data, '$.published') = 'true'
                    ELSE 0 END
         ORDER BY created_at, id",
    )
    .fetch_all(&state.pool)
    .await
    {
        Ok(rows) => rows,
        Err(e) => {
            tracing::warn!(error = %e, "menu pages failed to load");
            return Vec::new();
        }
    };
    rows
}

pub(crate) async fn load_page(state: &AppState, slug: &str) -> anyhow::Result<Option<Page>> {
    let row: Option<(String,)> =
        sqlx::query_as("SELECT data FROM site_page WHERE json_extract(data, '$.slug') = ?")
            .bind(slug)
            .fetch_optional(&state.pool)
            .await?;
    let Some((data,)) = row else { return Ok(None) };
    let v: serde_json::Value = serde_json::from_str(&data)?;
    Ok(Page::lenient(&v).filter(|p| p.published))
}

/// A stored page by id, published or not (the changeset preview of a
/// theme-only draft).
pub(crate) async fn load_page_by_id(state: &AppState, id: &str) -> anyhow::Result<Option<Page>> {
    let row: Option<(String,)> = sqlx::query_as("SELECT data FROM site_page WHERE id = ?")
        .bind(id)
        .fetch_optional(&state.pool)
        .await?;
    let Some((data,)) = row else { return Ok(None) };
    let v: serde_json::Value = serde_json::from_str(&data)?;
    Ok(Page::lenient(&v))
}

/// How long a source's read may take before its block is skipped.
pub(crate) const SOURCE_READ_LIMIT: std::time::Duration = std::time::Duration::from_secs(2);
