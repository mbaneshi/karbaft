//! The blob seam: where file bytes live. Two adapters implement it, the
//! local disk ([`super::local::LocalDisk`], on-prem) and any S3-compatible
//! bucket (`ground-provider-s3`, ArvanCloud in the cloud).
//!
//! Keys are always minted by the kernel ([`BlobKey::object`]), never taken
//! from a file name, and [`BlobKey::parse`] refuses anything that could
//! leave the store's root (`..`, absolute paths, backslashes, empty
//! segments, hidden names).

use async_trait::async_trait;
use chrono::{DateTime, Duration, Utc};
use serde::Serialize;

/// S3's limit, kept by every adapter so a client never depends on which one runs.
pub const MAX_PARTS: u32 = 10_000;

/// A request the browser makes itself, straight to the store.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PresignedRequest {
    /// `PUT` for a part, `GET` for a download.
    pub method: &'static str,
    pub url: String,
    /// Headers the request must carry exactly as given.
    pub headers: Vec<(String, String)>,
    /// UTC, in the database timestamp format.
    pub expires_at: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ObjectMeta {
    pub size: u64,
}

/// One uploaded part, as the client reports it on completion.
#[derive(Debug, Clone, PartialEq, Eq, serde::Deserialize, Serialize)]
pub struct CompletedPart {
    pub part_number: u32,
    pub etag: String,
}

/// How a download is presented: `Attachment` always saves; `Inline` is
/// only ever used for raster images (see [`super::content::inline_safe`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Disposition {
    Attachment,
    Inline,
}

#[derive(Debug, thiserror::Error)]
pub enum BlobError {
    #[error("object not found")]
    NotFound,
    /// The key, upload id, part number or part list is malformed.
    #[error("invalid request: {0}")]
    Invalid(String),
    /// The store refused or could not be reached.
    #[error("store unavailable: {0}")]
    Unavailable(String),
    #[error(transparent)]
    Other(#[from] anyhow::Error),
}

impl From<std::io::Error> for BlobError {
    fn from(e: std::io::Error) -> Self {
        if e.kind() == std::io::ErrorKind::NotFound {
            BlobError::NotFound
        } else {
            BlobError::Other(e.into())
        }
    }
}

/// A validated object key: `/`-separated segments of `[a-z0-9._-]`, no
/// segment empty or starting with `.`, at most 200 bytes.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct BlobKey(String);

impl BlobKey {
    pub fn parse(s: &str) -> Result<BlobKey, BlobError> {
        let bad = || BlobError::Invalid("bad object key".into());
        if s.is_empty() || s.len() > 200 {
            return Err(bad());
        }
        for seg in s.split('/') {
            if seg.is_empty()
                || seg.starts_with('.')
                || !seg.bytes().all(|b| {
                    b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'.' | b'-' | b'_')
                })
            {
                return Err(bad());
            }
        }
        Ok(BlobKey(s.to_owned()))
    }

    /// The key for an uploaded object: `o/<id>`.
    pub fn object(id: &str) -> Result<BlobKey, BlobError> {
        BlobKey::parse(&format!("o/{id}"))
    }

    /// The key for a derived image: `v/<id>/<name>`.
    pub fn variant(id: &str, name: &str) -> Result<BlobKey, BlobError> {
        BlobKey::parse(&format!("v/{id}/{name}"))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Display for BlobKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

/// Upload ids are opaque, but must be safe in a URL and a file name.
pub fn check_upload_id(id: &str) -> Result<(), BlobError> {
    let ok = !id.is_empty()
        && id.len() <= 1024
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~'));
    if ok {
        Ok(())
    } else {
        Err(BlobError::Invalid("bad upload id".into()))
    }
}

/// Part numbers run 1..=[`MAX_PARTS`]; completion needs them ascending,
/// unique and non-empty.
pub fn check_parts(parts: &[CompletedPart]) -> Result<(), BlobError> {
    if parts.is_empty() {
        return Err(BlobError::Invalid("no parts".into()));
    }
    let mut last = 0;
    for p in parts {
        if p.part_number <= last || p.part_number > MAX_PARTS || p.etag.trim().is_empty() {
            return Err(BlobError::Invalid(
                "parts must ascend from 1 with etags".into(),
            ));
        }
        last = p.part_number;
    }
    Ok(())
}

#[async_trait]
pub trait BlobStore: Send + Sync {
    /// `"local"`, `"s3"`.
    fn id(&self) -> &'static str;

    /// True when presigned requests go straight to the bucket, so file
    /// bytes never pass through this server. The local adapter proxies.
    fn direct(&self) -> bool;

    /// Starts a multipart upload and returns its id.
    async fn create_multipart(
        &self,
        key: &BlobKey,
        content_type: &str,
    ) -> Result<String, BlobError>;

    /// A `PUT` the client sends one part's bytes with; valid for `ttl` from `now`.
    fn presign_part(
        &self,
        key: &BlobKey,
        upload_id: &str,
        part_number: u32,
        now: DateTime<Utc>,
        ttl: Duration,
    ) -> Result<PresignedRequest, BlobError>;

    /// Joins the parts into the object and returns its size.
    async fn complete_multipart(
        &self,
        key: &BlobKey,
        upload_id: &str,
        parts: &[CompletedPart],
    ) -> Result<ObjectMeta, BlobError>;

    /// Drops an unfinished upload and its parts. Unknown ids are not an error.
    async fn abort_multipart(&self, key: &BlobKey, upload_id: &str) -> Result<(), BlobError>;

    async fn head(&self, key: &BlobKey) -> Result<Option<ObjectMeta>, BlobError>;

    /// A `GET` that downloads the object under `filename` with
    /// `content_type`, presented as `disposition`.
    fn presign_get(
        &self,
        key: &BlobKey,
        filename: &str,
        content_type: &str,
        disposition: Disposition,
        now: DateTime<Utc>,
        ttl: Duration,
    ) -> Result<PresignedRequest, BlobError>;

    /// Writes a small object in one call (derived images).
    async fn put(&self, key: &BlobKey, bytes: Vec<u8>, content_type: &str)
    -> Result<(), BlobError>;

    /// Reads a whole object, refusing ones larger than `max_bytes`.
    async fn get(&self, key: &BlobKey, max_bytes: u64) -> Result<Vec<u8>, BlobError>;

    /// Deletes an object. Missing objects are not an error.
    async fn delete(&self, key: &BlobKey) -> Result<(), BlobError>;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_cannot_escape_the_root() {
        for bad in [
            "",
            "..",
            "o/../x",
            "/etc/passwd",
            "o//x",
            "o/.hidden",
            "o\\x",
            "O/X",
            "o/x y",
            "o/x%2f",
            "o/\u{0}",
            "o/ٔfile",
        ] {
            assert!(BlobKey::parse(bad).is_err(), "{bad:?} was accepted");
        }
        assert!(BlobKey::parse("o/0193-abc").is_ok());
        assert!(BlobKey::variant("0193-abc", "w640.webp").is_ok());
        assert!(BlobKey::object("../x").is_err());
        assert!(BlobKey::parse(&"a".repeat(201)).is_err());
    }

    #[test]
    fn upload_ids_and_parts_are_checked() {
        assert!(check_upload_id("2~abc-DEF_1.x").is_ok());
        for bad in ["", "a/b", "../x", "a b", "a%2f"] {
            assert!(check_upload_id(bad).is_err(), "{bad:?}");
        }
        let p = |n, e: &str| CompletedPart {
            part_number: n,
            etag: e.into(),
        };
        assert!(check_parts(&[p(1, "a"), p(2, "b")]).is_ok());
        assert!(check_parts(&[]).is_err());
        assert!(check_parts(&[p(0, "a")]).is_err());
        assert!(check_parts(&[p(2, "a"), p(1, "b")]).is_err());
        assert!(check_parts(&[p(1, "a"), p(1, "b")]).is_err());
        assert!(check_parts(&[p(1, " ")]).is_err());
        assert!(check_parts(&[p(MAX_PARTS + 1, "a")]).is_err());
    }
}
