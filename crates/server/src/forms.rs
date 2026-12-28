//! `POST /f/{slug}/{block_id}`: the no-JS public form. The first
//! internet-reachable write path: a capped body here, then the block's
//! action through the one visitor path (`crate::action`): honeypot, per-IP
//! limit, consent, an anonymous `visitor` actor that may only run an intake
//! command, and no logging of what the visitor typed (lead data is personal
//! data). The rate limiter, the client key and the notices live here.

use crate::action::{self, Outcome};
use crate::app::AppState;
use crate::language::{self, PageLang};
use crate::public::{FormState, base_ctx, load_page, render_page, render_page_in, server_error};
use axum::{
    Form,
    extract::{ConnectInfo, FromRequestParts, Path, State},
    http::{HeaderValue, StatusCode, header, request::Parts},
    response::{Html, IntoResponse, Response},
};
use chrono::{DateTime, Duration, Utc};
use karb_core::site::Page;
use karb_core::text::Lang;
use minijinja::context;
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, HashMap, VecDeque};
use std::convert::Infallible;
use std::net::{IpAddr, SocketAddr};
use std::sync::Mutex;

/// Request bodies above this are refused with 413 before any work.
pub const BODY_LIMIT: usize = 16 * 1024;

/// Per-key sliding-window limit, kept in memory. Memory is bounded: expired
/// keys are pruned periodically and whenever the map is full; when it is
/// still full a new key is refused (fail closed) rather than evicting a
/// live one, which would let a flood of addresses reset everyone's count.
pub struct RateLimiter {
    limit: usize,
    window: Duration,
    max_keys: usize,
    inner: Mutex<Hits>,
}

#[derive(Default)]
struct Hits {
    by_key: HashMap<String, VecDeque<DateTime<Utc>>>,
    calls: u32,
}

const PRUNE_EVERY: u32 = 256;

fn drop_old(q: &mut VecDeque<DateTime<Utc>>, cutoff: DateTime<Utc>) {
    while q.front().is_some_and(|t| *t <= cutoff) {
        q.pop_front();
    }
}

impl Hits {
    fn prune(&mut self, cutoff: DateTime<Utc>) {
        self.by_key.retain(|_, q| {
            drop_old(q, cutoff);
            !q.is_empty()
        });
    }
}

impl RateLimiter {
    pub fn new(limit: usize, window: Duration, max_keys: usize) -> RateLimiter {
        RateLimiter {
            limit,
            window,
            max_keys,
            inner: Mutex::new(Hits::default()),
        }
    }

    /// Form intake: 5 submissions per 10 minutes per address, 10 000 addresses.
    pub fn intake() -> RateLimiter {
        RateLimiter::new(5, Duration::minutes(10), 10_000)
    }

    /// Booking holds and code confirms: 30 per 10 minutes per address,
    /// generous because one visitor may retry a typo or a code, and many
    /// users share one IPv4 behind carrier NAT (spec §5.5).
    pub fn booking() -> RateLimiter {
        RateLimiter::new(30, Duration::minutes(10), 10_000)
    }

    /// Failed sign-ins: 10 per 15 minutes per client address (#53).
    pub fn login_by_ip() -> RateLimiter {
        RateLimiter::new(10, Duration::minutes(15), 10_000)
    }

    /// Failed sign-ins: 20 per 15 minutes per username, from any address.
    pub fn login_by_user() -> RateLimiter {
        RateLimiter::new(20, Duration::minutes(15), 10_000)
    }

    /// Records a hit for `key` at `now`; false when over the limit (the
    /// refused hit is not recorded).
    pub fn allow(&self, key: &str, now: DateTime<Utc>) -> bool {
        let mut h = self.inner.lock().unwrap_or_else(|p| p.into_inner());
        h.calls = h.calls.wrapping_add(1);
        let full = h.by_key.len() >= self.max_keys && !h.by_key.contains_key(key);
        if full || h.calls.is_multiple_of(PRUNE_EVERY) {
            h.prune(now - self.window);
            if h.by_key.len() >= self.max_keys && !h.by_key.contains_key(key) {
                return false;
            }
        }
        let q = h.by_key.entry(key.to_owned()).or_default();
        drop_old(q, now - self.window);
        if q.len() >= self.limit {
            if q.is_empty() {
                // A zero limit: leave no empty entry behind.
                h.by_key.remove(key);
            }
            return false;
        }
        q.push_back(now);
        true
    }

    /// How long until `key` may try again, when it is at its limit now.
    /// Records nothing: pair with [`RateLimiter::record`] to count only
    /// some outcomes (e.g. failed logins).
    pub fn retry_after(&self, key: &str, now: DateTime<Utc>) -> Option<Duration> {
        if self.limit == 0 {
            // A zero limit refuses everything: there is never a free slot.
            return Some(self.window);
        }
        let mut h = self.inner.lock().unwrap_or_else(|p| p.into_inner());
        let q = h.by_key.get_mut(key)?;
        drop_old(q, now - self.window);
        if q.len() < self.limit {
            return None;
        }
        // `record` may have gone past the limit: enough must go to leave room.
        q.get(q.len() - self.limit).map(|t| *t + self.window - now)
    }

    /// [`RateLimiter::allow`], or `Err` with the wait: the key's own, or with
    /// no room for a new key, the time until the first one goes.
    pub fn take(&self, key: &str, now: DateTime<Utc>) -> Result<(), Duration> {
        if self.allow(key, now) {
            return Ok(());
        }
        Err(self.retry_after(key, now).unwrap_or_else(|| {
            let h = self.inner.lock().unwrap_or_else(|p| p.into_inner());
            let first = h.by_key.values().filter_map(|q| q.back()).min();
            first.map_or(Duration::zero(), |t| *t + self.window - now)
        }))
    }

    /// The one answer when a limit is full: 429 and `Retry-After`. Rounded up,
    /// so who waits that long is not refused for a part of a second.
    pub(crate) fn full(wait: Duration, mut res: Response) -> Response {
        let whole = wait.num_seconds();
        let secs = whole + i64::from(wait > Duration::seconds(whole));
        *res.status_mut() = StatusCode::TOO_MANY_REQUESTS;
        let headers = res.headers_mut();
        headers.insert(header::RETRY_AFTER, secs.max(1).into());
        res
    }

    /// Counts one event for `key`. When the map is full of live keys the
    /// event is dropped rather than evicting another key.
    pub fn record(&self, key: &str, now: DateTime<Utc>) {
        let mut h = self.inner.lock().unwrap_or_else(|p| p.into_inner());
        if h.by_key.len() >= self.max_keys && !h.by_key.contains_key(key) {
            h.prune(now - self.window);
            if h.by_key.len() >= self.max_keys {
                return;
            }
        }
        h.by_key.entry(key.to_owned()).or_default().push_back(now);
    }

    /// Takes back the most recent hit for `key` (a reservation by
    /// [`RateLimiter::allow`] that was not used). No-op when there is none.
    pub fn refund(&self, key: &str) {
        let mut h = self.inner.lock().unwrap_or_else(|p| p.into_inner());
        if let Some(q) = h.by_key.get_mut(key) {
            q.pop_back();
            if q.is_empty() {
                h.by_key.remove(key);
            }
        }
    }

    /// Number of keys held (for tests and metrics).
    pub fn len(&self) -> usize {
        self.inner
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .by_key
            .len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

/// The limits of what a buyer sends on the store's pages: an order, a purchase
/// request, a note of payment. Many phones share one address, so what fills up
/// is narrow and only what was stored counts.
///
/// Per 10 minutes:
/// - 5 new records per address and subject (the cart, the product or the
///   order's page);
/// - 20 new orders and requests per address, whatever the subject, so a
///   different cart each time is no way round;
/// - 60 sends per address in all, stored or refused.
pub struct BuyerLimits {
    sends: RateLimiter,
    purchases: RateLimiter,
    subjects: RateLimiter,
}

/// What [`BuyerLimits::admit`] set aside, to give back when nothing was stored.
pub struct Admitted {
    client: String,
    subject: String,
    purchase: bool,
}

impl BuyerLimits {
    pub fn new() -> BuyerLimits {
        let window = Duration::minutes(10);
        BuyerLimits {
            sends: RateLimiter::new(60, window, 10_000),
            purchases: RateLimiter::new(20, window, 10_000),
            subjects: RateLimiter::new(5, window, 10_000),
        }
    }

    /// `Err`: over a bound, with the wait. `purchase`: the send makes a new
    /// order or request, not a note on one.
    pub fn admit(
        &self,
        client: &str,
        subject: &str,
        purchase: bool,
        now: DateTime<Utc>,
    ) -> Result<Admitted, Duration> {
        // Hashed: a key stays short whatever was posted, and holds no words.
        let subject = action::hex(&Sha256::digest(subject.as_bytes()));
        let subject = format!("{client} {subject}");
        // Only a refused send can find another bound full for longer.
        let orders = self.purchases.retry_after(client, now);
        let other = self.subjects.retry_after(&subject, now);
        let other = other.max(orders.filter(|_| purchase)).unwrap_or_default();
        self.sends.take(client, now).map_err(|w| w.max(other))?;
        self.subjects.take(&subject, now)?;
        if purchase && let Err(wait) = self.purchases.take(client, now) {
            self.subjects.refund(&subject);
            return Err(wait);
        }
        Ok(Admitted {
            client: client.to_owned(),
            subject,
            purchase,
        })
    }

    /// Nothing was stored: only the send itself still counts.
    pub fn release(&self, admitted: Admitted) {
        self.subjects.refund(&admitted.subject);
        if admitted.purchase {
            self.purchases.refund(&admitted.client);
        }
    }
}

impl Default for BuyerLimits {
    fn default() -> BuyerLimits {
        BuyerLimits::new()
    }
}

/// The rate-limit key: the TCP peer, or with `trust_proxy` the last
/// `X-Forwarded-For` entry (the address our own proxy saw; earlier entries
/// are client-supplied). IPv6 is keyed by its /64, which one client
/// typically controls. Without connection info (in-process tests) the key is
/// `unknown`.
pub struct ClientKey(pub String);

impl FromRequestParts<AppState> for ClientKey {
    type Rejection = Infallible;

    async fn from_request_parts(parts: &mut Parts, state: &AppState) -> Result<Self, Infallible> {
        let forwarded = state
            .config
            .trust_proxy
            .then(|| forwarded_for(parts))
            .flatten();
        let peer = parts
            .extensions
            .get::<ConnectInfo<SocketAddr>>()
            .map(|c| c.0.ip());
        Ok(ClientKey(
            forwarded
                .or(peer)
                .map(ip_key)
                .unwrap_or_else(|| "unknown".to_owned()),
        ))
    }
}

fn forwarded_for(parts: &Parts) -> Option<IpAddr> {
    let last = parts
        .headers
        .get_all("x-forwarded-for")
        .iter()
        .next_back()?;
    last.to_str().ok()?.rsplit(',').next()?.trim().parse().ok()
}

fn ip_key(ip: IpAddr) -> String {
    match ip.to_canonical() {
        IpAddr::V4(v4) => v4.to_string(),
        IpAddr::V6(v6) => {
            let s = v6.segments();
            format!("{:x}:{:x}:{:x}:{:x}::/64", s[0], s[1], s[2], s[3])
        }
    }
}

async fn notice(
    state: &AppState,
    status: StatusCode,
    code: &str,
    title: &str,
    message: &str,
) -> Response {
    let (site, theme) = base_ctx(state).await;
    match state.renderer.render(
        "notice.html",
        context! { site, theme, code, title, message },
    ) {
        Ok(html) => (status, Html(html)).into_response(),
        Err(e) => server_error(state, "notice.html", &e),
    }
}

pub(crate) async fn closed(state: &AppState) -> Response {
    let (title, message) = if state.live.base() == Lang::Pt {
        (
            "Este formulário não está disponível",
            "Este formulário foi fechado ou não existe.",
        )
    } else {
        ("این فرم در دسترس نیست", "این فرم بسته شده یا وجود ندارد.")
    };
    notice(
        state,
        StatusCode::NOT_FOUND,
        "intake.closed",
        title,
        message,
    )
    .await
}

/// Back to the page (`/` for `home`), scrolled to the form's thank-you note.
/// `Page::check` keeps block ids to `[a-z0-9-]`, so the fragment needs no
/// encoding.
fn sent(state: &AppState, slug: &str, block_id: &str, lang: Option<Lang>) -> Response {
    let prefix = lang.map_or(String::new(), |l| format!("/{}", l.as_str()));
    let path = match (slug, prefix.as_str()) {
        ("home", "") => "/".to_owned(),
        ("home", p) => p.to_owned(),
        (slug, p) => format!("{p}/{slug}"),
    };
    match HeaderValue::try_from(format!("{path}?sent=1#{block_id}")) {
        Ok(to) => (StatusCode::SEE_OTHER, [(header::LOCATION, to)]).into_response(),
        Err(e) => server_error(state, "form redirect", &e),
    }
}

/// `None` when `client` may submit now; else the 429 notice. Every
/// submission past the honeypot counts.
pub(crate) async fn rate_limited(state: &AppState, client: &str) -> Option<Response> {
    let wait = state.intake_limiter.take(client, state.clock.now()).err()?;
    let (title, message) = if state.live.base() == Lang::Pt {
        (
            "Demasiadas tentativas",
            "Demasiadas tentativas; volte a tentar dentro de alguns minutos.",
        )
    } else {
        (
            "تلاش‌ها زیاد بود",
            "تلاش‌ها زیاد بود؛ چند دقیقه بعد دوباره امتحان کنید.",
        )
    };
    let code = "intake.rate_limited";
    let res = notice(state, StatusCode::TOO_MANY_REQUESTS, code, title, message).await;
    Some(RateLimiter::full(wait, res))
}

/// The page again with a form's errors, in the second language `lang`
/// (`None`, the base language: the page itself).
pub(crate) async fn render_in_lang(
    state: &AppState,
    page: &Page,
    form: &FormState,
    lang: Option<Lang>,
) -> Response {
    let (_, shown, pl) = in_lang(state, page, lang).await;
    render_form_page(state, &shown, form, pl.as_ref()).await
}

/// The page as `wanted` shows it, when that is a second language that is
/// ready; else the page itself, in the base language.
async fn in_lang(
    state: &AppState,
    page: &Page,
    wanted: Option<Lang>,
) -> (Option<Lang>, Page, Option<PageLang>) {
    if let Some(l) = wanted
        && let Some(pl) = language::for_lang(state, l, Some(&page.slug)).await
    {
        let shown = language::translated_page(state, l, &page.slug).await;
        return (Some(l), shown.unwrap_or_else(|| page.clone()), Some(pl));
    }
    (None, page.clone(), None)
}

/// The page again with the form's errors, in the language it was sent from.
async fn render_form_page(
    state: &AppState,
    page: &Page,
    form: &FormState,
    pl: Option<&PageLang>,
) -> Response {
    match pl {
        Some(pl) => render_page_in(state, page, form, false, None, None, false, pl).await,
        None => render_page(state, page, form, false, None).await,
    }
}

pub async fn submit(
    State(state): State<AppState>,
    Path((slug, block_id)): Path<(String, String)>,
    ClientKey(client): ClientKey,
    Form(fields): Form<Vec<(String, String)>>,
) -> Response {
    // The published page and the action of the block, found by its id.
    let page = match load_page(&state, &slug).await {
        Ok(Some(p)) => p,
        Ok(None) => return closed(&state).await,
        Err(e) => return server_error(&state, "form page lookup", &e),
    };
    let Some(act) = action::of_block(&page, &block_id) else {
        return closed(&state).await;
    };

    // The language of the page the form was on, when it is a second language
    // that is ready (a value for any other is ignored: the base language).
    let lang_field = fields
        .iter()
        .find(|(k, _)| k == "lang")
        .map(|(_, v)| v.trim().to_owned())
        .unwrap_or_default();
    let wanted: Option<Lang> = serde_json::from_value(serde_json::Value::String(lang_field)).ok();
    let (lang, shown, pl) = in_lang(&state, &page, wanted).await;

    let typed = |errors, values| FormState {
        block_id: Some(block_id.clone()),
        errors,
        values,
        ..Default::default()
    };
    let mark = action::mark_of_block(&shown, &block_id);
    match action::run(&state, &act, &client, &fields, lang, &mark).await {
        // POST/redirect/GET; a filled honeypot is answered the same way.
        Outcome::Pretend | Outcome::Created { .. } => sent(&state, &page.slug, &block_id, lang),
        Outcome::Fields { errors, values } => {
            let form = typed(errors, values);
            render_form_page(&state, &shown, &form, pl.as_ref()).await
        }
        // A block's form is never limited as a buyer's send is.
        Outcome::Limited { .. } => closed(&state).await,
        // The database had no turn to give in time: the form again with what
        // was typed, a sentence for the whole form, and 503.
        Outcome::Busy { values } => {
            let said = crate::wording::t(lang.unwrap_or_default(), "err_busy").to_owned();
            let errors = BTreeMap::from([(crate::public::FORM_WIDE_ERROR.to_owned(), said)]);
            let form = typed(errors, values);
            let mut res = render_form_page(&state, &shown, &form, pl.as_ref()).await;
            *res.status_mut() = StatusCode::SERVICE_UNAVAILABLE;
            res.headers_mut()
                .insert(header::RETRY_AFTER, HeaderValue::from_static("5"));
            res
        }
        Outcome::Answer(res) => res,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn t(secs: i64) -> DateTime<Utc> {
        DateTime::from_timestamp(1_800_000_000 + secs, 0).unwrap()
    }

    #[test]
    fn five_per_window_then_refused_until_it_slides() {
        let l = RateLimiter::intake();
        for i in 0..5 {
            assert!(l.allow("a", t(i)), "hit {i}");
        }
        assert!(!l.allow("a", t(10)));
        assert!(l.allow("b", t(10)), "other keys are independent");
        // The first hit (t=0) leaves the window at t=600.
        assert!(!l.allow("a", t(599)));
        assert!(l.allow("a", t(600)));
        assert!(!l.allow("a", t(600)), "window full again");
    }

    #[test]
    fn refund_takes_back_the_latest_hit() {
        let l = RateLimiter::new(2, Duration::minutes(10), 10);
        l.refund("a"); // nothing to take back
        assert!(l.is_empty());
        assert!(l.allow("a", t(0)));
        assert!(l.allow("a", t(5)));
        assert!(!l.allow("a", t(6)));
        l.refund("a");
        assert!(l.allow("a", t(7)), "the refunded slot is free again");
        assert!(!l.allow("a", t(8)));
        // The oldest hit stays: the window still slides from t=0.
        l.refund("a");
        assert!(l.retry_after("a", t(8)).is_none());
        l.refund("a");
        l.refund("a");
        assert!(l.is_empty(), "an emptied key is dropped");
    }

    #[test]
    fn zero_limit_refuses_always() {
        let l = RateLimiter::new(0, Duration::hours(1), 10);
        assert!(!l.allow("site", t(0)));
        assert!(!l.allow("site", t(1)));
        assert_eq!(l.retry_after("site", t(2)), Some(Duration::hours(1)));
        assert_eq!(l.retry_after("never-seen", t(2)), Some(Duration::hours(1)));
        assert!(l.is_empty());
    }

    #[test]
    fn memory_is_bounded() {
        let l = RateLimiter::new(5, Duration::minutes(10), 3);
        for k in ["a", "b", "c"] {
            assert!(l.allow(k, t(0)));
        }
        // Full of live keys: a new key is refused, known keys still work.
        assert!(!l.allow("d", t(1)));
        assert!(l.allow("a", t(1)));
        assert_eq!(l.len(), 3);
        // Once they expire, a new key prunes them.
        assert!(l.allow("d", t(1000)));
        assert_eq!(l.len(), 1);
    }

    #[test]
    fn periodic_prune_drops_expired_keys() {
        let l = RateLimiter::new(5, Duration::minutes(10), 100_000);
        for i in 0..(PRUNE_EVERY - 1) {
            assert!(l.allow(&format!("k{i}"), t(0)));
        }
        assert_eq!(l.len(), PRUNE_EVERY as usize - 1);
        assert!(l.allow("late", t(1000)));
        assert_eq!(l.len(), 1);
    }

    #[test]
    fn ipv6_keyed_by_slash_64() {
        let a: IpAddr = "2001:db8:1:2:aaaa::1".parse().unwrap();
        let b: IpAddr = "2001:db8:1:2:bbbb::2".parse().unwrap();
        assert_eq!(ip_key(a), ip_key(b));
        let mapped: IpAddr = "::ffff:203.0.113.7".parse().unwrap();
        assert_eq!(ip_key(mapped), "203.0.113.7");
    }

    #[test]
    fn record_counts_only_what_it_is_told_and_stays_bounded() {
        let now = Utc::now();
        let l = RateLimiter::new(2, Duration::minutes(15), 2);
        assert!(l.retry_after("a", now).is_none());
        l.record("a", now);
        assert!(l.retry_after("a", now).is_none());
        l.record("a", now);
        let wait = l.retry_after("a", now).expect("at the limit");
        assert_eq!(wait, Duration::minutes(15));
        // Full of live keys: a new key is not tracked, nothing is evicted.
        l.record("b", now);
        l.record("c", now);
        assert_eq!(l.len(), 2);
        assert!(l.retry_after("a", now).is_some());
        // After the window everything clears.
        assert!(l.retry_after("a", now + Duration::minutes(16)).is_none());
    }
}
