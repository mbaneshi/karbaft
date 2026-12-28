//! The `inbound` capability: an event a provider pushes to a site (a chat message, later a
//! payment confirmation). The adapter checks that the event is genuine and reads it; the shared
//! route (server crate) owns size caps, rate limits, the replay window, de-duplication and storage.
//! Design: docs/superpowers/specs/2026-12-22-inbound-event-intake-design.md.

use chrono::{DateTime, Utc};
use serde_json::Value;
use std::fmt;

/// Which lane a site or a provider belongs to (ADR 0029).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SiteLane {
    Iran,
    Foreign,
}

/// A site's lane as its configuration says it (`lane = ...`), in the words the intake uses.
impl From<crate::config::Lane> for SiteLane {
    fn from(lane: crate::config::Lane) -> SiteLane {
        match lane {
            crate::config::Lane::Iran => SiteLane::Iran,
            crate::config::Lane::Foreign => SiteLane::Foreign,
        }
    }
}

/// Refuses to enable a provider on a site of the other lane; checked when the site is configured.
pub fn check_lane(provider: &dyn InboundProvider, site: SiteLane) -> Result<(), String> {
    if provider.lane() == site {
        return Ok(());
    }
    Err(format!(
        "inbound provider {}: its lane differs from the site's",
        provider.id()
    ))
}

/// Request headers, looked up without regard to case. `Debug` shows the names only: a header can
/// hold the token or the signature.
#[derive(Clone, Default)]
pub struct Headers(Vec<(String, String)>);

impl fmt::Debug for Headers {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_list()
            .entries(self.0.iter().map(|(k, _)| k))
            .finish()
    }
}

impl Headers {
    pub fn with(mut self, name: &str, value: &str) -> Headers {
        self.0.push((name.to_ascii_lowercase(), value.to_owned()));
        self
    }

    pub fn get(&self, name: &str) -> Option<&str> {
        let name = name.to_ascii_lowercase();
        self.0
            .iter()
            .find(|(k, _)| *k == name)
            .map(|(_, v)| v.as_str())
    }
}

/// Query-string pairs. `Debug` shows the names only: a challenge request carries a token.
#[derive(Clone, Default)]
pub struct Query(Vec<(String, String)>);

impl fmt::Debug for Query {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_list()
            .entries(self.0.iter().map(|(k, _)| k))
            .finish()
    }
}

impl Query {
    pub fn with(mut self, name: &str, value: &str) -> Query {
        self.0.push((name.to_owned(), value.to_owned()));
        self
    }

    pub fn get(&self, name: &str) -> Option<&str> {
        self.0
            .iter()
            .find(|(k, _)| k == name)
            .map(|(_, v)| v.as_str())
    }
}

/// The secrets for one site and provider: the current one first, and a second while one is being
/// rotated. Never printed.
#[derive(Clone, Default)]
pub struct SecretSet(Vec<Vec<u8>>);

impl SecretSet {
    pub fn new(secrets: Vec<Vec<u8>>) -> SecretSet {
        SecretSet(secrets.into_iter().filter(|s| !s.is_empty()).collect())
    }

    pub fn iter(&self) -> impl Iterator<Item = &[u8]> {
        self.0.iter().map(Vec::as_slice)
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

impl fmt::Debug for SecretSet {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "SecretSet({} redacted)", self.0.len())
    }
}

/// Equal bytes, without stopping at the first difference (the length is not secret).
pub fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    a.iter().zip(b).fold(0u8, |d, (x, y)| d | (x ^ y)) == 0
}

/// A request the provider vouches for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Verified {
    /// The provider's own id for the delivery; with the provider's id and the account it is the
    /// de-duplication key, so it names one delivery, not one event inside it: a provider that
    /// batches events in one request gives one id for the whole request (a digest of the body is
    /// enough). A provider that reports a payment puts the status into the id, so that a later
    /// "paid" after a "pending" is a new delivery and not a duplicate.
    pub event_id: String,
    /// Which of the site's accounts at the provider this is for (a bot, a page, an endpoint), so
    /// that two accounts on one site, or a replaced one, never share ids. Empty when there is one.
    /// It comes from data the credential covers (a signed body) or from the site's own
    /// configuration (a secret), never from an unsigned header or query value.
    pub account: String,
    /// The provider's timestamp, where it sends one (the replay window applies). `None` means the
    /// provider sends none, and the window is skipped: de-duplication alone guards against replay.
    pub timestamp: Option<DateTime<Utc>>,
}

/// Why a request is not accepted. The route answers every one the same way.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refusal {
    /// A header or token the provider requires is absent.
    MissingCredential,
    /// The token or signature does not match any current secret.
    BadCredential,
    /// The body is not what the provider sends.
    Malformed,
}

/// One thing that happened, read from a verified body.
#[derive(Debug, Clone, PartialEq)]
pub struct Inbound {
    pub kind: String,
    pub payload: Value,
}

/// A direct reply to a handshake request.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reply {
    pub status: u16,
    pub body: String,
}

pub trait InboundProvider: Send + Sync {
    /// Stable, non-empty; part of the route and of the de-duplication key.
    fn id(&self) -> &str;
    fn lane(&self) -> SiteLane;
    /// Checks the credential on the raw, unparsed body. Never trusts anything in the body.
    fn verify(
        &self,
        headers: &Headers,
        raw: &[u8],
        secrets: &SecretSet,
    ) -> Result<Verified, Refusal>;
    /// Providers that confirm an address with a challenge answer it here; most return `None`.
    fn handshake(&self, _query: &Query, _secrets: &SecretSet) -> Option<Reply> {
        None
    }
    /// Reads a body that `verify` accepted.
    fn parse(&self, raw: &[u8]) -> Result<Vec<Inbound>, Refusal>;
}

/// Test double. A request carries the secret in the `x-fake-token` header; the body is JSON with
/// an `id`, an optional RFC 3339 `ts` and an optional `kind`.
pub struct FakeInbound {
    pub lane: SiteLane,
}

impl Default for FakeInbound {
    fn default() -> FakeInbound {
        FakeInbound {
            lane: SiteLane::Foreign,
        }
    }
}

fn read_json(raw: &[u8]) -> Result<Value, Refusal> {
    serde_json::from_slice(raw).map_err(|_| Refusal::Malformed)
}

impl InboundProvider for FakeInbound {
    fn id(&self) -> &str {
        "fake"
    }

    fn lane(&self) -> SiteLane {
        self.lane
    }

    fn verify(
        &self,
        headers: &Headers,
        raw: &[u8],
        secrets: &SecretSet,
    ) -> Result<Verified, Refusal> {
        let token = headers
            .get("x-fake-token")
            .ok_or(Refusal::MissingCredential)?;
        if !secrets
            .iter()
            .any(|s| constant_time_eq(s, token.as_bytes()))
        {
            return Err(Refusal::BadCredential);
        }
        let body = read_json(raw)?;
        let event_id = body["id"]
            .as_str()
            .filter(|s| !s.is_empty())
            .ok_or(Refusal::Malformed)?
            .to_owned();
        let timestamp = match body.get("ts") {
            None => None,
            Some(t) => Some(
                t.as_str()
                    .and_then(|s| DateTime::parse_from_rfc3339(s).ok())
                    .map(|d| d.with_timezone(&Utc))
                    .ok_or(Refusal::Malformed)?,
            ),
        };
        Ok(Verified {
            event_id,
            account: String::new(),
            timestamp,
        })
    }

    fn handshake(&self, query: &Query, secrets: &SecretSet) -> Option<Reply> {
        let token = query.get("token")?;
        let challenge = query.get("challenge")?;
        secrets
            .iter()
            .any(|s| constant_time_eq(s, token.as_bytes()))
            .then(|| Reply {
                status: 200,
                body: challenge.to_owned(),
            })
    }

    fn parse(&self, raw: &[u8]) -> Result<Vec<Inbound>, Refusal> {
        let payload = read_json(raw)?;
        let kind = payload["kind"].as_str().unwrap_or("message").to_owned();
        Ok(vec![Inbound { kind, payload }])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::capability::contract::inbound_suite;

    #[test]
    fn a_site_lane_from_its_configuration() {
        use crate::config::Lane;
        assert_eq!(SiteLane::from(Lane::Iran), SiteLane::Iran);
        assert_eq!(SiteLane::from(Lane::Foreign), SiteLane::Foreign);
    }

    #[test]
    fn the_fake_passes_the_contract_suite() {
        let headers = Headers::default().with("X-Fake-Token", "s3cret-value");
        let secrets = SecretSet::new(vec![b"s3cret-value".to_vec()]);
        inbound_suite(
            &FakeInbound::default(),
            &headers,
            br#"{"id":"e1","kind":"message"}"#,
            &secrets,
            false,
        );
    }
}
