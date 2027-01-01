use crate::ProtoError;
use base64::{Engine, engine::general_purpose::STANDARD};
use http::{HeaderMap, HeaderName, HeaderValue};
use ring::{
    digest::{SHA256, digest},
    rand::{SecureRandom, SystemRandom},
    signature::{ED25519, Ed25519KeyPair, KeyPair, UnparsedPublicKey},
};

const H_KEY_ID: &str = "x-karb-key-id";
const H_TIMESTAMP: &str = "x-karb-timestamp";
const H_NONCE: &str = "x-karb-nonce";
const H_SIGNATURE: &str = "x-karb-signature";

pub(crate) fn hex(bytes: &[u8]) -> String {
    use std::fmt::Write;
    bytes.iter().fold(String::new(), |mut s, b| {
        let _ = write!(s, "{b:02x}");
        s
    })
}

/// The exact byte string that is signed for a request. It is bound to the
/// target host: a request signed for host B never verifies on host A.
pub fn string_to_sign(
    host_id: &str,
    method: &str,
    path: &str,
    body: &[u8],
    timestamp: i64,
    nonce: &str,
) -> String {
    let body_hash = hex(digest(&SHA256, body).as_ref());
    format!("KARB-FLEET-V1\n{host_id}\n{method}\n{path}\n{body_hash}\n{timestamp}\n{nonce}")
}

/// 16 random bytes as 32 lowercase hex chars.
pub fn new_nonce() -> String {
    let mut b = [0u8; 16];
    // A failing system RNG is unrecoverable: a predictable nonce would be unsafe,
    // so we panic instead of returning a weak value.
    SystemRandom::new()
        .fill(&mut b)
        .expect("system random source unavailable");
    hex(&b)
}

pub struct SigningKey(Ed25519KeyPair);

impl std::fmt::Debug for SigningKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("SigningKey(..)")
    }
}

impl SigningKey {
    /// Parse PKCS#8: v2 (as produced by `Ed25519KeyPair::generate_pkcs8`) or
    /// v1 (as produced by `openssl genpkey -algorithm ed25519`, which carries
    /// no embedded public key; ring derives it from the seed). A v2 input is still
    /// checked for consistency between its seed and its embedded public key.
    pub fn from_pkcs8(bytes: &[u8]) -> Result<Self, ProtoError> {
        Ed25519KeyPair::from_pkcs8_maybe_unchecked(bytes)
            .map(Self)
            .map_err(|_| ProtoError::BadKey)
    }

    pub fn public_key(&self) -> PublicKey {
        let mut k = [0u8; 32];
        k.copy_from_slice(self.0.public_key().as_ref());
        PublicKey(k)
    }

    /// Signs raw bytes and returns the base64 signature. Callers own the
    /// domain separation of what they sign (see `outbound`).
    pub(crate) fn sign_bytes(&self, msg: &[u8]) -> String {
        STANDARD.encode(self.0.sign(msg).as_ref())
    }

    pub fn sign_request(
        &self,
        host_id: &str,
        method: &str,
        path: &str,
        body: &[u8],
        timestamp: i64,
        nonce: &str,
    ) -> SignedHeaders {
        let s = string_to_sign(host_id, method, path, body, timestamp, nonce);
        SignedHeaders {
            key_id: self.public_key().key_id(),
            timestamp,
            nonce: nonce.to_string(),
            signature: STANDARD.encode(self.0.sign(s.as_bytes()).as_ref()),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PublicKey([u8; 32]);

impl PublicKey {
    pub fn from_base64(s: &str) -> Result<Self, ProtoError> {
        let v = STANDARD
            .decode(s.trim())
            .map_err(|_| ProtoError::BadPublicKey)?;
        let a: [u8; 32] = v.try_into().map_err(|_| ProtoError::BadPublicKey)?;
        Ok(Self(a))
    }

    pub fn to_base64(&self) -> String {
        STANDARD.encode(self.0)
    }

    /// Checks a base64 Ed25519 signature over raw bytes.
    pub(crate) fn verify_bytes(&self, msg: &[u8], sig_b64: &str) -> Result<(), ProtoError> {
        let sig = STANDARD
            .decode(sig_b64)
            .map_err(|_| ProtoError::BadSignature)?;
        UnparsedPublicKey::new(&ED25519, self.0)
            .verify(msg, &sig)
            .map_err(|_| ProtoError::BadSignature)
    }

    /// First 16 lowercase hex chars of sha256(raw public key).
    pub fn key_id(&self) -> String {
        hex(&digest(&SHA256, &self.0).as_ref()[..8])
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SignedHeaders {
    pub key_id: String,
    pub timestamp: i64,
    pub nonce: String,
    pub signature: String,
}

impl SignedHeaders {
    pub fn apply(&self, h: &mut HeaderMap) {
        let put = |h: &mut HeaderMap, name: &'static str, v: &str| {
            // All values are ASCII (hex, digits, base64) when built by this crate;
            // skip silently if a caller put something unrepresentable in a field.
            if let Ok(val) = HeaderValue::from_str(v) {
                h.insert(HeaderName::from_static(name), val);
            }
        };
        put(h, H_KEY_ID, &self.key_id);
        put(h, H_TIMESTAMP, &self.timestamp.to_string());
        put(h, H_NONCE, &self.nonce);
        put(h, H_SIGNATURE, &self.signature);
    }

    pub fn from_headers(h: &HeaderMap) -> Result<Self, ProtoError> {
        Self::from_lookup(|name| h.get(name).and_then(|v| v.to_str().ok()))
    }

    /// The same from any store of headers: `header` answers by lower-case name.
    pub fn from_lookup<'a>(
        header: impl Fn(&'static str) -> Option<&'a str>,
    ) -> Result<Self, ProtoError> {
        let get = |name: &'static str| header(name).ok_or(ProtoError::BadHeader(name));
        let nonce = get(H_NONCE)?;
        if nonce.len() != 32
            || !nonce
                .bytes()
                .all(|c| matches!(c, b'0'..=b'9' | b'a'..=b'f'))
        {
            return Err(ProtoError::BadHeader(H_NONCE));
        }
        Ok(Self {
            key_id: get(H_KEY_ID)?.to_string(),
            timestamp: get(H_TIMESTAMP)?
                .parse()
                .map_err(|_| ProtoError::BadHeader(H_TIMESTAMP))?,
            nonce: nonce.to_string(),
            signature: get(H_SIGNATURE)?.to_string(),
        })
    }
}

/// Checks key id and signature only, for a request addressed to `host_id`.
/// Time window and nonce replay are the caller's job.
pub fn verify(
    keys: &[PublicKey],
    host_id: &str,
    method: &str,
    path: &str,
    body: &[u8],
    h: &SignedHeaders,
) -> Result<(), ProtoError> {
    let key = keys
        .iter()
        .find(|k| k.key_id() == h.key_id)
        .ok_or(ProtoError::UnknownKey)?;
    let sig = STANDARD
        .decode(&h.signature)
        .map_err(|_| ProtoError::BadSignature)?;
    let msg = string_to_sign(host_id, method, path, body, h.timestamp, &h.nonce);
    UnparsedPublicKey::new(&ED25519, key.0)
        .verify(msg.as_bytes(), &sig)
        .map_err(|_| ProtoError::BadSignature)
}
