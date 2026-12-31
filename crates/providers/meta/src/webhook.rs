//! What both webhooks share: the handshake and the `X-Hub-Signature-256` check.
//!
//! The secret set holds the app secret (it signs every delivery) and the verify token (it
//! answers the handshake), the latter stored as [`VERIFY_PREFIX`] followed by the token. Each
//! check reads only its own kind. A rotation adds
//! the new value beside the old.

use hmac::{Hmac, KeyInit, Mac};
use karb_core::capability::inbound::{Headers, Query, Refusal, Reply, SecretSet, constant_time_eq};
use sha2::{Digest, Sha256};

const SIGNATURE: &str = "x-hub-signature-256";

/// Marks the verify token in the secret set.
pub const VERIFY_PREFIX: &str = "verify:";

fn unhex(s: &str) -> Option<Vec<u8>> {
    if s.len() != 64 || !s.is_ascii() {
        return None;
    }
    (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&s[i..i + 2], 16).ok())
        .collect()
}

/// `sha256=<hex>` must be the HMAC-SHA256 of the raw body under one of the secrets. Every
/// secret is tried, so the time taken does not say which one matched.
pub fn check_signature(headers: &Headers, raw: &[u8], secrets: &SecretSet) -> Result<(), Refusal> {
    let sig = headers.get(SIGNATURE).ok_or(Refusal::MissingCredential)?;
    let want = sig
        .strip_prefix("sha256=")
        .and_then(unhex)
        .ok_or(Refusal::BadCredential)?;
    let mut ok = false;
    for s in secrets
        .iter()
        .filter(|s| !s.starts_with(VERIFY_PREFIX.as_bytes()))
    {
        let Ok(mut mac) = <Hmac<Sha256> as KeyInit>::new_from_slice(s) else {
            continue;
        };
        mac.update(raw);
        ok |= mac.verify_slice(&want).is_ok();
    }
    if ok {
        Ok(())
    } else {
        Err(Refusal::BadCredential)
    }
}

/// The GET Meta sends when a webhook is saved: `hub.mode=subscribe`, `hub.verify_token`, and a
/// `hub.challenge` to echo. Answers only when the token is one of ours, and echoes only a short
/// plain challenge, so the route cannot be used to reflect arbitrary text.
pub fn handshake(query: &Query, secrets: &SecretSet) -> Option<Reply> {
    if query.get("hub.mode") != Some("subscribe") {
        return None;
    }
    let token = query.get("hub.verify_token")?;
    let challenge = query.get("hub.challenge")?;
    let hit = secrets
        .iter()
        .filter_map(|s| s.strip_prefix(VERIFY_PREFIX.as_bytes()))
        .fold(false, |hit, s| constant_time_eq(s, token.as_bytes()) | hit);
    if !hit || challenge.is_empty() || challenge.len() > 64 {
        return None;
    }
    if !challenge.bytes().all(|b| b.is_ascii_alphanumeric()) {
        return None;
    }
    Some(Reply {
        status: 200,
        body: challenge.to_owned(),
    })
}

/// A short name for a delivery body: a retry carries the same bytes, so it carries the same name.
pub fn digest(raw: &[u8]) -> String {
    let d = Sha256::digest(raw);
    let hex: String = d.iter().take(12).map(|b| format!("{b:02x}")).collect();
    format!("d-{hex}")
}

/// Who receives: a short, safe label for the account in the body, or `unknown`.
pub fn clean_id(s: &str) -> Option<String> {
    (!s.is_empty()
        && s.len() <= 40
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-'))
    .then(|| s.to_owned())
}

/// A message or status id as Meta writes it (long, base64-like, with dots and `=`): printable
/// ASCII without spaces, kept short. Used for event names, never in a path.
pub fn clean_event(s: &str) -> Option<String> {
    (!s.is_empty() && s.len() <= 200 && s.bytes().all(|b| b.is_ascii_graphic()))
        .then(|| s.to_owned())
}
