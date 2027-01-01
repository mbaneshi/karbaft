//! A public sample keeps nothing a visitor sends: what its one gate decides
//! about a request and an answer. The gate itself stands in the host, before
//! every route.

use karb_core::sdk::Lang;
use std::sync::{Mutex, PoisonError};

/// Who may still write to an address of a public sample.
#[derive(Debug, PartialEq, Eq)]
pub enum Write {
    /// The owner's password sign-in, the one-time setup link we hand out, the
    /// dashboard and its uploads.
    Open,
    /// The API: whoever is signed in to the dashboard.
    SignedIn,
    /// The routes a visitor uses, refused whoever asks.
    Refused,
}

pub fn write_to(path: &str) -> Write {
    match path {
        "/v1/auth/login" | "/v1/auth/setup" | "/admin" => Write::Open,
        "/v1/auth/code" | "/v1/auth/code/verify" | "/v1/bot/links/redeem" | "/v1/bot/chat" => {
            Write::Refused
        }
        p if p.starts_with("/admin/") || p.starts_with("/blob/") => Write::Open,
        p if p.starts_with("/v1/") => Write::SignedIn,
        _ => Write::Refused,
    }
}

/// What a refused write is answered.
#[derive(Debug, PartialEq, Eq)]
pub enum Refusal {
    /// The visit beacon: nobody reads it.
    Nothing,
    /// A script.
    Problem,
    /// A person.
    Page,
}

/// `kinds`: what the request says it sends and what it takes.
pub fn refusal(path: &str, kinds: [Option<&str>; 2]) -> Refusal {
    let json = kinds.iter().flatten().any(|kind| kind.contains("json"));
    match path {
        "/a/e" => Refusal::Nothing,
        p if json || p.starts_with("/v1/") => Refusal::Problem,
        _ => Refusal::Page,
    }
}

/// Whether an answer is a page whose forms say that they are closed. The
/// dashboard and stored files are not visitors' forms.
pub fn says_closed(path: &str, content_type: Option<&str>) -> bool {
    let ours = ["/admin", "/blob/", "/media/"];
    content_type.is_some_and(|kind| kind.starts_with("text/html"))
        && !ours.iter().any(|p| path.starts_with(p))
}

/// The language code the brand's own words are asked in: the brand has no
/// Portuguese edition, so a Portuguese page gets the English one.
pub fn brand_code(lang: Lang) -> &'static str {
    if lang == Lang::Pt {
        "en"
    } else {
        lang.as_str()
    }
}

/// The switch as it was last read.
#[derive(Default)]
pub struct Switch(Mutex<Option<bool>>);

impl Switch {
    /// Whether the forms are closed. While the switch cannot be read (`None`)
    /// the last value holds; before any, they are closed only on a site that
    /// carries the sample marker, so a real site never turns its visitors away.
    pub fn now(&self, read: Option<bool>, is_sample: impl FnOnce() -> bool) -> bool {
        let mut last = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        match read {
            Some(closed) => *last.insert(closed),
            None => last.unwrap_or_else(is_sample),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_visitor_writes_nowhere_and_the_owner_where_the_dashboard_does() {
        for path in [
            "/v1/auth/login",
            "/v1/auth/setup",
            "/admin",
            "/admin/x",
            "/blob/1",
        ] {
            assert_eq!(write_to(path), Write::Open, "{path}");
        }
        for path in ["/v1/pages", "/v1/auth/logout", "/v1/auth/code/x"] {
            assert_eq!(write_to(path), Write::SignedIn, "{path}");
        }
        let visitors = [
            "/v1/auth/code",
            "/v1/auth/code/verify",
            "/v1/bot/chat",
            "/v1/bot/links/redeem",
            "/administrator",
            "/f/contact/form",
            "/b/book/bk/hold",
            "/v1",
            "/",
        ];
        for path in visitors {
            assert_eq!(write_to(path), Write::Refused, "{path}");
        }
    }

    #[test]
    fn a_script_gets_a_problem_and_a_person_a_page() {
        let form = Some("application/x-www-form-urlencoded");
        assert_eq!(
            refusal("/a/e", [Some("application/json"), None]),
            Refusal::Nothing
        );
        assert_eq!(refusal("/v1/x", [form, None]), Refusal::Problem);
        assert_eq!(
            refusal("/f/x", [Some("application/json"), None]),
            Refusal::Problem
        );
        assert_eq!(
            refusal("/f/x", [form, Some("text/x+json")]),
            Refusal::Problem
        );
        assert_eq!(refusal("/f/x", [form, Some("text/html")]), Refusal::Page);
        assert_eq!(refusal("/f/x", [None, None]), Refusal::Page);
    }

    #[test]
    fn only_visitors_pages_say_it() {
        let html = Some("text/html; charset=utf-8");
        assert!(says_closed("/book", html));
        assert!(!says_closed("/book", Some("application/json")));
        assert!(!says_closed("/book", None));
        for path in ["/admin/login", "/blob/1", "/media/1"] {
            assert!(!says_closed(path, html), "{path}");
        }
    }

    #[test]
    fn an_unreadable_switch_keeps_what_was_read_or_follows_the_marker() {
        let switch = Switch::default();
        assert!(switch.now(None, || true));
        assert!(!switch.now(None, || false));
        assert!(!switch.now(Some(false), || true));
        assert!(!switch.now(None, || true));
        assert!(switch.now(Some(true), || false));
        assert!(switch.now(None, || false));
    }

    #[test]
    fn the_brand_is_asked_in_the_page_language_or_english() {
        let asked = [Lang::Fa, Lang::Ar, Lang::En, Lang::Pt].map(brand_code);
        assert_eq!(asked, ["fa", "ar", "en", "en"]);
    }
}
