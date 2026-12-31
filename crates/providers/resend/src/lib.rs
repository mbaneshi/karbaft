//! Resend (transactional email), one message to one address.
//!
//! This crate stands alone on purpose: it has its own methods and its own
//! [`SendError`], and does not depend on `karb-core`. The `email` capability
//! (the port in core) does not exist yet; when it does, the adapter is a few
//! lines that map [`SendError`] onto the kernel's error kinds one to one.
//!
//! **Unconfirmed.** The endpoint, the bearer header, the field names of the
//! request and the `Idempotency-Key` header are from Resend's public API
//! reference. The error body's field name (`name`) and the exact answer to a
//! bad `to` are not stated on the pages we read; they are constants in one
//! place and the tests pin the shapes assumed here. A test account settles them.
//!
//! **Safe to try again.** Every send carries an `Idempotency-Key` (the caller
//! passes the outbox row's id). Resend keeps a key for 24 hours and does not
//! send a second time for the same key, so an answer of [`SendError::Unknown`]
//! may be tried again with the same key without a double mail.
//!
//! No key ever appears in an error or in `Debug`, and a response body is never
//! copied into an error: only Resend's error *name* (letters and underscores).
//! An address never appears in an error either.

use serde_json::{Value, json};
use std::time::Duration;

const SEND_PATH: &str = "emails";
/// Resend's idempotency keys are 1 to 256 characters.
const MAX_KEY_CHARS: usize = 256;
/// An address longer than this is not one (RFC 5321).
const MAX_ADDRESS_CHARS: usize = 254;
/// An answer bigger than this is not read.
const MAX_ANSWER_BYTES: usize = 64 * 1024;

pub fn default_api_base() -> url::Url {
    url::Url::parse("https://api.resend.com/").expect("static url")
}

/// The client could not be made from what it was given.
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum SetupError {
    #[error("the resend key is empty or has a space in it")]
    Key,
    #[error("the resend base address must be an http(s) base url")]
    Base,
    #[error("building the http client failed")]
    Client,
}

/// Why a message did not go. The kinds match the kernel's `CapabilityError`
/// so that the later port is a plain mapping.
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum SendError {
    /// The address, sender, subject or text is not one we will send. Decided
    /// here, before any request.
    #[error("invalid recipient")]
    InvalidRecipient,
    /// Nothing was taken; another try later, or another provider, may work.
    #[error("provider unavailable: {0}")]
    Unavailable(String),
    /// The request may have reached Resend and no usable answer came back.
    /// The same idempotency key makes a second try safe.
    #[error("no answer from the provider, it may have arrived: {0}")]
    Unknown(String),
    /// A daily or monthly quota is used up.
    #[error("provider quota exhausted")]
    Quota,
    /// Resend rejected the key: a site-wide fault, not one message's.
    #[error("provider rejected the credentials")]
    Auth,
    /// Resend refused this request (for example the sender's domain is not
    /// verified, or a field is wrong). The value is Resend's error name.
    #[error("provider refused the message: {0}")]
    Rejected(String),
}

/// One message. `to` is one address.
#[derive(Debug, Clone, Copy)]
pub struct Mail<'a> {
    /// `a@b.pt` or `Name <a@b.pt>`; the domain must be verified at Resend.
    pub from: &'a str,
    pub to: &'a str,
    pub subject: &'a str,
    pub text: &'a str,
    pub html: Option<&'a str>,
    pub reply_to: Option<&'a str>,
}

pub struct Resend {
    key: String,
    base: url::Url,
    client: reqwest::Client,
}

impl std::fmt::Debug for Resend {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Resend")
            .field("key", &"[redacted]")
            .field("base", &self.base.as_str())
            .finish()
    }
}

impl Resend {
    /// `key` comes from the site's own key file, never from config text.
    pub fn new(key: String, base: url::Url, timeout: Duration) -> Result<Resend, SetupError> {
        let key = key.trim().to_owned();
        if key.is_empty() || key.chars().any(|c| c.is_control() || c.is_whitespace()) {
            return Err(SetupError::Key);
        }
        if !matches!(base.scheme(), "http" | "https") || base.host_str().is_none() {
            return Err(SetupError::Base);
        }
        let client = reqwest::Client::builder()
            .timeout(timeout)
            // The message goes to the configured address and nowhere else.
            .redirect(reqwest::redirect::Policy::none())
            .build()
            .map_err(|_| SetupError::Client)?;
        Ok(Resend { key, base, client })
    }

    /// Sends one message and returns Resend's id for it. `idempotency_key`
    /// is the caller's stable id for this message (the outbox row's id).
    pub async fn send(&self, mail: &Mail<'_>, idempotency_key: &str) -> Result<String, SendError> {
        check(mail, idempotency_key)?;
        let mut body = json!({
            "from": mail.from,
            "to": [mail.to],
            "subject": mail.subject,
            "text": mail.text,
        });
        if let Some(html) = mail.html {
            body["html"] = Value::String(html.to_owned());
        }
        if let Some(r) = mail.reply_to {
            body["reply_to"] = Value::String(r.to_owned());
        }
        let url = self.base.join(SEND_PATH).map_err(|_| {
            SendError::Unavailable("the resend base address cannot take a path".into())
        })?;
        let sent = self
            .client
            .post(url)
            .bearer_auth(&self.key)
            .header("Idempotency-Key", idempotency_key)
            .json(&body)
            .send()
            .await;
        let resp = match sent {
            Ok(r) => r,
            Err(e) if e.is_connect() || e.is_builder() => {
                return Err(SendError::Unavailable("could not connect".into()));
            }
            Err(e) if e.is_timeout() => {
                return Err(SendError::Unknown("timed out".into()));
            }
            Err(_) => return Err(SendError::Unknown("the request broke off".into())),
        };
        let status = resp.status().as_u16();
        let answer = read_json(resp).await;
        classify(status, answer.as_ref())
    }
}

/// What can be refused without a request.
fn check(mail: &Mail<'_>, idempotency_key: &str) -> Result<(), SendError> {
    if !plausible_address(mail.to) {
        return Err(SendError::InvalidRecipient);
    }
    let one_line = |s: &str| !s.is_empty() && !s.contains(['\r', '\n']);
    if !one_line(mail.from)
        || !one_line(mail.subject)
        || mail.reply_to.is_some_and(|r| !one_line(r))
    {
        return Err(SendError::InvalidRecipient);
    }
    if mail.text.trim().is_empty() && mail.html.is_none_or(|h| h.trim().is_empty()) {
        return Err(SendError::InvalidRecipient);
    }
    let n = idempotency_key.chars().count();
    if n == 0 || n > MAX_KEY_CHARS || idempotency_key.chars().any(|c| c.is_control()) {
        return Err(SendError::InvalidRecipient);
    }
    Ok(())
}

/// One address, no name, no list, no line break: a stricter shape than the
/// standard, on purpose.
pub fn plausible_address(a: &str) -> bool {
    if a.is_empty() || a.chars().count() > MAX_ADDRESS_CHARS {
        return false;
    }
    if a.chars()
        .any(|c| c.is_whitespace() || c.is_control() || matches!(c, ',' | ';' | '<' | '>' | '"'))
    {
        return false;
    }
    match a.split_once('@') {
        Some((local, domain)) => {
            !local.is_empty()
                && !domain.contains('@')
                && domain.contains('.')
                && !domain.starts_with('.')
                && !domain.ends_with('.')
        }
        None => false,
    }
}

/// Reads at most [`MAX_ANSWER_BYTES`], whether or not a length is stated.
async fn read_json(mut resp: reqwest::Response) -> Option<Value> {
    if resp
        .content_length()
        .is_some_and(|n| n as usize > MAX_ANSWER_BYTES)
    {
        return None;
    }
    let mut bytes = Vec::new();
    while let Some(chunk) = resp.chunk().await.ok()? {
        if bytes.len() + chunk.len() > MAX_ANSWER_BYTES {
            return None;
        }
        bytes.extend_from_slice(&chunk);
    }
    serde_json::from_slice(&bytes).ok()
}

/// Resend's error name, kept only when it is letters, digits and underscores.
fn error_name(answer: Option<&Value>) -> String {
    answer
        .and_then(|v| v["name"].as_str())
        .filter(|n| {
            !n.is_empty()
                && n.len() <= 64
                && n.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
        })
        .unwrap_or("unnamed")
        .to_owned()
}

fn classify(status: u16, answer: Option<&Value>) -> Result<String, SendError> {
    if (200..300).contains(&status) {
        return match answer
            .and_then(|v| v["id"].as_str())
            .filter(|s| !s.is_empty())
        {
            Some(id) => Ok(id.to_owned()),
            // Resend answered well and gave no id: it may have taken it.
            None => Err(SendError::Unknown("no id in the answer".into())),
        };
    }
    let name = error_name(answer);
    match status {
        401 => Err(SendError::Auth),
        403 if matches!(
            name.as_str(),
            "restricted_api_key" | "suspended_api_key" | "invalid_permission"
        ) =>
        {
            Err(SendError::Auth)
        }
        400 | 403 | 422 => Err(SendError::Rejected(name)),
        409 if name == "concurrent_idempotent_requests" => {
            Err(SendError::Unknown("the same message is being sent".into()))
        }
        409 => Err(SendError::Rejected(name)),
        429 if matches!(
            name.as_str(),
            "daily_quota_exceeded" | "monthly_quota_exceeded"
        ) =>
        {
            Err(SendError::Quota)
        }
        429 => Err(SendError::Unavailable("rate limit".into())),
        500..=599 => Err(SendError::Unavailable(format!("status {status}"))),
        _ => Err(SendError::Rejected(name)),
    }
}
