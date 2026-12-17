//! The public site in a second language (ADR 0028, slice 2a): which
//! languages are ready, the translated page, site name and chrome, and the
//! links between them.

use crate::app::AppState;
use crate::public::lenient_page;
use karb_core::settings::languages::Languages;
use karb_core::settings::site::SiteSettings;
use karb_core::site::translatable::{
    apply_chrome, apply_page, apply_site, chrome_fields, merge, page_fields, site_fields,
};
use karb_core::site::{ChromeSettings, Page};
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
}

fn label(lang: Lang) -> &'static str {
    match lang {
        Lang::Fa => "فارسی",
        Lang::Ar => "العربية",
        Lang::En => "English",
    }
}

fn dir(lang: Lang) -> &'static str {
    if lang == Lang::En { "ltr" } else { "rtl" }
}

pub fn parse(code: &str) -> Option<Lang> {
    match code {
        "ar" => Some(Lang::Ar),
        "en" => Some(Lang::En),
        _ => None,
    }
}

async fn languages(state: &AppState) -> Languages {
    state.settings.get_typed().await.unwrap_or_default()
}

/// A link inside the site keeps the language: `/about` becomes `/en/about`.
/// Addresses the language layer does not own (files, forms, the blog) and
/// outside links stay as they are.
pub fn localize(prefix: &str, href: &str) -> String {
    let own = href.starts_with('/') && !href.starts_with("//");
    let first = href.trim_start_matches('/').split(['/', '?', '#']).next();
    let kept = [
        "static",
        "media",
        "f",
        "v1",
        "admin",
        "blog",
        "plans",
        "privacy",
        "robots.txt",
        "sitemap.xml",
        "healthz",
        "ar",
        "en",
    ];
    if prefix.is_empty() || !own || first.is_some_and(|f| kept.contains(&f)) {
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

fn localize_page(page: &mut Value, prefix: &str) {
    for s in page["doc"]["sections"].as_array_mut().into_iter().flatten() {
        for b in s["blocks"].as_array_mut().into_iter().flatten() {
            for k in ["cta_href", "markdown"] {
                if let Some(v) = b["props"][k].as_str() {
                    b["props"][k] = if k == "markdown" {
                        localize_markdown(prefix, v).into()
                    } else {
                        localize(prefix, v).into()
                    };
                }
            }
        }
    }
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

/// Ready means a visitor would see a whole site: the home page, the site
/// name and (when it has labels) the menu are translated and published.
async fn ready(state: &AppState, lang: Lang) -> bool {
    let Ok(mut conn) = state.pool.acquire().await else {
        return false;
    };
    let Some((home, _)) = page_row(&mut conn, "home").await else {
        return false;
    };
    if published(&mut conn, "page", &home, lang).await.is_none()
        || published(&mut conn, "settings", "site", lang)
            .await
            .is_none()
    {
        return false;
    }
    let chrome = state
        .settings
        .get_typed::<ChromeSettings>()
        .await
        .unwrap_or_default();
    let labels = chrome_fields(&serde_json::to_value(&chrome).unwrap_or_default());
    labels.is_empty()
        || published(&mut conn, "settings", "chrome", lang)
            .await
            .is_some()
}

/// The enabled languages that are ready, and the site's base language.
pub async fn available(state: &AppState) -> (Lang, Vec<Lang>) {
    let l = languages(state).await;
    let mut out = vec![];
    for lang in l.enabled {
        if ready(state, lang).await {
            out.push(lang);
        }
    }
    (l.base, out)
}

/// The link to `slug` (`home` or none: the home page) in `lang`.
async fn alt(state: &AppState, base: Lang, lang: Lang, slug: Option<&str>) -> Alt {
    let slug = slug.filter(|s| *s != "home");
    let href = if lang == base {
        slug.map_or("/".to_owned(), |s| format!("/{s}"))
    } else {
        let mut conn = state.pool.acquire().await.ok();
        let has = match (slug, conn.as_mut()) {
            (Some(s), Some(c)) => match page_row(c, s).await {
                Some((id, _)) => published(c, "page", &id, lang).await.is_some(),
                None => false,
            },
            _ => false,
        };
        let s = slug.filter(|_| has);
        s.map_or(format!("/{}", lang.as_str()), |s| {
            format!("/{}/{s}", lang.as_str())
        })
    };
    Alt {
        lang: lang.as_str(),
        label: label(lang),
        href,
    }
}

/// The page language of a base-language page (a Persian page on a Persian
/// site): the switcher lists the ready languages.
pub async fn for_base(state: &AppState, slug: Option<&str>) -> PageLang {
    let (base, ready) = available(state).await;
    let mut alternates = vec![];
    for lang in ready {
        alternates.push(alt(state, base, lang, slug).await);
    }
    PageLang {
        lang: base,
        dir: dir(base),
        alternates,
        prefix: String::new(),
        site: None,
        chrome: None,
    }
}

/// The page language of `/lang/...`; `None` when that language is not ready
/// (not enabled, or not yet fully translated).
pub async fn for_lang(state: &AppState, lang: Lang, slug: Option<&str>) -> Option<PageLang> {
    let (base, ready) = available(state).await;
    if !ready.contains(&lang) {
        return None;
    }
    let mut alternates = vec![alt(state, base, base, slug).await];
    for other in ready.into_iter().filter(|l| *l != lang) {
        alternates.push(alt(state, base, other, slug).await);
    }
    let prefix = format!("/{}", lang.as_str());
    let mut conn = state.pool.acquire().await.ok()?;
    let site_tr = published(&mut conn, "settings", "site", lang).await?;
    let mut site = serde_json::to_value(&*state.live.site()).ok()?;
    let m = merge(&site_fields(&site), &site_tr);
    apply_site(&mut site, &m);
    let mut chrome =
        serde_json::to_value(state.settings.get_typed::<ChromeSettings>().await.ok()?).ok()?;
    if let Some(tr) = published(&mut conn, "settings", "chrome", lang).await {
        let m = merge(&chrome_fields(&chrome), &tr);
        apply_chrome(&mut chrome, &m);
    }
    for list in ["menu", "footer_links"] {
        for item in chrome[list].as_array_mut().into_iter().flatten() {
            if let Some(h) = item["href"].as_str() {
                item["href"] = localize(&prefix, h).into();
            }
        }
    }
    Some(PageLang {
        lang,
        dir: dir(lang),
        alternates,
        prefix,
        site: serde_json::from_value(site).ok(),
        chrome: serde_json::from_value(chrome).ok(),
    })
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
    lenient_page(&page)
}
