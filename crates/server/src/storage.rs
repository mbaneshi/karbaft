//! File storage in the server (#90): building the blob store from
//! `[storage]`, the retention sweep task, and the public routes.
//!
//! Public routes (none under `/v1`):
//! - `PUT /blob/part?…` and `GET /blob/get?…`: the local adapter's signed
//!   URLs (bytes pass through here only with the local adapter);
//! - `GET /s/{token}`: a share link; spends one download, then redirects to
//!   a short-lived download URL;
//! - `GET /media/{id}?w=640`: site media, redirected to the closest variant
//!   (WebP, or JPEG for photos; see `karb_core::storage::media`).
//!
//! **Subjects:** end users are issued by the sign-in capability, not here.
//! [`SubjectResolver`] is the seam it plugs into. The app attaches
//! [`crate::end_users::MemberSubjects`] when `[end_users]` is set and
//! `[apps]` names a module with an app mount; otherwise the [`NoEndUsers`] stub resolves nobody, so only
//! signed-in site users (with `storage:*`) reach the API.

use crate::app::AppState;
use crate::forms::RateLimiter;
use crate::problem::Problem;
use async_trait::async_trait;
use axum::{
    Router,
    body::Body,
    extract::{Path, Query, State},
    http::{HeaderMap, HeaderValue, StatusCode, header, request::Parts},
    response::{IntoResponse, Response},
    routing::{get, put},
};
use chrono::{DateTime, Utc};
use karb_core::config::Config;
use karb_core::storage::{
    Backend, BlobError, Limits, Storage, StorageError, content, local::LocalDisk,
};
use karb_core::wallet::PriceList;
use karb_provider_s3::S3Store;
use rand::Rng;
use sqlx::SqlitePool;
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::{Arc, Mutex, RwLock};
use std::time::Duration;
use tokio::io::AsyncReadExt;
use tokio::time::MissedTickBehavior;

/// Who an end-user request acts for: an opaque subject id, or `None`.
#[async_trait]
pub trait SubjectResolver: Send + Sync {
    async fn subject(&self, parts: &Parts) -> Option<String>;

    /// `Some` narrows these end users to private small files under a quota.
    fn limits(&self) -> Option<MemberLimits> {
        None
    }
}

/// What a signed-in member gets instead of the whole end-user surface.
#[derive(Debug, Clone, Copy)]
pub struct MemberLimits {
    /// Their quota, unless one is set for the subject.
    pub quota_bytes: u64,
    /// Live files each may keep, unfinished uploads included.
    pub max_files: u64,
    /// Uploads each may attempt in an hour (in memory, per process).
    pub uploads_per_hour: usize,
}

/// The stub until end-user sign-in lands: nobody is an end user.
pub struct NoEndUsers;

#[async_trait]
impl SubjectResolver for NoEndUsers {
    async fn subject(&self, _parts: &Parts) -> Option<String> {
        None
    }
}

/// The storage capability as the server holds it.
pub struct Files {
    pub storage: Storage,
    /// Set when the local adapter runs: it serves its own signed URLs.
    pub local: Option<Arc<LocalDisk>>,
    subjects: RwLock<Arc<dyn SubjectResolver>>,
    /// Sized by the attached resolver's [`MemberLimits`].
    member_uploads: RwLock<Arc<RateLimiter>>,
    /// Members with an upload under way.
    member_busy: Arc<Mutex<HashSet<String>>>,
    /// How long an upload body may stall, and take in all.
    upload_timeouts: RwLock<UploadTimeouts>,
    pool: SqlitePool,
    prices: Option<PriceList>,
}

impl Files {
    pub fn subjects(&self) -> Arc<dyn SubjectResolver> {
        self.subjects.read().expect("not poisoned").clone()
    }

    /// The same store, with `quota_bytes` as the quota of a subject that
    /// has none set.
    pub fn with_default_quota(&self, quota_bytes: u64) -> Storage {
        let limits = Limits {
            default_quota_bytes: quota_bytes,
            ..self.storage.limits().clone()
        };
        let blob = self.storage.blob().clone();
        Storage::new(self.pool.clone(), blob, limits, self.prices.clone())
    }

    /// Bytes the site holds: ready files plus the declared size of recent
    /// unfinished uploads, over every subject and kind. One scan of
    /// `storage_object`, only when an upload is attempted.
    pub async fn site_used(&self, now: DateTime<Utc>) -> Result<u64, sqlx::Error> {
        let since = karb_core::clock::to_db(
            now - chrono::Duration::hours(karb_core::storage::UPLOAD_HOURS),
        );
        let used: i64 = sqlx::query_scalar(
            "SELECT COALESCE(SUM(CASE WHEN state = 'ready' THEN size_bytes
                                      WHEN state = 'uploading' AND created_at > ? THEN declared_bytes
                                 END), 0)
             FROM storage_object WHERE state IN ('ready', 'uploading')",
        )
        .bind(since)
        .fetch_one(&self.pool)
        .await?;
        Ok(used.max(0) as u64)
    }

    /// Refuses with 507 when `incoming` more bytes would pass
    /// `[storage] site_cap_bytes` (0 = no cap). Concurrent uploads can
    /// overshoot by at most what they carry at once.
    pub async fn check_site_cap(
        &self,
        cap: u64,
        incoming: u64,
        now: DateTime<Utc>,
    ) -> Result<(), Problem> {
        if cap == 0 {
            return Ok(());
        }
        let used = self
            .site_used(now)
            .await
            .map_err(|e| Problem::internal(&e.into()))?;
        if used.saturating_add(incoming) > cap {
            return Err(Problem::new(
                StatusCode::INSUFFICIENT_STORAGE,
                "storage.site_full",
                "this site has no room for more files; free some space or ask the owner",
            ));
        }
        Ok(())
    }

    /// Replaces the upload body timeouts (tests use short ones).
    pub fn set_upload_timeouts(&self, idle: Duration, total: Duration) {
        *self.upload_timeouts.write().expect("not poisoned") = UploadTimeouts { idle, total };
    }

    /// Reads an upload body of at most `max` bytes, giving up when it
    /// stalls or drags on past [`UploadTimeouts`].
    pub async fn read_upload_body(&self, body: Body, max: u64) -> Result<Vec<u8>, BodyError> {
        use futures_util::StreamExt;
        let t = *self.upload_timeouts.read().expect("not poisoned");
        let read = async {
            let mut stream = body.into_data_stream();
            let mut out = Vec::new();
            loop {
                match tokio::time::timeout(t.idle, stream.next()).await {
                    Err(_) => return Err(BodyError::TimedOut),
                    Ok(None) => return Ok(out),
                    Ok(Some(Err(_))) => return Err(BodyError::Interrupted),
                    Ok(Some(Ok(chunk))) => {
                        if (out.len() + chunk.len()) as u64 > max {
                            return Err(BodyError::TooLarge);
                        }
                        out.extend_from_slice(&chunk);
                    }
                }
            }
        };
        tokio::time::timeout(t.total, read)
            .await
            .unwrap_or(Err(BodyError::TimedOut))
    }

    /// Plugs in the end-user resolver (the sign-in capability, or a test stub).
    pub fn set_subjects(&self, r: Arc<dyn SubjectResolver>) {
        let per_hour = r.limits().map_or(0, |l| l.uploads_per_hour);
        *self.member_uploads.write().expect("not poisoned") = member_uploads(per_hour);
        *self.subjects.write().expect("not poisoned") = r;
    }

    /// Counts one upload attempt of a member; false when over the hour's cap.
    pub fn member_may_upload(&self, subject: &str, now: DateTime<Utc>) -> bool {
        let limiter = self.member_uploads.read().expect("not poisoned").clone();
        limiter.allow(subject, now)
    }

    /// The member's one upload, or `None` while another is under way. Taken
    /// before the body is read and held until the file is stored: one body
    /// per member in memory, and uploads arriving together cannot all pass
    /// the file count. A slow client holds up nobody but itself.
    pub fn try_member_turn(&self, subject: &str) -> Option<MemberTurn> {
        let mut busy = self.member_busy.lock().expect("not poisoned");
        busy.insert(subject.to_owned()).then(|| MemberTurn {
            busy: self.member_busy.clone(),
            subject: subject.to_owned(),
        })
    }
}

/// How long a `small` upload body may take. A slow client holds a
/// connection, and a member's one upload slot, for as long as the server
/// waits for it, so both bounds are on.
#[derive(Debug, Clone, Copy)]
pub struct UploadTimeouts {
    /// No byte for this long ends the upload.
    pub idle: Duration,
    /// The whole body must have arrived by then, however it trickles.
    pub total: Duration,
}

impl Default for UploadTimeouts {
    /// 10 MiB in 2 minutes is about 90 KiB/s: slow links still finish.
    fn default() -> Self {
        UploadTimeouts {
            idle: Duration::from_secs(20),
            total: Duration::from_secs(120),
        }
    }
}

/// Why an upload body was not read.
#[derive(Debug)]
pub enum BodyError {
    TooLarge,
    TimedOut,
    Interrupted,
}

/// Frees the member's turn when dropped.
pub struct MemberTurn {
    busy: Arc<Mutex<HashSet<String>>>,
    subject: String,
}

impl Drop for MemberTurn {
    fn drop(&mut self) {
        let mut busy = self.busy.lock().expect("not poisoned");
        busy.remove(&self.subject);
    }
}

fn member_uploads(per_hour: usize) -> Arc<RateLimiter> {
    Arc::new(RateLimiter::new(
        per_hour,
        chrono::Duration::hours(1),
        10_000,
    ))
}

/// Reads or creates the local adapter's URL-signing secret (0600).
fn signing_secret(dir: &std::path::Path) -> anyhow::Result<Vec<u8>> {
    let path = dir.join("signing.key");
    if let Ok(s) = std::fs::read_to_string(&path) {
        let bytes: Option<Vec<u8>> = (0..s.trim().len())
            .step_by(2)
            .map(|i| u8::from_str_radix(s.trim().get(i..i + 2)?, 16).ok())
            .collect();
        if let Some(b) = bytes.filter(|b| b.len() >= 32) {
            return Ok(b);
        }
        anyhow::bail!("storage signing.key is corrupt");
    }
    std::fs::create_dir_all(dir)?;
    let mut raw = [0u8; 32];
    rand::rng().fill_bytes(&mut raw);
    let hex: String = raw.iter().map(|b| format!("{b:02x}")).collect();
    let mut opts = std::fs::OpenOptions::new();
    opts.write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut opts, 0o600);
    std::io::Write::write_all(&mut opts.open(&path)?, hex.as_bytes())?;
    Ok(raw.to_vec())
}

/// Where the local adapter keeps its files.
pub fn local_dir(config: &Config) -> PathBuf {
    let dir = config.storage.local_dir.clone();
    dir.unwrap_or_else(|| config.data_dir.join("storage"))
}

/// The storage capability from `[storage]`.
pub fn build(config: &Config, pool: SqlitePool) -> anyhow::Result<Files> {
    let c = &config.storage;
    c.validate()?;
    let prices = config.wallet.as_ref().and_then(|w| w.prices.clone());
    let (blob, local): (Arc<dyn karb_core::storage::BlobStore>, _) = match c.backend {
        Backend::Local => {
            let dir = local_dir(config);
            let disk = Arc::new(LocalDisk::new(
                &dir,
                config.base_url.clone(),
                signing_secret(&dir)?,
            )?);
            (disk.clone(), Some(disk))
        }
        Backend::S3 => {
            let s = c.s3.as_ref().expect("validated");
            // The key lives in a file, never in the config; errors name the path only.
            let secret = std::fs::read_to_string(&s.secret_key_file).map_err(|e| {
                anyhow::anyhow!(
                    "reading [storage.s3] secret_key_file {}: {}",
                    s.secret_key_file.display(),
                    e.kind()
                )
            })?;
            let store = S3Store::new(
                s.endpoint.clone(),
                s.bucket.clone(),
                s.region.clone(),
                s.access_key.clone(),
                secret,
                s.path_style,
                None,
            )?;
            (Arc::new(store), None)
        }
    };
    Ok(Files {
        storage: Storage::new(pool.clone(), blob, Limits::from(c), prices.clone()),
        local,
        subjects: RwLock::new(Arc::new(NoEndUsers)),
        member_uploads: RwLock::new(member_uploads(0)),
        member_busy: Default::default(),
        upload_timeouts: RwLock::new(UploadTimeouts::default()),
        pool,
        prices,
    })
}

const SWEEP_EVERY: Duration = Duration::from_secs(60 * 60);

/// Runs the storage sweep at start-up and then hourly. Errors are logged
/// and retried at the next tick; a panic restarts it (H0-5).
pub fn spawn_sweep(state: &AppState) {
    let (files, clock) = (state.files.clone(), state.clock.clone());
    crate::supervise::supervise_on(&state.tasks, "storage-sweep", move || {
        let (files, clock) = (files.clone(), clock.clone());
        async move {
            let mut tick = tokio::time::interval(SWEEP_EVERY);
            tick.set_missed_tick_behavior(MissedTickBehavior::Delay);
            loop {
                tick.tick().await;
                match files.storage.sweep(clock.clone()).await {
                    Ok(r) => tracing::info!(
                        expired = r.expired_files,
                        abandoned = r.abandoned_uploads,
                        tombstones = r.tombstones,
                        "storage sweep"
                    ),
                    Err(e) => tracing::warn!(error = %e, "storage sweep failed; will retry"),
                }
            }
        }
    });
}

/// The problem an unreadable upload body answers with.
pub fn body_problem(e: BodyError, max: u64) -> Problem {
    match e {
        BodyError::TooLarge => problem(StorageError::TooLarge { max }),
        BodyError::TimedOut => Problem::new(
            StatusCode::REQUEST_TIMEOUT,
            "storage.upload_timeout",
            "the upload took too long; try again on a better connection",
        ),
        BodyError::Interrupted => problem(StorageError::Invalid("upload interrupted".into())),
    }
}

/// The problem a storage error answers with.
pub fn problem(e: StorageError) -> Problem {
    use StorageError as E;
    match e {
        E::NotFound | E::Blob(BlobError::NotFound) => {
            Problem::new(StatusCode::NOT_FOUND, "storage.not_found", "file not found")
        }
        E::Forbidden => Problem::forbidden(),
        E::QuotaExceeded { needed, available } => Problem::new(
            StatusCode::CONFLICT,
            "storage.quota_exceeded",
            format!("the quota is full: needed {needed} bytes, {available} available"),
        ),
        E::TooLarge { max } => Problem::new(
            StatusCode::PAYLOAD_TOO_LARGE,
            "storage.too_large",
            format!("the file is larger than {max} bytes"),
        ),
        E::Invalid(m) => {
            // A file refused as public media says which of the three reasons.
            let code = match m.as_str() {
                karb_core::storage::NOT_PUBLIC => "storage.not_public_type",
                karb_core::storage::TYPE_MISMATCH => "storage.type_mismatch",
                karb_core::storage::HAS_LOCATION => "storage.has_location",
                _ => "storage.invalid",
            };
            Problem::new(StatusCode::UNPROCESSABLE_ENTITY, code, m)
        }
        E::Blob(BlobError::Invalid(m)) => {
            Problem::new(StatusCode::UNPROCESSABLE_ENTITY, "storage.invalid", m)
        }
        E::LinkGone => Problem::new(
            StatusCode::GONE,
            "storage.link_gone",
            "the link has expired or been used up",
        ),
        E::InsufficientFunds => Problem::new(
            StatusCode::PAYMENT_REQUIRED,
            "wallet.insufficient_funds",
            "the wallet cannot cover this",
        ),
        E::Blob(BlobError::Unavailable(m)) => {
            tracing::warn!(error = %m, "blob store unavailable");
            Problem::new(
                StatusCode::BAD_GATEWAY,
                "storage.unavailable",
                "file storage is unavailable; try again shortly",
            )
        }
        E::Blob(BlobError::Other(e)) | E::Other(e) => Problem::internal(&e),
    }
}

pub fn public_routes() -> Router<AppState> {
    Router::new()
        .route(
            "/blob/part",
            put(local_part).layer(axum::extract::DefaultBodyLimit::disable()),
        )
        .route("/blob/get", get(local_get))
        .route("/s/{token}", get(share))
        .route("/media/{id}", get(media))
        .route("/media/{id}/file", get(media_file))
}

fn local(state: &AppState) -> Result<&Arc<LocalDisk>, Problem> {
    state
        .files
        .local
        .as_ref()
        .ok_or_else(|| Problem::new(StatusCode::NOT_FOUND, "storage.not_found", "not found"))
}

fn bad_link() -> Problem {
    Problem::new(
        StatusCode::FORBIDDEN,
        "storage.bad_link",
        "the link is invalid or has expired",
    )
}

/// A part upload to the local adapter: signed URL, bounded body.
async fn local_part(
    State(state): State<AppState>,
    Query(q): Query<HashMap<String, String>>,
    body: Body,
) -> Result<Response, Problem> {
    let disk = local(&state)?;
    let (key, upload, n) = disk
        .verify_part(&q, state.clock.now())
        .map_err(|_| bad_link())?;
    let limits = state.files.storage.limits();
    let max = limits
        .part_size_bytes
        .max(limits.max_file_bytes.div_ceil(10_000));
    let bytes = axum::body::to_bytes(body, max as usize)
        .await
        .map_err(|_| problem(StorageError::TooLarge { max }))?;
    let etag = disk
        .write_part(&key, &upload, n, &bytes)
        .await
        .map_err(|e| problem(e.into()))?;
    let mut r = StatusCode::OK.into_response();
    r.headers_mut().insert(
        header::ETAG,
        HeaderValue::from_str(&etag).expect("hex etag"),
    );
    Ok(r)
}

/// Headers that keep a stored file from running as part of the site.
fn safe_headers(h: &mut HeaderMap, content_type: &str, disposition: &str) {
    let ct = HeaderValue::from_str(content::served_type(content_type))
        .unwrap_or(HeaderValue::from_static("application/octet-stream"));
    h.insert(header::CONTENT_TYPE, ct);
    if let Ok(v) = HeaderValue::from_str(disposition) {
        h.insert(header::CONTENT_DISPOSITION, v);
    }
    h.insert(
        header::X_CONTENT_TYPE_OPTIONS,
        HeaderValue::from_static("nosniff"),
    );
    h.insert(
        header::CONTENT_SECURITY_POLICY,
        HeaderValue::from_static("default-src 'none'; sandbox"),
    );
    h.insert(
        header::REFERRER_POLICY,
        HeaderValue::from_static("no-referrer"),
    );
    h.insert(
        header::CACHE_CONTROL,
        HeaderValue::from_static("private, max-age=300"),
    );
}

/// A download from the local adapter: signed URL, streamed from disk.
async fn local_get(
    State(state): State<AppState>,
    Query(q): Query<HashMap<String, String>>,
) -> Result<Response, Problem> {
    let disk = local(&state)?;
    let g = disk
        .verify_get(&q, state.clock.now())
        .map_err(|_| bad_link())?;
    let file = tokio::fs::File::open(disk.object_path(&g.key))
        .await
        .map_err(|_| problem(StorageError::NotFound))?;
    let len = file.metadata().await.map(|m| m.len()).unwrap_or(0);
    let stream = futures_util::stream::unfold(file, |mut f| async move {
        let mut buf = vec![0u8; 64 * 1024];
        match f.read(&mut buf).await {
            Ok(0) => None,
            Ok(n) => {
                buf.truncate(n);
                Some((Ok::<_, std::io::Error>(buf), f))
            }
            Err(e) => Some((Err(e), f)),
        }
    });
    let mut r = Body::from_stream(stream).into_response();
    // Shown in place only when storage asked for it, and only a picture, a
    // video or a sound: never a document, never a page.
    let inline = g.disposition == karb_core::storage::Disposition::Inline
        && (content::inline_safe(&g.content_type) || content::playable(&g.content_type));
    safe_headers(
        r.headers_mut(),
        &g.content_type,
        &content::content_disposition(inline, &g.filename),
    );
    r.headers_mut()
        .insert(header::CONTENT_LENGTH, HeaderValue::from(len));
    Ok(r)
}

fn redirect(url: &str, cache: &'static str) -> Result<Response, Problem> {
    let mut r = StatusCode::FOUND.into_response();
    r.headers_mut().insert(
        header::LOCATION,
        HeaderValue::from_str(url).map_err(|e| Problem::internal(&e.into()))?,
    );
    r.headers_mut()
        .insert(header::CACHE_CONTROL, HeaderValue::from_static(cache));
    r.headers_mut().insert(
        header::REFERRER_POLICY,
        HeaderValue::from_static("no-referrer"),
    );
    Ok(r)
}

/// A share link: one download spent, then a redirect to the file.
async fn share(
    State(state): State<AppState>,
    Path(token): Path<String>,
) -> Result<Response, Problem> {
    let (_, url) = state
        .files
        .storage
        .redeem_share(&token, state.clock.as_ref())
        .await
        .map_err(problem)?;
    redirect(&url.url, "no-store")
}

#[derive(serde::Deserialize)]
struct MediaQuery {
    w: Option<u32>,
}

/// Site media: the variant closest to `w` (default 1280).
async fn media(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Query(q): Query<MediaQuery>,
) -> Result<Response, Problem> {
    let url = state
        .files
        .storage
        .media_url(&id, q.w.unwrap_or(1280).min(4096), state.clock.now())
        .await
        .map_err(problem)?;
    redirect(&url.url, "public, max-age=300")
}

/// A published file that is not a picture (a document, a video, a sound):
/// the file itself. Only site media is found here; a private file never is.
async fn media_file(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Response, Problem> {
    let url = state
        .files
        .storage
        .file_url(&id, state.clock.now())
        .await
        .map_err(problem)?;
    redirect(&url.url, "public, max-age=300")
}
