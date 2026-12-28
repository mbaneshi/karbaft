//! C6: privacy-preserving analytics (the Umami replacement).
//!
//! The public renderer calls [`Analytics::record`] for each successful HTML
//! page view. Nothing identifying is kept: no cookie, no address, no user
//! agent. A view becomes one count under (day, path, referrer host); counts
//! sit in a bounded in-memory buffer and are flushed to `pageview_daily`
//! every 60 s and on graceful shutdown.
//!
//! [`count`] also hands each counted view to Bazdid (`crate::bazdid`), which
//! keeps the richer daily aggregates and the one-day visitor paths.

use crate::app::AppState;
use axum::{
    extract::FromRequestParts,
    http::{Method, header, request::Parts},
};
use karb_core::sdk::Lang;
use serde::Deserialize;
use serde::de::{IntoDeserializer, value::StrDeserializer};
use sqlx::SqlitePool;
use std::collections::HashMap;
use std::convert::Infallible;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};

/// Longest stored path, in characters.
pub const MAX_PATH: usize = 200;
/// Longest stored referrer host.
const MAX_HOST: usize = 100;
/// Distinct (day, path, referrer) keys held between flushes.
pub const MAX_KEYS: usize = 5_000;

type Key = (String, String, String);

/// What one public request tells analytics (and nothing more). Read at
/// request time and dropped: none of these fields is ever stored as is.
#[derive(Debug, Clone, Default)]
pub struct Visit {
    pub is_get: bool,
    pub path: String,
    pub referer: Option<String>,
    pub user_agent: Option<String>,
    pub host: Option<String>,
    /// The client address key under the trusted-proxy rule
    /// ([`crate::forms::ClientKey`]): an IPv4 address or an IPv6 /64.
    pub client: String,
    /// `Sec-GPC: 1` or `DNT: 1`: counts only, no visitor key.
    pub private: bool,
}

impl FromRequestParts<AppState> for Visit {
    type Rejection = Infallible;

    async fn from_request_parts(parts: &mut Parts, state: &AppState) -> Result<Self, Infallible> {
        let crate::forms::ClientKey(client) =
            crate::forms::ClientKey::from_request_parts(parts, state).await?;
        let h = |name| {
            parts
                .headers
                .get(name)
                .and_then(|v| v.to_str().ok())
                .map(str::to_owned)
        };
        Ok(Visit {
            is_get: parts.method == Method::GET,
            path: parts.uri.path().to_owned(),
            referer: h(header::REFERER),
            user_agent: h(header::USER_AGENT),
            host: h(header::HOST),
            client,
            private: crate::bazdid::beacon::private(&parts.headers),
        })
    }
}

/// The in-memory buffer plus its drop counter.
pub struct Analytics {
    max_keys: usize,
    counts: Mutex<HashMap<Key, u64>>,
    dropped: AtomicU64,
}

impl Default for Analytics {
    fn default() -> Self {
        Analytics::new(MAX_KEYS)
    }
}

impl Analytics {
    pub fn new(max_keys: usize) -> Analytics {
        Analytics {
            max_keys,
            counts: Mutex::default(),
            dropped: AtomicU64::new(0),
        }
    }

    /// Counts one successful HTML view. Skips non-GET requests and bots.
    /// `own_host` is the site's own host: referrers from it count as direct.
    pub fn record(&self, visit: &Visit, own_host: &str, day: &str) {
        if !visit.is_get || is_bot(visit.user_agent.as_deref()) {
            return;
        }
        let referrer = visit
            .referer
            .as_deref()
            .and_then(host_of)
            .filter(|h| h != &own_host.to_ascii_lowercase())
            .filter(|h| visit.host.as_deref().and_then(host_of_authority).as_ref() != Some(h))
            .unwrap_or_default();
        self.bump((day.to_owned(), normalize_path(&visit.path), referrer));
    }

    fn bump(&self, key: Key) {
        let mut m = self.counts.lock().unwrap_or_else(|p| p.into_inner());
        if m.len() >= self.max_keys && !m.contains_key(&key) {
            self.dropped.fetch_add(1, Ordering::Relaxed);
            return;
        }
        *m.entry(key).or_default() += 1;
    }

    /// Views dropped because the buffer was full (reset by nothing; a gauge).
    pub fn dropped(&self) -> u64 {
        self.dropped.load(Ordering::Relaxed)
    }

    pub fn buffered_keys(&self) -> usize {
        self.counts.lock().unwrap_or_else(|p| p.into_inner()).len()
    }

    /// Writes the buffer to `pageview_daily`, adding to existing rows. On a
    /// database error the counts go back into the buffer (within its bound).
    pub async fn flush(&self, pool: &SqlitePool) -> anyhow::Result<usize> {
        let batch = std::mem::take(&mut *self.counts.lock().unwrap_or_else(|p| p.into_inner()));
        if batch.is_empty() {
            return Ok(0);
        }
        let n = batch.len();
        match write(pool, &batch).await {
            Ok(()) => Ok(n),
            Err(e) => {
                for (k, v) in batch {
                    let mut m = self.counts.lock().unwrap_or_else(|p| p.into_inner());
                    if m.len() >= self.max_keys && !m.contains_key(&k) {
                        self.dropped.fetch_add(v, Ordering::Relaxed);
                    } else {
                        *m.entry(k).or_default() += v;
                    }
                }
                Err(e)
            }
        }
    }
}

async fn write(pool: &SqlitePool, batch: &HashMap<Key, u64>) -> anyhow::Result<()> {
    let mut tx = karb_core::db::begin_write_in(pool).await?;
    for ((day, path, referrer), views) in batch {
        sqlx::query(
            "INSERT INTO pageview_daily (day, path, referrer_host, views) VALUES (?, ?, ?, ?) \
             ON CONFLICT(day, path, referrer_host) DO UPDATE SET views = views + excluded.views",
        )
        .bind(day)
        .bind(path)
        .bind(referrer)
        .bind(*views as i64)
        .execute(&mut *tx)
        .await?;
    }
    tx.commit().await?;
    Ok(())
}

/// Counts a view when the response is a 200 (renders, not 404s or errors).
pub fn count(state: &AppState, visit: &Visit, status: axum::http::StatusCode) {
    if status != axum::http::StatusCode::OK {
        return;
    }
    let own = state.config.base_url.host_str().unwrap_or_default();
    let now = state.clock.now();
    let day = state.bazdid.day_of(now);
    state.analytics.record(visit, own, &day);
    if !visit.is_get || is_bot(visit.user_agent.as_deref()) {
        return;
    }
    let request_host = visit.host.as_deref().and_then(host_of_authority);
    let own_hosts: Vec<&str> = [Some(own), request_host.as_deref()]
        .into_iter()
        .flatten()
        .collect();
    let path = normalize_path(&visit.path);
    state.bazdid.view(
        &crate::bazdid::View {
            path: &path,
            source: crate::bazdid::source_of(
                visit.referer.as_deref().and_then(host_of),
                &own_hosts,
            ),
            user_agent: visit.user_agent.as_deref(),
            client: &visit.client,
            ip: visit.client.parse().ok(),
            private: visit.private,
        },
        now,
    );
}

/// Strips query and fragment, drops a trailing slash (except the root), and
/// caps the length. A booking cancel link (`/b/cancel/{token}`) is kept as
/// `/b/cancel`: its token is a secret. In the same way nothing after
/// `/orders/`, `/checkout/` or `/cart/` is kept, under a language prefix
/// too: an order's token is a secret and a cart's item list is not a page.
pub fn normalize_path(raw: &str) -> String {
    let p = raw.split(['?', '#']).next().unwrap_or("");
    if p.starts_with("/b/cancel/") {
        return "/b/cancel".to_owned();
    }
    if let Some(masked) = masked(p) {
        return masked;
    }
    // An offer's address is its key (also under a language prefix).
    if let Some(at) = p.find("/proposal/") {
        return p[..at + "/proposal".len()].to_owned();
    }
    let p = if p.len() > 1 {
        p.trim_end_matches('/')
    } else {
        p
    };
    let p = if p.is_empty() { "/" } else { p };
    p.chars().take(MAX_PATH).collect()
}

/// First path segments of addresses that belong to one visitor: nothing
/// after them is stored, and module pages there are never cached.
const MASKED: [&str; 3] = ["orders", "checkout", "cart"];

/// Whether an address (a path, or a route pattern) is under [`MASKED`].
pub(crate) fn is_private(path: &str) -> bool {
    masked(path).is_some()
}

/// `/orders/x` -> `/orders`, `/en/checkout/a/b` -> `/en/checkout`; `None`
/// for any other path.
fn masked(path: &str) -> Option<String> {
    let mut segments = path.split('/').filter(|s| !s.is_empty());
    let first = segments.next()?;
    if MASKED.contains(&first) {
        return Some(format!("/{first}"));
    }
    let second = segments.next()?;
    (is_language(first) && MASKED.contains(&second)).then(|| format!("/{first}/{second}"))
}

/// Whether a path segment is a language's code (`en`).
fn is_language(code: &str) -> bool {
    let code: StrDeserializer<'_, serde::de::value::Error> = code.into_deserializer();
    Lang::deserialize(code).is_ok()
}

/// The lower-cased host of a referrer URL; `None` when it has none.
pub fn host_of(url: &str) -> Option<String> {
    let rest = url.split_once("://")?.1;
    host_of_authority(rest)
}

/// The host of `host[:port]` or `user@host:port/...` text.
fn host_of_authority(s: &str) -> Option<String> {
    let auth = s.split(['/', '?', '#']).next()?;
    let auth = auth.rsplit('@').next()?;
    let host = if let Some(v6) = auth.strip_prefix('[') {
        v6.split(']').next()?
    } else {
        auth.split(':').next()?
    };
    let host = host.to_ascii_lowercase();
    (!host.is_empty()).then(|| host.chars().take(MAX_HOST).collect())
}

/// A simple user-agent check: crawlers, link previewers, scripts, and
/// requests with no user agent at all.
pub fn is_bot(ua: Option<&str>) -> bool {
    let Some(ua) = ua.map(str::trim).filter(|u| !u.is_empty()) else {
        return true;
    };
    let ua = ua.to_ascii_lowercase();
    [
        "bot",
        "crawl",
        "spider",
        "slurp",
        "headless",
        "preview",
        "facebookexternalhit",
        "lighthouse",
        "curl/",
        "wget",
        "python-requests",
        "go-http-client",
        "httpclient",
        "monitor",
        "uptime",
    ]
    .iter()
    .any(|m| ua.contains(m))
}

#[cfg(test)]
mod tests {
    #[test]
    fn an_offers_address_is_not_counted() {
        let key = "0123456789abcdef0123456789abcdef";
        assert_eq!(normalize_path(&format!("/proposal/{key}")), "/proposal");
        assert_eq!(
            normalize_path(&format!("/en/proposal/{key}?sent=1")),
            "/en/proposal"
        );
    }

    use super::*;

    fn visit(path: &str, referer: Option<&str>) -> Visit {
        Visit {
            is_get: true,
            path: path.into(),
            referer: referer.map(Into::into),
            user_agent: Some("Mozilla/5.0 (X11; Linux) Firefox/130".into()),
            host: Some("example.ir".into()),
            ..Visit::default()
        }
    }

    fn only(a: &Analytics) -> (Key, u64) {
        let m = a.counts.lock().unwrap();
        assert_eq!(m.len(), 1, "{m:?}");
        m.iter().map(|(k, v)| (k.clone(), *v)).next().unwrap()
    }

    #[test]
    fn query_is_stripped_and_referrer_reduced_to_host() {
        let a = Analytics::default();
        a.record(
            &visit(
                "/blog/x?utm=1",
                Some("https://User@News.Example.com:8443/a/b?q=secret#f"),
            ),
            "example.ir",
            "2026-12-07",
        );
        let ((day, path, r), n) = only(&a);
        assert_eq!(
            (day.as_str(), path.as_str(), r.as_str(), n),
            ("2026-12-07", "/blog/x", "news.example.com", 1)
        );
    }

    #[test]
    fn same_site_referrer_is_direct() {
        let a = Analytics::default();
        a.record(
            &visit("/", Some("https://example.ir/blog")),
            "example.ir",
            "d",
        );
        assert_eq!(only(&a).0.2, "");
        // The request's own Host header counts too (behind a proxy).
        let b = Analytics::default();
        b.record(
            &visit("/", Some("https://example.ir:8443/")),
            "other.ir",
            "d",
        );
        assert_eq!(only(&b).0.2, "");
    }

    #[test]
    fn bots_empty_agents_and_non_get_are_skipped() {
        let a = Analytics::default();
        for ua in [
            Some("Mozilla/5.0 (compatible; Googlebot/2.1)"),
            Some("curl/8.0"),
            Some(""),
            None,
        ] {
            let mut v = visit("/", None);
            v.user_agent = ua.map(Into::into);
            a.record(&v, "example.ir", "d");
        }
        let mut head = visit("/", None);
        head.is_get = false;
        a.record(&head, "example.ir", "d");
        assert_eq!(a.buffered_keys(), 0);
        assert_eq!(a.dropped(), 0);
    }

    #[test]
    fn paths_are_normalised_and_capped() {
        assert_eq!(normalize_path("/a/b/?x=1#y"), "/a/b");
        assert_eq!(normalize_path("/"), "/");
        assert_eq!(normalize_path("?x"), "/");
        let long = format!("/{}", "ا".repeat(500));
        assert_eq!(normalize_path(&long).chars().count(), MAX_PATH);
    }

    /// A cancel link's token is a secret: analytics keeps only the route.
    #[test]
    fn cancel_link_tokens_are_not_kept() {
        let t = "ab".repeat(32);
        assert_eq!(normalize_path(&format!("/b/cancel/{t}")), "/b/cancel");
        assert_eq!(normalize_path(&format!("/b/cancel/{t}/?x")), "/b/cancel");
        assert_eq!(normalize_path("/b/cancel"), "/b/cancel");
        assert_eq!(normalize_path("/b/cancelled"), "/b/cancelled");
    }

    /// Order tokens and item lists never reach the stored path: the counted
    /// view and the beacon's page and link clicks all go through here.
    #[test]
    fn nothing_after_the_order_pages_is_kept() {
        let t = "ab".repeat(24);
        for (raw, kept) in [
            (format!("/orders/{t}"), "/orders"),
            (format!("/orders/{t}/?sent=1"), "/orders"),
            (format!("//orders//{t}"), "/orders"),
            (format!("/checkout/{t}/case:2,charger:1"), "/checkout"),
            (format!("/en/orders/{t}"), "/en/orders"),
            (format!("/ar/checkout/{t}/case:2"), "/ar/checkout"),
            ("/cart/case:2".to_owned(), "/cart"),
            ("/cart?items=case:2".to_owned(), "/cart"),
            ("/checkout?items=case:2".to_owned(), "/checkout"),
        ] {
            assert_eq!(normalize_path(&raw), kept, "{kept}");
        }
        // Only those segments, and only at the start of an address.
        assert_eq!(normalize_path("/blog/orders/x"), "/blog/orders/x");
        assert_eq!(normalize_path("/ordersheet/x"), "/ordersheet/x");
        let a = Analytics::default();
        a.record(&visit(&format!("/orders/{t}"), None), "example.ir", "d");
        assert_eq!(only(&a).0.1, "/orders");
    }

    #[test]
    fn a_language_is_what_the_server_takes_for_one() {
        for code in ["fa", "ar", "en", "pt", "de", "EN", "Fa", "", "en "] {
            let known = crate::language::parse(code).is_some();
            assert_eq!(is_language(code), known, "{code:?}");
        }
    }

    #[test]
    fn the_buffer_is_bounded_and_counts_drops() {
        let a = Analytics::new(2);
        for p in ["/a", "/b", "/c", "/c", "/a"] {
            a.record(&visit(p, None), "example.ir", "d");
        }
        assert_eq!(a.buffered_keys(), 2);
        assert_eq!(a.dropped(), 2);
        // Existing keys still count when full.
        assert_eq!(
            a.counts.lock().unwrap()[&("d".into(), "/a".into(), "".into())],
            2
        );
    }
}
