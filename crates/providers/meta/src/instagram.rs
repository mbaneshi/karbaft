//! Instagram messaging: reply to a person who wrote first (24-hour window), and read what
//! they and the platform send to the webhook.
//!
//! Sending: `POST {base}/{version}/{ig id}/messages` with a bearer token and
//! `{"recipient":{"id":..},"message":{"text":..}}`; text is at most 1000 bytes. Receiving:
//! signed deliveries (`object = "instagram"`); our own sent messages come back as echoes and
//! are named `echo`, never `message`.

use crate::graph;
use crate::webhook;
use async_trait::async_trait;
use karb_core::capability::inbound::{
    Headers, Inbound, InboundProvider, Query, Refusal, Reply, SecretSet, SiteLane, Verified,
};
use karb_core::capability::{CapabilityError, MessengerProvider, Update};
use serde_json::{Value, json};

/// The most bytes one text message may carry.
pub const MAX_TEXT_BYTES: usize = 1000;

pub struct Instagram {
    token: std::sync::RwLock<String>,
    ig_id: String,
    version: String,
    api_base: url::Url,
    client: reqwest::Client,
}

impl std::fmt::Debug for Instagram {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Instagram")
            .field("token", &"[redacted]")
            .field("api_base", &self.api_base.as_str())
            .finish()
    }
}

impl Instagram {
    pub fn default_api_base() -> url::Url {
        url::Url::parse("https://graph.instagram.com/").expect("static url")
    }

    /// `ig_id` is the account's id, or `me`. `version` is a Graph version such as `v23.0`.
    pub fn new(
        token: impl Into<String>,
        ig_id: impl Into<String>,
        version: impl Into<String>,
        api_base: url::Url,
    ) -> anyhow::Result<Instagram> {
        let (token, ig_id, version) = (token.into(), ig_id.into(), version.into());
        anyhow::ensure!(!token.trim().is_empty(), "instagram token is empty");
        anyhow::ensure!(
            ig_id == "me" || webhook::clean_id(&ig_id).is_some(),
            "instagram account id is not valid"
        );
        anyhow::ensure!(
            version.starts_with('v') && version.len() <= 8,
            "instagram graph version looks like v23.0"
        );
        graph::check_base(&api_base)?;
        Ok(Instagram {
            token: std::sync::RwLock::new(token),
            ig_id,
            version,
            api_base,
            client: graph::client()?,
        })
    }
}

impl Instagram {
    /// The token in use now (it changes when a refresh succeeds). Never log it.
    pub(crate) fn token(&self) -> String {
        self.token.read().expect("token lock").clone()
    }

    pub(crate) fn set_token(&self, t: String) {
        *self.token.write().expect("token lock") = t;
    }

    pub(crate) fn api_base(&self) -> &url::Url {
        &self.api_base
    }

    pub(crate) fn client(&self) -> &reqwest::Client {
        &self.client
    }
}

#[async_trait]
impl MessengerProvider for Instagram {
    fn id(&self) -> &str {
        "instagram"
    }

    /// `chat_id` is the person's Instagram-scoped id. Outside the 24-hour window the call is
    /// refused by Instagram and comes back as a plain error naming the window.
    async fn send(&self, chat_id: &str, text: &str) -> Result<String, CapabilityError> {
        if !chat_id.bytes().all(|b| b.is_ascii_digit()) || chat_id.bytes().all(|b| b == b'0') {
            return Err(CapabilityError::InvalidRecipient);
        }
        if text.is_empty() || text.len() > MAX_TEXT_BYTES {
            return Err(CapabilityError::Other(anyhow::anyhow!(
                "instagram: a message is 1 to {MAX_TEXT_BYTES} bytes"
            )));
        }
        let body = json!({"recipient": {"id": chat_id}, "message": {"text": text}});
        let v = graph::post(
            &self.client,
            "instagram",
            graph::url(&self.api_base, &[&self.version, &self.ig_id, "messages"]),
            &self.token(),
            &body,
            &[2534022],
            "outside the 24 hour reply window",
        )
        .await?;
        v["message_id"]
            .as_str()
            .filter(|s| !s.is_empty())
            .map(str::to_owned)
            .ok_or_else(|| {
                CapabilityError::Other(anyhow::anyhow!("instagram: the answer has no message id"))
            })
    }

    /// Events arrive on the webhook, so there is nothing to poll.
    async fn updates(&self, _offset: i64) -> Result<Vec<Update>, CapabilityError> {
        Ok(Vec::new())
    }
}

/// The inbound side. The secret set holds the app secret and the verify token.
#[derive(Debug, Default, Clone, Copy)]
pub struct InstagramHook;

fn read(raw: &[u8]) -> Result<Value, Refusal> {
    let v: Value = serde_json::from_slice(raw).map_err(|_| Refusal::Malformed)?;
    if v["object"] != "instagram" || !v["entry"].is_array() {
        return Err(Refusal::Malformed);
    }
    Ok(v)
}

/// Every `messaging` item of every entry, with the entry's account id.
fn items(v: &Value) -> Vec<(&str, &Value)> {
    v["entry"]
        .as_array()
        .into_iter()
        .flatten()
        .flat_map(|e| {
            let id = e["id"].as_str().unwrap_or("");
            e["messaging"]
                .as_array()
                .into_iter()
                .flatten()
                .map(move |m| (id, m))
        })
        .collect()
}

impl InboundProvider for InstagramHook {
    fn id(&self) -> &str {
        "instagram"
    }

    fn lane(&self) -> SiteLane {
        SiteLane::Foreign
    }

    /// Checks the signature, then names the delivery: the account is the first entry's id; the
    /// event id is the message id when the delivery holds exactly one message, else a short
    /// digest of the body (a retry carries the same bytes). There is no timestamp to replay-check.
    fn verify(
        &self,
        headers: &Headers,
        raw: &[u8],
        secrets: &SecretSet,
    ) -> Result<Verified, Refusal> {
        webhook::check_signature(headers, raw, secrets)?;
        let v = read(raw)?;
        let account = v["entry"][0]["id"]
            .as_str()
            .and_then(webhook::clean_id)
            .ok_or(Refusal::Malformed)?;
        let its = items(&v);
        let event_id = match its.as_slice() {
            [(_, m)] => m["message"]["mid"]
                .as_str()
                .and_then(webhook::clean_event)
                .unwrap_or_else(|| webhook::digest(raw)),
            _ => webhook::digest(raw),
        };
        Ok(Verified {
            event_id,
            account,
            timestamp: None,
        })
    }

    fn handshake(&self, query: &Query, secrets: &SecretSet) -> Option<Reply> {
        webhook::handshake(query, secrets)
    }

    /// A text becomes `message`, an echo of our own send `echo`, anything else `other`. Only
    /// what a handler needs is passed on.
    fn parse(&self, raw: &[u8]) -> Result<Vec<Inbound>, Refusal> {
        let v = read(raw)?;
        let mut out = Vec::new();
        for (account, m) in items(&v) {
            let msg = &m["message"];
            let payload = json!({
                "account": account,
                "sender_id": m["sender"]["id"].as_str().unwrap_or(""),
                "message_id": msg["mid"].as_str().unwrap_or(""),
                "text": msg["text"].as_str().unwrap_or(""),
            });
            let kind = if msg["is_echo"].as_bool() == Some(true) {
                "echo"
            } else if msg["text"].is_string() {
                "message"
            } else {
                "other"
            };
            out.push(Inbound {
                kind: kind.to_owned(),
                payload,
            });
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
