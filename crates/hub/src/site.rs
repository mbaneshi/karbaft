//! Client for the two site routes the hub relays to (`/v1/bot/links/redeem`
//! and `/v1/bot/chat`), plus an in-memory double for handler tests.
//!
//! Errors are mapped from the HTTP status and the problem `code` field, plus
//! the charge of a stopped answer. No text from a site response body ever
//! lands in a [`SiteError`], a log line or a chat message, and the bearer
//! token is never logged.

use async_trait::async_trait;
use reqwest::{Client, RequestBuilder, StatusCode, redirect::Policy};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, VecDeque};
use std::fmt;
use std::sync::Mutex;
use std::time::Duration;

use crate::config::SiteEntry;

/// Redeem is a quick lookup, so it never waits as long as a chat turn.
const REDEEM_TIMEOUT: Duration = Duration::from_secs(15);
/// A site closed for an upgrade is asked again this often, for at most this
/// long, so the message is answered once it opens.
const HOLD_EVERY: Duration = Duration::from_secs(5);
const HOLD_FOR: Duration = Duration::from_secs(15 * 60);
/// The header of a site's maintenance answer.
const MAINTENANCE: &str = "x-karb-maintenance";

/// A successful link redemption. The token is a secret.
#[derive(Clone, Deserialize)]
pub struct Redeemed {
    pub token: String,
    pub link_id: String,
    pub expires_at: String,
}

impl fmt::Debug for Redeemed {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Redeemed")
            .field("token", &"<redacted>")
            .field("link_id", &self.link_id)
            .field("expires_at", &self.expires_at)
            .finish()
    }
}

/// The site's answer to one chat turn.
#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
pub struct Chat {
    pub reply: String,
    pub conversation_id: String,
    #[serde(default)]
    pub changeset_id: Option<String>,
    #[serde(default)]
    pub review_url: Option<String>,
}

/// Why a site call failed. Carries nothing from the site's response.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SiteError {
    InvalidCode,
    LinkRevoked,
    /// The linked user lacks the `agent:chat` permission on the site.
    Forbidden,
    WalletRequired,
    TurnInProgress,
    InsufficientFunds,
    RateLimited,
    Unavailable,
    ConversationNotFound,
    /// The site's `ai` setting is `off`.
    AiOff,
    /// The site's `ai` setting is `local_only` and it has no local model.
    NoLocalModel,
    /// A kill switch stops the site's agents.
    Paused,
    /// A kill switch stopped this message's answer before it was finished.
    /// `charged_rial` is what the site says its wallet took.
    Stopped {
        charged_rial: Option<u64>,
    },
    Other,
}

impl fmt::Display for SiteError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            SiteError::InvalidCode => "invalid link code",
            SiteError::LinkRevoked => "link revoked",
            SiteError::Forbidden => "forbidden",
            SiteError::WalletRequired => "wallet required",
            SiteError::TurnInProgress => "turn in progress",
            SiteError::InsufficientFunds => "insufficient funds",
            SiteError::RateLimited => "rate limited",
            SiteError::Unavailable => "site unavailable",
            SiteError::ConversationNotFound => "conversation not found",
            SiteError::AiOff => "ai switched off",
            SiteError::NoLocalModel => "no local model",
            SiteError::Paused => "agents paused",
            SiteError::Stopped { .. } => "turn stopped unfinished",
            SiteError::Other => "site error",
        })
    }
}

impl std::error::Error for SiteError {}

#[async_trait]
pub trait SiteApi: Send + Sync {
    async fn redeem(
        &self,
        site_id: &str,
        code: &str,
        external_ref: &str,
    ) -> Result<Redeemed, SiteError>;

    async fn chat(
        &self,
        site_id: &str,
        token: &str,
        turn_ref: &str,
        conversation_id: Option<&str>,
        text: &str,
    ) -> Result<Chat, SiteError>;
}

/// HTTP implementation over one shared client: rustls, no redirects, no proxy,
/// and no `Origin` / `Sec-Fetch-Site` headers (reqwest sends neither by
/// default).
pub struct HttpSite {
    client: Client,
    bases: HashMap<String, String>,
    chat_timeout: Duration,
    redeem_timeout: Duration,
    hold_every: Duration,
    hold_for: Duration,
}

impl HttpSite {
    /// `timeout` bounds a chat turn (the binary passes 120 s). Redeem uses
    /// `min(timeout, 15 s)`.
    pub fn new(sites: &[SiteEntry], timeout: Duration) -> HttpSite {
        // Sites are loopback-only and every chat call carries a bearer token:
        // never route it through a proxy picked up from HTTP(S)_PROXY or
        // ALL_PROXY in the environment.
        let client = Client::builder()
            .redirect(Policy::none())
            .no_proxy()
            .build()
            .expect("static reqwest client config is valid");
        let bases = sites
            .iter()
            .map(|s| {
                (
                    s.id.clone(),
                    s.base_url.as_str().trim_end_matches('/').to_string(),
                )
            })
            .collect();
        HttpSite {
            client,
            bases,
            chat_timeout: timeout,
            redeem_timeout: timeout.min(REDEEM_TIMEOUT),
            hold_every: HOLD_EVERY,
            hold_for: HOLD_FOR,
        }
    }

    fn url(&self, site_id: &str, path: &str) -> Result<String, SiteError> {
        let base = self.bases.get(site_id).ok_or(SiteError::Other)?;
        Ok(format!("{base}/v1/{path}"))
    }
}

#[derive(Serialize)]
struct RedeemBody<'a> {
    code: &'a str,
    external_ref: &'a str,
}

#[derive(Serialize)]
struct ChatBody<'a> {
    #[serde(skip_serializing_if = "Option::is_none")]
    conversation_id: Option<&'a str>,
    text: &'a str,
    turn_ref: &'a str,
}

/// The problem `code` field of an error body, if any. Used only to pick a
/// variant; the value itself is never kept.
fn problem_code(body: &[u8]) -> Option<String> {
    let v: serde_json::Value = serde_json::from_slice(body).ok()?;
    v.get("code")?.as_str().map(str::to_owned)
}

async fn finish<T: serde::de::DeserializeOwned>(
    sent: Result<reqwest::Response, reqwest::Error>,
    map_error: fn(StatusCode, Option<&str>) -> SiteError,
) -> Result<T, SiteError> {
    let resp = sent.map_err(|_| SiteError::Unavailable)?;
    let status = resp.status();
    let body = resp.bytes().await.map_err(|_| SiteError::Unavailable)?;
    if status == StatusCode::OK {
        return serde_json::from_slice(&body).map_err(|_| SiteError::Other);
    }
    let code = problem_code(&body);
    Err(match map_error(status, code.as_deref()) {
        SiteError::Paused => paused_error(&body),
        other => other,
    })
}

/// `agent.paused`, with `unfinished` when the answer had been started. The
/// amount is the one thing kept from a body: a number, never its text.
fn paused_error(body: &[u8]) -> SiteError {
    let v: serde_json::Value = serde_json::from_slice(body).unwrap_or_default();
    if v["unfinished"] != true {
        return SiteError::Paused;
    }
    SiteError::Stopped {
        charged_rial: v["charged_rial"].as_u64(),
    }
}

/// Redeem: 404 `bot.invalid_code`; 429 `rate_limited` (the site also sends
/// `Retry-After`, which the user-facing text covers loosely); 422
/// `validation.failed` and anything else unexpected are `Other`.
fn redeem_error(status: StatusCode, _code: Option<&str>) -> SiteError {
    match status.as_u16() {
        404 => SiteError::InvalidCode,
        429 => SiteError::RateLimited,
        500..=599 => SiteError::Unavailable,
        _ => SiteError::Other,
    }
}

/// Chat, per the site's `/v1/bot/chat` contract: 401 `auth.unauthenticated`
/// (token unknown, expired or revoked); 403 `auth.forbidden` (user lacks
/// `agent:chat`); 409 `wallet_required`, `capability.missing` (no AI
/// provider) or `agent.turn_in_progress`; 402 `wallet.insufficient_funds`;
/// 404 `agent.conversation_not_found`; 503 `agent.unavailable` or
/// `agent.paused` (the owner stopped the agents); 500. The
/// site's own switch for AI answers 403 `ai.off` or 503 `ai.no_local_model`:
/// trying again does not help, so each has its own message.
fn chat_error(status: StatusCode, code: Option<&str>) -> SiteError {
    match (status.as_u16(), code) {
        (401, _) => SiteError::LinkRevoked,
        (403, Some("auth.forbidden")) => SiteError::Forbidden,
        (_, Some("ai.off")) => SiteError::AiOff,
        (_, Some("ai.no_local_model")) => SiteError::NoLocalModel,
        (_, Some("agent.paused")) => SiteError::Paused,
        (404, Some("agent.conversation_not_found")) => SiteError::ConversationNotFound,
        (409, Some("agent.turn_in_progress")) => SiteError::TurnInProgress,
        (409, Some("wallet_required")) => SiteError::WalletRequired,
        (409, Some("capability.missing")) => SiteError::Unavailable,
        (402, _) => SiteError::InsufficientFunds,
        (_, Some("wallet.insufficient_funds")) => SiteError::InsufficientFunds,
        (429, _) => SiteError::RateLimited,
        (500..=599, _) => SiteError::Unavailable,
        _ => SiteError::Other,
    }
}

impl HttpSite {
    /// Shorter waits for a closed site, for tests.
    pub fn holding(mut self, every: Duration, at_most: Duration) -> HttpSite {
        self.hold_every = every;
        self.hold_for = at_most;
        self
    }

    /// Sends, and sends again while the site says it is in maintenance: it
    /// handled nothing of such a request.
    async fn send(&self, req: RequestBuilder) -> Result<reqwest::Response, reqwest::Error> {
        let since = tokio::time::Instant::now();
        loop {
            let Some(again) = req.try_clone() else {
                return req.send().await;
            };
            let resp = again.send().await?;
            let closed = resp.status() == StatusCode::SERVICE_UNAVAILABLE
                && resp.headers().contains_key(MAINTENANCE);
            if !closed || since.elapsed() >= self.hold_for {
                return Ok(resp);
            }
            tokio::time::sleep(self.hold_every).await;
        }
    }
}

#[async_trait]
impl SiteApi for HttpSite {
    async fn redeem(
        &self,
        site_id: &str,
        code: &str,
        external_ref: &str,
    ) -> Result<Redeemed, SiteError> {
        let url = self.url(site_id, "bot/links/redeem")?;
        let req = self
            .client
            .post(url)
            .timeout(self.redeem_timeout)
            .json(&RedeemBody { code, external_ref });
        let sent = self.send(req).await;
        finish(sent, redeem_error).await
    }

    async fn chat(
        &self,
        site_id: &str,
        token: &str,
        turn_ref: &str,
        conversation_id: Option<&str>,
        text: &str,
    ) -> Result<Chat, SiteError> {
        let url = self.url(site_id, "bot/chat")?;
        let req = self
            .client
            .post(url)
            .timeout(self.chat_timeout)
            .bearer_auth(token)
            .json(&ChatBody {
                conversation_id,
                text,
                turn_ref,
            });
        let sent = self.send(req).await;
        finish(sent, chat_error).await
    }
}

/// One recorded `redeem` call.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RedeemCall {
    pub site_id: String,
    pub code: String,
    pub external_ref: String,
}

/// One recorded `chat` call. The token is kept so tests can assert routing;
/// `Debug` redacts it.
#[derive(Clone, PartialEq, Eq)]
pub struct ChatCall {
    pub site_id: String,
    pub token: String,
    pub turn_ref: String,
    pub conversation_id: Option<String>,
    pub text: String,
}

impl fmt::Debug for ChatCall {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ChatCall")
            .field("site_id", &self.site_id)
            .field("token", &"<redacted>")
            .field("turn_ref", &self.turn_ref)
            .field("conversation_id", &self.conversation_id)
            .field("text", &self.text)
            .finish()
    }
}

#[derive(Default)]
struct FakeState {
    redeem_results: VecDeque<Result<Redeemed, SiteError>>,
    chat_results: VecDeque<Result<Chat, SiteError>>,
    redeem_calls: Vec<RedeemCall>,
    chat_calls: Vec<ChatCall>,
}

/// In-memory [`SiteApi`]. Queued results are consumed first, one per call;
/// when a queue is empty, redeem returns token `fake-token-N` (N = call
/// number) and chat returns `reply` / conversation id `fake-conversation`.
#[derive(Default)]
pub struct FakeSite {
    state: Mutex<FakeState>,
}

impl FakeSite {
    pub fn new() -> FakeSite {
        FakeSite::default()
    }

    pub fn push_redeem(&self, result: Result<Redeemed, SiteError>) {
        self.state.lock().unwrap().redeem_results.push_back(result);
    }

    pub fn push_chat(&self, result: Result<Chat, SiteError>) {
        self.state.lock().unwrap().chat_results.push_back(result);
    }

    pub fn redeem_calls(&self) -> Vec<RedeemCall> {
        self.state.lock().unwrap().redeem_calls.clone()
    }

    pub fn chat_calls(&self) -> Vec<ChatCall> {
        self.state.lock().unwrap().chat_calls.clone()
    }
}

#[async_trait]
impl SiteApi for FakeSite {
    async fn redeem(
        &self,
        site_id: &str,
        code: &str,
        external_ref: &str,
    ) -> Result<Redeemed, SiteError> {
        let mut st = self.state.lock().unwrap();
        st.redeem_calls.push(RedeemCall {
            site_id: site_id.into(),
            code: code.into(),
            external_ref: external_ref.into(),
        });
        let n = st.redeem_calls.len();
        st.redeem_results.pop_front().unwrap_or_else(|| {
            Ok(Redeemed {
                token: format!("fake-token-{n}"),
                link_id: format!("fake-link-{n}"),
                expires_at: "2099-01-01T00:00:00Z".into(),
            })
        })
    }

    async fn chat(
        &self,
        site_id: &str,
        token: &str,
        turn_ref: &str,
        conversation_id: Option<&str>,
        text: &str,
    ) -> Result<Chat, SiteError> {
        let mut st = self.state.lock().unwrap();
        st.chat_calls.push(ChatCall {
            site_id: site_id.into(),
            token: token.into(),
            turn_ref: turn_ref.into(),
            conversation_id: conversation_id.map(str::to_owned),
            text: text.into(),
        });
        st.chat_results.pop_front().unwrap_or_else(|| {
            Ok(Chat {
                reply: "reply".into(),
                conversation_id: "fake-conversation".into(),
                changeset_id: None,
                review_url: None,
            })
        })
    }
}
