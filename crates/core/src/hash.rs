//! SHA-256, lowercase hex and secrets, once. Stored hashes depend on this output.

use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use rand::Rng;

/// A new secret (a link, a session, a key) and the hash stored in its place.
pub struct Secret {
    pub text: String,
    pub hash: String,
}

impl Secret {
    pub fn generate() -> Secret {
        let mut bytes = [0u8; 32];
        rand::rng().fill_bytes(&mut bytes);
        let text = URL_SAFE_NO_PAD.encode(bytes);
        let hash = Secret::hash_of(&text);
        Secret { text, hash }
    }

    /// The stored hash of a secret that came back. Only for a secret that
    /// [`Secret::generate`] made.
    pub fn hash_of(text: &str) -> String {
        sha256_hex(text.as_bytes())
    }
}

#[cfg(test)]
use karb_base::hash::hex;
pub(crate) use karb_base::hash::sha256_hex;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_vectors() {
        let empty = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855";
        assert_eq!(sha256_hex(b""), empty);
        let abc = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
        assert_eq!(sha256_hex(b"abc"), abc);
        assert_eq!(hex(&[0x00, 0x0f, 0xa0, 0xff]), "000fa0ff");
    }
}
