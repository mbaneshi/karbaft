//! Keeping an Instagram token alive. A long-lived token lasts 60 days and can be refreshed
//! once it is at least 24 hours old; one that is not refreshed in time is lost, and the owner
//! must sign in again. This module does the whole job except the scheduling: a periodic job
//! calls [`Instagram::refresh_if_due`] (daily is plenty) and logs an `Err`.
//!
//! The key file holds the token; a sidecar `<key file>.state` holds when it was issued and
//! when it expires. Both are written atomically (a temp file in the same folder, then a
//! rename) with owner-only permissions, so a crash never leaves half a token. Nothing here
//! puts a token in an error, a `Debug` output or a log line.

use crate::graph;
use crate::instagram::Instagram;
use karb_core::capability::CapabilityError;
use serde_json::{Value, json};
use std::path::{Path, PathBuf};

const DAY: u64 = 86_400;
/// Refresh once this little time is left (a daily job gets many tries before expiry).
pub const REFRESH_WITHIN_SECS: u64 = 20 * DAY;
/// The API refuses a token younger than this.
pub const MIN_AGE_SECS: u64 = DAY;

/// When the current token was issued and when it stops working (Unix seconds).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TokenState {
    pub issued_at: u64,
    pub expires_at: u64,
}

/// What a refresh run did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    /// Not due yet; `expires_at` is when the token stops working.
    NotDue { expires_at: u64 },
    /// A new token was saved.
    Refreshed { expires_at: u64 },
}

/// Whether to refresh now. An unknown state means try: the API refuses a token that is too
/// young, and that refusal is harmless.
pub fn due(state: Option<TokenState>, now: u64) -> bool {
    let Some(s) = state else { return true };
    let left = s.expires_at.saturating_sub(now);
    let age = now.saturating_sub(s.issued_at);
    left <= REFRESH_WITHIN_SECS && age >= MIN_AGE_SECS
}

fn state_path(key: &Path) -> PathBuf {
    let mut p = key.as_os_str().to_owned();
    p.push(".state");
    PathBuf::from(p)
}

fn read_state(key: &Path) -> Option<TokenState> {
    let v: Value = serde_json::from_slice(&std::fs::read(state_path(key)).ok()?).ok()?;
    Some(TokenState {
        issued_at: v["issued_at"].as_u64()?,
        expires_at: v["expires_at"].as_u64()?,
    })
}

/// A token is printable ASCII without spaces, so it cannot break a file or a header.
fn sane(t: &str) -> bool {
    !t.is_empty() && t.len() <= 1024 && t.bytes().all(|b| b.is_ascii_graphic())
}

fn write_private(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    use std::io::Write;
    let mut tmp = path.as_os_str().to_owned();
    tmp.push(".tmp");
    let tmp = PathBuf::from(tmp);
    let mut opts = std::fs::OpenOptions::new();
    opts.write(true).create(true).truncate(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.mode(0o600);
    }
    let mut f = opts.open(&tmp)?;
    f.write_all(bytes)?;
    f.sync_all()?;
    drop(f);
    std::fs::rename(&tmp, path)
}

fn io_err(what: &str, e: std::io::Error) -> CapabilityError {
    CapabilityError::Other(anyhow::anyhow!("instagram refresh: {what}: {}", e.kind()))
}

impl Instagram {
    /// Asks Instagram for a fresh token and returns it with its lifetime in seconds. The
    /// token in use is replaced only by [`Instagram::refresh_if_due`], after it is saved.
    async fn refresh_call(&self) -> Result<(String, u64), CapabilityError> {
        let mut url = graph::url(self.api_base(), &["refresh_access_token"]);
        url.query_pairs_mut()
            .append_pair("grant_type", "ig_refresh_token")
            .append_pair("access_token", &self.token());
        let resp = self
            .client()
            .get(url)
            .send()
            .await
            .map_err(|e| graph::transport("instagram", e))?;
        let status = resp.status().as_u16();
        let text = resp
            .text()
            .await
            .map_err(|e| graph::transport("instagram", e))?;
        let v: Value = serde_json::from_str(&text).unwrap_or(Value::Null);
        if !(200..300).contains(&status) {
            return Err(graph::map_error("instagram", status, &v, &[], ""));
        }
        let token = v["access_token"].as_str().filter(|t| sane(t));
        let secs = v["expires_in"]
            .as_u64()
            .filter(|s| (DAY..=366 * DAY).contains(s));
        match (token, secs) {
            (Some(t), Some(s)) => Ok((t.to_owned(), s)),
            _ => Err(CapabilityError::Other(anyhow::anyhow!(
                "instagram refresh: the answer has no usable token or lifetime"
            ))),
        }
    }

    /// Refreshes the token saved in `key_file` when it is due, at `now` (Unix seconds).
    /// On success the new token is on disk and in use; on any failure the old token stays in
    /// use and on disk, and the error says what to do (`Auth` means the token is already
    /// dead and the owner must sign in again).
    pub async fn refresh_if_due(
        &self,
        key_file: &Path,
        now: u64,
    ) -> Result<Outcome, CapabilityError> {
        let state = read_state(key_file);
        if !due(state, now) {
            let expires_at = state.map_or(0, |s| s.expires_at);
            return Ok(Outcome::NotDue { expires_at });
        }
        let (token, secs) = self.refresh_call().await?;
        let expires_at = now + secs;
        // The token first: if the state write fails after it, the next run only tries again.
        write_private(key_file, token.as_bytes()).map_err(|e| io_err("saving the token", e))?;
        let state = json!({"issued_at": now, "expires_at": expires_at});
        write_private(&state_path(key_file), state.to_string().as_bytes())
            .map_err(|e| io_err("saving the state", e))?;
        self.set_token(token);
        Ok(Outcome::Refreshed { expires_at })
    }
}
