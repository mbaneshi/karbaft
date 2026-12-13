//! Wire protocol shared by the karb host agent and the control room.

pub mod sign;
pub mod types;

pub use sign::{PublicKey, SignedHeaders, SigningKey, new_nonce, string_to_sign, verify};
pub use types::{
    Capabilities, JobAccepted, JobState, MAX_FREE_TEXT, OffsiteStatus, Pong, ProvisionRequest,
    SideEffect, SiteJobRequest, SiteStatus, StatusReport, VerbInfo, valid_job_id, valid_pack,
    valid_release, valid_site,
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
}
