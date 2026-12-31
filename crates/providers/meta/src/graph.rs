//! The Graph API call and its error mapping, shared by both senders.

use karb_core::capability::CapabilityError;
use serde_json::Value;
use std::time::Duration;

pub(crate) const TIMEOUT: Duration = Duration::from_secs(10);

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

pub(crate) fn client() -> anyhow::Result<reqwest::Client> {
    reqwest::Client::builder()
        .timeout(TIMEOUT)
        // The message goes to the configured address and nowhere else.
        .redirect(reqwest::redirect::Policy::none())
        .referer(false)
        .build()
        .map_err(|e| anyhow::anyhow!("building http client: {}", e.without_url()))
}

/// `{base}/{segments...}`, keeping any base path.
pub(crate) fn url(base: &url::Url, segments: &[&str]) -> url::Url {
    let mut u = base.clone();
    {
        let mut p = u.path_segments_mut().expect("checked in new");
        p.pop_if_empty();
        for s in segments {
            p.push(s);
        }
    }
    u
}

pub(crate) fn check_base(base: &url::Url) -> anyhow::Result<()> {
    anyhow::ensure!(
        matches!(base.scheme(), "http" | "https") && base.host_str().is_some(),
        "api_base must be an http(s) base url"
    );
    Ok(())
}

/// What a caller can act on. `window_codes` are the error codes that mean "outside the reply
/// window" for this channel; `window_hint` is what to tell the operator.
pub(crate) fn map_error(
    channel: &str,
    status: u16,
    body: &Value,
    window_codes: &[i64],
    window_hint: &str,
) -> CapabilityError {
    let code = body["error"]["code"].as_i64();
    let sub = body["error"]["error_subcode"].as_i64();
    if let Some(c) = code {
        if window_codes.contains(&c) || sub.is_some_and(|s| window_codes.contains(&s)) {
            return CapabilityError::Other(anyhow::anyhow!("{channel}: {window_hint}"));
        }
        // 131030: the number is not on the allowed list; 131026: cannot be delivered.
        if matches!(c, 131030 | 131026 | 100 | 551) && status == 400 {
            return CapabilityError::InvalidRecipient;
        }
        // Token problems: invalid or expired token, session, or missing permission.
        if matches!(c, 190 | 102 | 10 | 200) {
            return CapabilityError::Auth;
        }
        // Rate and throttle codes.
        if matches!(
            c,
            4 | 17 | 32 | 613 | 80002 | 80006 | 130429 | 131048 | 131056
        ) {
            return CapabilityError::Quota;
        }
    }
    match status {
        401 | 403 => CapabilityError::Auth,
        429 => CapabilityError::Quota,
        // A gateway waited in vain: as with a timeout, it may have arrived.
        504 => CapabilityError::Unknown(format!("{channel}: HTTP {status}")),
        500..=599 => CapabilityError::Unavailable(format!("{channel}: HTTP {status}")),
        _ => CapabilityError::Other(anyhow::anyhow!("{channel}: HTTP {status}")),
    }
}

pub(crate) fn transport(channel: &str, e: reqwest::Error) -> CapabilityError {
    if e.is_connect() || e.is_builder() {
        // Nothing reached Meta: certainly not sent.
        return CapabilityError::Unavailable(format!("{channel}: connection failed"));
    }
    // Sent, and no whole answer came back: it may have arrived.
    let why = if e.is_timeout() {
        "timeout"
    } else {
        "transport error"
    };
    CapabilityError::Unknown(format!("{channel}: {why}"))
}

/// POSTs JSON with a bearer token and returns the body of a 2xx answer.
pub(crate) async fn post(
    client: &reqwest::Client,
    channel: &str,
    url: url::Url,
    token: &str,
    body: &Value,
    window_codes: &[i64],
    window_hint: &str,
) -> Result<Value, CapabilityError> {
    let resp = client
        .post(url)
        .bearer_auth(token)
        .json(body)
        .send()
        .await
        .map_err(|e| transport(channel, e))?;
    let status = resp.status().as_u16();
    let v = read_json(resp).await.map_err(|e| transport(channel, e))?;
    if (200..300).contains(&status) {
        return Ok(v);
    }
    Err(map_error(channel, status, &v, window_codes, window_hint))
}
