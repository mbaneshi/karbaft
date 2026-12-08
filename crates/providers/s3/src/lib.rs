//! An S3-compatible blob store (ArvanCloud object storage, or any bucket
//! speaking the S3 API, e.g. MinIO on a LAN).
//!
//! Every request, the browser's and our own, is authorised with an AWS
//! Signature V4 **presigned URL** (`UNSIGNED-PAYLOAD`, only `host` signed):
//! one signer, no SDK. The browser `PUT`s parts straight to the bucket, so
//! file bytes never pass through the server. The bucket needs a CORS rule
//! allowing `PUT` from the site's origin and exposing the `ETag` header.
//!
//! The secret key never leaves this struct: `Debug` redacts it, and every
//! transport error is stripped of its URL (a presigned URL is a credential
//! for as long as it lives).

use async_trait::async_trait;
use chrono::{DateTime, Duration, Utc};
use ground_core::clock::to_db;
use ground_core::storage::blob::{
    BlobError, BlobKey, BlobStore, CompletedPart, Disposition, ObjectMeta, PresignedRequest,
    check_parts, check_upload_id,
};
use ground_core::storage::content::content_disposition;
use hmac::{Hmac, KeyInit, Mac};
use sha2::{Digest, Sha256};

const DEFAULT_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(30);
/// Our own calls to the bucket are signed for this long.
const SELF_TTL_MINUTES: i64 = 5;

pub struct S3Store {
    endpoint: url::Url,
    bucket: String,
    region: String,
    access_key: String,
    secret_key: String,
    path_style: bool,
    client: reqwest::Client,
}

impl std::fmt::Debug for S3Store {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("S3Store")
            .field("endpoint", &self.endpoint.as_str())
            .field("bucket", &self.bucket)
            .field("region", &self.region)
            .field("secret_key", &"[redacted]")
            .finish_non_exhaustive()
    }
}

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

fn hmac(key: &[u8], data: &str) -> Vec<u8> {
    let mut m = <Hmac<Sha256> as KeyInit>::new_from_slice(key).expect("any key length");
    m.update(data.as_bytes());
    m.finalize().into_bytes().to_vec()
}

/// RFC 3986 encoding as SigV4 wants it: unreserved bytes kept, `/` kept
/// only when `slash` (paths).
fn uri_encode(s: &str, slash: bool) -> String {
    let mut out = String::with_capacity(s.len());
    for b in s.bytes() {
        if b.is_ascii_alphanumeric()
            || matches!(b, b'-' | b'_' | b'.' | b'~')
            || (slash && b == b'/')
        {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

fn xml_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// The text of the first `<tag>…</tag>` in `xml`.
fn xml_tag<'a>(xml: &'a str, tag: &str) -> Option<&'a str> {
    let open = format!("<{tag}>");
    let start = xml.find(&open)? + open.len();
    let end = xml[start..].find(&format!("</{tag}>"))? + start;
    Some(&xml[start..end])
}

impl S3Store {
    pub fn new(
        endpoint: url::Url,
        bucket: impl Into<String>,
        region: impl Into<String>,
        access_key: impl Into<String>,
        secret_key: impl Into<String>,
        path_style: bool,
        timeout: Option<std::time::Duration>,
    ) -> anyhow::Result<S3Store> {
        let bucket = bucket.into();
        anyhow::ensure!(
            matches!(endpoint.scheme(), "http" | "https") && endpoint.host_str().is_some(),
            "s3 endpoint must be an http(s) url"
        );
        anyhow::ensure!(
            !bucket.is_empty()
                && bucket.len() <= 63
                && bucket.bytes().all(|b| b.is_ascii_lowercase()
                    || b.is_ascii_digit()
                    || matches!(b, b'-' | b'.')),
            "s3 bucket name is not valid"
        );
        let secret_key = secret_key.into().trim().to_owned();
        let access_key = access_key.into().trim().to_owned();
        anyhow::ensure!(
            !secret_key.is_empty() && !access_key.is_empty(),
            "s3 keys are empty"
        );
        let client = reqwest::Client::builder()
            .timeout(timeout.unwrap_or(DEFAULT_TIMEOUT))
            .build()
            .map_err(|e| anyhow::anyhow!("building http client: {}", e.without_url()))?;
        Ok(S3Store {
            endpoint,
            bucket,
            region: region.into(),
            access_key,
            secret_key,
            path_style,
            client,
        })
    }

    /// `(scheme, host[:port], path)` for `key`.
    fn location(&self, key: &str) -> (String, String) {
        let host = self.endpoint.host_str().expect("checked in new");
        let port = self
            .endpoint
            .port()
            .map(|p| format!(":{p}"))
            .unwrap_or_default();
        let base = self.endpoint.path().trim_end_matches('/');
        if self.path_style {
            (
                format!("{host}{port}"),
                format!("{base}/{}/{}", self.bucket, uri_encode(key, true)),
            )
        } else {
            (
                format!("{}.{host}{port}", self.bucket),
                format!("{base}/{}", uri_encode(key, true)),
            )
        }
    }

    /// A SigV4 presigned URL for `method` on `key` with `params`.
    pub fn presign(
        &self,
        method: &str,
        key: &str,
        params: &[(&str, &str)],
        now: DateTime<Utc>,
        ttl: Duration,
    ) -> String {
        let (host, path) = self.location(key);
        let date = now.format("%Y%m%d").to_string();
        let amz_date = now.format("%Y%m%dT%H%M%SZ").to_string();
        let scope = format!("{date}/{}/s3/aws4_request", self.region);
        let credential = format!("{}/{scope}", self.access_key);
        let expires = ttl.num_seconds().clamp(1, 604_800).to_string();
        let mut q: Vec<(String, String)> = params
            .iter()
            .map(|(k, v)| (uri_encode(k, false), uri_encode(v, false)))
            .collect();
        for (k, v) in [
            ("X-Amz-Algorithm", "AWS4-HMAC-SHA256"),
            ("X-Amz-Credential", credential.as_str()),
            ("X-Amz-Date", amz_date.as_str()),
            ("X-Amz-Expires", expires.as_str()),
            ("X-Amz-SignedHeaders", "host"),
        ] {
            q.push((uri_encode(k, false), uri_encode(v, false)));
        }
        q.sort();
        let query = q
            .iter()
            .map(|(k, v)| format!("{k}={v}"))
            .collect::<Vec<_>>()
            .join("&");
        let canonical = format!("{method}\n{path}\n{query}\nhost:{host}\n\nhost\nUNSIGNED-PAYLOAD");
        let to_sign = format!(
            "AWS4-HMAC-SHA256\n{amz_date}\n{scope}\n{}",
            hex(&Sha256::digest(canonical.as_bytes()))
        );
        let k = hmac(format!("AWS4{}", self.secret_key).as_bytes(), &date);
        let k = hmac(&k, &self.region);
        let k = hmac(&k, "s3");
        let k = hmac(&k, "aws4_request");
        let sig = hex(&hmac(&k, &to_sign));
        format!(
            "{}://{host}{path}?{query}&X-Amz-Signature={sig}",
            self.endpoint.scheme()
        )
    }

    fn self_url(&self, method: &str, key: &BlobKey, params: &[(&str, &str)]) -> String {
        self.presign(
            method,
            key.as_str(),
            params,
            Utc::now(),
            Duration::minutes(SELF_TTL_MINUTES),
        )
    }

    async fn send(&self, req: reqwest::RequestBuilder) -> Result<reqwest::Response, BlobError> {
        req.send()
            .await
            .map_err(|e| BlobError::Unavailable(e.without_url().to_string()))
    }

    async fn ok_body(&self, resp: reqwest::Response) -> Result<String, BlobError> {
        let status = resp.status();
        let body = resp
            .text()
            .await
            .map_err(|e| BlobError::Unavailable(e.without_url().to_string()))?;
        // CompleteMultipartUpload can fail with 200 and an <Error> body.
        if !status.is_success() || body.contains("<Error>") {
            let code = xml_tag(&body, "Code")
                .unwrap_or("")
                .chars()
                .take(64)
                .collect::<String>();
            return Err(match (status.as_u16(), code.as_str()) {
                (404, _) | (_, "NoSuchKey" | "NoSuchUpload") => BlobError::NotFound,
                (400, c) => BlobError::Invalid(format!("s3: {c}")),
                (s, c) => BlobError::Unavailable(format!("s3 {s} {c}")),
            });
        }
        Ok(body)
    }
}

#[async_trait]
impl BlobStore for S3Store {
    fn id(&self) -> &'static str {
        "s3"
    }

    fn direct(&self) -> bool {
        true
    }

    async fn create_multipart(
        &self,
        key: &BlobKey,
        content_type: &str,
    ) -> Result<String, BlobError> {
        let url = self.self_url("POST", key, &[("uploads", "")]);
        let resp = self
            .send(self.client.post(url).header("content-type", content_type))
            .await?;
        let body = self.ok_body(resp).await?;
        let id = xml_tag(&body, "UploadId")
            .ok_or_else(|| BlobError::Unavailable("s3: no UploadId".into()))?
            .to_owned();
        check_upload_id(&id)?;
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
        let n = part_number.to_string();
        Ok(PresignedRequest {
            method: "PUT",
            url: self.presign(
                "PUT",
                key.as_str(),
                &[("partNumber", &n), ("uploadId", upload_id)],
                now,
                ttl,
            ),
            headers: Vec::new(),
            expires_at: to_db(now + ttl),
        })
    }

    async fn complete_multipart(
        &self,
        key: &BlobKey,
        upload_id: &str,
        parts: &[CompletedPart],
    ) -> Result<ObjectMeta, BlobError> {
        check_upload_id(upload_id)?;
        check_parts(parts)?;
        let mut xml = String::from("<CompleteMultipartUpload>");
        for p in parts {
            let etag = p.etag.trim().trim_matches('"');
            xml.push_str(&format!(
                "<Part><PartNumber>{}</PartNumber><ETag>\"{}\"</ETag></Part>",
                p.part_number,
                xml_escape(etag)
            ));
        }
        xml.push_str("</CompleteMultipartUpload>");
        let url = self.self_url("POST", key, &[("uploadId", upload_id)]);
        let resp = self
            .send(
                self.client
                    .post(url)
                    .header("content-type", "application/xml")
                    .body(xml),
            )
            .await?;
        self.ok_body(resp).await?;
        self.head(key).await?.ok_or(BlobError::NotFound)
    }

    async fn abort_multipart(&self, key: &BlobKey, upload_id: &str) -> Result<(), BlobError> {
        check_upload_id(upload_id)?;
        let url = self.self_url("DELETE", key, &[("uploadId", upload_id)]);
        let resp = self.send(self.client.delete(url)).await?;
        match self.ok_body(resp).await {
            Ok(_) | Err(BlobError::NotFound) => Ok(()),
            Err(e) => Err(e),
        }
    }

    async fn head(&self, key: &BlobKey) -> Result<Option<ObjectMeta>, BlobError> {
        let url = self.self_url("HEAD", key, &[]);
        let resp = self.send(self.client.head(url)).await?;
        if resp.status().as_u16() == 404 {
            return Ok(None);
        }
        if !resp.status().is_success() {
            return Err(BlobError::Unavailable(format!(
                "s3 head {}",
                resp.status().as_u16()
            )));
        }
        let size = resp
            .headers()
            .get("content-length")
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.parse().ok())
            .ok_or_else(|| BlobError::Unavailable("s3: no content-length".into()))?;
        Ok(Some(ObjectMeta { size }))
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
        let cd = content_disposition(disposition == Disposition::Inline, filename);
        Ok(PresignedRequest {
            method: "GET",
            url: self.presign(
                "GET",
                key.as_str(),
                &[
                    ("response-content-disposition", &cd),
                    ("response-content-type", content_type),
                ],
                now,
                ttl,
            ),
            headers: Vec::new(),
            expires_at: to_db(now + ttl),
        })
    }

    async fn put(
        &self,
        key: &BlobKey,
        bytes: Vec<u8>,
        content_type: &str,
    ) -> Result<(), BlobError> {
        let url = self.self_url("PUT", key, &[]);
        let resp = self
            .send(
                self.client
                    .put(url)
                    .header("content-type", content_type)
                    .body(bytes),
            )
            .await?;
        self.ok_body(resp).await.map(|_| ())
    }

    async fn get(&self, key: &BlobKey, max_bytes: u64) -> Result<Vec<u8>, BlobError> {
        match self.head(key).await? {
            None => return Err(BlobError::NotFound),
            Some(m) if m.size > max_bytes => {
                return Err(BlobError::Invalid("object too large".into()));
            }
            Some(_) => {}
        }
        let url = self.self_url("GET", key, &[]);
        let resp = self.send(self.client.get(url)).await?;
        if resp.status().as_u16() == 404 {
            return Err(BlobError::NotFound);
        }
        if !resp.status().is_success() {
            return Err(BlobError::Unavailable(format!(
                "s3 get {}",
                resp.status().as_u16()
            )));
        }
        let bytes = resp
            .bytes()
            .await
            .map_err(|e| BlobError::Unavailable(e.without_url().to_string()))?;
        if bytes.len() as u64 > max_bytes {
            return Err(BlobError::Invalid("object too large".into()));
        }
        Ok(bytes.to_vec())
    }

    async fn delete(&self, key: &BlobKey) -> Result<(), BlobError> {
        let url = self.self_url("DELETE", key, &[]);
        let resp = self.send(self.client.delete(url)).await?;
        match self.ok_body(resp).await {
            Ok(_) | Err(BlobError::NotFound) => Ok(()),
            Err(e) => Err(e),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    /// The presigned-URL example from the AWS SigV4 documentation
    /// ("Authenticating Requests: Using Query Parameters").
    #[test]
    fn matches_the_aws_presigned_url_example() {
        let s = S3Store::new(
            "https://s3.amazonaws.com/".parse().unwrap(),
            "examplebucket",
            "us-east-1",
            "AKIAIOSFODNN7EXAMPLE",
            "wJalrXUtnFEMI/K7MDENG/bPxRfiCYEXAMPLEKEY",
            false,
            None,
        )
        .unwrap();
        let now = Utc.with_ymd_and_hms(2013, 5, 24, 0, 0, 0).unwrap();
        let url = s.presign("GET", "test.txt", &[], now, Duration::seconds(86400));
        assert!(
            url.starts_with("https://examplebucket.s3.amazonaws.com/test.txt?X-Amz-Algorithm="),
            "{url}"
        );
        assert!(
            url.ends_with(
                "X-Amz-Signature=aeeed9bbccd4d02ee5c0109b86d86835f995330da4c265957d157751f604d404"
            ),
            "{url}"
        );
    }

    #[test]
    fn debug_hides_the_secret_and_names_are_checked() {
        let s = S3Store::new(
            "https://s3.example.ir/".parse().unwrap(),
            "b",
            "r",
            "AK",
            "TOPSECRET",
            true,
            None,
        )
        .unwrap();
        assert!(!format!("{s:?}").contains("TOPSECRET"));
        let bad = |b: &str| {
            S3Store::new(
                "https://s3.example.ir/".parse().unwrap(),
                b,
                "r",
                "a",
                "s",
                true,
                None,
            )
            .is_err()
        };
        assert!(bad("") && bad("Up") && bad("a/b") && !bad("files-1"));
        assert!(S3Store::new("ftp://x/".parse().unwrap(), "b", "r", "a", "s", true, None).is_err());
    }

    #[test]
    fn xml_helpers() {
        assert_eq!(
            xml_tag("<a><UploadId>x~1</UploadId></a>", "UploadId"),
            Some("x~1")
        );
        assert_eq!(xml_tag("<a/>", "UploadId"), None);
        assert_eq!(xml_escape("<&\">"), "&lt;&amp;&quot;&gt;");
        assert_eq!(uri_encode("a b/ک", true), "a%20b/%DA%A9");
        assert_eq!(uri_encode("a/b", false), "a%2Fb");
    }
}
