//! The public site in a second language (ADR 0028, slice 2a): which
//! languages are ready, the translated page, site name and chrome, and the
//! links between them.

use crate::app::AppState;
use karb_core::settings::languages::Languages;
use karb_core::site::translatable::{apply_chrome, apply_site, chrome_fields, site_fields};
use karb_core::text::Lang;
use karb_pages::settings::{chrome::ChromeSettings, site::SiteSettings};
use karb_public::About;
use karb_site::language::{own_lang, page_row, post_row, published, ready};
use karb_site::translation::merge;

use karb_languages::dir;
pub use karb_languages::{parse, plain_slug};

/// [`karb_languages::localize`] with the words this build's modules take.
pub fn localize(prefix: &str, href: &str) -> String {
    karb_languages::localize(prefix, href, &karb_core::module::is_public_prefix)
}

pub use karb_public::Alt;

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

async fn languages(state: &AppState) -> Languages {
    state.settings.get_typed().await.unwrap_or_default()
}

/// Whether `lang` has a published post, as `site.menu` says it.
pub async fn has_translated_post(state: &AppState, lang: Lang) -> bool {
    crate::public::stored(state, Some(lang)).await.posts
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
    // The post this is about: its id, only for a published post.
    let post = match subject {
        Subject::Post(s) => post_row(&mut conn, s).await.map(|(id, _)| (s, id)),
        _ => None,
    };
    // A post written in a second language exists only there.
    let written_in = match &post {
        Some((_, id)) => own_lang(&mut conn, id).await,
        None => None,
    };
    // The ready languages this page or post is translated into.
    let asked = match (&post, &page) {
        (Some((_, id)), _) if written_in.is_none() => Some(("post", id)),
        (None, Some((s, id))) if *s != "home" => Some(("page", id)),
        _ => None,
    };
    let mut translated = vec![];
    if let Some((ty, id)) = asked {
        for &lang in ready.iter().filter(|l| **l != base) {
            if published(&mut conn, ty, id, lang).await.is_some() {
                translated.push(lang);
            }
        }
    }
    let translated = translated.as_slice();
    let about = match (&post, &page) {
        (Some((slug, _)), _) => About::Post {
            slug,
            written_in,
            translated,
        },
        _ if matches!(subject, Subject::Blog | Subject::Post(_)) => About::Blog,
        (None, Some((slug, _))) => About::Page { slug, translated },
        (None, None) => About::Elsewhere,
    };
    let made = karb_public::switcher(state.config.base_url.as_str(), base, current, ready, &about);
    (pl.alternates, pl.hreflangs) = (made.alternates, made.hreflangs);
    (pl.canonical, pl.x_default) = (made.canonical, made.x_default);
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
    let mut conn = state.pool.acquire().await.ok()?;
    let site_tr = published(&mut conn, "settings", "site", lang).await?;
    let m = merge(&site_fields(&site), &site_tr);
    apply_site(&mut site, &m.values);
    if let Some(tr) = published(&mut conn, "settings", "chrome", lang).await {
        let m = merge(&chrome_fields(&chrome), &tr);
        apply_chrome(&mut chrome, &m.values);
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
    Some(pl)
}

/// Whether `/lang/...` is the language layer's: the language is ready or was
/// live before. Otherwise `/en` is just a page slug an older site may have.
pub async fn claims(state: &AppState, lang: Lang) -> bool {
    available(state).await.1.contains(&lang) || retired(state, lang).await
}

/// [`karb_site::language::retired`], by this site's settings.
pub async fn retired(state: &AppState, lang: Lang) -> bool {
    let enabled = languages(state).await.enabled;
    karb_site::language::retired(&state.pool, &enabled, lang).await
}
