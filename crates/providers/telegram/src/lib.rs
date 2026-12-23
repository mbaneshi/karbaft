//! Telegram for the foreign lane (ADR 0029; RFC 2026-12-22-foreign-channels-credentials-and-relay-rfc):
//! sending through the Bot API, and receiving by webhook.
//!
//! Two types share the provider id `telegram`:
//! - [`Telegram`] is the messenger: `send` posts a text to a chat. `updates` returns nothing: a bot
//!   with a webhook cannot also be polled, so events arrive on the inbound route instead.
//! - [`TelegramHook`] is the inbound provider: it checks the secret-token header Telegram adds to
//!   every webhook call and reads an update.
//!
//! Both belong to the foreign lane only. The bot token sits in the request path (`/bot<token>/...`)
//! and the webhook address holds a secret path segment, so neither is ever put in an error, a
//! `Debug` output or a log line: reqwest errors are stripped of their URL and every message is
//! scrubbed of both before it leaves this crate. Details of Telegram's API (the header name, the
//! secret-token rules, the 4096-character limit) are from its documentation and are worth
//! re-checking against it before a go-live.

use async_trait::async_trait;
use karb_core::capability::inbound::{
    Headers, Inbound, InboundProvider, Refusal, SecretSet, SiteLane, Verified, constant_time_eq,
};
use karb_core::capability::{CapabilityError, MessengerProvider, Update};
use reqwest::StatusCode;
use serde_json::{Value, json};
use std::time::Duration;

const TIMEOUT: Duration = Duration::from_secs(10);

/// The most characters one message may carry.
pub const MAX_TEXT_CHARS: usize = 4096;

/// The header Telegram adds to every webhook call when a secret token was set.
const SECRET_HEADER: &str = "x-telegram-bot-api-secret-token";

/// A webhook secret token is 1 to 256 of `A-Z a-z 0-9 _ -`.
pub fn valid_secret_token(s: &str) -> bool {
    (1..=256).contains(&s.len())
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
}

pub struct Telegram {
    token: String,
    api_base: url::Url,
    client: reqwest::Client,
}

impl std::fmt::Debug for Telegram {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Telegram")
            .field("token", &"[redacted]")
            .field("api_base", &self.api_base.as_str())
            .finish()
    }
}

impl Telegram {
    pub fn default_api_base() -> url::Url {
        url::Url::parse("https://api.telegram.org/").expect("static url")
    }

    pub fn new(token: impl Into<String>, api_base: url::Url) -> anyhow::Result<Telegram> {
        let token = token.into();
        anyhow::ensure!(!token.trim().is_empty(), "telegram token is empty");
        anyhow::ensure!(
            !api_base.cannot_be_a_base(),
            "telegram api_base must be an http(s) base url"
        );
        let client = reqwest::Client::builder()
            .timeout(TIMEOUT)
            .build()
            .map_err(|e| anyhow::anyhow!("building http client: {}", e.without_url()))?;
        Ok(Telegram {
            token,
            api_base,
            client,
        })
    }

    /// `{api_base}/bot{token}/{method}`. Never log or return this URL.
    fn url(&self, method: &str) -> url::Url {
        let mut u = self.api_base.clone();
        u.path_segments_mut()
            .expect("checked in new")
            .pop_if_empty()
            .push(&format!("bot{}", self.token))
            .push(method);
        u
    }

    fn scrub(&self, s: &str, extra: &[&str]) -> String {
        extra
            .iter()
            .fold(s.replace(&self.token, "[redacted]"), |acc, e| {
                if e.is_empty() {
                    acc
                } else {
                    acc.replace(e, "[redacted]")
                }
            })
    }

    fn transport(&self, e: reqwest::Error) -> CapabilityError {
        let e = e.without_url();
        let msg = self.scrub(&format!("telegram: {e}"), &[]);
        if e.is_decode() {
            CapabilityError::Other(anyhow::anyhow!(msg))
        } else {
            // timeout, connect, reset mid-request: all worth a retry
            CapabilityError::Unavailable(msg)
        }
    }

    /// Maps a Bot API answer to its `result` or a `CapabilityError`. `secrets` are further
    /// strings to scrub from any message.
    async fn call(
        &self,
        req: reqwest::RequestBuilder,
        secrets: &[&str],
    ) -> Result<Value, CapabilityError> {
        let resp = req.send().await.map_err(|e| self.transport(e))?;
        let status = resp.status();
        let text = resp.text().await.map_err(|e| self.transport(e))?;
        let body: Value = serde_json::from_str(&text).unwrap_or(Value::Null);
        if status.is_success() && body["ok"].as_bool() == Some(true) {
            return Ok(body["result"].clone());
        }
        let code = body["error_code"]
            .as_u64()
            .and_then(|c| u16::try_from(c).ok())
            .and_then(|c| StatusCode::from_u16(c).ok())
            .filter(|_| status.is_success())
            .unwrap_or(status);
        let description = self.scrub(body["description"].as_str().unwrap_or(""), secrets);
        Err(map_status(code, &description))
    }

    /// Points the bot at `url` (https only) and asks Telegram to add `secret_token` to every call.
    /// An operator step, run once per bot; nothing in this crate calls it on its own. Only
    /// message updates are requested.
    pub async fn set_webhook(&self, url: &str, secret_token: &str) -> Result<(), CapabilityError> {
        if !url.starts_with("https://") {
            return Err(CapabilityError::Other(anyhow::anyhow!(
                "telegram: a webhook address must be https"
            )));
        }
        if !valid_secret_token(secret_token) {
            return Err(CapabilityError::Other(anyhow::anyhow!(
                "telegram: the secret token is 1 to 256 of A-Z a-z 0-9 _ -"
            )));
        }
        let req = self.client.post(self.url("setWebhook")).json(&json!({
            "url": url,
            "secret_token": secret_token,
            "allowed_updates": ["message", "edited_message"],
        }));
        self.call(req, &[url, secret_token]).await.map(|_| ())
    }

    /// Takes the webhook off, so the bot can be polled or pointed elsewhere.
    pub async fn delete_webhook(&self) -> Result<(), CapabilityError> {
        let req = self.client.post(self.url("deleteWebhook")).json(&json!({}));
        self.call(req, &[]).await.map(|_| ())
    }
}

fn map_status(code: StatusCode, description: &str) -> CapabilityError {
    let d = description.to_lowercase();
    match code.as_u16() {
        // A bad or revoked token: callers hold their queue instead of failing each row.
        401 => CapabilityError::Auth,
        // The bot was blocked or removed: this one chat cannot be written to.
        403 => CapabilityError::InvalidRecipient,
        400 if d.contains("chat not found") || d.contains("user not found") => {
            CapabilityError::InvalidRecipient
        }
        429 => CapabilityError::Quota,
        c if code.is_server_error() => CapabilityError::Unavailable(format!("telegram HTTP {c}")),
        c => CapabilityError::Other(anyhow::anyhow!("telegram HTTP {c}: {description}")),
    }
}

/// Chat ids are integers (negative for groups); send them as numbers when they parse.
fn chat_value(chat_id: &str) -> Value {
    chat_id
        .parse::<i64>()
        .map_or_else(|_| Value::String(chat_id.to_owned()), Value::from)
}

fn id_string(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Number(n) => n.to_string(),
        _ => String::new(),
    }
}

#[async_trait]
impl MessengerProvider for Telegram {
    fn id(&self) -> &str {
        "telegram"
    }

    async fn send(&self, chat_id: &str, text: &str) -> Result<String, CapabilityError> {
        if text.chars().count() > MAX_TEXT_CHARS {
            return Err(CapabilityError::Other(anyhow::anyhow!(
                "telegram: a message is at most {MAX_TEXT_CHARS} characters"
            )));
        }
        let req = self
            .client
            .post(self.url("sendMessage"))
            .json(&json!({"chat_id": chat_value(chat_id), "text": text}));
        let result = self.call(req, &[]).await?;
        let id = id_string(&result["message_id"]);
        if id.is_empty() {
            return Err(CapabilityError::Other(anyhow::anyhow!(
                "telegram: sendMessage answered without a message_id"
            )));
        }
        Ok(id)
    }

    /// Always empty: events arrive by webhook on the inbound route.
    async fn updates(&self, _offset: i64) -> Result<Vec<Update>, CapabilityError> {
        Ok(Vec::new())
    }
}

use sha2::{Digest, Sha256};

/// The inbound side: what Telegram posts to the webhook.
#[derive(Debug, Default, Clone, Copy)]
pub struct TelegramHook;

impl InboundProvider for TelegramHook {
    fn id(&self) -> &str {
        "telegram"
    }

    fn lane(&self) -> SiteLane {
        SiteLane::Foreign
    }

    /// The secret-token header must equal one of the secrets; the body must carry an
    /// `update_id`, which is the de-duplication key (Telegram sends no timestamp to replay-check).
    fn verify(
        &self,
        headers: &Headers,
        raw: &[u8],
        secrets: &SecretSet,
    ) -> Result<Verified, Refusal> {
        let token = headers
            .get(SECRET_HEADER)
            .ok_or(Refusal::MissingCredential)?;
        // Every secret is compared, so the time taken does not say which one matched.
        let hit = secrets
            .iter()
            .fold(false, |hit, s| constant_time_eq(s, token.as_bytes()) | hit);
        if !hit {
            return Err(Refusal::BadCredential);
        }
        // Update ids count up per bot, and a bot has its own secret token: a short digest of the
        // token names the bot, so a replaced bot never collides with the old one's ids.
        let account: String = Sha256::digest(token.as_bytes())
            .iter()
            .take(6)
            .map(|b| format!("{b:02x}"))
            .collect();
        let body: Value = serde_json::from_slice(raw).map_err(|_| Refusal::Malformed)?;
        let update_id = body["update_id"].as_i64().ok_or(Refusal::Malformed)?;
        Ok(Verified {
            event_id: update_id.to_string(),
            account,
            timestamp: None,
        })
    }

    /// A text message becomes kind `message` and an edited one `message_edited`, each with the
    /// chat, the sender, the message id and the text. Any other update is kind `other` carrying
    /// only its id, so nothing a handler does not need is passed on.
    fn parse(&self, raw: &[u8]) -> Result<Vec<Inbound>, Refusal> {
        let body: Value = serde_json::from_slice(raw).map_err(|_| Refusal::Malformed)?;
        let update_id = body["update_id"].as_i64().ok_or(Refusal::Malformed)?;
        for (key, kind) in [("message", "message"), ("edited_message", "message_edited")] {
            let m = &body[key];
            if let Some(text) = m["text"].as_str() {
                return Ok(vec![Inbound {
                    kind: kind.to_owned(),
                    payload: json!({
                        "update_id": update_id,
                        "chat_id": id_string(&m["chat"]["id"]),
                        "chat_type": m["chat"]["type"].as_str().unwrap_or(""),
                        "from_id": id_string(&m["from"]["id"]),
                        "message_id": id_string(&m["message_id"]),
                        "text": text,
                    }),
                }]);
            }
        }
        Ok(vec![Inbound {
            kind: "other".to_owned(),
            payload: json!({ "update_id": update_id }),
        }])
    }
}
