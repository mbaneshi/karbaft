//! The rules of a second language that need no site: what a code in an address
//! names, how a language calls itself and writes, and which links of a page
//! stay in it. What reads the site's records is still the server's.

use karb_core::text::Lang;
use karb_tree::node::for_each_block_mut;
use serde::Deserialize;
use serde::de::value::{Error as NotALanguage, StrDeserializer};
use serde_json::Value;

pub fn label(lang: Lang) -> &'static str {
    match lang {
        Lang::Fa => "فارسی",
        Lang::Ar => "العربية",
        Lang::En => "English",
        Lang::Pt => "Português",
    }
}

pub fn dir(lang: Lang) -> &'static str {
    if matches!(lang, Lang::En | Lang::Pt) {
        "ltr"
    } else {
        "rtl"
    }
}

pub fn parse(code: &str) -> Option<Lang> {
    // The kernel's own spelling of each language (`Lang::as_str`), so a new
    // language needs no line here. Persian is a second language on a site
    // whose base is another one.
    Lang::deserialize(StrDeserializer::<NotALanguage>::new(code)).ok()
}

pub fn plain_slug(s: &str) -> bool {
    (1..=60).contains(&s.len())
        && s.bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

/// A link inside the site keeps the language: `/about` becomes `/en/about`.
/// Addresses the language layer does not own (files, forms, booking, payment,
/// module pages, the blog) and outside links stay as they are; `is_taken` says
/// whether a first word is a module's.
pub fn localize(prefix: &str, href: &str, is_taken: &dyn Fn(&str) -> bool) -> String {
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
    if prefix.is_empty() || !own || kept.contains(&first) || is_taken(first) {
        return href.to_owned();
    }
    if href == "/" {
        prefix.to_owned()
    } else {
        format!("{prefix}{href}")
    }
}

pub fn localize_markdown(prefix: &str, md: &str, is_taken: &dyn Fn(&str) -> bool) -> String {
    let (mut out, mut rest) = (String::new(), md);
    while let Some(i) = rest.find("](/") {
        out.push_str(&rest[..i + 2]);
        let after = &rest[i + 2..];
        let end = after.find([')', ' ']).unwrap_or(after.len());
        out.push_str(&localize(prefix, &after[..end], is_taken));
        rest = &after[end..];
    }
    out + rest
}

/// Site links in a page's blocks at any depth: a hero's `cta_href`, a
/// layout button's `href` (stage 5b) and links inside Markdown.
pub fn localize_page(page: &mut Value, prefix: &str, is_taken: &dyn Fn(&str) -> bool) {
    let Some(doc) = page.get_mut("doc") else {
        return;
    };
    for_each_block_mut(doc, &mut |b| {
        for k in ["cta_href", "href", "markdown"] {
            if let Some(v) = b["props"][k].as_str() {
                b["props"][k] = if k == "markdown" {
                    localize_markdown(prefix, v, is_taken).into()
                } else {
                    localize(prefix, v, is_taken).into()
                };
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::parse;
    use karb_core::text::Lang;

    #[test]
    fn a_code_in_an_address_is_exactly_the_kernels_own() {
        for lang in [Lang::Fa, Lang::Ar, Lang::En, Lang::Pt] {
            assert_eq!(parse(lang.as_str()), Some(lang));
        }
        for other in ["", "FA", "Pt", "fa ", "fr", "farsi", "0"] {
            assert_eq!(parse(other), None, "{other:?}");
        }
    }
}
