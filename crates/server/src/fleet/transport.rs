//! How the control room reaches a host agent. v1 has one transport: plain
//! HTTP over the private tunnel, every request signed with the control
//! room's Ed25519 key (`karb-fleet-proto`).

use async_trait::async_trait;
use karb_core::config::FleetHost;
use karb_fleet_proto::{SigningKey, new_nonce};
use std::path::Path;
use std::time::Duration;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TransportError {
    /// No answer: connection refused, timeout, broken body. The detail is
    /// for logs only and is never stored.
    Unreachable(String),
    /// The agent refused the signature (401): wrong key or skewed clock.
    Auth,
    /// Any other non-2xx status.
    Status(u16),
    /// The answer was not what the verb promises (including a body over
    /// [`BODY_LIMIT`]).
    Decode(String),
}

impl TransportError {
    /// The kind string stored per host: never a response body. The poller
    /// adds one more kind, `mismatch` (see `poll_once`).
    pub fn kind(&self) -> String {
        match self {
            TransportError::Unreachable(_) => "unreachable".to_owned(),
            TransportError::Auth => "auth".to_owned(),
            TransportError::Status(code) => format!("http {code}"),
            TransportError::Decode(_) => "decode".to_owned(),
        }
    }
}

#[async_trait]
pub trait Transport: Send + Sync {
    /// A signed `GET` of `path` on `host`: the path and any query are signed
    /// exactly as sent. Returns the body of a 2xx, at most [`BODY_LIMIT`].
    async fn get(&self, host: &FleetHost, path: &str) -> Result<Vec<u8>, TransportError>;
}

/// Reads the control room's PKCS#8 signing key. Errors name the config key
/// only, never the file's content.
pub fn load_signing_key(path: &Path) -> anyhow::Result<SigningKey> {
    let bytes = std::fs::read(path).map_err(|e| {
        anyhow::anyhow!(
            "[control_room] signing_key_file {}: cannot read ({})",
            path.display(),
            e.kind()
        )
    })?;
    SigningKey::from_pkcs8(&bytes).map_err(|_| {
        anyhow::anyhow!(
            "[control_room] signing_key_file {}: not a PKCS#8 Ed25519 private key",
            path.display()
        )
    })
}

/// The largest agent answer read; a longer body is `Decode`.
pub const BODY_LIMIT: usize = 1024 * 1024;

/// Appends `chunk` to `buf` unless that would pass `cap`.
fn push_capped(buf: &mut Vec<u8>, chunk: &[u8], cap: usize) -> Result<(), TransportError> {
    if buf.len() + chunk.len() > cap {
        return Err(TransportError::Decode("body too large".into()));
    }
    buf.extend_from_slice(chunk);
    Ok(())
}

pub struct HttpTransport {
    client: reqwest::Client,
    key: SigningKey,
}

impl HttpTransport {
    /// Whole-request timeout. The agent gives its ops wrapper up to 20 s
    /// (`karb_agent::CommandOps::TIMEOUT`) before it answers 502; 30 s leaves
    /// a margin for the tunnel, so a slow wrapper reads as `http 502` and
    /// not as `unreachable`.
    pub const TIMEOUT: Duration = Duration::from_secs(30);

    pub fn new(key: SigningKey) -> anyhow::Result<HttpTransport> {
        let client = reqwest::Client::builder()
            .timeout(Self::TIMEOUT)
            // A signed request goes exactly where it was addressed: no
            // redirects, no environment proxy in front of the tunnel.
            .redirect(reqwest::redirect::Policy::none())
            .no_proxy()
            .build()?;
        Ok(HttpTransport { client, key })
    }
}

/// The agent's origin (`base_url`, whose path config validation pins to
/// `/`) with `path` as the whole path: what is sent is exactly the route
/// path that is signed.
fn target(base: &url::Url, path: &str) -> Result<url::Url, TransportError> {
    if !path.starts_with('/') {
        return Err(TransportError::Unreachable("bad path".into()));
    }
    base.join(path)
        .map_err(|e| TransportError::Unreachable(format!("bad url: {e}")))
}

#[async_trait]
impl Transport for HttpTransport {
    async fn get(&self, host: &FleetHost, path: &str) -> Result<Vec<u8>, TransportError> {
        let url = target(&host.base_url, path)?;
        // Sign the agent's route path (and query) as sent, bound to this
        // host's id: the agent verifies with its own `host_id`.
        let signed_path = match url.query() {
            Some(q) => format!("{}?{q}", url.path()),
            None => url.path().to_owned(),
        };
        let headers = self.key.sign_request(
            &host.id,
            "GET",
            &signed_path,
            b"",
            chrono::Utc::now().timestamp(),
            &new_nonce(),
        );
        let mut map = reqwest::header::HeaderMap::new();
        headers.apply(&mut map);
        let resp = self
            .client
            .get(url)
            .headers(map)
            .send()
            .await
            .map_err(|e| TransportError::Unreachable(e.without_url().to_string()))?;
        let status = resp.status();
        if status == reqwest::StatusCode::UNAUTHORIZED {
            return Err(TransportError::Auth);
        }
        if !status.is_success() {
            return Err(TransportError::Status(status.as_u16()));
        }
        if resp.content_length().is_some_and(|n| n > BODY_LIMIT as u64) {
            return Err(TransportError::Decode("body too large".into()));
        }
        let mut body = Vec::new();
        let mut resp = resp;
        while let Some(chunk) = resp
            .chunk()
            .await
            .map_err(|e| TransportError::Unreachable(e.without_url().to_string()))?
        {
            push_capped(&mut body, &chunk, BODY_LIMIT)?;
        }
        Ok(body)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn target_is_the_origin_plus_the_route_path() {
        let u = |s: &str| url::Url::parse(s).unwrap();
        assert_eq!(
            target(&u("http://10.0.0.2:7700/"), "/v1/status")
                .unwrap()
                .as_str(),
            "http://10.0.0.2:7700/v1/status"
        );
        assert_eq!(
            target(&u("http://10.0.0.2:7700/"), "/v1/status?x=1")
                .unwrap()
                .as_str(),
            "http://10.0.0.2:7700/v1/status?x=1"
        );
        assert!(target(&u("http://10.0.0.2:7700/"), "v1/status").is_err());
    }

    #[test]
    fn timeout_outlasts_the_agent_ops_timeout() {
        assert_eq!(HttpTransport::TIMEOUT, Duration::from_secs(30));
    }

    #[test]
    fn body_cap() {
        let mut buf = Vec::new();
        push_capped(&mut buf, &[0; 6], 10).unwrap();
        push_capped(&mut buf, &[0; 4], 10).unwrap();
        assert_eq!(buf.len(), 10);
        assert_eq!(
            push_capped(&mut buf, &[0; 1], 10).unwrap_err().kind(),
            "decode"
        );
    }

    #[test]
    fn kinds() {
        assert_eq!(
            TransportError::Unreachable("x".into()).kind(),
            "unreachable"
        );
        assert_eq!(TransportError::Auth.kind(), "auth");
        assert_eq!(TransportError::Status(502).kind(), "http 502");
        assert_eq!(TransportError::Decode("x".into()).kind(), "decode");
    }
}
