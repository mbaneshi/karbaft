//! The official WhatsApp Cloud API: free text inside the 24-hour window, approved templates
//! outside it, and signed webhooks for messages and delivery statuses.
//!
//! Sending: `POST {base}/{version}/{phone number id}/messages` with a bearer token. A 200
//! means accepted, not delivered: delivery arrives as a `status` event. The recipient must
//! have opted in; that is the operator's duty, not something this crate can check.

use crate::graph;
use crate::webhook;
use async_trait::async_trait;
use karb_core::capability::inbound::{
    Headers, Inbound, InboundProvider, Query, Refusal, Reply, SecretSet, SiteLane, Verified,
};
use karb_core::capability::{CapabilityError, MessengerProvider, Update};
use serde_json::{Value, json};

/// The most characters a text body may carry.
pub const MAX_TEXT_CHARS: usize = 4096;

/// "Re-engagement": the 24-hour window is closed, a template is needed.
const OUTSIDE_WINDOW: i64 = 131047;

pub struct WhatsApp {
    token: String,
    phone_number_id: String,
    version: String,
    api_base: url::Url,
    client: reqwest::Client,
}

impl std::fmt::Debug for WhatsApp {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("WhatsApp")
            .field("token", &"[redacted]")
            .field("api_base", &self.api_base.as_str())
            .finish()
    }
}

fn number(to: &str) -> Option<String> {
    let d = to.strip_prefix('+').unwrap_or(to);
    ((8..=15).contains(&d.len()) && d.bytes().all(|b| b.is_ascii_digit())).then(|| d.to_owned())
}

impl WhatsApp {
    pub fn default_api_base() -> url::Url {
        url::Url::parse("https://graph.facebook.com/").expect("static url")
    }

    pub fn new(
        token: impl Into<String>,
        phone_number_id: impl Into<String>,
        version: impl Into<String>,
        api_base: url::Url,
    ) -> anyhow::Result<WhatsApp> {
        let (token, phone_number_id, version) =
            (token.into(), phone_number_id.into(), version.into());
        let token = token.trim().to_owned();
        anyhow::ensure!(!token.is_empty(), "whatsapp token is empty");
        anyhow::ensure!(
            !token.contains(|c: char| c.is_whitespace() || c.is_control()),
            "whatsapp token is not valid"
        );
        anyhow::ensure!(
            webhook::clean_id(&phone_number_id).is_some(),
            "whatsapp phone number id is not valid"
        );
        anyhow::ensure!(
            version.starts_with('v') && version.len() <= 8,
            "whatsapp graph version looks like v23.0"
        );
        graph::check_base(&api_base)?;
        Ok(WhatsApp {
            token,
            phone_number_id,
            version,
            api_base,
            client: graph::client()?,
        })
    }

    async fn post(&self, body: Value) -> Result<String, CapabilityError> {
        let v = graph::post(
            &self.client,
            "whatsapp",
            graph::url(
                &self.api_base,
                &[&self.version, &self.phone_number_id, "messages"],
            ),
            &self.token,
            &body,
            &[OUTSIDE_WINDOW],
            "outside the 24 hour window, send an approved template",
        )
        .await?;
        v["messages"][0]["id"]
            .as_str()
            .filter(|s| !s.is_empty())
            .map(str::to_owned)
            .ok_or_else(|| CapabilityError::Unknown("whatsapp: no message id in the answer".into()))
    }

    /// Sends an approved template: `name` and `language` (for example `pt_PT`) as registered,
    /// and the body parameters in order. This is how a business opens a conversation.
    pub async fn send_template(
        &self,
        to: &str,
        name: &str,
        language: &str,
        params: &[&str],
    ) -> Result<String, CapabilityError> {
        let to = number(to).ok_or(CapabilityError::InvalidRecipient)?;
        let ident = |s: &str| {
            !s.is_empty()
                && s.len() <= 64
                && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
        };
        if !ident(name) || !ident(language) {
            return Err(CapabilityError::Other(anyhow::anyhow!(
                "whatsapp: template name and language are not valid"
            )));
        }
        let mut template = json!({"name": name, "language": {"code": language}});
        if !params.is_empty() {
            let ps: Vec<Value> = params
                .iter()
                .map(|p| json!({"type": "text", "text": p}))
                .collect();
            template["components"] = json!([{"type": "body", "parameters": ps}]);
        }
        self.post(json!({
            "messaging_product": "whatsapp",
            "to": to,
            "type": "template",
            "template": template,
        }))
        .await
    }
}

#[async_trait]
impl MessengerProvider for WhatsApp {
    fn id(&self) -> &str {
        "whatsapp"
    }

    /// Free text; works only inside the 24-hour window. Outside it the answer is a plain error
    /// that says to send a template.
    async fn send(&self, chat_id: &str, text: &str) -> Result<String, CapabilityError> {
        let to = number(chat_id).ok_or(CapabilityError::InvalidRecipient)?;
        if text.is_empty() || text.chars().count() > MAX_TEXT_CHARS {
            return Err(CapabilityError::Other(anyhow::anyhow!(
                "whatsapp: a message is 1 to {MAX_TEXT_CHARS} characters"
            )));
        }
        self.post(json!({
            "messaging_product": "whatsapp",
            "to": to,
            "type": "text",
            "text": {"body": text},
        }))
        .await
    }

    async fn updates(&self, _offset: i64) -> Result<Vec<Update>, CapabilityError> {
        Ok(Vec::new())
    }
}

/// The inbound side. The secret set holds the app secret and the verify token.
#[derive(Debug, Default, Clone, Copy)]
pub struct WhatsAppHook;

fn read(raw: &[u8]) -> Result<Value, Refusal> {
    let v: Value = serde_json::from_slice(raw).map_err(|_| Refusal::Malformed)?;
    if v["object"] != "whatsapp_business_account" || !v["entry"].is_array() {
        return Err(Refusal::Malformed);
    }
    Ok(v)
}

/// Every `value` of every `messages` change.
fn values(v: &Value) -> Vec<&Value> {
    v["entry"]
        .as_array()
        .into_iter()
        .flatten()
        .flat_map(|e| e["changes"].as_array().into_iter().flatten())
        .filter(|c| c["field"] == "messages")
        .map(|c| &c["value"])
        .collect()
}

impl InboundProvider for WhatsAppHook {
    fn id(&self) -> &str {
        "whatsapp"
    }

    fn lane(&self) -> SiteLane {
        SiteLane::Foreign
    }

    /// Checks the signature. The account is the receiving number's id; the event id is the
    /// message or status id when the delivery holds exactly one item (a status is named with
    /// its state, since one message gets several), else a short digest of the body.
    fn verify(
        &self,
        headers: &Headers,
        raw: &[u8],
        secrets: &SecretSet,
    ) -> Result<Verified, Refusal> {
        webhook::check_signature(headers, raw, secrets)?;
        let v = read(raw)?;
        let vals = values(&v);
        let account = vals
            .first()
            .and_then(|x| x["metadata"]["phone_number_id"].as_str())
            .or_else(|| v["entry"][0]["id"].as_str())
            .and_then(webhook::clean_id)
            .ok_or(Refusal::Malformed)?;
        let mut ids = Vec::new();
        for x in &vals {
            for m in x["messages"].as_array().into_iter().flatten() {
                ids.push(m["id"].as_str().unwrap_or("").to_owned());
            }
            for s in x["statuses"].as_array().into_iter().flatten() {
                ids.push(format!(
                    "{}-{}",
                    s["id"].as_str().unwrap_or(""),
                    s["status"].as_str().unwrap_or("")
                ));
            }
        }
        let event_id = match ids.as_slice() {
            [one] => webhook::clean_event(one).unwrap_or_else(|| webhook::digest(raw)),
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

    /// A text message becomes `message`; a delivery state `status`; anything else `other`.
    fn parse(&self, raw: &[u8]) -> Result<Vec<Inbound>, Refusal> {
        let v = read(raw)?;
        let mut out = Vec::new();
        for x in values(&v) {
            let account = x["metadata"]["phone_number_id"].as_str().unwrap_or("");
            for m in x["messages"].as_array().into_iter().flatten() {
                let text = m["text"]["body"].as_str();
                out.push(Inbound {
                    kind: if text.is_some() { "message" } else { "other" }.to_owned(),
                    payload: json!({
                        "account": account,
                        "from": m["from"].as_str().unwrap_or(""),
                        "message_id": m["id"].as_str().unwrap_or(""),
                        "text": text.unwrap_or(""),
                    }),
                });
            }
            for s in x["statuses"].as_array().into_iter().flatten() {
                out.push(Inbound {
                    kind: "status".to_owned(),
                    payload: json!({
                        "account": account,
                        "message_id": s["id"].as_str().unwrap_or(""),
                        "status": s["status"].as_str().unwrap_or(""),
                        "recipient": s["recipient_id"].as_str().unwrap_or(""),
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
