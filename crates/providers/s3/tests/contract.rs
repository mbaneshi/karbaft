//! The S3 adapter against an S3-compatible stand-in.
//!
//! By default the stand-in is an in-process fake (below) that checks every
//! request's SigV4 presigned signature independently, enforces S3's 5 MiB
//! minimum part size and keeps multipart state like a bucket. Set
//! `KARB_TEST_S3_ENDPOINT`, `KARB_TEST_S3_BUCKET`,
//! `KARB_TEST_S3_ACCESS_KEY` and `KARB_TEST_S3_SECRET_KEY` to run the
//! same tests against a real S3-compatible server (e.g. MinIO in a
//! container); the bucket must exist.

use axum::{
    Router,
    body::Bytes,
    extract::State,
    http::{HeaderMap, Method, StatusCode, Uri},
    response::{IntoResponse, Response},
};
use chrono::{NaiveDateTime, Utc};
use hmac::{Hmac, KeyInit, Mac};
use karb_core::auth::{Actor, ActorKind};
use karb_core::clock::FixedClock;
use karb_core::ctx::Ctx;
use karb_core::storage::blob::{BlobKey, BlobStore, CompletedPart};
use karb_core::storage::{Kind, Limits, Scope, StartUpload, Storage, StorageError};
use karb_provider_s3::S3Store;
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, HashMap};
use std::sync::{Arc, Mutex};

const MIB: usize = 1024 * 1024;
const AK: &str = "TESTACCESS";
const SK: &str = "TESTSECRET/xyz";

/// Part number to (etag, bytes).
type Parts = BTreeMap<u32, (String, Vec<u8>)>;

#[derive(Default)]
struct Bucket {
    objects: HashMap<String, Vec<u8>>,
    uploads: HashMap<String, (String, Parts)>,
    n: u64,
}

type Fake = Arc<Mutex<Bucket>>;

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

fn hmac(key: &[u8], data: &str) -> Vec<u8> {
    let mut m = <Hmac<Sha256> as KeyInit>::new_from_slice(key).unwrap();
    m.update(data.as_bytes());
    m.finalize().into_bytes().to_vec()
}

fn err(status: StatusCode, code: &str) -> Response {
    (status, format!("<Error><Code>{code}</Code></Error>")).into_response()
}

/// Verifies a presigned request the way a bucket does: from the bytes on
/// the wire, not from what the client meant.
fn verify(method: &Method, uri: &Uri, headers: &HeaderMap) -> Result<(), &'static str> {
    let raw = uri.query().ok_or("no query")?;
    let mut pairs: Vec<(String, String)> = Vec::new();
    let mut sig = None;
    for kv in raw.split('&') {
        let (k, v) = kv.split_once('=').unwrap_or((kv, ""));
        if k == "X-Amz-Signature" {
            sig = Some(v.to_owned());
        } else {
            pairs.push((k.to_owned(), v.to_owned()));
        }
    }
    let sig = sig.ok_or("no signature")?;
    let get = |name: &str| {
        pairs
            .iter()
            .find(|(k, _)| k == name)
            .map(|(_, v)| v.clone())
            .ok_or("missing param")
    };
    let amz_date = get("X-Amz-Date")?;
    let expires: i64 = get("X-Amz-Expires")?.parse().map_err(|_| "expires")?;
    let signed_at = NaiveDateTime::parse_from_str(&amz_date, "%Y%m%dT%H%M%SZ")
        .map_err(|_| "date")?
        .and_utc();
    if Utc::now() > signed_at + chrono::Duration::seconds(expires) {
        return Err("expired");
    }
    let credential = get("X-Amz-Credential")?.replace("%2F", "/");
    let mut c = credential.split('/');
    let (ak, date, region) = (
        c.next().unwrap_or(""),
        c.next().unwrap_or(""),
        c.next().unwrap_or(""),
    );
    if ak != AK {
        return Err("access key");
    }
    pairs.sort();
    let query = pairs
        .iter()
        .map(|(k, v)| format!("{k}={v}"))
        .collect::<Vec<_>>()
        .join("&");
    let host = headers
        .get("host")
        .and_then(|h| h.to_str().ok())
        .ok_or("host")?;
    let canonical = format!(
        "{method}\n{}\n{query}\nhost:{host}\n\nhost\nUNSIGNED-PAYLOAD",
        uri.path()
    );
    let scope = format!("{date}/{region}/s3/aws4_request");
    let to_sign = format!(
        "AWS4-HMAC-SHA256\n{amz_date}\n{scope}\n{}",
        hex(&Sha256::digest(canonical.as_bytes()))
    );
    let k = hmac(format!("AWS4{SK}").as_bytes(), date);
    let k = hmac(&k, region);
    let k = hmac(&k, "s3");
    let k = hmac(&k, "aws4_request");
    if hex(&hmac(&k, &to_sign)) == sig {
        Ok(())
    } else {
        Err("signature")
    }
}

fn param(uri: &Uri, name: &str) -> Option<String> {
    url::form_urlencoded::parse(uri.query().unwrap_or("").as_bytes())
        .find(|(k, _)| k == name)
        .map(|(_, v)| v.into_owned())
}

async fn handle(
    State(fake): State<Fake>,
    method: Method,
    uri: Uri,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    if let Err(why) = verify(&method, &uri, &headers) {
        return err(StatusCode::FORBIDDEN, why);
    }
    let Some(key) = uri.path().strip_prefix("/bucket/") else {
        return err(StatusCode::NOT_FOUND, "NoSuchBucket");
    };
    let key = key.to_owned();
    let mut b = fake.lock().unwrap();
    let upload = param(&uri, "uploadId");
    match (method.as_str(), upload, param(&uri, "partNumber")) {
        ("POST", None, None) if param(&uri, "uploads").is_some() => {
            b.n += 1;
            let id = format!("up~{}", b.n);
            b.uploads.insert(id.clone(), (key, BTreeMap::new()));
            format!("<InitiateMultipartUploadResult><UploadId>{id}</UploadId></InitiateMultipartUploadResult>")
                .into_response()
        }
        ("PUT", Some(id), Some(n)) => {
            let Some((k, parts)) = b.uploads.get_mut(&id) else {
                return err(StatusCode::NOT_FOUND, "NoSuchUpload");
            };
            if *k != key {
                return err(StatusCode::BAD_REQUEST, "InvalidRequest");
            }
            let etag = format!("\"{}\"", &hex(&Sha256::digest(&body))[..32]);
            parts.insert(n.parse().unwrap(), (etag.clone(), body.to_vec()));
            ([("etag", etag)], "").into_response()
        }
        ("POST", Some(id), None) => {
            let xml = String::from_utf8_lossy(&body).into_owned();
            let Some((k, parts)) = b.uploads.remove(&id) else {
                return err(StatusCode::NOT_FOUND, "NoSuchUpload");
            };
            let mut out = Vec::new();
            let listed: Vec<&str> = xml.split("<Part>").skip(1).collect();
            for (i, p) in listed.iter().enumerate() {
                let n: u32 = p
                    .split("<PartNumber>")
                    .nth(1)
                    .and_then(|s| s.split('<').next())
                    .and_then(|s| s.parse().ok())
                    .unwrap_or(0);
                let etag = p
                    .split("<ETag>")
                    .nth(1)
                    .and_then(|s| s.split('<').next())
                    .unwrap_or("")
                    .replace("&quot;", "\"");
                let Some((e, bytes)) = parts.get(&n) else {
                    return err(StatusCode::BAD_REQUEST, "InvalidPart");
                };
                if *e != etag {
                    return err(StatusCode::BAD_REQUEST, "InvalidPart");
                }
                if i + 1 < listed.len() && bytes.len() < 5 * MIB {
                    return err(StatusCode::BAD_REQUEST, "EntityTooSmall");
                }
                out.extend_from_slice(bytes);
            }
            b.objects.insert(k, out);
            // Real buckets answer 200 first and may still fail in the body.
            "<CompleteMultipartUploadResult/>".into_response()
        }
        ("DELETE", Some(id), None) => {
            b.uploads.remove(&id);
            StatusCode::NO_CONTENT.into_response()
        }
        ("PUT", None, None) => {
            b.objects.insert(key, body.to_vec());
            StatusCode::OK.into_response()
        }
        ("HEAD", None, None) => match b.objects.get(&key) {
            Some(o) => ([("content-length", o.len().to_string())], "").into_response(),
            None => StatusCode::NOT_FOUND.into_response(),
        },
        ("GET", None, None) => match b.objects.get(&key) {
            Some(o) => {
                let mut h = vec![];
                if let Some(cd) = param(&uri, "response-content-disposition") {
                    h.push(("content-disposition", cd));
                }
                if let Some(ct) = param(&uri, "response-content-type") {
                    h.push(("content-type", ct));
                }
                let mut r = o.clone().into_response();
                for (k, v) in h {
                    r.headers_mut().insert(k, v.parse().unwrap());
                }
                r
            }
            None => err(StatusCode::NOT_FOUND, "NoSuchKey"),
        },
        ("DELETE", None, None) => {
            b.objects.remove(&key);
            StatusCode::NO_CONTENT.into_response()
        }
        _ => err(StatusCode::BAD_REQUEST, "NotImplemented"),
    }
}

/// The store under test: a real server from the env, else the fake.
async fn store() -> (S3Store, Option<Fake>) {
    if let (Ok(e), Ok(b), Ok(a), Ok(s)) = (
        std::env::var("KARB_TEST_S3_ENDPOINT"),
        std::env::var("KARB_TEST_S3_BUCKET"),
        std::env::var("KARB_TEST_S3_ACCESS_KEY"),
        std::env::var("KARB_TEST_S3_SECRET_KEY"),
    ) {
        return (
            S3Store::new(e.parse().unwrap(), b, "us-east-1", a, s, true, None).unwrap(),
            None,
        );
    }
    let fake: Fake = Arc::default();
    let app = Router::new()
        .fallback(handle)
        .layer(axum::extract::DefaultBodyLimit::disable())
        .with_state(fake.clone());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    let s = S3Store::new(
        format!("http://{addr}/").parse().unwrap(),
        "bucket",
        "ir-test-1",
        AK,
        SK,
        true,
        None,
    )
    .unwrap();
    (s, Some(fake))
}

fn human() -> Ctx {
    Ctx::system(Actor {
        sub: "u1".into(),
        username: "owner".into(),
        perms: vec!["*:*".into()],
        kind: ActorKind::Human,
    })
}

/// The acceptance test: a 26 MiB file in 6 parts, sent by the "browser"
/// straight to the bucket through presigned URLs, never through `Storage`.
/// A caller's context whose clock stands at `now`.
fn at(now: chrono::DateTime<Utc>) -> Ctx {
    let mut ctx = Ctx::system(Actor::system());
    ctx.clock = Arc::new(FixedClock(now));
    ctx
}

#[tokio::test]
async fn a_large_multipart_upload_goes_straight_to_the_bucket() {
    let (s3, fake) = store().await;
    let s3 = Arc::new(s3);
    let dir = tempfile::tempdir().unwrap();
    let pool = karb_core::db::open(dir.path()).await.unwrap();
    let st = Storage::new(
        pool,
        s3.clone(),
        Limits {
            part_size_bytes: 5 * MIB as u64,
            ..Limits::default()
        },
        None,
    );
    let ctx = human();
    let body: Vec<u8> = (0..26 * MIB + 3).map(|i| (i % 253) as u8).collect();
    let plan = st
        .start_upload(
            &ctx,
            StartUpload {
                subject_id: "user-1".into(),
                kind: Kind::File,
                filename: "big.bin".into(),
                content_type: "application/octet-stream".into(),
                size_bytes: body.len() as u64,
                expires_in_hours: Some(48),
            },
        )
        .await
        .unwrap();
    assert!(plan.direct);
    assert_eq!(plan.parts.len(), 6);
    let browser = reqwest::Client::new();
    let mut parts = Vec::new();
    for (i, (req, chunk)) in plan
        .parts
        .iter()
        .zip(body.chunks(plan.part_size as usize))
        .enumerate()
    {
        assert_eq!(req.method, "PUT");
        let r = browser
            .put(&req.url)
            .body(chunk.to_vec())
            .send()
            .await
            .unwrap();
        assert!(r.status().is_success(), "part {}: {}", i + 1, r.status());
        let etag = r.headers()["etag"].to_str().unwrap().to_owned();
        parts.push(CompletedPart {
            part_number: i as u32 + 1,
            etag,
        });
    }
    let f = st
        .complete_upload(&ctx, &plan.file.id, Scope::Subject("user-1"), &parts)
        .await
        .unwrap();
    assert_eq!(f.size_bytes, Some(body.len() as u64));
    if let Some(fake) = &fake {
        let b = fake.lock().unwrap();
        assert_eq!(b.objects[&format!("o/{}", f.id)], body);
    }
    // The owner's download is a presigned GET that saves the file.
    let d = st.download(&f.id, Scope::All, Utc::now()).await.unwrap();
    let r = browser.get(&d.url).send().await.unwrap();
    assert!(r.status().is_success());
    let cd = r.headers()["content-disposition"]
        .to_str()
        .unwrap()
        .to_owned();
    assert!(cd.starts_with("attachment;"), "{cd}");
    assert_eq!(r.bytes().await.unwrap().len(), body.len());
    // A share link with a download limit, then expiry through the sweep.
    let (_, token) = st
        .create_share(&ctx, &f.id, Scope::All, 1, Some(1))
        .await
        .unwrap();
    st.redeem_share(&token, &at(Utc::now())).await.unwrap();
    assert!(matches!(
        st.redeem_share(&token, &at(Utc::now())).await,
        Err(StorageError::LinkGone)
    ));
    let r = st
        .sweep(&at(Utc::now() + chrono::Duration::hours(49)))
        .await
        .unwrap();
    assert_eq!(r.expired_files, 1);
    assert!(
        s3.head(&BlobKey::object(&f.id).unwrap())
            .await
            .unwrap()
            .is_none()
    );
}

#[tokio::test]
async fn tampered_or_expired_urls_are_refused_by_the_bucket() {
    let (s3, fake) = store().await;
    if fake.is_none() {
        return; // a real server's error bodies vary; the fake pins ours.
    }
    let key = BlobKey::object("t1").unwrap();
    s3.put(&key, b"secret".to_vec(), "text/plain")
        .await
        .unwrap();
    let now = Utc::now();
    let u = s3.presign("GET", key.as_str(), &[], now, chrono::Duration::minutes(1));
    let c = reqwest::Client::new();
    assert!(c.get(&u).send().await.unwrap().status().is_success());
    let other = u.replace("/o/t1?", "/o/t2?");
    assert_eq!(c.get(&other).send().await.unwrap().status(), 403);
    let old = s3.presign(
        "GET",
        key.as_str(),
        &[],
        now - chrono::Duration::hours(2),
        chrono::Duration::minutes(1),
    );
    assert_eq!(c.get(&old).send().await.unwrap().status(), 403);
}

#[tokio::test]
async fn blob_basics_and_missing_objects() {
    let (s3, _) = store().await;
    let key = BlobKey::object(&format!("b{}", Utc::now().timestamp_micros())).unwrap();
    assert!(s3.head(&key).await.unwrap().is_none());
    assert!(s3.get(&key, 10).await.is_err());
    s3.put(&key, vec![1; 100], "application/octet-stream")
        .await
        .unwrap();
    assert_eq!(s3.head(&key).await.unwrap().unwrap().size, 100);
    assert!(s3.get(&key, 99).await.is_err());
    assert_eq!(s3.get(&key, 100).await.unwrap().len(), 100);
    s3.delete(&key).await.unwrap();
    s3.delete(&key).await.unwrap();
    // Aborting an upload drops it; an unknown id is not an error.
    let up = s3.create_multipart(&key, "x/y").await.unwrap();
    s3.abort_multipart(&key, &up).await.unwrap();
    // Completing with a wrong etag fails.
    let up = s3.create_multipart(&key, "x/y").await.unwrap();
    let r = s3
        .presign_part(&key, &up, 1, Utc::now(), chrono::Duration::minutes(5))
        .unwrap();
    reqwest::Client::new()
        .put(&r.url)
        .body(vec![1u8; 10])
        .send()
        .await
        .unwrap();
    let bad = [CompletedPart {
        part_number: 1,
        etag: "\"0000\"".into(),
    }];
    assert!(s3.complete_multipart(&key, &up, &bad).await.is_err());
    s3.abort_multipart(&key, &up).await.unwrap();
}
