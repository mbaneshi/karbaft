//! The links from a page to itself in the other languages, and the addresses
//! its head names, from what the host read about it.

use crate::url;
use karb_core::sdk::Lang;
use karb_languages::label;

pub struct Alt {
    pub lang: &'static str,
    pub label: &'static str,
    pub href: String,
}

/// What the links are about. `translated`: the ready languages it has a
/// published translation in.
pub enum About<'a> {
    /// No page of the owner's: each language's home page.
    Elsewhere,
    Page {
        slug: &'a str,
        translated: &'a [Lang],
    },
    Blog,
    /// A published post; `written_in` a second language it has no other.
    Post {
        slug: &'a str,
        written_in: Option<Lang>,
        translated: &'a [Lang],
    },
}

pub struct Switcher {
    /// The other languages this page is offered in.
    pub alternates: Vec<Alt>,
    /// `(language, absolute URL)` of this page in every language that has it,
    /// its own canonical URL and the base language's (`x-default`). All empty
    /// unless a page or a post is there in two languages.
    pub hreflangs: Vec<(&'static str, String)>,
    pub canonical: String,
    pub x_default: String,
}

/// The address in `lang`, and whether it is this thing or only stands for it.
fn address(base: Lang, lang: Lang, about: &About) -> (String, bool) {
    let prefix = match lang == base {
        true => String::new(),
        false => format!("/{}", lang.as_str()),
    };
    let root = |prefix: String| match prefix.is_empty() {
        true => "/".to_owned(),
        false => prefix,
    };
    match *about {
        About::Elsewhere => (root(prefix), lang == base),
        About::Page { slug: "home", .. } => (root(prefix), true),
        About::Page { slug, translated } => match lang == base || translated.contains(&lang) {
            true => (format!("{prefix}/{slug}"), true),
            false => (root(prefix), false),
        },
        About::Blog => (format!("{prefix}/blog"), false),
        About::Post {
            slug,
            written_in,
            translated,
        } => {
            let there = match written_in {
                Some(own) => own == lang,
                None => lang == base || translated.contains(&lang),
            };
            match there {
                true => (format!("{prefix}/blog/{slug}"), true),
                false => (format!("{prefix}/blog"), false),
            }
        }
    }
}

/// `ready`: the second languages a visitor can read the whole site in.
pub fn switcher(
    base_url: &str,
    base: Lang,
    current: Lang,
    ready: &[Lang],
    about: &About,
) -> Switcher {
    let all: Vec<(Alt, bool)> = std::iter::once(base)
        .chain(ready.iter().copied())
        .map(|lang| {
            let (href, exact) = address(base, lang, about);
            let alt = Alt {
                lang: lang.as_str(),
                label: label(lang),
                href,
            };
            (alt, exact)
        })
        .collect();
    let (mut hreflangs, mut canonical, mut x_default) = (vec![], String::new(), String::new());
    let named = matches!(about, About::Page { .. } | About::Post { .. });
    if named && all.iter().filter(|(_, exact)| *exact).count() > 1 {
        let abs = |a: &Alt| url(base_url, a.href.trim_start_matches('/'));
        hreflangs = all
            .iter()
            .filter(|(_, exact)| *exact)
            .map(|(a, _)| (a.lang, abs(a)))
            .collect();
        canonical = all
            .iter()
            .find(|(a, _)| a.lang == current.as_str())
            .map(|(a, _)| abs(a))
            .unwrap_or_default();
        x_default = abs(&all[0].0);
    }
    let alternates = all
        .into_iter()
        .map(|(a, _)| a)
        .filter(|a| a.lang != current.as_str())
        .collect();
    Switcher {
        alternates,
        hreflangs,
        canonical,
        x_default,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn said(about: &About, current: Lang) -> (Vec<String>, Vec<String>, String) {
        let ready = [Lang::En, Lang::Pt];
        let s = switcher("https://x.test", Lang::Fa, current, &ready, about);
        let hrefs = s.alternates.into_iter().map(|a| a.href).collect();
        let named = s.hreflangs.into_iter().map(|(_, u)| u).collect();
        (hrefs, named, s.canonical)
    }

    #[test]
    fn a_page_leads_to_itself_where_it_is_translated() {
        let page = About::Page {
            slug: "about",
            translated: &[Lang::En],
        };
        let (hrefs, named, canonical) = said(&page, Lang::En);
        assert_eq!(hrefs, ["/about", "/pt"]);
        assert_eq!(named, ["https://x.test/about", "https://x.test/en/about"]);
        assert_eq!(canonical, "https://x.test/en/about");
    }

    #[test]
    fn what_is_no_page_names_no_address() {
        let (hrefs, named, canonical) = said(&About::Elsewhere, Lang::Fa);
        assert_eq!(hrefs, ["/en", "/pt"]);
        assert!(named.is_empty() && canonical.is_empty());
        let (hrefs, named, _) = said(&About::Blog, Lang::Fa);
        assert_eq!(hrefs, ["/en/blog", "/pt/blog"]);
        assert!(named.is_empty());
    }

    #[test]
    fn a_post_written_in_a_second_language_is_there_alone() {
        let post = About::Post {
            slug: "p",
            written_in: Some(Lang::En),
            translated: &[],
        };
        let (hrefs, named, _) = said(&post, Lang::En);
        assert_eq!(hrefs, ["/blog", "/pt/blog"]);
        assert!(named.is_empty());
    }
}
