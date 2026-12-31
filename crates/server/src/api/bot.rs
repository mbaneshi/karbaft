//! The chat link over HTTP (spec §5 "Chat link").
//!
//! - `POST /bot/link-codes` (session, `agent:chat`): a one-time code.
//! - `POST /bot/links/redeem` (no auth; the code is the credential): the
//!   bearer token, returned here once. Misses are rate-limited per
//!   `external_ref` and per site; over either limit the request is refused
//!   before the database is touched.
//! - `POST /bot/chat` (bearer token only, never a session): one agent turn,
//!   idempotent on `turn_ref`. The token authorises this route and nothing
//!   else: [`BotUser`] is its only extractor, and the session extractor
//!   reads the cookie only.
//! - `GET /bot/links`, `DELETE /bot/links/{id}` (session): the caller's own
//!   links.

use crate::{
    api::auth::{CurrentUser, Proof, proven},
    app::AppState,
    limiter::{ClientKey, RateLimiter},
    problem::Problem,
};
use axum::{
    Json, Router,
    extract::{FromRequestParts, Path, State},
    http::{HeaderValue, StatusCode, header, request::Parts},
    response::{IntoResponse, Response},
    routing::{delete, get, post},
};
use chrono::Duration;
use karb_core::{
    auth::{Actor, User},
    bot_link::{self, LinkError},
    config::Config,
    ctx::Ctx,
    policy::Decision,
};
use karb_engine::{ChatError, agent};
use serde::Deserialize;
use serde_json::{Value, json};

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/bot/link-codes", post(link_code))
        .route("/bot/links/redeem", post(redeem))
        .route("/bot/chat", post(chat))
        .route("/bot/links", get(links))
        .route("/bot/links/{id}", delete(unlink))
}

/// Redeem misses: 5 per `external_ref` and 20 per site, per 10 minutes.
/// `serial` is held across check → redeem → record, so a parallel burst
/// cannot pass the check before its misses are counted (redeems already
/// serialize on SQLite's write lock).
pub struct BotLimits {
    pub by_ref: RateLimiter,
    pub by_site: RateLimiter,
    pub serial: tokio::sync::Mutex<()>,
}

impl Default for BotLimits {
    fn default() -> Self {
        BotLimits {
            by_ref: RateLimiter::new(5, Duration::minutes(10), 10_000),
            by_site: RateLimiter::new(20, Duration::minutes(10), 1),
            serial: tokio::sync::Mutex::new(()),
        }
    }
}

/// The one key of the per-site limiter (one site per process state).
const SITE_KEY: &str = "site";

/// The user behind `Authorization: Bearer <bot token>`. Any failure is a
/// bare 401: the response never says whether a token existed, expired or
/// was revoked.
pub struct BotUser(pub User);

impl FromRequestParts<AppState> for BotUser {
    type Rejection = Problem;

    async fn from_request_parts(parts: &mut Parts, state: &AppState) -> Result<Self, Problem> {
        let token = parts
            .headers
            .get(header::AUTHORIZATION)
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.strip_prefix("Bearer "))
            .map(str::trim)
            .filter(|t| !t.is_empty())
            .ok_or_else(Problem::unauthorized)?;
        match bot_link::resolve(&state.pool, state.clock.as_ref(), token).await {
            Ok(Some((_, user))) => Ok(BotUser(user)),
            Ok(None) => Err(Problem::unauthorized()),
            Err(e) => {
                tracing::warn!(error = %e, "bot token lookup failed");
                Err(Problem::unauthorized())
            }
        }
    }
}

fn require_chat(state: &AppState, user: &Actor) -> Result<(), Problem> {
    match state.policy.check(user, "agent:chat") {
        Decision::Allow => Ok(()),
        Decision::Deny { .. } => Err(Problem::forbidden()),
    }
}

fn no_store(body: Value) -> Response {
    (
        [(header::CACHE_CONTROL, HeaderValue::from_static("no-store"))],
        Json(body),
    )
        .into_response()
}

/// `{code, expires_at}`; the code is shown once.
async fn link_code(
    State(state): State<AppState>,
    ClientKey(client): ClientKey,
    CurrentUser(user): CurrentUser,
    body: Option<Json<Proof>>,
) -> Result<Response, Problem> {
    require_chat(&state, &user)?;
    let proof = body.map(|Json(p)| p).unwrap_or_default();
    proven(&state, &client, &user, &proof).await?;
    let issued = bot_link::issue_code(
        &state.pool,
        state.clock.as_ref(),
        &user.sub,
        &state.config.bot_site_prefix(),
    )
    .await
    .map_err(|e| Problem::internal(&e))?;
    Ok(no_store(
        json!({ "code": issued.code, "expires_at": issued.expires_at }),
    ))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RedeemIn {
    code: String,
    external_ref: String,
}

fn invalid_ref() -> Problem {
    Problem::invalid_field(
        "/external_ref",
        "invalid",
        "external_ref must be 1 to 128 characters",
    )
}

/// `{token, link_id, expires_at}`; 404 `bot.invalid_code`; 429 when the
/// ref or the site is over its miss limit.
async fn redeem(
    State(state): State<AppState>,
    body: Result<Json<RedeemIn>, axum::extract::rejection::JsonRejection>,
) -> Result<Response, Problem> {
    let Json(input) = body?;
    // Validated here too, so a malformed ref costs no limiter key.
    let external_ref = input.external_ref.trim();
    if external_ref.is_empty() || external_ref.chars().count() > bot_link::MAX_EXTERNAL_REF_CHARS {
        return Err(invalid_ref());
    }
    let limits = &state.bot_limits;
    let _serial = limits.serial.lock().await;
    let now = state.clock.now();
    let wait = [
        limits.by_ref.retry_after(external_ref, now),
        limits.by_site.retry_after(SITE_KEY, now),
    ]
    .into_iter()
    .flatten()
    .max();
    if let Some(wait) = wait {
        tracing::warn!("chat link redeem throttled");
        let secs = wait.num_seconds().max(1).to_string();
        return Ok((
            [(
                header::RETRY_AFTER,
                HeaderValue::from_str(&secs).expect("digits"),
            )],
            Problem::rate_limited(),
        )
            .into_response());
    }
    match bot_link::redeem(&state.pool, state.clock.as_ref(), &input.code, external_ref).await {
        Ok(r) => Ok(no_store(json!({
            "token": r.token,
            "link_id": r.link_id,
            "expires_at": r.expires_at,
        }))),
        Err(LinkError::InvalidCode) => {
            limits.by_ref.record(external_ref, now);
            limits.by_site.record(SITE_KEY, now);
            Err(Problem::new(
                StatusCode::NOT_FOUND,
                "bot.invalid_code",
                "the code is invalid or has expired",
            ))
        }
        Err(LinkError::InvalidRef) => Err(invalid_ref()),
        Err(LinkError::Other(e)) => Err(Problem::internal(&e)),
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ChatIn {
    conversation_id: Option<String>,
    text: String,
    turn_ref: String,
}

const MAX_TEXT: usize = 2000;
const MAX_TURN_REF: usize = 64;

/// `^[A-Za-z0-9:_-]{1,64}$`.
pub(super) fn valid_turn_ref(r: &str) -> bool {
    (1..=MAX_TURN_REF).contains(&r.len())
        && r.bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b':' | b'_' | b'-'))
}

pub(super) fn bad_turn_ref() -> Problem {
    Problem::invalid_field(
        "/turn_ref",
        "pattern",
        "turn_ref must be 1 to 64 of A-Z a-z 0-9 : _ -",
    )
}

async fn has_wallet(state: &AppState) -> Result<bool, Problem> {
    let row: Option<i64> = sqlx::query_scalar("SELECT 1 FROM wallet WHERE id = 1")
        .fetch_optional(&state.pool)
        .await
        .map_err(|e| Problem::internal(&e.into()))?;
    Ok(row.is_some())
}

/// What either path answers.
struct Reply {
    conversation_id: String,
    reply: String,
    changeset_id: Option<String>,
    proposal_ids: Vec<String>,
}

/// A spawned turn's result; 500 when its task died.
async fn joined<T>(turn: tokio::task::JoinHandle<T>) -> Result<T, Problem> {
    turn.await.map_err(|e| {
        tracing::error!(panicked = e.is_panic(), "bot chat turn task failed");
        Problem::new(
            StatusCode::INTERNAL_SERVER_ERROR,
            "internal",
            "internal server error",
        )
    })
}

/// One agent turn as the agent of the linked user: what `/agent/chat` does,
/// plus `turn_ref` idempotency and a `review_url` for a proposal.
async fn chat(
    State(state): State<AppState>,
    BotUser(user): BotUser,
    body: Result<Json<ChatIn>, axum::extract::rejection::JsonRejection>,
) -> Result<Json<Value>, Problem> {
    require_chat(&state, &user)?;
    let Json(input) = body?;
    let len = input.text.chars().count();
    if input.text.trim().is_empty() || len > MAX_TEXT {
        return Err(Problem::invalid_field(
            "/text",
            if len > MAX_TEXT {
                "maxLength"
            } else {
                "minLength"
            },
            "text must be 1 to 2000 characters",
        ));
    }
    if !valid_turn_ref(&input.turn_ref) {
        return Err(bad_turn_ref());
    }
    if state.config.bot.require_wallet && !has_wallet(&state).await? {
        return Err(Problem::new(
            StatusCode::CONFLICT,
            "wallet_required",
            "this site has no wallet; chat needs one",
        ));
    }
    // A message the engine already holds stays the engine's after the switch
    // is turned off: the kernel's path would run and file it again.
    let engine = state
        .assistant
        .on()
        .await
        .map_err(|e| Problem::internal(&e))?
        || state
            .assistant
            .has_turn(&user, &input.turn_ref)
            .await
            .map_err(|e| Problem::internal(&e))?;
    // Spawned so a client disconnect cannot cancel the turn mid-way. If the
    // turn panics, core's guard clears its `running` row, and the engine's
    // releases its run's lease.
    let out = if engine {
        let assistant = state.assistant.clone();
        joined(tokio::spawn(async move {
            assistant
                .bot_chat(
                    &user,
                    input.conversation_id.as_deref(),
                    &input.text,
                    &input.turn_ref,
                )
                .await
        }))
        .await?
        .map(|o| Reply {
            conversation_id: o.conversation_id,
            reply: o.reply,
            changeset_id: o.changeset_id,
            proposal_ids: o.proposal_ids,
        })?
    } else if let Some(done) = paused_replay(&state, &user, &input.turn_ref).await? {
        done
    } else {
        let ctx = Ctx {
            lang: None,
            actor: Actor::agent_for(&user),
            clock: state.clock.clone(),
            ids: state.ids.clone(),
            cause: None,
        };
        let deps = state.agent.clone();
        joined(tokio::spawn(async move {
            agent::run_bot_turn(
                &deps,
                &ctx,
                input.conversation_id.as_deref(),
                &input.text,
                &input.turn_ref,
            )
            .await
        }))
        .await?
        .map(|o| Reply {
            conversation_id: o.conversation_id,
            reply: o.reply,
            changeset_id: o.changeset_id,
            proposal_ids: o.proposal_ids,
        })?
    };
    let review_url = out.changeset_id.as_ref().map(|_| review_url(&state.config));
    Ok(Json(json!({
        "reply": out.reply,
        "conversation_id": out.conversation_id,
        "changeset_id": out.changeset_id,
        "proposal_ids": out.proposal_ids,
        "review_url": review_url,
    })))
}

/// While the agents are stopped, the kernel's path answers as the engine's
/// does: a message it already answered gets that answer again (no model
/// call), one it is still working on is `TurnInProgress`, and a new one is
/// refused with `agent.paused` before anything is stored. `None`: not
/// stopped, the kernel's turn runs.
async fn paused_replay(
    state: &AppState,
    user: &Actor,
    turn_ref: &str,
) -> Result<Option<Reply>, Problem> {
    if !super::agent::assistant_paused(state).await? {
        return Ok(None);
    }
    match state.assistant.kernel_bot_turn(user, turn_ref).await? {
        Some(o) => Ok(Some(Reply {
            conversation_id: o.conversation_id,
            reply: o.reply,
            changeset_id: o.changeset_id,
            proposal_ids: o.proposal_ids,
        })),
        None => Err(ChatError::Paused.into()),
    }
}

/// The dashboard page that lists proposed changesets, under `base_url`
/// whether or not it ends in `/` (`https://x.example.ir/site` →
/// `https://x.example.ir/site/admin/agent`).
fn review_url(config: &Config) -> String {
    let mut base = config.base_url.clone();
    if !base.path().ends_with('/') {
        let path = format!("{}/", base.path());
        base.set_path(&path);
    }
    base.set_query(None);
    base.set_fragment(None);
    base.join("admin/agent")
        .map_or_else(|_| base.to_string(), |u| u.to_string())
}

/// `{links: [{id, external_ref, created_at, expires_at, last_used_at}]}`:
/// the caller's active links, newest first. Never a token.
async fn links(
    State(state): State<AppState>,
    CurrentUser(user): CurrentUser,
) -> Result<Json<Value>, Problem> {
    let links = bot_link::list(&state.pool, state.clock.as_ref(), &user.sub)
        .await
        .map_err(|e| Problem::internal(&e))?;
    Ok(Json(json!({ "links": links })))
}

/// 204, or 404 `bot.link_not_found` unless it is the caller's active link.
async fn unlink(
    State(state): State<AppState>,
    CurrentUser(user): CurrentUser,
    Path(id): Path<String>,
) -> Result<StatusCode, Problem> {
    let revoked = bot_link::revoke(&state.pool, &user.sub, &id)
        .await
        .map_err(|e| Problem::internal(&e))?;
    if revoked {
        Ok(StatusCode::NO_CONTENT)
    } else {
        Err(Problem::new(
            StatusCode::NOT_FOUND,
            "bot.link_not_found",
            "link not found",
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::{review_url, valid_turn_ref};
    use karb_core::config::Config;

    #[test]
    fn review_url_ignores_a_missing_trailing_slash() {
        for (base, want) in [
            ("https://x.example.ir/", "https://x.example.ir/admin/agent"),
            ("https://x.example.ir", "https://x.example.ir/admin/agent"),
            (
                "https://x.example.ir/site",
                "https://x.example.ir/site/admin/agent",
            ),
            (
                "https://x.example.ir/site/",
                "https://x.example.ir/site/admin/agent",
            ),
            (
                "https://x.example.ir/site?q=1#f",
                "https://x.example.ir/site/admin/agent",
            ),
        ] {
            let config = Config {
                base_url: base.parse().unwrap(),
                ..Config::minimal("/tmp/unused")
            };
            assert_eq!(review_url(&config), want, "{base}");
        }
    }

    #[test]
    fn turn_ref_pattern() {
        for ok in ["a", "x:123", "A-z_0:9", &"a".repeat(64)] {
            assert!(valid_turn_ref(ok), "{ok}");
        }
        for bad in ["", "a b", "a/b", "é", "a.b", &"a".repeat(65)] {
            assert!(!valid_turn_ref(bad), "{bad}");
        }
    }
}
