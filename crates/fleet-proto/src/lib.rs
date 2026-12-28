//! Wire protocol shared by the karb host agent and the control room.

pub mod outbound;
pub mod sample;
pub mod sign;
pub mod types;

pub use outbound::{
    CHECKIN_PATH, CLOCK_SKEW_SECS, CONTROL_AUDIENCE, CheckIn, CheckInReply, Command,
    CommandOutcome, CommandResult, MAX_CHECKIN_BODY, MAX_COMMAND_BODY, MAX_COMMAND_TTL_SECS,
    MAX_COMMANDS, MAX_RESULTS, SignedCommand, command_string_to_sign, valid_command_id,
    valid_host_id, valid_verb, verify_checkin, verify_command,
};
pub use sign::{PublicKey, SignedHeaders, SigningKey, new_nonce, string_to_sign, verify};
pub use types::{
    Capabilities, ClientDetails, DETAIL_KEYS, JobAccepted, JobState, MAX_FREE_TEXT, MAX_REASON,
    MAX_VARS_BYTES, OffsiteStatus, Pong, ProvisionRequest, SetHostRequest, SideEffect, SiteCare,
    SiteJobRequest, SiteStatus, SiteUsage, StatusReport, VerbInfo, clean_reason, valid_colour,
    valid_detail, valid_host, valid_job_id, valid_look, valid_pack, valid_release, valid_site,
    vars_file,
};

/// Protocol version string carried in reports and the signing string prefix.
pub const PROTOCOL: &str = "v1";

/// Errors from this crate. `Display` never includes key or signature bytes.
#[derive(Debug, thiserror::Error)]
pub enum ProtoError {
    #[error("invalid signing key")]
    BadKey,
    #[error("invalid public key encoding")]
    BadPublicKey,
    #[error("missing or malformed header: {0}")]
    BadHeader(&'static str),
    #[error("unknown key id")]
    UnknownKey,
    #[error("signature verification failed")]
    BadSignature,
    #[error("malformed command or check-in")]
    BadCommand,
    #[error("command is addressed to another host")]
    CommandWrongHost,
    #[error("command has expired")]
    CommandExpired,
    #[error("command is not valid yet")]
    CommandNotYetValid,
    #[error("too many commands or results")]
    TooMany,
}
