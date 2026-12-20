//! Matching an old address against the owner's rules. Pure: no database, so
//! every rule of the design (NFC, case, wildcard, chains, loops) is a unit test.

use percent_encoding::{AsciiSet, CONTROLS, percent_decode_str, utf8_percent_encode};
use unicode_normalization::UnicodeNormalization;

/// Serving follows at most this many rules for one request, so a rule set
/// edited around the save-time check can never loop forever.
pub const MAX_HOPS: usize = 5;

/// A rule as stored: `from` and `to` are kept as the owner typed them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rule {
    pub from: String,
    pub to: String,
    pub gone: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Verdict {
    /// 301 to this address (already percent-encoded for a `Location` header).
    Moved(String),
    /// 410.
    Gone,
    /// The rules lead round in a circle (or further than `MAX_HOPS`).
    Loop,
}

/// Everything but letters, digits and `-._~/` is escaped on output.
const PATH: &AsciiSet = &CONTROLS
    .add(b' ')
    .add(b'"')
    .add(b'#')
    .add(b'%')
    .add(b'<')
    .add(b'>')
    .add(b'?')
    .add(b'`')
    .add(b'{')
    .add(b'}')
    .add(b'\\')
    .add(b'^')
    .add(b'|')
    .add(b'[')
    .add(b']');

/// The address in its readable form: percent-decoded as UTF-8 and normalised
/// to NFC (an Arabic yeh or kaf from an old CMS becomes the Persian letter
/// only if the text already was Persian; NFC alone does not fold them, which
/// is deliberate: the owner lists the address as it was). `None` for a bad
/// escape sequence.
pub fn readable(s: &str) -> Option<String> {
    let decoded = percent_decode_str(s).decode_utf8().ok()?;
    Some(decoded.nfc().collect())
}

/// The matching key of an address: readable, ASCII letters lowercased, no
/// trailing slash, one leading slash. `None` for the home address, a bad
/// escape, or something that is not an address.
pub fn key(path: &str) -> Option<String> {
    let mut s = readable(path)?;
    s.make_ascii_lowercase();
    if !s.starts_with('/') || s.starts_with("//") || s.contains(['?', '#', '\\']) {
        return None;
    }
    let trimmed = s.trim_end_matches('/');
    if trimmed.is_empty() {
        return None;
    }
    Some(trimmed.to_owned())
}

/// `from = /articles/*`: the prefix including its last slash.
fn wildcard_prefix(from_key: &str) -> Option<&str> {
    from_key.strip_suffix('*').filter(|p| p.ends_with('/'))
}

/// The rule that answers this key: an exact one first, then the longest
/// wildcard prefix. Returns the rule and what the star matched.
fn find<'a>(rules: &'a [Rule], k: &str) -> Option<(&'a Rule, Option<String>)> {
    let mut best: Option<(&Rule, usize, String)> = None;
    for rule in rules {
        let Some(rk) = key_of_from(&rule.from) else {
            continue;
        };
        if rk == k {
            return Some((rule, None));
        }
        if let Some(prefix) = wildcard_prefix(&rk)
            && let Some(rest) = k.strip_prefix(prefix)
            && !rest.is_empty()
            && best.as_ref().is_none_or(|(_, len, _)| prefix.len() > *len)
        {
            best = Some((rule, prefix.len(), rest.to_owned()));
        }
    }
    best.map(|(rule, _, rest)| (rule, Some(rest)))
}

/// The key of a stored `from`, which may end in `/*` (a prefix rule).
pub fn key_of_from(from: &str) -> Option<String> {
    let s = readable(from)?;
    if let Some(prefix) = s.strip_suffix('*') {
        if !prefix.ends_with('/') || prefix.contains(['*', '?', '#', '\\']) {
            return None;
        }
        let mut k = prefix.to_ascii_lowercase();
        if !k.starts_with('/') || k.starts_with("//") {
            return None;
        }
        k.push('*');
        return Some(k);
    }
    key(&s)
}

fn target(rule: &Rule, star: Option<&str>) -> String {
    let to = readable(&rule.to).unwrap_or_default();
    match (to.strip_suffix('*'), star) {
        (Some(prefix), Some(rest)) if prefix.ends_with('/') => format!("{prefix}{rest}"),
        _ => to,
    }
}

fn location(to: &str) -> String {
    utf8_percent_encode(to, PATH).to_string()
}

/// What an old address gets. `None` = no rule answers it.
pub fn resolve(rules: &[Rule], path: &str) -> Option<Verdict> {
    let mut k = key(path)?;
    let mut last: Option<String> = None;
    for _ in 0..=MAX_HOPS {
        match find(rules, &k) {
            None => return last.map(|to| Verdict::Moved(location(&to))),
            Some((rule, _)) if rule.gone => return Some(Verdict::Gone),
            Some((rule, star)) => {
                let to = target(rule, star.as_deref());
                k = match key(&to) {
                    Some(next) => next,
                    // The target is the home address: nothing can follow it.
                    None => return Some(Verdict::Moved(location(&to))),
                };
                last = Some(to);
            }
        }
    }
    Some(Verdict::Loop)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn moved(from: &str, to: &str) -> Rule {
        Rule {
            from: from.into(),
            to: to.into(),
            gone: false,
        }
    }
    fn gone(from: &str) -> Rule {
        Rule {
            from: from.into(),
            to: String::new(),
            gone: true,
        }
    }

    #[test]
    fn wildcard_prefix_swap_keeps_the_star() {
        let rules = [moved("/articles/*", "/blog/*")];
        assert_eq!(
            resolve(&rules, "/articles/foo"),
            Some(Verdict::Moved("/blog/foo".into()))
        );
        assert_eq!(resolve(&rules, "/articles/"), None);
        assert_eq!(resolve(&rules, "/other"), None);
    }

    #[test]
    fn persian_raw_and_escaped_are_the_same_address() {
        let raw = [moved("/مقاله", "/blog/a")];
        assert_eq!(
            resolve(&raw, "/%D9%85%D9%82%D8%A7%D9%84%D9%87"),
            Some(Verdict::Moved("/blog/a".into()))
        );
        let escaped = [moved("/%D9%85%D9%82%D8%A7%D9%84%D9%87", "/blog/a")];
        assert_eq!(
            resolve(&escaped, "/مقاله/"),
            Some(Verdict::Moved("/blog/a".into()))
        );
    }

    #[test]
    fn a_bad_escape_matches_nothing_and_does_not_panic() {
        let rules = [moved("/a", "/b")];
        assert_eq!(resolve(&rules, "/%FF%FE"), None);
        assert_eq!(resolve(&rules, "/%"), None);
    }

    #[test]
    fn target_is_percent_encoded_for_the_header() {
        let rules = [moved("/old", "/مقاله")];
        assert_eq!(
            resolve(&rules, "/old"),
            Some(Verdict::Moved("/%D9%85%D9%82%D8%A7%D9%84%D9%87".into()))
        );
    }

    #[test]
    fn html_suffix_and_trailing_slash_land_on_the_same_rule() {
        let rules = [moved(
            "/blog/n8n/ch01-mindset.html",
            "/blog/n8n-ch01-mindset",
        )];
        for p in [
            "/blog/n8n/ch01-mindset.html",
            "/blog/n8n/ch01-mindset.html/",
            "/Blog/N8N/CH01-Mindset.html",
        ] {
            assert_eq!(
                resolve(&rules, p),
                Some(Verdict::Moved("/blog/n8n-ch01-mindset".into())),
                "{p}"
            );
        }
    }

    #[test]
    fn gone_answers_gone() {
        assert_eq!(resolve(&[gone("/old")], "/old"), Some(Verdict::Gone));
    }

    #[test]
    fn a_chain_is_followed_to_its_end_in_one_answer() {
        let rules = [moved("/a", "/b"), moved("/b", "/c")];
        assert_eq!(resolve(&rules, "/a"), Some(Verdict::Moved("/c".into())));
        let to_gone = [moved("/a", "/b"), gone("/b")];
        assert_eq!(resolve(&to_gone, "/a"), Some(Verdict::Gone));
    }

    #[test]
    fn a_circle_is_a_loop() {
        let rules = [moved("/a", "/b"), moved("/b", "/a")];
        assert_eq!(resolve(&rules, "/a"), Some(Verdict::Loop));
        let itself = [moved("/a", "/a")];
        assert_eq!(resolve(&itself, "/a"), Some(Verdict::Loop));
    }

    #[test]
    fn the_longest_wildcard_wins_and_exact_beats_wildcard() {
        let rules = [
            moved("/a/*", "/one/*"),
            moved("/a/b/*", "/two/*"),
            moved("/a/b/c", "/three"),
        ];
        assert_eq!(
            resolve(&rules, "/a/x"),
            Some(Verdict::Moved("/one/x".into()))
        );
        assert_eq!(
            resolve(&rules, "/a/b/x"),
            Some(Verdict::Moved("/two/x".into()))
        );
        assert_eq!(
            resolve(&rules, "/a/b/c"),
            Some(Verdict::Moved("/three".into()))
        );
    }

    #[test]
    fn the_home_address_has_no_key() {
        assert_eq!(key("/"), None);
        assert_eq!(key("//evil.example"), None);
        assert_eq!(key("/a?x=1"), None);
    }
}
