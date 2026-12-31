//! The local-disk adapter (on-prem, and any site without a bucket).
//!
//! There is no bucket to presign against, so this adapter signs its own
//! URLs: `blob/part` and `blob/get` on the site itself, each carrying an
//! expiry and an HMAC-SHA256 over every parameter. The server's handlers
//! verify the signature ([`LocalDisk::verify_part`], [`LocalDisk::verify_get`])
//! and then write or stream the bytes, so here file bytes do pass through
//! the server (the brief allows it for this adapter).
//!
//! Layout under the root: `objects/<key>`, `uploads/<upload id>/<n>` (+
//! `<n>.etag`, and `key` naming the target), `tmp/` for joins. Every path is
//! built from a [`BlobKey`] or a checked upload id, so nothing a client sends
//! can name a file outside the root.

mod key;

pub use key::signing_secret;

use async_trait::async_trait;
use chrono::{DateTime, Duration, TimeZone, Utc};
use hmac::{Hmac, KeyInit, Mac};
use karb_core::storage::blob::{
    BlobError, BlobKey, BlobStore, CompletedPart, Disposition, MAX_PARTS, ObjectMeta,
    PresignedRequest, check_parts, check_upload_id,
};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use tokio::io::AsyncWriteExt;

pub struct LocalDisk {
    root: PathBuf,
    base_url: url::Url,
    secret: Vec<u8>,
}

/// What a verified `blob/get` URL allows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GetGrant {
    pub key: BlobKey,
    pub filename: String,
    pub content_type: String,
    pub disposition: Disposition,
}

impl LocalDisk {
    /// `secret` signs the URLs (at least 32 bytes); `base_url` is the site's.
    pub fn new(
        root: impl Into<PathBuf>,
        base_url: url::Url,
        secret: Vec<u8>,
    ) -> anyhow::Result<LocalDisk> {
        anyhow::ensure!(secret.len() >= 32, "the signing secret is too short");
        Ok(LocalDisk {
            root: root.into(),
            base_url,
            secret,
        })
    }

    /// Each field is length-prefixed, so no field can borrow another's bytes.
    fn mac(&self, parts: &[&str]) -> Hmac<Sha256> {
        let mut mac = <Hmac<Sha256> as KeyInit>::new_from_slice(&self.secret).expect("any key");
        for p in parts {
            mac.update(&(p.len() as u64).to_be_bytes());
            mac.update(p.as_bytes());
        }
        mac
    }

    fn sign(&self, parts: &[&str]) -> String {
        hex(&self.mac(parts).finalize().into_bytes())
    }

    fn verify_sig(&self, parts: &[&str], sig: &str) -> bool {
        let mac = self.mac(parts);
        let Some(bytes) = unhex(sig) else {
            return false;
        };
        mac.verify_slice(&bytes).is_ok()
    }

    pub fn object_path(&self, key: &BlobKey) -> PathBuf {
        self.root.join("objects").join(key.as_str())
    }

    fn upload_dir(&self, upload_id: &str) -> Result<PathBuf, BlobError> {
        check_upload_id(upload_id)?;
        Ok(self.root.join("uploads").join(upload_id))
    }

    fn url(&self, path: &str, query: &[(&str, &str)]) -> String {
        let mut u = self.base_url.join(path).expect("a relative path joins");
        u.query_pairs_mut().extend_pairs(query);
        u.to_string()
    }

    /// Checks a `blob/part` query: signature, expiry, key, upload id and
    /// part number. Returns what may be written.
    pub fn verify_part(
        &self,
        q: &HashMap<String, String>,
        now: DateTime<Utc>,
    ) -> Result<(BlobKey, String, u32), BlobError> {
        let get = |k: &str| q.get(k).map(String::as_str).unwrap_or("");
        let (k, u, n, e) = (get("k"), get("u"), get("n"), get("e"));
        if !self.verify_sig(&["part", k, u, n, e], get("s")) {
            return Err(BlobError::Invalid("bad signature".into()));
        }
        expiry_ok(e, now)?;
        let n: u32 = n
            .parse()
            .map_err(|_| BlobError::Invalid("bad part".into()))?;
        if !(1..=MAX_PARTS).contains(&n) {
            return Err(BlobError::Invalid("bad part".into()));
        }
        check_upload_id(u)?;
        Ok((BlobKey::parse(k)?, u.to_owned(), n))
    }

    /// Checks a `blob/get` query.
    pub fn verify_get(
        &self,
        q: &HashMap<String, String>,
        now: DateTime<Utc>,
    ) -> Result<GetGrant, BlobError> {
        let get = |k: &str| q.get(k).map(String::as_str).unwrap_or("");
        let (k, f, t, d, e) = (get("k"), get("f"), get("t"), get("d"), get("e"));
        if !self.verify_sig(&["get", k, f, t, d, e], get("s")) {
            return Err(BlobError::Invalid("bad signature".into()));
        }
        expiry_ok(e, now)?;
        Ok(GetGrant {
            key: BlobKey::parse(k)?,
            filename: f.to_owned(),
            content_type: t.to_owned(),
            disposition: if d == "i" {
                Disposition::Inline
            } else {
                Disposition::Attachment
            },
        })
    }

    /// Stores one part of a started upload and returns its ETag.
    pub async fn write_part(
        &self,
        key: &BlobKey,
        upload_id: &str,
        n: u32,
        bytes: &[u8],
    ) -> Result<String, BlobError> {
        let dir = self.upload_dir(upload_id)?;
        let target = tokio::fs::read_to_string(dir.join("key")).await?;
        if target != key.as_str() {
            return Err(BlobError::Invalid("upload is for another key".into()));
        }
        let etag = format!("\"{}\"", &hex(&Sha256::digest(bytes))[..32]);
        write_atomic(&dir, &n.to_string(), bytes).await?;
        tokio::fs::write(dir.join(format!("{n}.etag")), &etag).await?;
        Ok(etag)
    }
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn unhex(s: &str) -> Option<Vec<u8>> {
    if !s.len().is_multiple_of(2) || s.len() > 128 {
        return None;
    }
    (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(s.get(i..i + 2)?, 16).ok())
        .collect()
}

fn expiry_ok(e: &str, now: DateTime<Utc>) -> Result<(), BlobError> {
    let e: i64 = e
        .parse()
        .map_err(|_| BlobError::Invalid("bad expiry".into()))?;
    match Utc.timestamp_opt(e, 0).single() {
        Some(t) if t > now => Ok(()),
        _ => Err(BlobError::Invalid("link expired".into())),
    }
}

async fn write_atomic(dir: &Path, name: &str, bytes: &[u8]) -> Result<(), BlobError> {
    let tmp = dir.join(format!("{name}.tmp"));
    let mut f = tokio::fs::File::create(&tmp).await?;
    f.write_all(bytes).await?;
    f.sync_all().await?;
    drop(f);
    tokio::fs::rename(&tmp, dir.join(name)).await?;
    Ok(())
}

#[async_trait]
impl BlobStore for LocalDisk {
    fn id(&self) -> &'static str {
        "local"
    }

    fn direct(&self) -> bool {
        false
    }

    async fn create_multipart(
        &self,
        key: &BlobKey,
        _content_type: &str,
    ) -> Result<String, BlobError> {
        let id = uuid::Uuid::now_v7().simple().to_string();
        let dir = self.upload_dir(&id)?;
        tokio::fs::create_dir_all(&dir).await?;
        tokio::fs::write(dir.join("key"), key.as_str()).await?;
        Ok(id)
    }

    fn presign_part(
        &self,
        key: &BlobKey,
        upload_id: &str,
        part_number: u32,
        now: DateTime<Utc>,
        ttl: Duration,
    ) -> Result<PresignedRequest, BlobError> {
        check_upload_id(upload_id)?;
        let expires_at = now + ttl;
        let (n, e) = (part_number.to_string(), expires_at.timestamp().to_string());
        let s = self.sign(&["part", key.as_str(), upload_id, &n, &e]);
        Ok(PresignedRequest {
            method: "PUT",
            url: self.url(
                "blob/part",
                &[
                    ("k", key.as_str()),
                    ("u", upload_id),
                    ("n", &n),
                    ("e", &e),
                    ("s", &s),
                ],
            ),
            headers: Vec::new(),
            expires_at: karb_core::clock::to_db(expires_at),
        })
    }

    async fn complete_multipart(
        &self,
        key: &BlobKey,
        upload_id: &str,
        parts: &[CompletedPart],
    ) -> Result<ObjectMeta, BlobError> {
        check_parts(parts)?;
        let dir = self.upload_dir(upload_id)?;
        let target = tokio::fs::read_to_string(dir.join("key")).await?;
        if target != key.as_str() {
            return Err(BlobError::Invalid("upload is for another key".into()));
        }
        let tmp_dir = self.root.join("tmp");
        tokio::fs::create_dir_all(&tmp_dir).await?;
        let tmp = tmp_dir.join(upload_id);
        let mut out = tokio::fs::File::create(&tmp).await?;
        let mut size = 0u64;
        for p in parts {
            let etag = tokio::fs::read_to_string(dir.join(format!("{}.etag", p.part_number)))
                .await
                .map_err(|_| BlobError::Invalid(format!("part {} missing", p.part_number)))?;
            if etag.trim_matches('"') != p.etag.trim_matches('"') {
                return Err(BlobError::Invalid(format!(
                    "part {} etag mismatch",
                    p.part_number
                )));
            }
            let mut f = tokio::fs::File::open(dir.join(p.part_number.to_string())).await?;
            size += tokio::io::copy(&mut f, &mut out).await?;
        }
        out.sync_all().await?;
        drop(out);
        let dest = self.object_path(key);
        if let Some(parent) = dest.parent() {
            tokio::fs::create_dir_all(parent).await?;
        }
        tokio::fs::rename(&tmp, &dest).await?;
        tokio::fs::remove_dir_all(&dir).await?;
        Ok(ObjectMeta { size })
    }

    async fn abort_multipart(&self, _key: &BlobKey, upload_id: &str) -> Result<(), BlobError> {
        let dir = self.upload_dir(upload_id)?;
        match tokio::fs::remove_dir_all(&dir).await {
            Ok(()) => Ok(()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(e) => Err(e.into()),
        }
    }

    async fn head(&self, key: &BlobKey) -> Result<Option<ObjectMeta>, BlobError> {
        match tokio::fs::metadata(self.object_path(key)).await {
            Ok(m) if m.is_file() => Ok(Some(ObjectMeta { size: m.len() })),
            Ok(_) => Ok(None),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(e.into()),
        }
    }

    fn presign_get(
        &self,
        key: &BlobKey,
        filename: &str,
        content_type: &str,
        disposition: Disposition,
        now: DateTime<Utc>,
        ttl: Duration,
    ) -> Result<PresignedRequest, BlobError> {
        let expires_at = now + ttl;
        let e = expires_at.timestamp().to_string();
        let d = if disposition == Disposition::Inline {
            "i"
        } else {
            "a"
        };
        let s = self.sign(&["get", key.as_str(), filename, content_type, d, &e]);
        Ok(PresignedRequest {
            method: "GET",
            url: self.url(
                "blob/get",
                &[
                    ("k", key.as_str()),
                    ("f", filename),
                    ("t", content_type),
                    ("d", d),
                    ("e", &e),
                    ("s", &s),
                ],
            ),
            headers: Vec::new(),
            expires_at: karb_core::clock::to_db(expires_at),
        })
    }

    async fn put(
        &self,
        key: &BlobKey,
        bytes: Vec<u8>,
        _content_type: &str,
    ) -> Result<(), BlobError> {
        let dest = self.object_path(key);
        let parent = dest.parent().expect("objects/<key> has a parent");
        tokio::fs::create_dir_all(parent).await?;
        let name = dest
            .file_name()
            .and_then(|n| n.to_str())
            .expect("keys are ASCII");
        write_atomic(parent, name, &bytes).await
    }

    async fn get(&self, key: &BlobKey, max_bytes: u64) -> Result<Vec<u8>, BlobError> {
        let path = self.object_path(key);
        let len = tokio::fs::metadata(&path).await?.len();
        if len > max_bytes {
            return Err(BlobError::Invalid("object too large".into()));
        }
        Ok(tokio::fs::read(path).await?)
    }

    async fn delete(&self, key: &BlobKey) -> Result<(), BlobError> {
        match tokio::fs::remove_file(self.object_path(key)).await {
            Ok(()) => Ok(()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(e) => Err(e.into()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn disk(dir: &Path) -> LocalDisk {
        LocalDisk::new(dir, "https://example.ir/".parse().unwrap(), vec![7; 32]).unwrap()
    }

    fn query(url: &str) -> HashMap<String, String> {
        url::Url::parse(url)
            .unwrap()
            .query_pairs()
            .map(|(k, v)| (k.into_owned(), v.into_owned()))
            .collect()
    }

    /// Worked out apart from this code: an address given out by an older
    /// version opens, and a file it stored is found at the same place.
    #[test]
    fn addresses_and_places_are_what_they_were() {
        let d = disk(Path::new("/data/storage"));
        let key = BlobKey::object("abc").unwrap();
        assert_eq!(
            d.object_path(&key),
            Path::new("/data/storage/objects/o/abc")
        );
        let end = Utc.timestamp_opt(4_102_444_800, 0).unwrap();
        let ttl = Duration::minutes(5);
        let now = end - ttl;
        let (name, kind) = ("گزارش.pdf", "application/pdf");
        let get = d.presign_get(&key, name, kind, Disposition::Attachment, now, ttl);
        assert_eq!(
            get.unwrap().url,
            "https://example.ir/blob/get?k=o%2Fabc&f=%DA%AF%D8%B2%D8%A7%D8%B1%D8%B4.pdf&t=application%2Fpdf&d=a&e=4102444800&s=c46b46476da4aa8f0baf26af0d73f540e78b9f88a84ddab87c955ac203eefea9"
        );
        let upload = "0123456789abcdef0123456789abcdef";
        let part = d.presign_part(&key, upload, 3, now, ttl);
        assert_eq!(
            part.unwrap().url,
            "https://example.ir/blob/part?k=o%2Fabc&u=0123456789abcdef0123456789abcdef&n=3&e=4102444800&s=cdfeaf7b37dde191753fddfd57ca00a376a2eaa195febbca6e1ce19e894c82e1"
        );
    }

    #[tokio::test]
    async fn multipart_round_trip_with_signed_urls() {
        let dir = tempfile::tempdir().unwrap();
        let d = disk(dir.path());
        let key = BlobKey::object("abc").unwrap();
        let up = d.create_multipart(&key, "text/plain").await.unwrap();
        let now = Utc::now();
        let mut parts = Vec::new();
        for (n, chunk) in [(1u32, b"hello ".as_slice()), (2, b"world")] {
            let r = d
                .presign_part(&key, &up, n, now, Duration::minutes(5))
                .unwrap();
            assert!(r.url.starts_with("https://example.ir/blob/part?"));
            let (k, u, pn) = d.verify_part(&query(&r.url), now).unwrap();
            let etag = d.write_part(&k, &u, pn, chunk).await.unwrap();
            parts.push(CompletedPart {
                part_number: n,
                etag,
            });
        }
        let meta = d.complete_multipart(&key, &up, &parts).await.unwrap();
        assert_eq!(meta.size, 11);
        assert_eq!(d.get(&key, 100).await.unwrap(), b"hello world");
        assert!(d.get(&key, 5).await.is_err());
        assert!(!dir.path().join("uploads").join(&up).exists());

        let g = d
            .presign_get(
                &key,
                "a.txt",
                "text/plain",
                Disposition::Attachment,
                now,
                Duration::minutes(1),
            )
            .unwrap();
        let grant = d.verify_get(&query(&g.url), now).unwrap();
        assert_eq!(grant.key, key);
        assert_eq!(grant.disposition, Disposition::Attachment);
        // Expired, and tampered.
        assert!(
            d.verify_get(&query(&g.url), now + Duration::minutes(2))
                .is_err()
        );
        let mut q = query(&g.url);
        q.insert("d".into(), "i".into());
        assert!(d.verify_get(&q, now).is_err());
        let mut q = query(&g.url);
        q.insert("k".into(), "o/other".into());
        assert!(d.verify_get(&q, now).is_err());

        d.delete(&key).await.unwrap();
        d.delete(&key).await.unwrap();
        assert!(d.head(&key).await.unwrap().is_none());
    }

    #[tokio::test]
    async fn wrong_etags_and_foreign_keys_are_refused() {
        let dir = tempfile::tempdir().unwrap();
        let d = disk(dir.path());
        let key = BlobKey::object("a").unwrap();
        let other = BlobKey::object("b").unwrap();
        let up = d.create_multipart(&key, "x/y").await.unwrap();
        assert!(d.write_part(&other, &up, 1, b"x").await.is_err());
        d.write_part(&key, &up, 1, b"x").await.unwrap();
        let bad = [CompletedPart {
            part_number: 1,
            etag: "\"nope\"".into(),
        }];
        assert!(d.complete_multipart(&key, &up, &bad).await.is_err());
        assert!(d.write_part(&key, "../../x", 1, b"x").await.is_err());
        d.abort_multipart(&key, &up).await.unwrap();
        d.abort_multipart(&key, &up).await.unwrap();
    }

    #[test]
    fn a_signature_is_bound_to_its_kind() {
        let dir = tempfile::tempdir().unwrap();
        let d = disk(dir.path());
        let now = Utc::now();
        let key = BlobKey::object("a").unwrap();
        let p = d
            .presign_part(&key, "up1", 1, now, Duration::minutes(1))
            .unwrap();
        assert!(d.verify_get(&query(&p.url), now).is_err());
        let mut q = query(&p.url);
        q.insert("n".into(), "2".into());
        assert!(d.verify_part(&q, now).is_err());
        assert!(
            LocalDisk::new(
                dir.path(),
                "https://example.ir/".parse().unwrap(),
                vec![1; 8]
            )
            .is_err()
        );
    }
}
