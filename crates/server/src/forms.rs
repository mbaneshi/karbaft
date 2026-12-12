//! `POST /f/{slug}/{block_id}`: the no-JS public form. The first
//! internet-reachable write path, so: honeypot, per-IP limit, a capped body,
//! an anonymous `visitor` actor that may only run `<target>.intake`, and no
//! logging of what the visitor typed (lead data is personal data).

use crate::app::AppState;
use crate::public::{FormState, base_ctx, load_page, render_page, server_error};
use axum::{
    Form,
    extract::{ConnectInfo, FromRequestParts, Path, State},
    http::{HeaderValue, StatusCode, header, request::Parts},
    response::{Html, IntoResponse, Response},
};
use chrono::{DateTime, Duration, Utc};
use karb_core::{
    auth::Actor,
    command::{CommandError, FieldErrors},
    ctx::Ctx,
};
use minijinja::context;
use serde_json::json;
use std::collections::{BTreeMap, HashMap, VecDeque};
use std::convert::Infallible;
use std::net::{IpAddr, SocketAddr};
use std::sync::Mutex;

/// Request bodies above this are refused with 413 before any work.
pub const BODY_LIMIT: usize = 16 * 1024;

const PHONE_ERROR: &str = "شمارهٔ موبایل درست نیست.";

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
        let cutoff = now - self.window;
        h.calls = h.calls.wrapping_add(1);
        let full = h.by_key.len() >= self.max_keys && !h.by_key.contains_key(key);
        if full || h.calls.is_multiple_of(PRUNE_EVERY) {
            h.by_key.retain(|_, q| {
                while q.front().is_some_and(|t| *t <= cutoff) {
                    q.pop_front();
                }
                !q.is_empty()
            });
            if h.by_key.len() >= self.max_keys && !h.by_key.contains_key(key) {
                return false;
            }
        }
        let q = h.by_key.entry(key.to_owned()).or_default();
        while q.front().is_some_and(|t| *t <= cutoff) {
            q.pop_front();
        }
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
        let cutoff = now - self.window;
        let q = h.by_key.get_mut(key)?;
        while q.front().is_some_and(|t| *t <= cutoff) {
            q.pop_front();
        }
        if q.len() < self.limit {
            return None;
        }
        q.front().map(|oldest| *oldest + self.window - now)
    }

    /// Counts one event for `key`. When the map is full of live keys the
    /// event is dropped rather than evicting another key.
    pub fn record(&self, key: &str, now: DateTime<Utc>) {
        let mut h = self.inner.lock().unwrap_or_else(|p| p.into_inner());
        let cutoff = now - self.window;
        if h.by_key.len() >= self.max_keys && !h.by_key.contains_key(key) {
            h.by_key.retain(|_, q| {
                while q.front().is_some_and(|t| *t <= cutoff) {
                    q.pop_front();
                }
                !q.is_empty()
            });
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

/// Persian copy for the validation codes a lead form can produce (mirrors
/// the dashboard's `fieldMessage`).
pub(crate) fn field_message(code: &str) -> &'static str {
    match code {
        "required" => "این خانه لازم است.",
        "minLength" => "این خانه نباید خالی باشد.",
        "maxLength" => "بلندتر از حد مجاز است.",
        "phone" => PHONE_ERROR,
        _ => "مقدار درست نیست.",
    }
}

/// `/data/<field>...` codes to `{ field: Persian message }`.
fn field_errors(e: &FieldErrors) -> BTreeMap<String, String> {
    e.codes
        .iter()
        .filter_map(|(pointer, code)| {
            let field = pointer.strip_prefix("/data/")?.split('/').next()?;
            Some((field.to_owned(), field_message(code).to_owned()))
        })
        .collect()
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

async fn closed(state: &AppState) -> Response {
    notice(
        state,
        StatusCode::NOT_FOUND,
        "intake.closed",
        "این فرم در دسترس نیست",
        "این فرم بسته شده یا وجود ندارد.",
    )
    .await
}

/// Back to the page (`/` for `home`), scrolled to the form's thank-you note.
/// `Page::check` keeps block ids to `[a-z0-9-]`, so the fragment needs no
/// encoding.
fn sent(state: &AppState, slug: &str, block_id: &str) -> Response {
    let path = if slug == "home" {
        "/".to_owned()
    } else {
        format!("/{slug}")
    };
    match HeaderValue::try_from(format!("{path}?sent=1#{block_id}")) {
        Ok(to) => (StatusCode::SEE_OTHER, [(header::LOCATION, to)]).into_response(),
        Err(e) => server_error(state, "form redirect", &e),
    }
}

pub async fn submit(
    State(state): State<AppState>,
    Path((slug, block_id)): Path<(String, String)>,
    ClientKey(client): ClientKey,
    Form(fields): Form<Vec<(String, String)>>,
) -> Response {
    // 1. The published page, its form block, and an enabled intake target.
    let page = match load_page(&state, &slug).await {
        Ok(Some(p)) => p,
        Ok(None) => return closed(&state).await,
        Err(e) => return server_error(&state, "form page lookup", &e),
    };
    let target = page
        .doc
        .sections
        .iter()
        .flat_map(|s| s.blocks.iter())
        .find(|b| b.id == block_id && b.type_ == "form")
        .and_then(|b| b.props["target"].as_str())
        .map(str::to_owned);
    let Some(target) = target else {
        return closed(&state).await;
    };
    let perms = state.modules.intake_perms();
    if !perms.iter().any(|p| *p == format!("{target}:intake")) {
        return closed(&state).await;
    }

    // First value wins; everything is trimmed. Only these three are read:
    // `page` comes from the URL, anything else (e.g. `status`) is ignored.
    let field = |name: &str| {
        fields
            .iter()
            .find(|(k, _)| k == name)
            .map(|(_, v)| v.trim().to_owned())
            .unwrap_or_default()
    };

    // 2. Honeypot: pretend it worked.
    if !field("website").is_empty() {
        return sent(&state, &page.slug, &block_id);
    }

    // 3. Per-IP limit; every submission past the honeypot counts.
    if !state.intake_limiter.allow(&client, state.clock.now()) {
        let mut res = notice(
            &state,
            StatusCode::TOO_MANY_REQUESTS,
            "intake.rate_limited",
            "تلاش‌ها زیاد بود",
            "تلاش‌ها زیاد بود؛ چند دقیقه بعد دوباره امتحان کنید.",
        )
        .await;
        res.headers_mut()
            .insert(header::RETRY_AFTER, HeaderValue::from_static("600"));
        return res;
    }

    let values: BTreeMap<String, String> = ["name", "phone", "message"]
        .into_iter()
        .map(|k| (k.to_owned(), field(k)))
        .collect();
    let rerender = |errors: BTreeMap<String, String>| FormState {
        sent: false,
        block_id: Some(block_id.clone()),
        errors,
        values: values.clone(),
        ..Default::default()
    };

    // 4. Intake (the core normalizes the phone: `x-type: phone`) as an anonymous visitor.
    let ctx = Ctx {
        actor: Actor::visitor(perms),
        clock: state.clock.clone(),
        ids: state.ids.clone(),
        cause: None,
    };
    let input = json!({"data": {
        "name": values["name"],
        "phone": values["phone"],
        "message": values["message"],
        "page": page.slug,
    }});
    match state
        .commands
        .run(&ctx, &format!("{target}.intake"), input)
        .await
    {
        // 5. POST/redirect/GET.
        Ok(_) => sent(&state, &page.slug, &block_id),
        Err(CommandError::Invalid(e)) => {
            let errors = field_errors(&e);
            if errors.is_empty() {
                // Codes only: messages may quote what the visitor typed.
                tracing::warn!(target_type = %target, codes = ?e.codes, "form intake rejected at the root");
                return server_error(&state, "form intake", &"invalid input");
            }
            render_page(&state, &page, &rerender(errors), false, None).await
        }
        Err(
            CommandError::Forbidden { .. }
            | CommandError::NotFound(_)
            | CommandError::ModuleDisabled
            | CommandError::ModuleUnknown,
        ) => closed(&state).await,
        Err(e) => server_error(&state, "form intake", &e),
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
    fn codes_map_to_persian() {
        let mut e = FieldErrors::default();
        e.insert("/data/name".into(), "minLength".into(), "x".into());
        e.insert("/data/phone".into(), "phone".into(), "x".into());
        e.insert("/data/message".into(), "maxLength".into(), "x".into());
        let m = field_errors(&e);
        assert_eq!(m["name"], "این خانه نباید خالی باشد.");
        assert_eq!(m["phone"], PHONE_ERROR);
        assert_eq!(m["message"], "بلندتر از حد مجاز است.");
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
