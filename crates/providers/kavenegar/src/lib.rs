//! Kavenegar SMS provider: the REST API at `api.kavenegar.com`.
//!
//! The API key sits in the request path (`/v1/<key>/sms/send.json`), so it is
//! kept out of every error, `Debug` output and log line: reqwest errors are
//! stripped of their URL, and every message is scrubbed of the key before it
//! leaves this crate.

use async_trait::async_trait;
use karb_core::capability::{CapabilityError, Delivery, Report, SmsProvider};
use reqwest::StatusCode;
use serde_json::Value;
use std::time::Duration;

const DEFAULT_TIMEOUT: Duration = Duration::from_secs(10);
/// Ids one `sms/status` call takes (error 414 past it).
const STATUS_BATCH: usize = 500;

/// Kavenegar's table 2 of message states. 6: the carrier failed; 11: not
/// received, e.g. a phone that is off; 13: cancelled and refunded; 14: the
/// recipient blocks such lines; 100: no longer known (older than 48 hours).
/// Any other number is a message on its way.
fn delivery(status: u64) -> Delivery {
    match status {
        10 => Delivery::Delivered,
        6 | 11 | 13 | 14 => Delivery::Undelivered,
        100 => Delivery::Unknown,
        _ => Delivery::Awaiting,
    }
}

/// The `messageid` of one entry of a reply, a number or a word.
fn message_id(entry: &Value) -> Option<String> {
    match &entry["messageid"] {
        Value::Number(n) => Some(n.to_string()),
        Value::String(s) if !s.is_empty() => Some(s.clone()),
        _ => None,
    }
}

pub struct Kavenegar {
    key: String,
    api_base: url::Url,
    sender: Option<String>,
    template: Option<String>,
    client: reqwest::Client,
}

impl std::fmt::Debug for Kavenegar {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Kavenegar")
            .field("key", &"[redacted]")
            .field("api_base", &self.api_base.as_str())
            .field("sender", &self.sender)
            .field("template", &self.template)
            .finish()
    }
}

impl Kavenegar {
    pub fn default_api_base() -> url::Url {
        url::Url::parse("https://api.kavenegar.com/").expect("static url")
    }

    /// `sender` is the line number to send from; `None` uses the account default.
    pub fn new(
        key: impl Into<String>,
        api_base: url::Url,
        sender: Option<String>,
        timeout: Option<Duration>,
    ) -> anyhow::Result<Kavenegar> {
        let key = key.into().trim().to_owned();
        anyhow::ensure!(!key.is_empty(), "kavenegar api key is empty");
        anyhow::ensure!(
            !api_base.cannot_be_a_base(),
            "kavenegar api_base must be an http(s) base url"
        );
        let client = reqwest::Client::builder()
            .timeout(timeout.unwrap_or(DEFAULT_TIMEOUT))
            .build()
            .map_err(|e| anyhow::anyhow!("building http client: {}", e.without_url()))?;
        Ok(Kavenegar {
            key,
            api_base,
            sender,
            template: None,
            client,
        })
    }

    /// Sends one-time codes (`send_code`) through this approved template.
    pub fn with_template(mut self, template: impl Into<String>) -> Kavenegar {
        self.template = Some(template.into());
        self
    }

    /// `{api_base}/v1/{key}/{method}`. Never log or return this URL.
    fn url(&self, method: &str) -> url::Url {
        let mut u = self.api_base.clone();
        {
            let mut segs = u.path_segments_mut().expect("checked in new");
            segs.pop_if_empty().push("v1").push(&self.key);
            for part in method.split('/') {
                segs.push(part);
            }
        }
        u
    }

    fn scrub(&self, s: &str) -> String {
        s.replace(&self.key, "[redacted]")
    }

    fn transport(&self, e: reqwest::Error) -> CapabilityError {
        let e = e.without_url();
        let msg = self.scrub(&format!("kavenegar: {e}"));
        if e.is_decode() {
            CapabilityError::Other(anyhow::anyhow!(msg))
        } else if e.is_connect() || e.is_builder() {
            // Nothing reached the provider: certainly not sent.
            CapabilityError::Unavailable(msg)
        } else {
            // Sent, and no whole answer came back (a timeout, a cut-off
            // reply): it may have arrived.
            CapabilityError::Unknown(msg)
        }
    }

    /// Sends one message; the reply's first entry holds its id.
    async fn call(&self, method: &str, params: &[(&str, &str)]) -> Result<String, CapabilityError> {
        self.entries(method, params)
            .await?
            .first()
            .and_then(message_id)
            .ok_or_else(|| {
                CapabilityError::Other(anyhow::anyhow!("kavenegar: reply has no message id"))
            })
    }

    async fn entries(
        &self,
        method: &str,
        params: &[(&str, &str)],
    ) -> Result<Vec<Value>, CapabilityError> {
        let form: String = url::form_urlencoded::Serializer::new(String::new())
            .extend_pairs(params)
            .finish();
        let resp = self
            .client
            .post(self.url(method))
            .header(
                reqwest::header::CONTENT_TYPE,
                "application/x-www-form-urlencoded",
            )
            .body(form)
            .send()
            .await
            .map_err(|e| self.transport(e))?;
        let http = resp.status();
        let body: Option<Value> = resp.json().await.ok();
        // Kavenegar reports its own status in `return.status`; it wins over HTTP.
        let status = body
            .as_ref()
            .and_then(|b| b["return"]["status"].as_u64())
            .map(|s| s as u16)
            .unwrap_or(http.as_u16());
        if status == 200 {
            return Ok(body
                .as_ref()
                .and_then(|b| b["entries"].as_array().cloned())
                .unwrap_or_default());
        }
        let note = body
            .as_ref()
            .and_then(|b| b["return"]["message"].as_str())
            .unwrap_or("");
        Err(self.map_status(status, note))
    }

    fn map_status(&self, status: u16, note: &str) -> CapabilityError {
        let msg = self.scrub(&format!("kavenegar: status {status} {note}"));
        match status {
            // 424: template missing or not approved; 426: the account lacks the
            // advanced service. Both are configuration faults, not one message's.
            401 | 403 | 424 | 426 => CapabilityError::Auth,
            418 => CapabilityError::Quota,
            411 => CapabilityError::InvalidRecipient,
            s if StatusCode::from_u16(s).is_ok_and(|c| c.is_server_error()) => {
                CapabilityError::Unavailable(msg)
            }
            _ => CapabilityError::Other(anyhow::anyhow!(msg)),
        }
    }

    /// Sends through a pre-approved template (`verify/lookup`), the route for
    /// OTP codes. `tokens` fill `%token`, `%token2`, `%token3` in order (at most 3).
    pub async fn send_template(
        &self,
        to: &str,
        template: &str,
        tokens: &[&str],
    ) -> Result<String, CapabilityError> {
        if tokens.is_empty() || tokens.len() > 3 {
            return Err(CapabilityError::Other(anyhow::anyhow!(
                "kavenegar: a template takes 1 to 3 tokens"
            )));
        }
        let mut params = vec![("receptor", to), ("template", template)];
        for (name, t) in ["token", "token2", "token3"].iter().zip(tokens) {
            params.push((name, t));
        }
        self.call("verify/lookup.json", &params).await
    }
}

#[async_trait]
impl SmsProvider for Kavenegar {
    fn id(&self) -> &'static str {
        "kavenegar"
    }

    async fn send(&self, to: &str, text: &str) -> Result<String, CapabilityError> {
        let mut params = vec![("receptor", to), ("message", text)];
        if let Some(s) = &self.sender {
            params.push(("sender", s));
        }
        self.call("sms/send.json", &params).await
    }

    async fn send_code(&self, to: &str, code: &str, text: &str) -> Result<String, CapabilityError> {
        let Some(template) = &self.template else {
            return self.send(to, text).await;
        };
        // Kavenegar tokens: letters or digits only, at most 100 (error 431 otherwise).
        if code.is_empty() || code.len() > 100 || !code.bytes().all(|b| b.is_ascii_alphanumeric()) {
            return Err(CapabilityError::Other(anyhow::anyhow!(
                "kavenegar: the code is not a valid template token"
            )));
        }
        self.send_template(to, template, &[code]).await
    }

    fn report_batch(&self) -> usize {
        STATUS_BATCH
    }

    async fn reports(&self, ids: &[String]) -> Result<Vec<Report>, CapabilityError> {
        let list = ids.join(",");
        let entries = self
            .entries("sms/status.json", &[("messageid", &list)])
            .await?;
        Ok(entries
            .iter()
            .filter_map(|e| {
                let status = e["status"].as_u64()?;
                Some(Report {
                    id: message_id(e)?,
                    state: delivery(status),
                    code: status.to_string(),
                })
            })
            .collect())
    }
}
