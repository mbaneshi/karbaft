//! File storage in the server (#90): building the blob store from
//! `[storage]`, the retention sweep task, and the public routes.
//!
//! Public routes (none under `/v1`):
//! - `PUT /blob/part?…` and `GET /blob/get?…`: the local adapter's signed
//!   URLs (bytes pass through here only with the local adapter);
//! - `GET /s/{token}`: a share link; spends one download, then redirects to
//!   a short-lived download URL;
//! - `GET /media/{id}?w=640`: site media, redirected to the closest variant
//!   (WebP, or JPEG for photos; see `karb_files::media`).
//!
//! **Subjects:** end users are issued by the sign-in capability, not here.
//! [`SubjectResolver`] is the seam it plugs into. The app attaches
//! [`crate::end_users::MemberSubjects`] when `[end_users]` is set and
//! `[apps]` names a module with an app mount; otherwise the [`NoEndUsers`] stub resolves nobody, so only
//! signed-in site users (with `storage:*`) reach the API.

use crate::app::AppState;
use crate::limiter::RateLimiter;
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
use karb_core::wallet::PriceList;
use karb_files::{
    Backend, BlobError, Limits, MemberTurns, Storage, StorageError, content, read_body,
};
pub use karb_files::{BodyError, MemberLimits, MemberTurn, UploadTimeouts};
use karb_provider_disk::{LocalDisk, signing_secret};
use karb_provider_s3::S3Store;
use sqlx::SqlitePool;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, RwLock};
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
    member_turns: MemberTurns,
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

    /// Refuses with 507 when `incoming` more bytes would pass
    /// `[storage] site_cap_bytes` (0 = no cap). Concurrent uploads can
    /// overshoot by at most what they carry at once.
    pub async fn check_site_cap(
        &self,
        cap: u64,
        incoming: u64,
        now: DateTime<Utc>,
    ) -> Result<(), Problem> {
        let room = self.storage.has_room(cap, incoming, now).await;
        if !room.map_err(|e| Problem::internal(&e.into()))? {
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
        let timeouts = *self.upload_timeouts.read().expect("not poisoned");
        read_body(body.into_data_stream(), timeouts, max).await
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

    /// The member's one upload, or `None` while another is under way.
    pub fn try_member_turn(&self, subject: &str) -> Option<MemberTurn> {
        self.member_turns.take(subject)
    }
}

fn member_uploads(per_hour: usize) -> Arc<RateLimiter> {
    Arc::new(RateLimiter::new(
        per_hour,
        chrono::Duration::hours(1),
        10_000,
    ))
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
    let (blob, local): (Arc<dyn karb_files::BlobStore>, _) = match c.backend {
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
        member_turns: MemberTurns::default(),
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
    let maintenance = state.maintenance.clone();
    crate::supervise::supervise_on(&state.tasks, "storage-sweep", move || {
        let (files, clock) = (files.clone(), clock.clone());
        let maintenance = maintenance.clone();
        async move {
            let mut tick = tokio::time::interval(SWEEP_EVERY);
            tick.set_missed_tick_behavior(MissedTickBehavior::Delay);
            loop {
                tick.tick().await;
                maintenance.open().await;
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
        E::Invalid(m) => Problem::new(StatusCode::UNPROCESSABLE_ENTITY, "storage.invalid", m),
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
    let inline =
        g.disposition == karb_files::Disposition::Inline && content::inline_safe(&g.content_type);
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
