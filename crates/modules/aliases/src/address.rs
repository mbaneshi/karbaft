//! How an address becomes a matching key. The same rules as the redirects
//! module (percent-decoded as UTF-8, NFC, ASCII lowercase, no trailing
//! slash); modules may not depend on each other (F22), so the few lines live
//! here too. This is the third copy (redirects, seo, aliases): the point where
//! `KERNEL.md` (two consumers to enter, three to freeze) says a shared kernel
//! helper is due.

use percent_encoding::percent_decode_str;
use unicode_normalization::UnicodeNormalization;

/// The address in readable form; `None` for a bad escape sequence.
pub fn readable(s: &str) -> Option<String> {
    let decoded = percent_decode_str(s).decode_utf8().ok()?;
    Some(decoded.nfc().collect())
}

/// The matching key of an address; `/` is the home page. `None` for
/// something that is not a plain site address.
pub fn key(s: &str) -> Option<String> {
    let mut s = readable(s)?;
    s.make_ascii_lowercase();
    if !s.starts_with('/') || s.starts_with("//") || s.contains(['?', '#', '\\', '*']) {
        return None;
    }
    if s.chars().any(char::is_control) {
        return None;
    }
    let trimmed = s.trim_end_matches('/');
    Some(if trimmed.is_empty() {
        "/".to_owned()
    } else {
        trimmed.to_owned()
    })
}

/// A path on this site: one leading slash, no scheme or host, no query,
/// fragment, backslash or control character.
pub fn is_site_path(s: &str) -> bool {
    readable(s).is_some_and(|r| {
        r.starts_with('/')
            && !r.starts_with("//")
            && !r.contains(['\\', '?', '#', '*'])
            && !r.chars().any(char::is_control)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn home_and_persian_keys() {
        assert_eq!(key("/").as_deref(), Some("/"));
        assert_eq!(key("///").as_deref(), None);
        assert_eq!(key("/%D9%85%D9%82%D8%A7%D9%84%D9%87/"), key("/مقاله"));
        assert_eq!(key("/About/").as_deref(), Some("/about"));
        assert_eq!(key("/a?x=1"), None);
        assert_eq!(key("/%FF"), None);
    }

    #[test]
    fn site_paths_only() {
        assert!(is_site_path("/blog/x"));
        for bad in [
            "https://x.example",
            "//evil.example",
            "/a?b",
            "/a#b",
            "x",
            "/a\\b",
        ] {
            assert!(!is_site_path(bad), "{bad}");
        }
    }
}
