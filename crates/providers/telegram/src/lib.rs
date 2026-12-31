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
//! `Debug` output or a log line: an error names what kind of failure it was and the HTTP status,
//! and nothing from the request or the answer's body. Details of Telegram's API (the header name, the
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

/// An answer bigger than this is not read.
const MAX_ANSWER_BYTES: usize = 64 * 1024;

/// The answer's body as JSON, read up to [`MAX_ANSWER_BYTES`] whether or not a length is stated.
/// `Value::Null` for a body that is too big or is not JSON.
async fn read_json(mut resp: reqwest::Response) -> Result<Value, reqwest::Error> {
    let mut bytes = Vec::new();
    while let Some(chunk) = resp.chunk().await? {
        if bytes.len() + chunk.len() > MAX_ANSWER_BYTES {
            return Ok(Value::Null);
        }
        bytes.extend_from_slice(&chunk);
    }
    Ok(serde_json::from_slice(&bytes).unwrap_or(Value::Null))
}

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
        let token = token.into().trim().to_owned();
        anyhow::ensure!(!token.is_empty(), "telegram token is empty");
        anyhow::ensure!(
            !token.contains(|c: char| c.is_whitespace() || c.is_control() || c == '/'),
            "telegram token is not valid"
        );
        anyhow::ensure!(
            matches!(api_base.scheme(), "http" | "https") && api_base.host_str().is_some(),
            "telegram api_base must be an http(s) base url"
        );
        let client = reqwest::Client::builder()
            .timeout(TIMEOUT)
            // The token is in the path: it goes to the configured address and nowhere else.
            .redirect(reqwest::redirect::Policy::none())
            .referer(false)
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

    fn transport(e: reqwest::Error) -> CapabilityError {
        if e.is_connect() || e.is_builder() {
            // Nothing reached Telegram: certainly not sent.
            CapabilityError::Unavailable("telegram: connection failed".into())
        } else {
            // Sent, and no whole answer came back: it may have arrived.
            let why = if e.is_timeout() {
                "timeout"
            } else {
                "transport error"
            };
            CapabilityError::Unknown(format!("telegram: {why}"))
        }
    }

    /// Maps a Bot API answer to its `result` or a `CapabilityError`.
    async fn call(&self, req: reqwest::RequestBuilder) -> Result<Value, CapabilityError> {
        let resp = req.send().await.map_err(Self::transport)?;
        let status = resp.status();
        let body = read_json(resp).await.map_err(Self::transport)?;
        if status.is_success() {
            if body["ok"].as_bool() == Some(true) {
                return Ok(body["result"].clone());
            }
            if body["ok"].as_bool().is_none() {
                return Err(CapabilityError::Unknown(
                    "telegram: unreadable answer".into(),
                ));
            }
        }
        let code = body["error_code"]
            .as_u64()
            .and_then(|c| u16::try_from(c).ok())
            .and_then(|c| StatusCode::from_u16(c).ok())
            .filter(|_| status.is_success())
            .unwrap_or(status);
        // Read to sort the error, never copied into it.
        let description = body["description"].as_str().unwrap_or("");
        Err(map_status(code, description))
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
        self.call(req).await.map(|_| ())
    }

    /// Takes the webhook off, so the bot can be polled or pointed elsewhere.
    pub async fn delete_webhook(&self) -> Result<(), CapabilityError> {
        let req = self.client.post(self.url("deleteWebhook")).json(&json!({}));
        self.call(req).await.map(|_| ())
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
        // A gateway waited in vain: as with a timeout, it may have arrived.
        c @ 504 => CapabilityError::Unknown(format!("telegram HTTP {c}")),
        c if code.is_server_error() => CapabilityError::Unavailable(format!("telegram HTTP {c}")),
        c => CapabilityError::Other(anyhow::anyhow!("telegram HTTP {c}")),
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
        let result = self.call(req).await?;
        let id = id_string(&result["message_id"]);
        if id.is_empty() {
            return Err(CapabilityError::Unknown(
                "telegram: no message id in the answer".into(),
            ));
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
