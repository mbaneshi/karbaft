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
    /// The answer was not what the verb promises.
    Decode(String),
}

impl TransportError {
    /// The kind string stored per host: never a response body.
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
    /// A signed `GET` of `path` (no query) on `host`; the body of a 2xx.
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

pub struct HttpTransport {
    client: reqwest::Client,
    key: SigningKey,
}

impl HttpTransport {
    pub const TIMEOUT: Duration = Duration::from_secs(10);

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

/// `base_url` + `path`, keeping any path prefix in `base_url`.
fn target(base: &url::Url, path: &str) -> Result<url::Url, TransportError> {
    let mut base = base.clone();
    if !base.path().ends_with('/') {
        let p = format!("{}/", base.path());
        base.set_path(&p);
    }
    base.join(path.trim_start_matches('/'))
        .map_err(|e| TransportError::Unreachable(format!("bad url: {e}")))
}

#[async_trait]
impl Transport for HttpTransport {
    async fn get(&self, host: &FleetHost, path: &str) -> Result<Vec<u8>, TransportError> {
        let url = target(&host.base_url, path)?;
        // The agent verifies over the path and query exactly as sent.
        let signed_path = match url.query() {
            Some(q) => format!("{}?{q}", url.path()),
            None => url.path().to_owned(),
        };
        let headers = self.key.sign_request(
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
        let body = resp
            .bytes()
            .await
            .map_err(|e| TransportError::Unreachable(e.without_url().to_string()))?;
        Ok(body.to_vec())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn target_keeps_a_base_prefix() {
        let u = |s: &str| url::Url::parse(s).unwrap();
        assert_eq!(
            target(&u("http://10.0.0.2:7700/"), "/v1/status")
                .unwrap()
                .as_str(),
            "http://10.0.0.2:7700/v1/status"
        );
        assert_eq!(
            target(&u("http://10.0.0.2:7700/agent"), "/v1/status")
                .unwrap()
                .as_str(),
            "http://10.0.0.2:7700/agent/v1/status"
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
