//! Wire protocol shared by the karb host agent and the control room.

pub mod sign;
pub mod types;

pub use sign::{PublicKey, SignedHeaders, SigningKey, new_nonce, string_to_sign, verify};
pub use types::{
    Capabilities, OffsiteStatus, Pong, SideEffect, SiteStatus, StatusReport, VerbInfo,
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
    #[error("random number generator failure")]
    Rng,
}
