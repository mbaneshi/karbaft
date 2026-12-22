//! Outbound mode: a host calls the control room instead of being polled.
//!
//! Every so often the agent sends a [`CheckIn`] (its status and the results of
//! finished commands) to `CHECKIN_PATH`, signed with the *host's* key. The
//! reply is a [`CheckInReply`] whose commands are each signed by the *control
//! room* with an id, the host id and an expiry. Both directions are signed, so
//! nothing relies on TLS alone.
//!
//! Domain separation, so one kind of signature can never pass for another:
//! - a check-in is an ordinary request signature whose target is
//!   [`CONTROL_AUDIENCE`], which no host id may equal;
//! - a command is signed over its own string, which starts `KARB-FLEET-V1-CMD`
//!   and has no overlap with the request string (`KARB-FLEET-V1`).
//!
//! Time and replay: a command is valid from `issued_at` (minus the clock
//! skew) until `expires_at`, at most [`MAX_COMMAND_TTL_SECS`] later. Refusing
//! a command id already seen is the agent's job (it keeps the ids on disk);
//! this module checks everything that needs no state.

use crate::{
    ProtoError,
    sign::{PublicKey, SignedHeaders, SigningKey, hex, verify},
    types::{JobState, StatusReport, valid_job_id},
};
use ring::digest::{SHA256, digest};
use serde::{Deserialize, Serialize};

/// Where a host checks in, on the control room.
pub const CHECKIN_PATH: &str = "/v1/fleet/checkin";
/// The target a check-in is signed for. Never a valid host id.
pub const CONTROL_AUDIENCE: &str = "control-room";
/// Largest check-in body the control room accepts.
pub const MAX_CHECKIN_BODY: usize = 64 * 1024;
/// Most commands in one reply.
pub const MAX_COMMANDS: usize = 16;
/// Most command results in one check-in.
pub const MAX_RESULTS: usize = 64;
/// Longest life of a command, from issue to expiry.
pub const MAX_COMMAND_TTL_SECS: i64 = 600;
/// Largest command body.
pub const MAX_COMMAND_BODY: usize = 64 * 1024;
/// Accepted difference between the two clocks.
pub const CLOCK_SKEW_SECS: i64 = 60;

/// What happened to one command, reported in the next check-in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CommandOutcome {
    /// Accepted and handed to the verb (a lifecycle verb may still be running: see `job`).
    Done,
    /// Dropped before running: bad signature, expired, repeated, wrong host, unknown or disallowed verb.
    Refused,
    /// Accepted but the verb failed.
    Failed,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CommandResult {
    pub id: String,
    pub outcome: CommandOutcome,
    /// The job's state when the verb started one.
    #[serde(default)]
    pub job: Option<JobState>,
}

/// The body of a check-in.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CheckIn {
    pub protocol: String,
    pub agent_version: String,
    pub host_id: String,
    /// The host's clock (unix seconds), so the control room can flag skew.
    pub clock_unix: i64,
    pub status: StatusReport,
    #[serde(default)]
    pub results: Vec<CommandResult>,
}

impl CheckIn {
    /// Shape checks that need no keys: the host id is well formed and matches
    /// the report, and the lists are bounded.
    pub fn validate(&self) -> Result<(), ProtoError> {
        if !valid_host_id(&self.host_id) || self.status.host_id != self.host_id {
            return Err(ProtoError::BadCommand);
        }
        if self.results.len() > MAX_RESULTS {
            return Err(ProtoError::TooMany);
        }
        if self.results.iter().any(|r| !valid_command_id(&r.id)) {
            return Err(ProtoError::BadCommand);
        }
        Ok(())
    }
}

/// One instruction for a host. `body` is the verb's request body as JSON text.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Command {
    pub id: String,
    pub host_id: String,
    pub verb: String,
    pub body: String,
    pub issued_at: i64,
    pub expires_at: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SignedCommand {
    pub command: Command,
    pub key_id: String,
    pub signature: String,
}

/// The control room's answer to a check-in.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CheckInReply {
    /// The control room's clock (unix seconds), so the agent can report skew.
    pub server_time: i64,
    #[serde(default)]
    pub commands: Vec<SignedCommand>,
}

impl CheckInReply {
    pub fn validate(&self) -> Result<(), ProtoError> {
        if self.commands.len() > MAX_COMMANDS {
            return Err(ProtoError::TooMany);
        }
        Ok(())
    }
}

/// `^[0-9a-f]{32}$`, like a job id.
pub fn valid_command_id(s: &str) -> bool {
    valid_job_id(s)
}

/// `^[a-z][a-z0-9-]{1,30}$`, and never [`CONTROL_AUDIENCE`].
pub fn valid_host_id(s: &str) -> bool {
    let b = s.as_bytes();
    (2..=31).contains(&b.len())
        && b[0].is_ascii_lowercase()
        && b[1..]
            .iter()
            .all(|&c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-')
        && s != CONTROL_AUDIENCE
}

/// `^[a-z][a-z-]{1,31}$`.
pub fn valid_verb(s: &str) -> bool {
    let b = s.as_bytes();
    (2..=32).contains(&b.len())
        && b[0].is_ascii_lowercase()
        && b[1..].iter().all(|&c| c.is_ascii_lowercase() || c == b'-')
}

/// The exact byte string a command signature covers.
pub fn command_string_to_sign(c: &Command) -> String {
    let body_hash = hex(digest(&SHA256, c.body.as_bytes()).as_ref());
    format!(
        "KARB-FLEET-V1-CMD\n{}\n{}\n{}\n{}\n{}\n{}",
        c.host_id, c.id, c.verb, body_hash, c.issued_at, c.expires_at
    )
}

impl SigningKey {
    /// Signs a check-in body for the control room.
    pub fn sign_checkin(&self, body: &[u8], timestamp: i64, nonce: &str) -> SignedHeaders {
        self.sign_request(
            CONTROL_AUDIENCE,
            "POST",
            CHECKIN_PATH,
            body,
            timestamp,
            nonce,
        )
    }

    /// Signs a command with the control room's key.
    pub fn sign_command(&self, command: Command) -> SignedCommand {
        let signature = self.sign_bytes(command_string_to_sign(&command).as_bytes());
        SignedCommand {
            key_id: self.public_key().key_id(),
            signature,
            command,
        }
    }
}

/// Checks a check-in's key id and signature (time window and nonce replay are the
/// caller's job, as for any signed request).
pub fn verify_checkin(
    keys: &[PublicKey],
    body: &[u8],
    h: &SignedHeaders,
) -> Result<(), ProtoError> {
    verify(keys, CONTROL_AUDIENCE, "POST", CHECKIN_PATH, body, h)
}

/// Checks a command the agent received: its shape, the control room's
/// signature, that it is addressed to `host_id`, and that `now` (unix seconds)
/// is inside its life. Returns the command to run. Whether its id was already
/// seen is not checked here.
pub fn verify_command<'a>(
    control_keys: &[PublicKey],
    sc: &'a SignedCommand,
    host_id: &str,
    now: i64,
) -> Result<&'a Command, ProtoError> {
    let c = &sc.command;
    if !valid_command_id(&c.id)
        || !valid_host_id(&c.host_id)
        || !valid_verb(&c.verb)
        || c.body.len() > MAX_COMMAND_BODY
        // Header-grade numbers arrive before the signature is checked: never
        // overflow on them. A life must be positive and at most the ceiling.
        || !matches!(
            c.expires_at.checked_sub(c.issued_at),
            Some(life) if life > 0 && life <= MAX_COMMAND_TTL_SECS
        )
    {
        return Err(ProtoError::BadCommand);
    }
    let key = control_keys
        .iter()
        .find(|k| k.key_id() == sc.key_id)
        .ok_or(ProtoError::UnknownKey)?;
    key.verify_bytes(command_string_to_sign(c).as_bytes(), &sc.signature)?;
    if c.host_id != host_id {
        return Err(ProtoError::CommandWrongHost);
    }
    if now >= c.expires_at {
        return Err(ProtoError::CommandExpired);
    }
    if now.saturating_add(CLOCK_SKEW_SECS) < c.issued_at {
        return Err(ProtoError::CommandNotYetValid);
    }
    Ok(c)
}
