//! `POST /hooks/{provider}/{secret}`: where a provider pushes an event to this site (slice F2b of
//! the inbound intake; design: docs/superpowers/specs/2026-12-22-inbound-event-intake-design.md).
//!
//! The checks run cheapest first and every failure closes: provider known, path secret, content
//! type, declared size, rate limits, the capped read of the raw body, the provider's own
//! verification, the replay window, then de-duplication and storage in one transaction. What the
//! event means is decided later by a job (F2c); the route only accepts it, once, and answers fast.
//!
//! Nothing a sender typed is ever logged: a log line carries the provider and the outcome only.

use crate::app::AppState;
use crate::forms::{ClientKey, RateLimiter};
use async_trait::async_trait;
use axum::{
    Router,
    body::Body,
    extract::{Path, State},
    http::{HeaderMap, StatusCode, Uri, header},
    response::{IntoResponse, Response},
    routing::post,
};
use chrono::{DateTime, Duration, Utc};
use karb_core::capability::inbound::{
    Headers, InboundProvider, Query, Refusal, SecretSet, SiteLane, Verified, check_lane,
    constant_time_eq,
};
use karb_core::inbound::{self, Recorded};
use sqlx::SqliteConnection;
use std::collections::{BTreeMap, HashMap};
use std::sync::{Arc, Mutex, RwLock};

/// The body cap unless a provider asks for more.
pub const DEFAULT_BODY_CAP: usize = 64 * 1024;
/// The most a provider may ask for.
pub const MAX_BODY_CAP: usize = 1024 * 1024;
/// A path secret is at least this many characters of `[A-Za-z0-9_-]` (22 is 128 bits of base64url).
pub const MIN_PATH_SECRET: usize = 22;

/// Work to do in the same transaction that stores a new event: F2c writes the processing job here.
#[async_trait]
pub trait EventSink: Send + Sync {
    async fn accepted(
        &self,
        tx: &mut SqliteConnection,
        id: &str,
        provider: &str,
        event_id: &str,
        at: DateTime<Utc>,
    ) -> anyhow::Result<()>;
}

struct NoSink;

#[async_trait]
impl EventSink for NoSink {
    async fn accepted(
        &self,
        _: &mut SqliteConnection,
        _: &str,
        _: &str,
        _: &str,
        _: DateTime<Utc>,
    ) -> anyhow::Result<()> {
        Ok(())
    }
}

/// One enabled provider on this site.
pub struct Hook {
    provider: Arc<dyn InboundProvider>,
    path_secrets: SecretSet,
    secrets: SecretSet,
    max_body: usize,
}

/// The providers enabled on this site, the limits, the counters and the sink.
pub struct Inbound {
    lane: Mutex<SiteLane>,
    handlers: RwLock<HashMap<String, Arc<dyn crate::inbound_work::InboundHandler>>>,
    hooks: RwLock<HashMap<String, Arc<Hook>>>,
    sink: RwLock<Arc<dyn EventSink>>,
    by_route: RateLimiter,
    by_address: RateLimiter,
    counts: Mutex<BTreeMap<String, u64>>,
}

impl Default for Inbound {
    fn default() -> Inbound {
        Inbound::new()
    }
}

impl Inbound {
    /// A site is in the Iranian lane until its configuration says otherwise, so no foreign
    /// provider can be enabled by accident.
    pub fn new() -> Inbound {
        Inbound {
            lane: Mutex::new(SiteLane::Iran),
            handlers: RwLock::default(),
            hooks: RwLock::default(),
            sink: RwLock::new(Arc::new(NoSink)),
            by_route: RateLimiter::new(600, Duration::minutes(1), 64),
            by_address: RateLimiter::new(120, Duration::minutes(1), 10_000),
            counts: Mutex::default(),
        }
    }

    pub fn set_lane(&self, lane: SiteLane) {
        *self.lane.lock().unwrap_or_else(|p| p.into_inner()) = lane;
    }

    pub fn set_sink(&self, sink: Arc<dyn EventSink>) {
        *self.sink.write().unwrap_or_else(|p| p.into_inner()) = sink;
    }

    /// Enables a provider. Refused when its lane differs from the site's, when the path secret
    /// is too short or not URL-safe, when there is no credential secret, or when the body cap
    /// is zero or above [`MAX_BODY_CAP`].
    pub fn register(
        &self,
        provider: Arc<dyn InboundProvider>,
        path_secrets: SecretSet,
        secrets: SecretSet,
        max_body: usize,
    ) -> Result<(), String> {
        let lane = *self.lane.lock().unwrap_or_else(|p| p.into_inner());
        check_lane(provider.as_ref(), lane)?;
        let id = provider.id().to_owned();
        if path_secrets.is_empty()
            || !path_secrets.iter().all(|s| {
                s.len() >= MIN_PATH_SECRET
                    && s.iter()
                        .all(|b| b.is_ascii_alphanumeric() || *b == b'-' || *b == b'_')
            })
        {
            return Err(format!(
                "inbound provider {id}: path secrets need {MIN_PATH_SECRET} or more of A-Z a-z 0-9 - _"
            ));
        }
        if secrets.is_empty() {
            return Err(format!("inbound provider {id}: no credential secret"));
        }
        if max_body == 0 || max_body > MAX_BODY_CAP {
            return Err(format!("inbound provider {id}: body cap out of range"));
        }
        self.hooks
            .write()
            .unwrap_or_else(|p| p.into_inner())
            .insert(
                id,
                Arc::new(Hook {
                    provider,
                    path_secrets,
                    secrets,
                    max_body,
                }),
            );
        Ok(())
    }

    /// Who handles events of `kind` once the processing job has read them. One handler per kind;
    /// a kind with none is counted as unhandled and its event is marked done.
    pub fn set_handler(&self, kind: &str, handler: Arc<dyn crate::inbound_work::InboundHandler>) {
        self.handlers
            .write()
            .unwrap_or_else(|p| p.into_inner())
            .insert(kind.to_owned(), handler);
    }

    pub(crate) fn handler(
        &self,
        kind: &str,
    ) -> Option<Arc<dyn crate::inbound_work::InboundHandler>> {
        self.handlers
            .read()
            .unwrap_or_else(|p| p.into_inner())
            .get(kind)
            .cloned()
    }

    /// The enabled provider with this id, for the processing job.
    pub(crate) fn provider(&self, id: &str) -> Option<Arc<dyn InboundProvider>> {
        self.hook(id).map(|h| h.provider.clone())
    }

    fn hook(&self, provider: &str) -> Option<Arc<Hook>> {
        self.hooks
            .read()
            .unwrap_or_else(|p| p.into_inner())
            .get(provider)
            .cloned()
    }

    /// Counters as `provider:outcome`, for status and tests. Unknown providers share one name
    /// so a flood of made-up addresses cannot grow the map.
    pub fn counts(&self) -> BTreeMap<String, u64> {
        self.counts
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .clone()
    }

    pub(crate) fn count(&self, provider: &str, outcome: &str) {
        tracing::info!(provider, outcome, "inbound");
        *self
            .counts
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .entry(format!("{provider}:{outcome}"))
            .or_default() += 1;
    }
}

/// The provider a configuration entry names, or `None` for an id this build does not know.
fn provider_for(id: &str) -> Option<Arc<dyn InboundProvider>> {
    match id {
        "telegram" => Some(Arc::new(karb_provider_telegram::TelegramHook)),
        "instagram" => Some(Arc::new(karb_provider_instagram::InstagramHook)),
        "gowa" => Some(Arc::new(karb_provider_gowa::GowaHook)),
        _ => None,
    }
}

/// A secret read from its file: surrounding whitespace is trimmed, and an error names the file
/// but never what it held.
fn read_secret(path: &std::path::Path) -> anyhow::Result<Vec<u8>> {
    let text = std::fs::read_to_string(path)
        .map_err(|e| anyhow::anyhow!("reading {}: {}", path.display(), e.kind()))?;
    Ok(text.trim().as_bytes().to_vec())
}

impl Inbound {
    /// Sets the site's lane and enables every `[[inbound]]` entry. Any problem is an error, so a
    /// site with a wrong lane, an unknown provider or an unreadable or weak secret does not start.
    pub fn configure(
        &self,
        lane: SiteLane,
        entries: &[karb_core::config::InboundConfig],
    ) -> anyhow::Result<()> {
        self.set_lane(lane);
        for e in entries {
            let provider = provider_for(&e.provider)
                .ok_or_else(|| anyhow::anyhow!("[[inbound]] {}: no such provider", e.provider))?;
            let path = SecretSet::new(vec![read_secret(&e.path_secret_file)?]);
            let secrets = SecretSet::new(
                e.secret_files
                    .iter()
                    .map(|f| read_secret(f))
                    .collect::<anyhow::Result<_>>()?,
            );
            self.register(
                provider,
                path,
                secrets,
                e.max_body.unwrap_or(DEFAULT_BODY_CAP),
            )
            .map_err(|m| anyhow::anyhow!("[[inbound]] {}: {m}", e.provider))?;
        }
        Ok(())
    }
}

pub fn routes() -> Router<AppState> {
    Router::new().route("/hooks/{provider}/{secret}", post(receive).get(challenge))
}

fn plain(status: StatusCode, body: &'static str) -> Response {
    (status, body).into_response()
}

fn path_secret_ok(hook: &Hook, given: &str) -> bool {
    // Every secret is compared, so the time taken does not say which one matched.
    hook.path_secrets
        .iter()
        .fold(false, |hit, s| constant_time_eq(s, given.as_bytes()) | hit)
}

fn request_headers(h: &HeaderMap) -> Headers {
    h.iter()
        .fold(Headers::default(), |acc, (k, v)| match v.to_str() {
            Ok(v) => acc.with(k.as_str(), v),
            Err(_) => acc,
        })
}

fn query_of(uri: &Uri) -> Query {
    url::form_urlencoded::parse(uri.query().unwrap_or("").as_bytes())
        .fold(Query::default(), |q, (k, v)| q.with(&k, &v))
}

/// The limits shared by both methods; `Some(response)` when the request is refused.
fn limited(state: &AppState, provider: &str, client: &str, now: DateTime<Utc>) -> Option<Response> {
    let inbound = &state.inbound;
    if inbound.by_route.allow(provider, now)
        && inbound
            .by_address
            .allow(&format!("{provider}:{client}"), now)
    {
        return None;
    }
    inbound.count(provider, "limited");
    Some(plain(StatusCode::TOO_MANY_REQUESTS, "slow down"))
}

async fn receive(
    State(state): State<AppState>,
    Path((provider, secret)): Path<(String, String)>,
    ClientKey(client): ClientKey,
    headers: HeaderMap,
    body: Body,
) -> Response {
    let inbound = &state.inbound;
    let Some(hook) = inbound.hook(&provider) else {
        inbound.count("_unknown", "no_provider");
        return plain(StatusCode::NOT_FOUND, "not found");
    };
    let p = hook.provider.id().to_owned();
    if !path_secret_ok(&hook, &secret) {
        inbound.count(&p, "bad_path");
        return plain(StatusCode::NOT_FOUND, "not found");
    }
    let json = headers
        .get(header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .is_some_and(|v| v.to_ascii_lowercase().starts_with("application/json"));
    if !json {
        inbound.count(&p, "bad_type");
        return plain(StatusCode::UNSUPPORTED_MEDIA_TYPE, "refused");
    }
    let declared = headers
        .get(header::CONTENT_LENGTH)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.parse::<usize>().ok());
    if declared.is_some_and(|n| n > hook.max_body) {
        inbound.count(&p, "too_large");
        return plain(StatusCode::PAYLOAD_TOO_LARGE, "too large");
    }
    let now = state.clock.now();
    if let Some(refused) = limited(&state, &p, &client, now) {
        return refused;
    }
    let Ok(raw) = axum::body::to_bytes(body, hook.max_body).await else {
        // Over the cap while streaming, or the sender hung up: either way nothing is kept.
        inbound.count(&p, "too_large");
        return plain(StatusCode::PAYLOAD_TOO_LARGE, "too large");
    };
    let verified = match hook
        .provider
        .verify(&request_headers(&headers), &raw, &hook.secrets)
    {
        Ok(v) => v,
        Err(Refusal::Malformed) => {
            inbound.count(&p, "malformed");
            return plain(StatusCode::BAD_REQUEST, "refused");
        }
        Err(_) => {
            inbound.count(&p, "bad_credential");
            return plain(StatusCode::UNAUTHORIZED, "refused");
        }
    };
    if verified
        .timestamp
        .is_some_and(|t| !inbound::within_replay_window(now, t))
    {
        inbound.count(&p, "stale");
        return plain(StatusCode::UNAUTHORIZED, "refused");
    }
    let Ok(text) = String::from_utf8(raw.to_vec()) else {
        inbound.count(&p, "malformed");
        return plain(StatusCode::BAD_REQUEST, "refused");
    };
    let sink = inbound
        .sink
        .read()
        .unwrap_or_else(|e| e.into_inner())
        .clone();
    match store(&state, &*sink, &p, &verified, now, &text).await {
        Ok(Recorded::New(_)) => {
            inbound.count(&p, "accepted");
            plain(StatusCode::OK, "ok")
        }
        Ok(Recorded::Duplicate) => {
            inbound.count(&p, "duplicate");
            plain(StatusCode::OK, "ok")
        }
        Ok(Recorded::Rejected(_)) => {
            inbound.count(&p, "malformed");
            plain(StatusCode::BAD_REQUEST, "refused")
        }
        Err(_) => {
            // Nothing is kept, so the provider's own retry is the recovery.
            inbound.count(&p, "store_error");
            plain(StatusCode::INTERNAL_SERVER_ERROR, "try again")
        }
    }
}

/// The event and the sink's work commit together or not at all.
async fn store(
    state: &AppState,
    sink: &dyn EventSink,
    provider: &str,
    verified: &Verified,
    now: DateTime<Utc>,
    body: &str,
) -> anyhow::Result<Recorded> {
    let id = state.ids.new_id();
    let mut tx = state.pool.begin_with("BEGIN IMMEDIATE").await?;
    let recorded = inbound::record(&mut tx, &id, provider, verified, now, body).await?;
    if let Recorded::New(id) = &recorded {
        sink.accepted(&mut tx, id, provider, &verified.event_id, now)
            .await?;
    }
    tx.commit().await?;
    Ok(recorded)
}

/// `GET` of the same address: a provider that confirms the address with a challenge.
async fn challenge(
    State(state): State<AppState>,
    Path((provider, secret)): Path<(String, String)>,
    ClientKey(client): ClientKey,
    uri: Uri,
) -> Response {
    let inbound = &state.inbound;
    let Some(hook) = inbound.hook(&provider) else {
        inbound.count("_unknown", "no_provider");
        return plain(StatusCode::NOT_FOUND, "not found");
    };
    let p = hook.provider.id().to_owned();
    if !path_secret_ok(&hook, &secret) {
        inbound.count(&p, "bad_path");
        return plain(StatusCode::NOT_FOUND, "not found");
    }
    if let Some(refused) = limited(&state, &p, &client, state.clock.now()) {
        return refused;
    }
    match hook.provider.handshake(&query_of(&uri), &hook.secrets) {
        Some(reply) => {
            inbound.count(&p, "handshake");
            (
                StatusCode::from_u16(reply.status).unwrap_or(StatusCode::OK),
                reply.body,
            )
                .into_response()
        }
        None => {
            inbound.count(&p, "bad_handshake");
            plain(StatusCode::NOT_FOUND, "not found")
        }
    }
}
