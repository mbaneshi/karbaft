//! Melli Payamak (ملی پیامک) SMS provider: the REST web service at
//! `rest.payamak-panel.com`, free-text `SendSimpleSMS` only.
//!
//! The credential (the panel password, or an ApiKey where the panel demands
//! one, code 110) travels in the POST body. It is kept out of every error,
//! `Debug` output and log line: reqwest errors are stripped of their URL and
//! every message is scrubbed of the credential before it leaves this crate.
//!
//! OTP and pattern (`bodyId`) sends are out of scope: the `SmsProvider` port
//! only has `send(to, text)`.

use async_trait::async_trait;
use karb_core::capability::{CapabilityError, SmsProvider};
use serde_json::Value;
use std::time::Duration;

const DEFAULT_TIMEOUT: Duration = Duration::from_secs(10);

pub struct MelliPayamak {
    username: String,
    secret: String,
    sender: String,
    api_base: url::Url,
    client: reqwest::Client,
}

impl std::fmt::Debug for MelliPayamak {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("MelliPayamak")
            .field("username", &self.username)
            .field("secret", &"[redacted]")
            .field("sender", &self.sender)
            .field("api_base", &self.api_base.as_str())
            .finish()
    }
}

impl MelliPayamak {
    pub fn default_api_base() -> url::Url {
        url::Url::parse("https://rest.payamak-panel.com/").expect("static url")
    }

    /// `username` is the panel login; `secret` the password or ApiKey;
    /// `sender` the private line (shared lines are refused over the API).
    pub fn new(
        username: impl Into<String>,
        secret: impl Into<String>,
        sender: impl Into<String>,
        api_base: url::Url,
        timeout: Option<Duration>,
    ) -> anyhow::Result<MelliPayamak> {
        let username = username.into().trim().to_owned();
        let secret = secret.into().trim().to_owned();
        let sender = sender.into().trim().to_owned();
        anyhow::ensure!(!username.is_empty(), "mellipayamak username is empty");
        anyhow::ensure!(!secret.is_empty(), "mellipayamak key is empty");
        anyhow::ensure!(
            !sender.is_empty(),
            "mellipayamak needs a private sender line"
        );
        anyhow::ensure!(
            !api_base.cannot_be_a_base(),
            "mellipayamak api_base must be an http(s) base url"
        );
        let client = reqwest::Client::builder()
            .timeout(timeout.unwrap_or(DEFAULT_TIMEOUT))
            .build()
            .map_err(|e| anyhow::anyhow!("building http client: {}", e.without_url()))?;
        Ok(MelliPayamak {
            username,
            secret,
            sender,
            api_base,
            client,
        })
    }

    /// The auth fields of a request. UNCONFIRMED (issue #502, open point 1):
    /// the "key in the password field" rule below is a guess. The public docs
    /// say code 110 means "use an ApiKey instead of the password" but not how
    /// it is sent. Until `webservice-send.pdf` or a real test confirms it, the
    /// secret goes in the `password` field. This is the only place to change.
    fn auth_fields(&self) -> [(&'static str, &str); 2] {
        [("username", &self.username), ("password", &self.secret)]
    }

    fn url(&self) -> url::Url {
        let mut u = self.api_base.clone();
        {
            let mut segs = u.path_segments_mut().expect("checked in new");
            segs.pop_if_empty()
                .push("api")
                .push("SendSMS")
                .push("SendSMS");
        }
        u
    }

    fn scrub(&self, s: &str) -> String {
        s.replace(&self.secret, "[redacted]")
    }

    fn transport(&self, e: reqwest::Error) -> CapabilityError {
        let e = e.without_url();
        let msg = self.scrub(&format!("mellipayamak: {e}"));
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

    /// Maps a reply value: a long number is the record id, a short one a
    /// return code.
    fn map_value(&self, value: &str) -> Result<String, CapabilityError> {
        let v = value.trim();
        let Ok(n) = v.parse::<u64>() else {
            return Err(CapabilityError::Other(anyhow::anyhow!(
                self.scrub(&format!("mellipayamak: unreadable reply {v:?}"))
            )));
        };
        // Code 1 is "ok" on the classic call; real record ids are long.
        if n == 1 || n > 1000 {
            return Ok(v.to_owned());
        }
        let msg = |what: &str| self.scrub(&format!("mellipayamak: code {n} {what}"));
        Err(match n {
            0 | 108 | 109 | 110 | 111 => CapabilityError::Auth,
            2..=4 => CapabilityError::Quota,
            16 | 18 => CapabilityError::InvalidRecipient,
            6 | 11 | 35 => CapabilityError::Unavailable(msg("not sent, try the next provider")),
            5 => CapabilityError::Other(anyhow::anyhow!(msg("bad sender line"))),
            7 => CapabilityError::Other(anyhow::anyhow!(msg("filtered word in the text"))),
            9 => CapabilityError::Other(anyhow::anyhow!(msg("public lines are not allowed"))),
            10 => CapabilityError::Other(anyhow::anyhow!(msg("panel user is inactive"))),
            12 => CapabilityError::Other(anyhow::anyhow!(msg("panel documents incomplete"))),
            14 => CapabilityError::Other(anyhow::anyhow!(msg("links are not allowed in text"))),
            17 => CapabilityError::Other(anyhow::anyhow!(msg("empty text"))),
            _ => CapabilityError::Other(anyhow::anyhow!(msg("unknown return code"))),
        })
    }
}

#[async_trait]
impl SmsProvider for MelliPayamak {
    fn id(&self) -> &'static str {
        "mellipayamak"
    }

    async fn send(&self, to: &str, text: &str) -> Result<String, CapabilityError> {
        let mut params: Vec<(&str, &str)> = self.auth_fields().to_vec();
        params.extend([
            ("to", to),
            ("from", self.sender.as_str()),
            ("text", text),
            ("isflash", "false"),
        ]);
        let form: String = url::form_urlencoded::Serializer::new(String::new())
            .extend_pairs(params)
            .finish();
        let resp = self
            .client
            .post(self.url())
            .header(
                reqwest::header::CONTENT_TYPE,
                "application/x-www-form-urlencoded",
            )
            .body(form)
            .send()
            .await
            .map_err(|e| self.transport(e))?;
        let http = resp.status();
        if http.is_server_error() {
            return Err(CapabilityError::Unavailable(format!(
                "mellipayamak: http {}",
                http.as_u16()
            )));
        }
        let body = resp.text().await.map_err(|e| self.transport(e))?;
        // The REST call answers JSON `{"Value": "...", "RetStatus": 1, ...}`;
        // accept a bare number too (the classic call).
        let parsed = serde_json::from_str::<Value>(&body);
        // A failed login answers `{"Value":"","RetStatus":0,
        // "StrRetStatus":"UserNameAndPasswordFailed"}`: no code in `Value`.
        if let Ok(Value::Object(o)) = &parsed
            && o.get("RetStatus").and_then(Value::as_u64) == Some(0)
            && o.get("StrRetStatus").and_then(Value::as_str) == Some("UserNameAndPasswordFailed")
        {
            return Err(CapabilityError::Auth);
        }
        let value = match parsed {
            Ok(Value::Object(o)) => match o.get("Value") {
                Some(Value::String(s)) => s.clone(),
                Some(Value::Number(n)) => n.to_string(),
                _ => String::new(),
            },
            Ok(Value::Number(n)) => n.to_string(),
            Ok(Value::String(s)) => s,
            _ => body.trim().trim_matches('"').to_owned(),
        };
        self.map_value(&value)
    }
}
