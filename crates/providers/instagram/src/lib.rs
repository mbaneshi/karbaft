//! Instagram direct messages for the foreign lane (ADR 0029): receiving by Meta webhook, and
//! replying through the Instagram messaging API.
//!
//! Two types share the provider id `instagram`:
//! - [`Instagram`] is the messenger: `send` replies to one Instagram-scoped user id. `updates`
//!   returns nothing: events arrive on the inbound route.
//! - [`InstagramHook`] is the inbound provider. Meta confirms a callback address with a GET
//!   carrying `hub.verify_token` and `hub.challenge`, and signs every POST with the app secret
//!   (`X-Hub-Signature-256: sha256=<hex HMAC-SHA256 of the raw body>`).
//!
//! Both secrets live in the route's secret set: the verify token and the app secret. The
//! handshake accepts either as the token, and a signature made with either is accepted. That is
//! looser than two separate sets, and fine here: both are held only by the operator.
//!
//! Meta retries a delivery for hours, so the replay window is not used (`timestamp` is `None`);
//! the de-duplication key is the digest of the body, which a retry repeats exactly.
//!
//! An account can only be written to within the window Meta allows after the user's last
//! message. That rule is Meta's, and a rejected send comes back as `InvalidRecipient`.
//!
//! Details of Meta's API (header, handshake, the 1000-byte text limit, the endpoint) are from its
//! documentation and are worth re-checking before a go-live.

use async_trait::async_trait;
use hmac::{Hmac, KeyInit, Mac};
use karb_core::capability::inbound::{
    Headers, Inbound, InboundProvider, Query, Refusal, Reply, SecretSet, SiteLane, Verified,
    constant_time_eq,
};
use karb_core::capability::{CapabilityError, MessengerProvider, Update};
use reqwest::StatusCode;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::time::Duration;

const TIMEOUT: Duration = Duration::from_secs(10);

/// Meta's documented limit for a text reply, in bytes.
pub const MAX_TEXT_BYTES: usize = 1000;

const SIGNATURE_HEADER: &str = "x-hub-signature-256";
const SIGNATURE_PREFIX: &str = "sha256=";

/// The challenge Meta sends is a number; only a short plain token is echoed back, so a request
/// cannot make this route reflect markup.
fn plain_challenge(s: &str) -> bool {
    (1..=64).contains(&s.len())
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn unhex(s: &str) -> Option<Vec<u8>> {
    if s.is_empty() || !s.len().is_multiple_of(2) || !s.is_ascii() {
        return None;
    }
    (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&s[i..i + 2], 16).ok())
        .collect()
}

/// True when `header` carries the HMAC-SHA256 of `raw` under any one of the secrets. Every secret
/// is tried, so the time taken does not say which one matched.
pub fn signature_matches(header: &str, raw: &[u8], secrets: &SecretSet) -> bool {
    let Some(provided) = header
        .strip_prefix(SIGNATURE_PREFIX)
        .and_then(|h| unhex(h.trim()))
    else {
        return false;
    };
    secrets.iter().fold(false, |hit, secret| {
        let ok = Hmac::<Sha256>::new_from_slice(secret)
            .map(|mut m| {
                m.update(raw);
                m.verify_slice(&provided).is_ok()
            })
            .unwrap_or(false);
        ok | hit
    })
}

/// The inbound side: what Meta posts to the webhook.
#[derive(Debug, Default, Clone, Copy)]
pub struct InstagramHook;

impl InboundProvider for InstagramHook {
    fn id(&self) -> &str {
        "instagram"
    }

    fn lane(&self) -> SiteLane {
        SiteLane::Foreign
    }

    fn verify(
        &self,
        headers: &Headers,
        raw: &[u8],
        secrets: &SecretSet,
    ) -> Result<Verified, Refusal> {
        let header = headers
            .get(SIGNATURE_HEADER)
            .ok_or(Refusal::MissingCredential)?;
        if !signature_matches(header, raw, secrets) {
            return Err(Refusal::BadCredential);
        }
        let body: Value = serde_json::from_slice(raw).map_err(|_| Refusal::Malformed)?;
        if body["object"].as_str() != Some("instagram") {
            return Err(Refusal::Malformed);
        }
        // One delivery may batch several entries; its id is the digest of the whole body. The
        // account is the first entry's id (the Instagram account the event is for).
        let account = body["entry"][0]["id"]
            .as_str()
            .unwrap_or_default()
            .to_owned();
        Ok(Verified {
            event_id: hex(&Sha256::digest(raw)),
            account,
            timestamp: None,
        })
    }

    /// Answers Meta's subscription check: the token must equal one of the secrets, and the
    /// challenge is echoed as is. A request with no `hub.mode` is not a handshake.
    fn handshake(&self, query: &Query, secrets: &SecretSet) -> Option<Reply> {
        let mode = query.get("hub.mode")?;
        let refuse = |status: u16, body: &str| {
            Some(Reply {
                status,
                body: body.to_owned(),
            })
        };
        let (Some(token), Some(challenge)) =
            (query.get("hub.verify_token"), query.get("hub.challenge"))
        else {
            return refuse(400, "bad request");
        };
        if mode != "subscribe" || !plain_challenge(challenge) {
            return refuse(400, "bad request");
        }
        let hit = secrets
            .iter()
            .fold(false, |hit, s| constant_time_eq(s, token.as_bytes()) | hit);
        if !hit {
            return refuse(403, "forbidden");
        }
        Some(Reply {
            status: 200,
            body: challenge.to_owned(),
        })
    }

    /// Each direct message from a person becomes kind `message`. The account's own messages
    /// (`is_echo`) are skipped: reacting to them would loop. A body with nothing else in it is one
    /// `other` event, so the row still records that Meta called.
    fn parse(&self, raw: &[u8]) -> Result<Vec<Inbound>, Refusal> {
        let body: Value = serde_json::from_slice(raw).map_err(|_| Refusal::Malformed)?;
        let mut out = Vec::new();
        for entry in body["entry"].as_array().into_iter().flatten() {
            for ev in entry["messaging"].as_array().into_iter().flatten() {
                let m = &ev["message"];
                if m.is_null() || m["is_echo"].as_bool() == Some(true) {
                    continue;
                }
                let Some(sender) = ev["sender"]["id"].as_str() else {
                    continue;
                };
                out.push(Inbound {
                    kind: "message".to_owned(),
                    payload: json!({
                        "igsid": sender,
                        "account_id": ev["recipient"]["id"].as_str()
                            .or_else(|| entry["id"].as_str()).unwrap_or(""),
                        "message_id": m["mid"].as_str().unwrap_or(""),
                        "text": m["text"].as_str().unwrap_or(""),
                        "attachments": m["attachments"].as_array().into_iter().flatten()
                            .filter_map(|a| a["type"].as_str()).collect::<Vec<_>>(),
                    }),
                });
            }
        }
        if out.is_empty() {
            out.push(Inbound {
                kind: "other".to_owned(),
                payload: json!({}),
            });
        }
        Ok(out)
    }
}

pub struct Instagram {
    token: String,
    api_base: url::Url,
    api_version: String,
    client: reqwest::Client,
}

impl std::fmt::Debug for Instagram {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Instagram")
            .field("token", &"[redacted]")
            .field("api_base", &self.api_base.as_str())
            .field("api_version", &self.api_version)
            .finish()
    }
}

impl Instagram {
    pub fn default_api_base() -> url::Url {
        url::Url::parse("https://graph.instagram.com/").expect("static url")
    }

    pub fn new(
        token: impl Into<String>,
        api_base: url::Url,
        api_version: impl Into<String>,
    ) -> anyhow::Result<Instagram> {
        let token = token.into();
        anyhow::ensure!(!token.trim().is_empty(), "instagram token is empty");
        anyhow::ensure!(
            !api_base.cannot_be_a_base(),
            "instagram api_base must be an http(s) base url"
        );
        let api_version = api_version.into();
        anyhow::ensure!(
            api_version.starts_with('v')
                && api_version.len() > 1
                && api_version[1..]
                    .bytes()
                    .all(|b| b.is_ascii_digit() || b == b'.'),
            "instagram api version looks like v25.0"
        );
        let client = reqwest::Client::builder()
            .timeout(TIMEOUT)
            .build()
            .map_err(|e| anyhow::anyhow!("building http client: {}", e.without_url()))?;
        Ok(Instagram {
            token,
            api_base,
            api_version,
            client,
        })
    }

    fn scrub(&self, s: &str) -> String {
        s.replace(&self.token, "[redacted]")
    }

    fn transport(&self, e: reqwest::Error) -> CapabilityError {
        let e = e.without_url();
        let msg = self.scrub(&format!("instagram: {e}"));
        if e.is_decode() {
            CapabilityError::Other(anyhow::anyhow!(msg))
        } else {
            CapabilityError::Unavailable(msg)
        }
    }
}

fn map_status(code: StatusCode, message: &str) -> CapabilityError {
    match code.as_u16() {
        401 => CapabilityError::Auth,
        // Meta answers 400 for a recipient outside the messaging window or one that cannot be
        // written to; 403 for a permission that was never granted.
        400 | 403 | 404 => {
            let m = message.to_lowercase();
            if code == StatusCode::BAD_REQUEST
                && !(m.contains("recipient") || m.contains("window") || m.contains("user"))
            {
                CapabilityError::Other(anyhow::anyhow!("instagram HTTP 400: {message}"))
            } else if code == StatusCode::FORBIDDEN && m.contains("token") {
                CapabilityError::Auth
            } else {
                CapabilityError::InvalidRecipient
            }
        }
        429 => CapabilityError::Quota,
        c if code.is_server_error() => CapabilityError::Unavailable(format!("instagram HTTP {c}")),
        c => CapabilityError::Other(anyhow::anyhow!("instagram HTTP {c}: {message}")),
    }
}

#[async_trait]
impl MessengerProvider for Instagram {
    fn id(&self) -> &str {
        "instagram"
    }

    async fn send(&self, chat_id: &str, text: &str) -> Result<String, CapabilityError> {
        if chat_id.is_empty() || !chat_id.bytes().all(|b| b.is_ascii_digit()) {
            return Err(CapabilityError::InvalidRecipient);
        }
        if text.len() > MAX_TEXT_BYTES {
            return Err(CapabilityError::Other(anyhow::anyhow!(
                "instagram: a message is at most {MAX_TEXT_BYTES} bytes"
            )));
        }
        let mut url = self.api_base.clone();
        url.path_segments_mut()
            .expect("checked in new")
            .pop_if_empty()
            .push(&self.api_version)
            .push("me")
            .push("messages");
        let resp = self
            .client
            .post(url)
            .bearer_auth(&self.token)
            .json(&json!({"recipient": {"id": chat_id}, "message": {"text": text}}))
            .send()
            .await
            .map_err(|e| self.transport(e))?;
        let status = resp.status();
        let body: Value = resp
            .text()
            .await
            .map_err(|e| self.transport(e))
            .map(|t| serde_json::from_str(&t).unwrap_or(Value::Null))?;
        if status.is_success() {
            return body["message_id"]
                .as_str()
                .filter(|s| !s.is_empty())
                .map(str::to_owned)
                .ok_or_else(|| {
                    CapabilityError::Other(anyhow::anyhow!(
                        "instagram: the send answered without a message_id"
                    ))
                });
        }
        let message = self.scrub(body["error"]["message"].as_str().unwrap_or(""));
        Err(map_status(status, &message))
    }

    /// Always empty: events arrive by webhook on the inbound route.
    async fn updates(&self, _offset: i64) -> Result<Vec<Update>, CapabilityError> {
        Ok(Vec::new())
    }
}
