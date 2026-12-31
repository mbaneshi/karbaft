//! Bale (bale.ai) messenger provider: the Bot API at `tapi.bale.ai`.
//!
//! The bot token is a secret. It sits in the request path (`/bot<token>/…`),
//! so it is kept out of every error, `Debug` output and log line: reqwest
//! errors are stripped of their URL, and every message is scrubbed of the
//! token before it leaves this crate.

use async_trait::async_trait;
use karb_core::capability::{CapabilityError, MessengerProvider, Update};
use reqwest::StatusCode;
use serde_json::{Value, json};
use std::time::Duration;

const TIMEOUT: Duration = Duration::from_secs(10);

pub struct Bale {
    token: String,
    api_base: url::Url,
    client: reqwest::Client,
}

impl std::fmt::Debug for Bale {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Bale")
            .field("token", &"[redacted]")
            .field("api_base", &self.api_base.as_str())
            .finish()
    }
}

impl Bale {
    pub fn default_api_base() -> url::Url {
        url::Url::parse("https://tapi.bale.ai/").expect("static url")
    }

    pub fn new(token: impl Into<String>, api_base: url::Url) -> anyhow::Result<Bale> {
        Bale::with_timeout(token, api_base, TIMEOUT)
    }

    /// `new` with another time limit for each request.
    pub fn with_timeout(
        token: impl Into<String>,
        api_base: url::Url,
        timeout: Duration,
    ) -> anyhow::Result<Bale> {
        let token = token.into();
        anyhow::ensure!(!token.trim().is_empty(), "bale token is empty");
        anyhow::ensure!(
            !api_base.cannot_be_a_base(),
            "bale api_base must be an http(s) base url"
        );
        let client = reqwest::Client::builder()
            .timeout(timeout)
            .build()
            .map_err(|e| anyhow::anyhow!("building http client: {}", e.without_url()))?;
        Ok(Bale {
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

    fn scrub(&self, s: &str) -> String {
        s.replace(&self.token, "[redacted]")
    }

    fn transport(&self, e: reqwest::Error) -> CapabilityError {
        let e = e.without_url();
        let msg = self.scrub(&format!("bale: {e}"));
        if e.is_connect() || e.is_builder() {
            // Nothing reached Bale: certainly not sent.
            CapabilityError::Unavailable(msg)
        } else {
            // Sent, and no whole answer came back (a timeout, a cut-off
            // reply, which reqwest calls a decode error): it may have arrived.
            CapabilityError::Unknown(msg)
        }
    }

    /// Maps a Bot API answer to its `result` or a `CapabilityError`.
    async fn call(&self, req: reqwest::RequestBuilder) -> Result<Value, CapabilityError> {
        let resp = req.send().await.map_err(|e| self.transport(e))?;
        let status = resp.status();
        let text = resp.text().await.map_err(|e| self.transport(e))?;
        let body: Value = serde_json::from_str(&text).unwrap_or(Value::Null);
        let ok = body["ok"].as_bool() == Some(true);
        if status.is_success() && ok {
            return Ok(body["result"].clone());
        }
        let code = body["error_code"]
            .as_u64()
            .and_then(|c| u16::try_from(c).ok())
            .and_then(|c| StatusCode::from_u16(c).ok())
            .filter(|_| status.is_success())
            .unwrap_or(status);
        let description = self.scrub(body["description"].as_str().unwrap_or(""));
        Err(map_status(code, &description))
    }
}

fn map_status(code: StatusCode, description: &str) -> CapabilityError {
    match code.as_u16() {
        // Bad or revoked token: the outbox holds every row instead of
        // failing them one by one.
        401 | 403 => CapabilityError::Auth,
        429 => CapabilityError::Quota,
        400 if description.to_lowercase().contains("chat not found") => {
            CapabilityError::InvalidRecipient
        }
        // A gateway passed the request on and waited in vain: as with a
        // timeout, it may have arrived. A 502 stays "try again" until the
        // outbox pauses after an unknown (docs/architecture/outbox-pause.md).
        c @ 504 => CapabilityError::Unknown(format!("bale HTTP {c}")),
        c if code.is_server_error() => CapabilityError::Unavailable(format!("bale HTTP {c}")),
        c => CapabilityError::Other(anyhow::anyhow!("bale HTTP {c}: {description}")),
    }
}

/// Bale chat ids are integers; send them as numbers when they parse.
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
impl MessengerProvider for Bale {
    fn id(&self) -> &str {
        "bale"
    }

    async fn send(&self, chat_id: &str, text: &str) -> Result<String, CapabilityError> {
        let req = self
            .client
            .post(self.url("sendMessage"))
            .json(&json!({"chat_id": chat_value(chat_id), "text": text}));
        let result = self.call(req).await?;
        let id = id_string(&result["message_id"]);
        if id.is_empty() {
            return Err(CapabilityError::Other(anyhow::anyhow!(
                "bale: sendMessage answered without a message_id"
            )));
        }
        Ok(id)
    }

    async fn updates(&self, offset: i64) -> Result<Vec<Update>, CapabilityError> {
        let mut url = self.url("getUpdates");
        url.query_pairs_mut()
            .append_pair("offset", &offset.to_string())
            .append_pair("timeout", "0");
        let result = self.call(self.client.get(url)).await;
        // Asking twice does no harm: no answer here is only "try later".
        let result = result.map_err(|e| match e {
            CapabilityError::Unknown(m) => CapabilityError::Unavailable(m),
            e => e,
        })?;
        let Some(items) = result.as_array() else {
            return Err(CapabilityError::Other(anyhow::anyhow!(
                "bale: getUpdates result is not a list"
            )));
        };
        let mut out = Vec::with_capacity(items.len());
        for u in items {
            let Some(update_id) = u["update_id"].as_i64() else {
                continue;
            };
            let msg = &u["message"];
            out.push(Update {
                update_id,
                chat_id: id_string(&msg["chat"]["id"]),
                text: msg["text"].as_str().unwrap_or("").to_owned(),
                from_id: id_string(&msg["from"]["id"]),
                message_id: id_string(&msg["message_id"]),
                chat_type: msg["chat"]["type"].as_str().unwrap_or("").to_owned(),
            });
        }
        out.sort_by_key(|u| u.update_id);
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn url_keeps_base_path_and_token_segment() {
        let b = Bale::new("1:abc", "http://h/api/".parse().unwrap()).unwrap();
        assert_eq!(b.url("getMe").as_str(), "http://h/api/bot1:abc/getMe");
        let b = Bale::new("1:abc", "http://h/api".parse().unwrap()).unwrap();
        assert_eq!(b.url("getMe").as_str(), "http://h/api/bot1:abc/getMe");
        let b = Bale::new("1:abc", Bale::default_api_base()).unwrap();
        assert_eq!(
            b.url("sendMessage").as_str(),
            "https://tapi.bale.ai/bot1:abc/sendMessage"
        );
    }

    #[test]
    fn empty_token_is_rejected() {
        assert!(Bale::new(" ", Bale::default_api_base()).is_err());
    }
}
