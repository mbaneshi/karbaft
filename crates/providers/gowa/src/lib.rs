//! WhatsApp for the foreign lane through a GOWA bridge (`go-whatsapp-web-multidevice`): the
//! owner's own number, linked as a companion device, with GOWA running next to karb.
//!
//! This is the unofficial route. It needs no Meta business account, and it carries WhatsApp's
//! own risk for automated accounts: keep it for the owner's own number, low volume, replies to
//! people who wrote first. The official Business API would be a separate provider.
//!
//! Two types share the provider id `gowa`:
//! - [`Gowa`] is the messenger: `send` posts to the bridge's REST API (`POST /send/message`).
//!   The bridge listens on loopback; if it is given a basic-auth login, that is sent too.
//! - [`GowaHook`] is the inbound provider. GOWA posts every event to its configured webhook and
//!   signs the raw body (`X-Hub-Signature-256: sha256=<hex HMAC-SHA256>`) with its webhook
//!   secret. Its default secret is the word `secret`: the bridge must be given a real one.
//!
//! GOWA has no replay protection of its own and gives no delivery timestamp worth trusting, so
//! `timestamp` is `None` and the de-duplication key is the event name with the message id.

use async_trait::async_trait;
use hmac::{Hmac, KeyInit, Mac};
use karb_core::capability::inbound::{
    Headers, Inbound, InboundProvider, Refusal, SecretSet, SiteLane, Verified,
};
use karb_core::capability::{CapabilityError, MessengerProvider, Update};
use reqwest::StatusCode;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::time::Duration;

const TIMEOUT: Duration = Duration::from_secs(15);

/// WhatsApp's own limit for one text message, in characters.
pub const MAX_TEXT_CHARS: usize = 4096;

const SIGNATURE_HEADER: &str = "x-hub-signature-256";
const SIGNATURE_PREFIX: &str = "sha256=";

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

/// The inbound side: what the bridge posts to the webhook.
#[derive(Debug, Default, Clone, Copy)]
pub struct GowaHook;

impl InboundProvider for GowaHook {
    fn id(&self) -> &str {
        "gowa"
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
        let event = body["event"].as_str().filter(|e| !e.is_empty());
        let event = event.ok_or(Refusal::Malformed)?;
        // The message id when there is one, else the digest of the body: a repeat of the same
        // call is the same event either way.
        let id = body["payload"]["id"]
            .as_str()
            .filter(|s| !s.is_empty())
            .map_or_else(|| hex(&Sha256::digest(raw)), str::to_owned);
        // The linked device is the account: a re-linked number starts a new one.
        let account = body["device_id"].as_str().unwrap_or_default().to_owned();
        Ok(Verified {
            event_id: format!("{event}:{id}"),
            account,
            timestamp: None,
        })
    }

    /// A text message from someone else becomes kind `message`, carrying the chat, the sender,
    /// the id and the text. The owner's own messages and every other event are kind `other`
    /// carrying only the event name, so nothing a handler does not need is passed on.
    fn parse(&self, raw: &[u8]) -> Result<Vec<Inbound>, Refusal> {
        let body: Value = serde_json::from_slice(raw).map_err(|_| Refusal::Malformed)?;
        let event = body["event"].as_str().ok_or(Refusal::Malformed)?;
        let p = &body["payload"];
        if event == "message"
            && p["is_from_me"].as_bool() != Some(true)
            && let Some(text) = p["body"].as_str().filter(|t| !t.is_empty())
        {
            let chat = p["chat_id"].as_str().unwrap_or("");
            return Ok(vec![Inbound {
                kind: "message".to_owned(),
                payload: json!({
                    "chat_id": chat,
                    "from": p["from"].as_str().unwrap_or(""),
                    "from_name": p["from_name"].as_str().unwrap_or(""),
                    "message_id": p["id"].as_str().unwrap_or(""),
                    "is_group": chat.ends_with("@g.us"),
                    "text": text,
                }),
            }]);
        }
        Ok(vec![Inbound {
            kind: "other".to_owned(),
            payload: json!({ "event": event }),
        }])
    }
}

pub struct Gowa {
    base: url::Url,
    login: Option<(String, String)>,
    device_id: Option<String>,
    client: reqwest::Client,
}

impl std::fmt::Debug for Gowa {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Gowa")
            .field("base", &self.base.as_str())
            .field("login", &self.login.as_ref().map(|_| "[redacted]"))
            .finish()
    }
}

impl Gowa {
    /// `base` is the bridge's REST address, normally on loopback. `login` is its basic-auth
    /// user and password when it has them. `device_id` goes in `X-Device-Id` when the bridge
    /// runs more than one device.
    pub fn new(
        base: url::Url,
        login: Option<(String, String)>,
        device_id: Option<String>,
    ) -> anyhow::Result<Gowa> {
        anyhow::ensure!(
            !base.cannot_be_a_base() && matches!(base.scheme(), "http" | "https"),
            "gowa base must be an http(s) base url"
        );
        let client = reqwest::Client::builder()
            .timeout(TIMEOUT)
            .build()
            .map_err(|e| anyhow::anyhow!("building http client: {}", e.without_url()))?;
        Ok(Gowa {
            base,
            login,
            device_id,
            client,
        })
    }

    fn scrub(&self, s: &str) -> String {
        match &self.login {
            Some((u, p)) => {
                let s = if p.is_empty() {
                    s.to_owned()
                } else {
                    s.replace(p, "[redacted]")
                };
                if u.is_empty() {
                    s
                } else {
                    s.replace(u, "[redacted]")
                }
            }
            None => s.to_owned(),
        }
    }

    fn transport(&self, e: reqwest::Error) -> CapabilityError {
        let e = e.without_url();
        let msg = self.scrub(&format!("gowa: {e}"));
        if e.is_decode() {
            CapabilityError::Other(anyhow::anyhow!(msg))
        } else {
            // The bridge is down or restarting: worth a retry.
            CapabilityError::Unavailable(msg)
        }
    }
}

/// A chat address is a phone number (digits, optionally with a leading `+`) or a JID such as
/// `628…@s.whatsapp.net` or `120…@g.us`. Anything else is refused before it reaches the bridge.
fn valid_recipient(s: &str) -> bool {
    let (user, server) = match s.split_once('@') {
        Some((u, srv)) => (u, Some(srv)),
        None => (s, None),
    };
    let user = user.strip_prefix('+').unwrap_or(user);
    // A real number or group id is never this short; the contract's "0" must be refused.
    (5..=40).contains(&user.len())
        && user
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'.')
        && matches!(server, None | Some("s.whatsapp.net" | "g.us" | "lid"))
}

#[async_trait]
impl MessengerProvider for Gowa {
    fn id(&self) -> &str {
        "gowa"
    }

    async fn send(&self, chat_id: &str, text: &str) -> Result<String, CapabilityError> {
        if !valid_recipient(chat_id) {
            return Err(CapabilityError::InvalidRecipient);
        }
        if text.chars().count() > MAX_TEXT_CHARS {
            return Err(CapabilityError::Other(anyhow::anyhow!(
                "gowa: a message is at most {MAX_TEXT_CHARS} characters"
            )));
        }
        let mut url = self.base.clone();
        url.path_segments_mut()
            .expect("checked in new")
            .pop_if_empty()
            .push("send")
            .push("message");
        let mut req = self
            .client
            .post(url)
            .json(&json!({"phone": chat_id.strip_prefix('+').unwrap_or(chat_id), "message": text}));
        if let Some((u, p)) = &self.login {
            req = req.basic_auth(u, Some(p));
        }
        if let Some(d) = &self.device_id {
            req = req.header("X-Device-Id", d);
        }
        let resp = req.send().await.map_err(|e| self.transport(e))?;
        let status = resp.status();
        let text = resp.text().await.map_err(|e| self.transport(e))?;
        let body: Value = serde_json::from_str(&text).unwrap_or(Value::Null);
        if status.is_success() {
            return body["results"]["message_id"]
                .as_str()
                .filter(|s| !s.is_empty())
                .map(str::to_owned)
                .ok_or_else(|| {
                    CapabilityError::Other(anyhow::anyhow!(
                        "gowa: the send answered without a message_id"
                    ))
                });
        }
        let message = self.scrub(body["message"].as_str().unwrap_or(""));
        Err(match status {
            StatusCode::UNAUTHORIZED => CapabilityError::Auth,
            StatusCode::TOO_MANY_REQUESTS => CapabilityError::Quota,
            // The bridge answers 400 for a number it cannot resolve.
            StatusCode::BAD_REQUEST => CapabilityError::InvalidRecipient,
            // 500 is a send that failed, usually because the phone has gone offline or the
            // session is logged out: a retry may succeed once it is back.
            s if s.is_server_error() => {
                CapabilityError::Unavailable(format!("gowa HTTP {}", s.as_u16()))
            }
            s => CapabilityError::Other(anyhow::anyhow!("gowa HTTP {}: {message}", s.as_u16())),
        })
    }

    /// Always empty: events arrive by webhook on the inbound route.
    async fn updates(&self, _offset: i64) -> Result<Vec<Update>, CapabilityError> {
        Ok(Vec::new())
    }
}
