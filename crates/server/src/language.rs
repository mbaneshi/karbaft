//! The public site in a second language (ADR 0028, slice 2a): which
//! languages are ready, the translated page, site name and chrome, and the
//! links between them.

use crate::app::AppState;
use karb_core::settings::languages::Languages;
use karb_core::settings::site::SiteSettings;
use karb_core::site::node::for_each_block_mut;
use karb_core::site::translatable::{
    apply_chrome, apply_footer, apply_page, apply_post, apply_site, chrome_fields, footer_fields,
    merge, page_fields, post_fields, site_fields,
};
use karb_core::site::{ChromeSettings, FooterSettings, Page, Post};
use karb_core::text::Lang;
use karb_core::translation::{self, Translation};
use serde_json::Value;
use sqlx::SqliteConnection;

pub struct Alt {
    pub lang: &'static str,
    pub label: &'static str,
    pub href: String,
}

/// What a page needs to know about its language.
pub struct PageLang {
    pub lang: Lang,
    pub dir: &'static str,
    /// The other languages this page is offered in (the switcher).
    pub alternates: Vec<Alt>,
    /// `/en` for a second language, empty for the base.
    pub prefix: String,
    pub site: Option<SiteSettings>,
    pub chrome: Option<ChromeSettings>,
    pub footer: Option<FooterSettings>,
    /// `(language, absolute URL)` of this page in every ready language, the
    /// page's own canonical URL and the base language's (`x-default`). All
    /// empty on a site with one language.
    pub hreflangs: Vec<(&'static str, String)>,
    pub canonical: String,
    pub x_default: String,
}

impl PageLang {
    /// The same page language for a page that is not there: no canonical,
    /// no `hreflang`.
    pub fn without_head(self) -> PageLang {
        PageLang {
            hreflangs: vec![],
            canonical: String::new(),
            x_default: String::new(),
            ..self
        }
    }
}

fn label(lang: Lang) -> &'static str {
    match lang {
        Lang::Fa => "فارسی",
        Lang::Ar => "العربية",
        Lang::En => "English",
        Lang::Pt => "Português",
    }
}

fn dir(lang: Lang) -> &'static str {
    if matches!(lang, Lang::En | Lang::Pt) {
        "ltr"
    } else {
        "rtl"
    }
}

pub fn parse(code: &str) -> Option<Lang> {
    match code {
        "ar" => Some(Lang::Ar),
        "en" => Some(Lang::En),
        "pt" => Some(Lang::Pt),
        // Persian is a second language on a site whose base is another one.
        "fa" => Some(Lang::Fa),
        _ => None,
    }
}

async fn languages(state: &AppState) -> Languages {
    state.settings.get_typed().await.unwrap_or_default()
}

/// A link inside the site keeps the language: `/about` becomes `/en/about`.
/// Addresses the language layer does not own (files, forms, booking, payment,
/// module pages, the blog) and outside links stay as they are.
pub fn localize(prefix: &str, href: &str) -> String {
    let own = href.starts_with('/') && !href.starts_with("//") && !href.contains('\\');
    let first = href
        .trim_start_matches('/')
        .split(['/', '?', '#'])
        .next()
        .unwrap_or("");
    let kept = [
        "static",
        "media",
        "blob",
        "f",
        "v1",
        "admin",
        "blog",
        "plans",
        "privacy",
        "whats-new",
        "robots.txt",
        "sitemap.xml",
        "rss.xml",
        "healthz",
        "readyz",
        "b",
        "s",
        "u",
        "pay",
        "bazdid",
        "ar",
        "en",
        "fa",
        "pt",
    ];
    if prefix.is_empty()
        || !own
        || kept.contains(&first)
        || karb_core::module::is_public_prefix(first)
    {
        return href.to_owned();
    }
    if href == "/" {
        prefix.to_owned()
    } else {
        format!("{prefix}{href}")
    }
}

fn localize_markdown(prefix: &str, md: &str) -> String {
    let (mut out, mut rest) = (String::new(), md);
    while let Some(i) = rest.find("](/") {
        out.push_str(&rest[..i + 2]);
        let after = &rest[i + 2..];
        let end = after.find([')', ' ']).unwrap_or(after.len());
        out.push_str(&localize(prefix, &after[..end]));
        rest = &after[end..];
    }
    out + rest
}

/// Site links in a page's blocks at any depth: a hero's `cta_href`, a
/// layout button's `href` (stage 5b) and links inside Markdown.
fn localize_page(page: &mut Value, prefix: &str) {
    let Some(doc) = page.get_mut("doc") else {
        return;
    };
    for_each_block_mut(doc, &mut |b| {
        for k in ["cta_href", "href", "markdown"] {
            if let Some(v) = b["props"][k].as_str() {
                b["props"][k] = if k == "markdown" {
                    localize_markdown(prefix, v).into()
                } else {
                    localize(prefix, v).into()
                };
            }
        }
    });
}

async fn published(
    conn: &mut SqliteConnection,
    ty: &str,
    id: &str,
    lang: Lang,
) -> Option<Translation> {
    translation::get(conn, ty, id, lang)
        .await
        .ok()
        .flatten()
        .filter(|t| t.published)
}

async fn page_row(conn: &mut SqliteConnection, slug: &str) -> Option<(String, Value)> {
    let row: Option<(String, String)> =
        sqlx::query_as("SELECT id, data FROM site_page WHERE json_extract(data, '$.slug') = ?")
            .bind(slug)
            .fetch_optional(&mut *conn)
            .await
            .ok()
            .flatten();
    let (id, data) = row?;
    let v: Value = serde_json::from_str(&data).ok()?;
    (v["published"] == true).then_some((id, v))
}

/// The language a post was written in when it is not the site's base
/// language (`record_language`, ADR 0028): such a post has no base version,
/// it is listed and served only under its own language.
pub(crate) async fn own_lang(conn: &mut SqliteConnection, id: &str) -> Option<Lang> {
    let code: Option<String> =
        sqlx::query_scalar("SELECT lang FROM record_language WHERE target_id = ?")
            .bind(id)
            .fetch_optional(&mut *conn)
            .await
            .ok()
            .flatten();
    code.and_then(|c| serde_json::from_value(Value::String(c)).ok())
}

async fn post_row(conn: &mut SqliteConnection, slug: &str) -> Option<(String, Value)> {
    let row: Option<(String, String)> =
        sqlx::query_as("SELECT id, data FROM site_post WHERE json_extract(data, '$.slug') = ?")
            .bind(slug)
            .fetch_optional(&mut *conn)
            .await
            .ok()
            .flatten();
    let (id, data) = row?;
    let v: Value = serde_json::from_str(&data).ok()?;
    (v["published"] == true).then_some((id, v))
}

/// The published posts of `lang`, newest first: those written in it, as
/// written, and the base-language posts that have a published translation,
/// with the translated title and body. With `slug`, only the posts with that
/// slug (a translation keeps the slug), so one post's page reads one post.
pub async fn translated_posts_of(state: &AppState, lang: Lang, slug: Option<&str>) -> Vec<Post> {
    let Ok(mut conn) = state.pool.acquire().await else {
        return vec![];
    };
    translated_posts_where(&mut conn, lang, slug).await
}

/// Every post of `lang` on a given connection: the reading the posts block
/// used before it read only what it shows, kept as the yardstick of its tests.
#[cfg(test)]
pub(crate) async fn translated_posts_on(conn: &mut SqliteConnection, lang: Lang) -> Vec<Post> {
    translated_posts_where(conn, lang, None).await
}

pub(crate) async fn translated_posts_where(
    conn: &mut SqliteConnection,
    lang: Lang,
    slug: Option<&str>,
) -> Vec<Post> {
    let rows: Vec<(String, String, Option<String>)> = match slug {
        None => {
            sqlx::query_as(
                "SELECT p.id, p.data, r.lang FROM site_post p
                 LEFT JOIN record_language r ON r.target_id = p.id",
            )
            .fetch_all(&mut *conn)
            .await
        }
        Some(slug) => {
            sqlx::query_as(
                "SELECT p.id, p.data, r.lang FROM site_post p
                 LEFT JOIN record_language r ON r.target_id = p.id
                 WHERE json_extract(p.data, '$.slug') = ?",
            )
            .bind(slug)
            .fetch_all(&mut *conn)
            .await
        }
    }
    .unwrap_or_default();
    let prefix = format!("/{}", lang.as_str());
    let mut out = vec![];
    for (id, data, own) in rows {
        if let Some(p) = translated_row(conn, lang, &prefix, &id, &data, own.as_deref()).await {
            out.push(p);
        }
    }
    crate::public::sort_newest(&mut out);
    out
}

/// One stored post as `lang` shows it: written in it, as written; a base
/// post with a published translation, translated; `None` otherwise.
async fn translated_row(
    conn: &mut SqliteConnection,
    lang: Lang,
    prefix: &str,
    id: &str,
    data: &str,
    own: Option<&str>,
) -> Option<Post> {
    let mut v = serde_json::from_str::<Value>(data).ok()?;
    if v["published"] != true {
        return None;
    }
    match own {
        // Written in this language: shown as written.
        Some(code) if code == lang.as_str() => {}
        // Written in another second language: not this language's.
        Some(_) => return None,
        None => {
            let tr = published(conn, "post", id, lang).await?;
            let m = merge(&post_fields(&v), &tr);
            apply_post(&mut v, &m);
        }
    }
    if let Some(b) = v["body"].as_str() {
        v["body"] = localize_markdown(prefix, b).into();
    }
    serde_json::from_value::<Post>(v).ok()
}

/// At most `limit` posts of [`translated_posts_on`], newest first, read in
/// the list's order until there are enough (a translation keeps the date
/// and the slug, so the order is known before translating).
pub(crate) async fn translated_newest_on(
    conn: &mut SqliteConnection,
    lang: Lang,
    limit: usize,
) -> Vec<Post> {
    const PAGE: i64 = 64;
    let prefix = format!("/{}", lang.as_str());
    let mut out = Vec::with_capacity(limit.min(16));
    let mut offset: i64 = 0;
    while out.len() < limit {
        let rows: Vec<(String, String, Option<String>)> = sqlx::query_as(concat!(
            "SELECT id, data, lang FROM (
                 SELECT p.rowid AS n, p.id, p.data, r.lang,
                        json_extract(p.data, '$.published_at') AS at,
                        json_extract(p.data, '$.slug') AS slug
                 FROM site_post p LEFT JOIN record_language r ON r.target_id = p.id
                 WHERE json_extract(p.data, '$.published') = 1
                   AND (r.lang = ?1
                     OR (r.lang IS NULL AND EXISTS (
                           SELECT 1 FROM translation t
                           WHERE t.target_type = 'post' AND t.target_id = p.id
                             AND t.lang = ?1 AND t.published = 1)))
             )
             ORDER BY ",
            crate::public::newest_first!(),
            ", n LIMIT ?2 OFFSET ?3"
        ))
        .bind(lang.as_str())
        .bind(PAGE)
        .bind(offset)
        .fetch_all(&mut *conn)
        .await
        .unwrap_or_default();
        let read = rows.len() as i64;
        offset += read;
        for (id, data, own) in rows {
            if out.len() == limit {
                break;
            }
            if let Some(p) = translated_row(conn, lang, &prefix, &id, &data, own.as_deref()).await {
                out.push(p);
            }
        }
        if read < PAGE {
            break;
        }
    }
    out
}

/// Whether `lang` has a published post, written in it or translated into it
/// (the automatic menu links to the blog only then).
pub async fn has_translated_post(state: &AppState, lang: Lang) -> bool {
    sqlx::query_scalar::<_, i64>(
        "SELECT 1 FROM site_post p
         WHERE json_extract(p.data, '$.published') = 1
           AND (EXISTS (SELECT 1 FROM record_language r
                        WHERE r.target_id = p.id AND r.lang = ?1)
             OR (NOT EXISTS (SELECT 1 FROM record_language r WHERE r.target_id = p.id)
                 AND EXISTS (SELECT 1 FROM translation t
                             WHERE t.target_id = p.id AND t.target_type = 'post'
                               AND t.lang = ?1 AND t.published = 1)))
         LIMIT 1",
    )
    .bind(lang.as_str())
    .fetch_optional(&state.pool)
    .await
    .ok()
    .flatten()
    .is_some()
}

/// Ready means a visitor would see a whole site: the home page, the site
/// name and the menu and footer are translated and published. The chrome row
/// is required even when the chrome has no labels (it may be empty), so a
/// label added later does not take a live language down: it shows the base
/// text until it is translated.
async fn ready(conn: &mut SqliteConnection, lang: Lang) -> bool {
    let Some((home, _)) = page_row(conn, "home").await else {
        return false;
    };
    published(conn, "page", &home, lang).await.is_some()
        && published(conn, "settings", "site", lang).await.is_some()
        && published(conn, "settings", "chrome", lang).await.is_some()
}

/// The site's base language and the enabled languages that are ready. A
/// site with no second language costs one settings read.
pub async fn available(state: &AppState) -> (Lang, Vec<Lang>) {
    let l = languages(state).await;
    if l.enabled.is_empty() {
        return (l.base, vec![]);
    }
    let Ok(mut conn) = state.pool.acquire().await else {
        return (l.base, vec![]);
    };
    let mut out = vec![];
    for lang in l.enabled {
        if ready(&mut conn, lang).await {
            out.push(lang);
        }
    }
    (l.base, out)
}

pub fn plain_slug(s: &str) -> bool {
    (1..=60).contains(&s.len())
        && s.bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

/// The switcher's links and the head's `hreflang` set for `slug`, seen from
/// `current`. `slug` is `None` for anything that is not an owner page (the
/// blog, a 404): the switcher then goes to each language's home page and the
/// head carries no canonical or `hreflang`. An address that is no page of the
/// site is treated like that too.
/// What a language's links are about: an owner page, the blog index or one
/// post.
#[derive(Clone, Copy)]
pub enum Subject<'a> {
    Page(Option<&'a str>),
    Blog,
    Post(&'a str),
}

async fn links(
    state: &AppState,
    base: Lang,
    current: Lang,
    ready: &[Lang],
    subject: Subject<'_>,
) -> PageLang {
    let slug = match subject {
        Subject::Page(s) => s,
        _ => None,
    };
    let mut pl = PageLang {
        lang: current,
        dir: dir(current),
        alternates: vec![],
        prefix: if current == base {
            String::new()
        } else {
            format!("/{}", current.as_str())
        },
        site: None,
        chrome: None,
        footer: None,
        hreflangs: vec![],
        canonical: String::new(),
        x_default: String::new(),
    };
    if ready.is_empty() {
        return pl;
    }
    let Ok(mut conn) = state.pool.acquire().await else {
        return pl;
    };
    // The page this is about: its slug and id, only for a real published page.
    let page = match slug {
        Some(s) if plain_slug(s) => page_row(&mut conn, s).await.map(|(id, _)| (s, id)),
        _ => None,
    };
    let is_home = page.as_ref().is_some_and(|(s, _)| *s == "home");
    // The post this is about: its id, only for a published post.
    let post = match subject {
        Subject::Post(s) => post_row(&mut conn, s).await.map(|(id, _)| (s, id)),
        _ => None,
    };
    // A post written in a second language exists only there.
    let post_lang = match &post {
        Some((_, id)) => own_lang(&mut conn, id).await,
        None => None,
    };
    let mut all = vec![];
    for lang in std::iter::once(base).chain(ready.iter().copied()) {
        let (href, exact) = if matches!(subject, Subject::Blog | Subject::Post(_)) {
            let blog = if lang == base {
                "/blog".to_owned()
            } else {
                format!("/{}/blog", lang.as_str())
            };
            match &post {
                Some((s, _)) if post_lang.is_some() => {
                    if post_lang == Some(lang) {
                        (format!("{blog}/{s}"), true)
                    } else {
                        (blog, false)
                    }
                }
                Some((s, _)) if lang == base => (format!("{blog}/{s}"), true),
                Some((s, id)) if published(&mut conn, "post", id, lang).await.is_some() => {
                    (format!("{blog}/{s}"), true)
                }
                _ => (blog, false),
            }
        } else if lang == base {
            let h = match &page {
                Some((s, _)) if !is_home => format!("/{s}"),
                _ => "/".to_owned(),
            };
            (h, true)
        } else {
            match &page {
                Some((s, id))
                    if !is_home && published(&mut conn, "page", id, lang).await.is_some() =>
                {
                    (format!("/{}/{s}", lang.as_str()), true)
                }
                Some((_, _)) if is_home => (format!("/{}", lang.as_str()), true),
                _ => (format!("/{}", lang.as_str()), false),
            }
        };
        all.push((
            Alt {
                lang: lang.as_str(),
                label: label(lang),
                href,
            },
            exact,
        ));
    }
    if (page.is_some() || post.is_some()) && all.iter().filter(|(_, exact)| *exact).count() > 1 {
        let abs = |a: &Alt| crate::seo::url(state, a.href.trim_start_matches('/'));
        pl.hreflangs = all
            .iter()
            .filter(|(_, e)| *e)
            .map(|(a, _)| (a.lang, abs(a)))
            .collect();
        pl.canonical = all
            .iter()
            .find(|(a, _)| a.lang == current.as_str())
            .map(|(a, _)| abs(a))
            .unwrap_or_default();
        pl.x_default = abs(&all[0].0);
    }
    pl.alternates = all
        .into_iter()
        .map(|(a, _)| a)
        .filter(|a| a.lang != current.as_str())
        .collect();
    pl
}

/// The page language of a base-language page (a Persian page on a Persian
/// site): the switcher lists the ready languages.
pub async fn for_base(state: &AppState, slug: Option<&str>) -> PageLang {
    for_base_of(state, Subject::Page(slug)).await
}

/// [`for_base`] for the blog or a post too.
pub async fn for_base_of(state: &AppState, subject: Subject<'_>) -> PageLang {
    let (base, ready) = available(state).await;
    links(state, base, base, &ready, subject).await
}

/// The page language of `/lang/...`; `None` when that language is not ready
/// (not enabled, or not yet fully translated).
pub async fn for_lang(state: &AppState, lang: Lang, slug: Option<&str>) -> Option<PageLang> {
    for_lang_of(state, lang, Subject::Page(slug)).await
}

/// [`for_lang`] for the blog or a post too.
pub async fn for_lang_of(state: &AppState, lang: Lang, subject: Subject<'_>) -> Option<PageLang> {
    let (base, ready) = available(state).await;
    if !ready.contains(&lang) {
        return None;
    }
    let mut pl = links(state, base, lang, &ready, subject).await;
    // Settings reads first: no connection is held while another is taken.
    let mut chrome =
        serde_json::to_value(state.settings.get_typed::<ChromeSettings>().await.ok()?).ok()?;
    let mut site = serde_json::to_value(&*state.live.site()).ok()?;
    // Optional, unlike the chrome: a row that cannot be read leaves today's footer.
    let mut footer = state
        .settings
        .get_typed::<FooterSettings>()
        .await
        .ok()
        .and_then(|f| serde_json::to_value(f).ok());
    let mut conn = state.pool.acquire().await.ok()?;
    let site_tr = published(&mut conn, "settings", "site", lang).await?;
    let m = merge(&site_fields(&site), &site_tr);
    apply_site(&mut site, &m);
    if let Some(tr) = published(&mut conn, "settings", "chrome", lang).await {
        let m = merge(&chrome_fields(&chrome), &tr);
        apply_chrome(&mut chrome, &m);
    }
    if let Some(footer) = &mut footer {
        if let Some(tr) = published(&mut conn, "settings", "footer", lang).await {
            let m = merge(&footer_fields(footer), &tr);
            apply_footer(footer, &m);
        }
        let groups = footer.get_mut("link_groups").and_then(|g| g.as_array_mut());
        for group in groups.into_iter().flatten() {
            for item in group["links"].as_array_mut().into_iter().flatten() {
                if let Some(h) = item["href"].as_str() {
                    item["href"] = localize(&pl.prefix, h).into();
                }
            }
        }
    }
    for list in ["menu", "footer_links"] {
        for item in chrome[list].as_array_mut().into_iter().flatten() {
            if let Some(h) = item["href"].as_str() {
                item["href"] = localize(&pl.prefix, h).into();
            }
        }
    }
    if let Some(h) = chrome["header_cta_href"].as_str() {
        chrome["header_cta_href"] = localize(&pl.prefix, h).into();
    }
    pl.site = serde_json::from_value(site).ok();
    pl.chrome = serde_json::from_value(chrome).ok();
    pl.footer = footer.and_then(|f| serde_json::from_value(f).ok());
    Some(pl)
}

/// Whether `/lang/...` is the language layer's: the language is ready or was
/// live before. Otherwise `/en` is just a page slug an older site may have.
pub async fn claims(state: &AppState, lang: Lang) -> bool {
    available(state).await.1.contains(&lang) || retired(state, lang).await
}

/// A language that was switched off after it had translations: its old
/// addresses move to the base language's page.
pub async fn retired(state: &AppState, lang: Lang) -> bool {
    if languages(state).await.enabled.contains(&lang) {
        return false;
    }
    sqlx::query_scalar::<_, i64>("SELECT 1 FROM translation WHERE lang = ? LIMIT 1")
        .bind(lang.as_str())
        .fetch_optional(&state.pool)
        .await
        .ok()
        .flatten()
        .is_some()
}

/// The menu pages of a second language: the published pages that have a
/// published translation, with their translated titles.
pub async fn nav_pages(
    state: &AppState,
    lang: Lang,
    pages: &[minijinja::Value],
) -> Vec<(String, String)> {
    let Ok(mut conn) = state.pool.acquire().await else {
        return vec![];
    };
    let mut out = vec![];
    for p in pages {
        let slug = p
            .get_attr("slug")
            .ok()
            .map(|s| s.to_string())
            .unwrap_or_default();
        let Some((id, mut page)) = page_row(&mut conn, &slug).await else {
            continue;
        };
        if let Some(tr) = published(&mut conn, "page", &id, lang).await {
            let m = merge(&page_fields(&page), &tr);
            apply_page(&mut page, &m);
            out.push((slug, page["title"].as_str().unwrap_or_default().to_owned()));
        }
    }
    out
}

/// The page `slug` in `lang`: its published translation laid over the page.
/// `None` when the page is missing, unpublished or not translated.
pub async fn translated_page(state: &AppState, lang: Lang, slug: &str) -> Option<Page> {
    let mut conn = state.pool.acquire().await.ok()?;
    let (id, mut page) = page_row(&mut conn, slug).await?;
    let tr = published(&mut conn, "page", &id, lang).await?;
    let m = merge(&page_fields(&page), &tr);
    apply_page(&mut page, &m);
    localize_page(&mut page, &format!("/{}", lang.as_str()));
    Page::lenient(&page)
}
