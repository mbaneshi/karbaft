//! What the control room asks of the network. The traits are here; who
//! carries them out is handed over by the host (`karb-provider-fleet-http`),
//! so that the module `fleet`, which may not open the network, can use them.

pub mod domain;

pub use karb_core::config::FleetHost;
use karb_core::sdk::async_trait;
use std::net::{IpAddr, Ipv4Addr};

/// The answer header by which a demo says it keeps no visitor data.
pub const INTAKE_HEADER: &str = "x-karb-sample-intake";

/// The largest agent answer read; a longer body is `Decode`.
pub const BODY_LIMIT: usize = 1024 * 1024;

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
    /// A signed `POST` of a JSON `body` to `path` on `host`: the body is
    /// covered by the signature. Any 2xx (a lifecycle verb answers `202`)
    /// returns the answer's body, at most [`BODY_LIMIT`].
    async fn post(
        &self,
        host: &FleetHost,
        path: &str,
        body: &[u8],
    ) -> Result<Vec<u8>, TransportError>;
    /// The addresses a customer's domain answers with now.
    /// Empty when the name has none, `None` when DNS did not answer.
    async fn resolve(&self, name: &str) -> Option<Vec<IpAddr>>;
    /// Whether `ip` answers `name` over HTTPS with a trusted certificate.
    async fn https_answers(&self, name: &str, ip: Ipv4Addr) -> bool;
}

/// Looks a name up, for a check that only looks.
#[async_trait]
pub trait Names: Send + Sync {
    /// Empty when the name has none, `None` when DNS did not answer.
    async fn resolve(&self, name: &str) -> Option<Vec<IpAddr>>;
}

/// The most of a demo's answer that is read.
pub const PROBE_BODY_LIMIT: usize = 512 * 1024;
/// What a demo answered.
#[derive(Debug, Clone, Default)]
pub struct Answer {
    pub status: u16,
    /// Every `X-Robots-Tag` value, joined.
    pub robots: String,
    /// At most [`PROBE_BODY_LIMIT`] bytes.
    pub body: String,
    /// The answer was longer than what was read.
    pub truncated: bool,
    /// The [`INTAKE_HEADER`] value, if any.
    pub intake: String,
    /// The `Location` header, if any.
    pub location: Option<String>,
}

/// No whole answer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProbeFailed {
    /// Not within the time limit.
    Slow,
    /// Refused or broken.
    Unreachable,
}

/// How the check reaches a demo.
#[async_trait]
pub trait DemoProbe: Send + Sync {
    /// One GET of `url`, redirects not followed. The caller has already
    /// checked that `url` is one of our own hosts.
    async fn get(&self, url: &str) -> Result<Answer, ProbeFailed>;
}

#[cfg(test)]
mod tests {
    use super::*;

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
