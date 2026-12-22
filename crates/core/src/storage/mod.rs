//! File storage (#90): uploads straight to the blob store, per-subject
//! quotas, share links, retention and image variants, metered through the
//! wallet. An engine capability (FD-24): first consumers are a file-transfer
//! site and site media.
//!
//! - [`blob`]: the seam ([`BlobStore`]) and safe object keys;
//!   [`local::LocalDisk`] is the on-prem adapter, `karb-provider-s3` the
//!   bucket one.
//! - [`Storage`]: the kernel's side. Owners are an opaque `subject_id` (an
//!   end-user id issued by the sign-in capability, or [`SITE_SUBJECT`]);
//!   there is no user table here.
//!
//! **Large files** go through presigned multipart uploads: [`Storage::start_upload`]
//! checks the quota (with every unfinished upload's declared size reserved)
//! and returns one presigned `PUT` per part; with a bucket the browser sends
//! the bytes to the bucket itself. [`Storage::complete_upload`] joins the
//! parts and confirms the real size against the reservation.
//!
//! **Small files the server must process** (e.g. a photo whose EXIF/GPS has
//! to go before it is stored and attached to a message) go through
//! [`Storage::put_small`]: size-capped, type-checked, same quota.
//!
//! Every change writes one event-log row (`storage.*`, entity type
//! `storage_object`) with sizes and types only, never a file name.

pub mod blob;
pub mod config;
pub mod content;
pub mod local;
pub mod media;

pub use blob::{BlobError, BlobKey, BlobStore, CompletedPart, Disposition, PresignedRequest};
pub use config::{Backend, S3Config, StorageConfig};

use crate::auth::{Actor, ActorKind};
use crate::clock::{Clock, to_db};
use crate::ctx::Ctx;
use crate::eventlog::{self, NewEvent};
use crate::ids::UuidV7;
use crate::policy::{Decision, Policy, RolePolicy};
use crate::wallet::{self, HoldId, PriceList, WalletCtx, WalletError};
use base64::Engine;
use chrono::{DateTime, Duration, Utc};
use rand::Rng;
use serde::Serialize;
use serde_json::json;
use sha2::{Digest, Sha256};
use sqlx::{SqliteConnection, SqlitePool};
use std::sync::Arc;

/// The subject the site's own media belongs to.
pub const SITE_SUBJECT: &str = "site";
/// The capability usage is metered under in the wallet.
pub const CAPABILITY: &str = "storage";
/// Wallet unit for bytes stored (decimal GB, once per upload).
pub const UNIT_UPLOAD: &str = "gb_uploaded";
/// Wallet unit for bytes served through share links.
pub const UNIT_DOWNLOAD: &str = "gb_downloaded";
/// Presigned part URLs stay valid this long (slow links, large files).
pub const PART_URL_HOURS: i64 = 12;
/// An upload not completed within this is aborted by the sweep.
pub const UPLOAD_HOURS: i64 = 24;
/// Presigned download URLs (owner downloads, share redirects, media).
pub const GET_URL_MINUTES: i64 = 10;
/// The longest share link.
pub const MAX_SHARE_DAYS: i64 = 30;
/// Deleted rows and spent share links are kept this long for the audit view.
pub const TOMBSTONE_DAYS: i64 = 30;
/// The permission to set a subject's quota.
pub const QUOTA_PERMISSION: &str = "storage:quota";

const S3_MIN_PART: u64 = 5 * 1024 * 1024;

#[derive(Debug, thiserror::Error)]
pub enum StorageError {
    #[error("not found")]
    NotFound,
    #[error("forbidden")]
    Forbidden,
    /// Problem code `storage.quota_exceeded`.
    #[error("quota exceeded: needed {needed} bytes, {available} available")]
    QuotaExceeded { needed: u64, available: u64 },
    /// Problem code `storage.too_large`.
    #[error("file too large (max {max} bytes)")]
    TooLarge { max: u64 },
    /// Problem code `storage.invalid`; the message is safe to show.
    #[error("{0}")]
    Invalid(String),
    /// Problem code `storage.link_gone`: expired, revoked or used up.
    #[error("link expired or used up")]
    LinkGone,
    /// Problem code `wallet.insufficient_funds`.
    #[error("insufficient funds")]
    InsufficientFunds,
    #[error(transparent)]
    Blob(#[from] BlobError),
    #[error(transparent)]
    Other(#[from] anyhow::Error),
}

impl From<sqlx::Error> for StorageError {
    fn from(e: sqlx::Error) -> Self {
        StorageError::Other(e.into())
    }
}

impl From<WalletError> for StorageError {
    fn from(e: WalletError) -> Self {
        match e {
            WalletError::InsufficientFunds { .. } => StorageError::InsufficientFunds,
            WalletError::Other(e) => StorageError::Other(e),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    File,
    Media,
}

impl Kind {
    fn as_str(self) -> &'static str {
        match self {
            Kind::File => "file",
            Kind::Media => "media",
        }
    }
}

/// Limits from `[storage]`.
#[derive(Debug, Clone)]
pub struct Limits {
    pub default_quota_bytes: u64,
    pub max_file_bytes: u64,
    pub part_size_bytes: u64,
    pub max_small_bytes: u64,
}

impl From<&StorageConfig> for Limits {
    fn from(c: &StorageConfig) -> Limits {
        Limits {
            default_quota_bytes: c.default_quota_bytes,
            max_file_bytes: c.max_file_bytes,
            part_size_bytes: c.part_size_bytes,
            max_small_bytes: c.max_small_bytes,
        }
    }
}

impl Default for Limits {
    fn default() -> Limits {
        Limits::from(&StorageConfig::default())
    }
}

/// A subject's quota: `used` counts ready files, `reserved` unfinished uploads.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Quota {
    pub max_bytes: u64,
    pub used_bytes: u64,
    pub reserved_bytes: u64,
}

impl Quota {
    pub fn available(&self) -> u64 {
        self.max_bytes
            .saturating_sub(self.used_bytes + self.reserved_bytes)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct FileView {
    pub id: String,
    pub subject_id: String,
    pub kind: Kind,
    pub filename: String,
    pub content_type: String,
    pub size_bytes: Option<u64>,
    pub state: String,
    pub created_at: String,
    pub expires_at: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct UploadPlan {
    pub file: FileView,
    pub part_size: u64,
    /// One presigned `PUT` per part, in order; part `n` is `parts[n - 1]`.
    pub parts: Vec<PresignedRequest>,
    /// True when the parts go straight to the bucket.
    pub direct: bool,
}

#[derive(Debug, Clone)]
pub struct StartUpload {
    pub subject_id: String,
    pub kind: Kind,
    pub filename: String,
    pub content_type: String,
    pub size_bytes: u64,
    /// The sweep removes the file this many hours after the upload starts.
    pub expires_in_hours: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ShareView {
    pub id: String,
    pub object_id: String,
    pub created_at: String,
    pub expires_at: String,
    pub max_downloads: Option<u32>,
    pub downloads: u32,
    pub revoked: bool,
}

#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize)]
pub struct SweepReport {
    pub expired_files: u64,
    pub abandoned_uploads: u64,
    pub tombstones: u64,
}

/// Which objects a caller may touch: everything (a site user with the
/// storage permission) or only one subject's (an end user).
#[derive(Debug, Clone, Copy)]
pub enum Scope<'a> {
    All,
    Subject(&'a str),
}

/// A subject id is opaque but bounded: 1..=128 of `[A-Za-z0-9._:-]`.
pub fn valid_subject(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 128
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b':' | b'-'))
}

fn token_hash(token: &str) -> String {
    Sha256::digest(token.as_bytes())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

fn gb(bytes: u64) -> f64 {
    bytes as f64 / 1e9
}

type ObjectRow = (
    String,
    String,
    String,
    String,
    String,
    String,
    Option<i64>,
    String,
    String,
    Option<String>,
);

type ShareRow = (
    String,
    String,
    String,
    String,
    Option<i64>,
    i64,
    Option<String>,
);

const OBJECT_COLS: &str = "id, subject_id, kind, blob_key, filename, content_type, size_bytes, \
                           state, created_at, expires_at";

fn view(r: &ObjectRow) -> FileView {
    FileView {
        id: r.0.clone(),
        subject_id: r.1.clone(),
        kind: if r.2 == "media" {
            Kind::Media
        } else {
            Kind::File
        },
        filename: r.4.clone(),
        content_type: r.5.clone(),
        size_bytes: r.6.map(|v| v as u64),
        state: r.7.clone(),
        created_at: r.8.clone(),
        expires_at: r.9.clone(),
    }
}

/// The storage capability over one site's database and blob store.
#[derive(Clone)]
pub struct Storage {
    pool: SqlitePool,
    blob: Arc<dyn BlobStore>,
    limits: Limits,
    prices: Option<PriceList>,
}

/// The three reasons a file is refused as public media, as
/// [`StorageError::Invalid`] carries them: a type that is never published,
/// bytes that are not the type they claim, a video that says where it was
/// recorded. Problem codes `storage.not_public_type`,
/// `storage.type_mismatch`, `storage.has_location`.
pub const NOT_PUBLIC: &str = "a published file must be a JPEG, PNG, WebP or GIF picture, a PDF, an MP4 or WebM video, or an MP3, M4A or OGG sound";
pub const TYPE_MISMATCH: &str = "the file is not the type it says it is";
pub const HAS_LOCATION: &str =
    "this video carries the place it was recorded; export it without location and upload again";

/// `Ok` when `bytes` are a file of `ct` (one of [`content::FILE_TYPES`])
/// that may be published.
fn public_file(bytes: &[u8], ct: &str) -> Result<(), StorageError> {
    if !content::is_type(bytes, ct) {
        return Err(StorageError::Invalid(TYPE_MISMATCH.into()));
    }
    if matches!(ct, "video/mp4" | "audio/mp4") && content::mp4_has_location(bytes) {
        return Err(StorageError::Invalid(HAS_LOCATION.into()));
    }
    Ok(())
}

impl Storage {
    pub fn new(
        pool: SqlitePool,
        blob: Arc<dyn BlobStore>,
        limits: Limits,
        config_prices: Option<PriceList>,
    ) -> Storage {
        Storage {
            pool,
            blob,
            limits,
            prices: config_prices,
        }
    }

    pub fn blob(&self) -> &Arc<dyn BlobStore> {
        &self.blob
    }

    pub fn limits(&self) -> &Limits {
        &self.limits
    }

    // ---- quota ----------------------------------------------------------

    async fn quota_on(
        &self,
        conn: &mut SqliteConnection,
        subject: &str,
        now: DateTime<Utc>,
    ) -> Result<Quota, StorageError> {
        let max: Option<i64> =
            sqlx::query_scalar("SELECT max_bytes FROM storage_quota WHERE subject_id = ?")
                .bind(subject)
                .fetch_optional(&mut *conn)
                .await?;
        let (used, reserved): (i64, i64) = sqlx::query_as(
            "SELECT
               COALESCE(SUM(CASE WHEN state = 'ready' THEN size_bytes END), 0),
               COALESCE(SUM(CASE WHEN state = 'uploading' AND created_at > ?
                                 THEN declared_bytes END), 0)
             FROM storage_object WHERE subject_id = ?",
        )
        .bind(to_db(now - Duration::hours(UPLOAD_HOURS)))
        .bind(subject)
        .fetch_one(&mut *conn)
        .await?;
        Ok(Quota {
            max_bytes: max.map_or(self.limits.default_quota_bytes, |m| m as u64),
            used_bytes: used as u64,
            reserved_bytes: reserved as u64,
        })
    }

    pub async fn quota(&self, subject: &str, now: DateTime<Utc>) -> Result<Quota, StorageError> {
        let mut conn = self.pool.acquire().await?;
        self.quota_on(&mut conn, subject, now).await
    }

    /// Sets `subject`'s quota. The System actor, or a Human holding
    /// [`QUOTA_PERMISSION`]; never an agent or a visitor.
    pub async fn set_quota(
        &self,
        ctx: &Ctx,
        subject: &str,
        max_bytes: u64,
    ) -> Result<(), StorageError> {
        let allowed = match ctx.actor.kind {
            ActorKind::System => true,
            ActorKind::Human => RolePolicy.check(&ctx.actor, QUOTA_PERMISSION) == Decision::Allow,
            ActorKind::Agent | ActorKind::Visitor => false,
        };
        if !allowed {
            return Err(StorageError::Forbidden);
        }
        if !valid_subject(subject) || max_bytes > i64::MAX as u64 {
            return Err(StorageError::Invalid("bad subject or size".into()));
        }
        let now = to_db(ctx.clock.now());
        let mut tx = self.pool.begin_with("BEGIN IMMEDIATE").await?;
        sqlx::query(
            "INSERT INTO storage_quota (subject_id, max_bytes, updated_at) VALUES (?, ?, ?)
             ON CONFLICT (subject_id) DO UPDATE SET max_bytes = excluded.max_bytes,
                                                    updated_at = excluded.updated_at",
        )
        .bind(subject)
        .bind(max_bytes as i64)
        .bind(&now)
        .execute(&mut *tx)
        .await?;
        log(
            &mut tx,
            ctx,
            "storage.quota_set",
            subject,
            json!({ "max_bytes": max_bytes }),
        )
        .await?;
        tx.commit().await?;
        Ok(())
    }

    // ---- uploads --------------------------------------------------------

    fn part_size_for(&self, size: u64) -> u64 {
        let needed = size.div_ceil(u64::from(blob::MAX_PARTS));
        self.limits.part_size_bytes.max(needed).max(S3_MIN_PART)
    }

    async fn prices(&self) -> Result<PriceList, StorageError> {
        Ok(wallet::prices(&self.pool, self.prices.as_ref()).await?.0)
    }

    /// Checks the quota (unfinished uploads reserved), reserves `size_bytes`
    /// and returns one presigned `PUT` per part. A wallet hold covers the
    /// upload's estimated price; a prepaid wallet without funds refuses it.
    pub async fn start_upload(
        &self,
        ctx: &Ctx,
        req: StartUpload,
    ) -> Result<UploadPlan, StorageError> {
        if !valid_subject(&req.subject_id) {
            return Err(StorageError::Invalid("bad subject".into()));
        }
        if req.size_bytes == 0 {
            return Err(StorageError::Invalid("empty file".into()));
        }
        if req.size_bytes > self.limits.max_file_bytes {
            return Err(StorageError::TooLarge {
                max: self.limits.max_file_bytes,
            });
        }
        let content_type = content::normalize_type(&req.content_type);
        if req.kind == Kind::Media && !content::public_type(&content_type) {
            return Err(StorageError::Invalid(NOT_PUBLIC.into()));
        }
        let filename = content::safe_filename(&req.filename);
        let now = ctx.clock.now();
        let id = ctx.ids.new_id();
        let key = BlobKey::object(&id)?;
        let part_size = self.part_size_for(req.size_bytes);
        let expires_at = req
            .expires_in_hours
            .map(|h| to_db(now + Duration::hours(i64::from(h.clamp(1, 24 * 3650)))));

        // Reserve first, so two uploads can't both pass the same check.
        let mut tx = self.pool.begin_with("BEGIN IMMEDIATE").await?;
        let q = self.quota_on(&mut tx, &req.subject_id, now).await?;
        if req.size_bytes > q.available() {
            return Err(StorageError::QuotaExceeded {
                needed: req.size_bytes,
                available: q.available(),
            });
        }
        sqlx::query(
            "INSERT INTO storage_object (id, subject_id, kind, blob_key, filename, content_type,
                                         declared_bytes, state, part_size, created_at, expires_at)
             VALUES (?, ?, ?, ?, ?, ?, ?, 'uploading', ?, ?, ?)",
        )
        .bind(&id)
        .bind(&req.subject_id)
        .bind(req.kind.as_str())
        .bind(key.as_str())
        .bind(&filename)
        .bind(&content_type)
        .bind(req.size_bytes as i64)
        .bind(part_size as i64)
        .bind(to_db(now))
        .bind(&expires_at)
        .execute(&mut *tx)
        .await?;
        tx.commit().await?;

        let fail = |e: StorageError| async {
            let _ = self.forget(&id).await;
            Err(e)
        };
        let est = self
            .prices()
            .await?
            .unit_charge(CAPABILITY, UNIT_UPLOAD, gb(req.size_bytes));
        let hold = match wallet::hold(
            &WalletCtx::new(&self.pool, &system_ctx(ctx)),
            CAPABILITY,
            &format!("storage:upload:{id}"),
            est,
        )
        .await
        {
            Ok(h) => h,
            Err(e) => return fail(e.into()).await,
        };
        let upload_id = match self.blob.create_multipart(&key, &content_type).await {
            Ok(u) => u,
            Err(e) => {
                let _ = wallet::release(&WalletCtx::new(&self.pool, &system_ctx(ctx)), hold).await;
                return fail(e.into()).await;
            }
        };
        sqlx::query("UPDATE storage_object SET upload_id = ?, hold_id = ? WHERE id = ?")
            .bind(&upload_id)
            .bind(hold.0)
            .bind(&id)
            .execute(&self.pool)
            .await?;
        let count = req.size_bytes.div_ceil(part_size) as u32;
        let parts = (1..=count)
            .map(|n| {
                self.blob
                    .presign_part(&key, &upload_id, n, now, Duration::hours(PART_URL_HOURS))
            })
            .collect::<Result<Vec<_>, _>>()?;
        Ok(UploadPlan {
            file: self.get(&id, Scope::All).await?,
            part_size,
            parts,
            direct: self.blob.direct(),
        })
    }

    /// Drops a row that never got an upload started.
    async fn forget(&self, id: &str) -> Result<(), StorageError> {
        sqlx::query("DELETE FROM storage_object WHERE id = ? AND upload_id IS NULL")
            .bind(id)
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    async fn row(&self, id: &str, scope: Scope<'_>) -> Result<ObjectRow, StorageError> {
        let r: Option<ObjectRow> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
            "SELECT {OBJECT_COLS} FROM storage_object WHERE id = ? AND state != 'deleted'"
        )))
        .bind(id)
        .fetch_optional(&self.pool)
        .await?;
        let r = r.ok_or(StorageError::NotFound)?;
        match scope {
            Scope::Subject(s) if s != r.1 => Err(StorageError::NotFound),
            _ => Ok(r),
        }
    }

    pub async fn get(&self, id: &str, scope: Scope<'_>) -> Result<FileView, StorageError> {
        Ok(view(&self.row(id, scope).await?))
    }

    /// Joins the parts, then confirms the real size: larger than declared
    /// (the quota reservation) deletes the object and fails. Charges the
    /// wallet hold for the real size. Media also gets its variants.
    pub async fn complete_upload(
        &self,
        ctx: &Ctx,
        id: &str,
        scope: Scope<'_>,
        parts: &[CompletedPart],
    ) -> Result<FileView, StorageError> {
        let r = self.row(id, scope).await?;
        if r.7 == "ready" {
            return Ok(view(&r));
        }
        let (declared, upload_id, hold_id): (i64, Option<String>, Option<i64>) = sqlx::query_as(
            "SELECT declared_bytes, upload_id, hold_id FROM storage_object WHERE id = ?",
        )
        .bind(id)
        .fetch_one(&self.pool)
        .await?;
        let upload_id =
            upload_id.ok_or_else(|| StorageError::Invalid("upload not started".into()))?;
        blob::check_parts(parts)?;
        let key = BlobKey::parse(&r.3)?;
        self.blob
            .complete_multipart(&key, &upload_id, parts)
            .await?;
        let size = self
            .blob
            .head(&key)
            .await?
            .ok_or(StorageError::Blob(BlobError::NotFound))?
            .size;
        if size > declared as u64 {
            self.blob.delete(&key).await?;
            self.mark_deleted(ctx, id, "storage.rejected").await?;
            self.release_hold(ctx, hold_id).await;
            return Err(StorageError::Invalid(
                "the uploaded file is larger than declared".into(),
            ));
        }
        let checked = match (r.2.as_str(), content::FILE_TYPES.contains(&r.5.as_str())) {
            ("media", true) => self.check_public_file(&key, &r.5).await,
            ("media", false) => self.make_variants(id, &key, &r.5).await,
            _ => Ok(()),
        };
        if let Err(e) = checked {
            self.blob.delete(&key).await?;
            self.mark_deleted(ctx, id, "storage.rejected").await?;
            self.release_hold(ctx, hold_id).await;
            return Err(e);
        }
        // A private image gets its preview sizes too, best effort: a file
        // that does not decode is still a file (it just shows a type icon).
        if r.2 == "file"
            && content::IMAGE_TYPES.contains(&r.5.as_str())
            && size <= media::MAX_SOURCE_BYTES
            && let Err(e) = self.make_variants(id, &key, &r.5).await
        {
            tracing::debug!(error = %e, "no preview for an uploaded image");
        }
        self.mark_ready(ctx, id, size).await?;
        self.charge_upload(ctx, id, hold_id, size).await;
        self.get(id, Scope::All).await
    }

    async fn mark_ready(&self, ctx: &Ctx, id: &str, size: u64) -> Result<(), StorageError> {
        let mut tx = self.pool.begin_with("BEGIN IMMEDIATE").await?;
        let (kind, ct): (String, String) =
            sqlx::query_as("SELECT kind, content_type FROM storage_object WHERE id = ?")
                .bind(id)
                .fetch_one(&mut *tx)
                .await?;
        sqlx::query(
            "UPDATE storage_object SET state = 'ready', size_bytes = ?, declared_bytes = ?,
                    upload_id = NULL, completed_at = ? WHERE id = ?",
        )
        .bind(size as i64)
        .bind(size as i64)
        .bind(to_db(ctx.clock.now()))
        .bind(id)
        .execute(&mut *tx)
        .await?;
        log(
            &mut tx,
            ctx,
            "storage.uploaded",
            id,
            json!({ "kind": kind, "content_type": ct, "size_bytes": size }),
        )
        .await?;
        tx.commit().await?;
        Ok(())
    }

    async fn mark_deleted(&self, ctx: &Ctx, id: &str, event: &str) -> Result<(), StorageError> {
        let mut tx = self.pool.begin_with("BEGIN IMMEDIATE").await?;
        sqlx::query(
            "UPDATE storage_object SET state = 'deleted', deleted_at = ?, upload_id = NULL
             WHERE id = ?",
        )
        .bind(to_db(ctx.clock.now()))
        .bind(id)
        .execute(&mut *tx)
        .await?;
        sqlx::query(
            "UPDATE storage_share SET revoked_at = COALESCE(revoked_at, ?) WHERE object_id = ?",
        )
        .bind(to_db(ctx.clock.now()))
        .bind(id)
        .execute(&mut *tx)
        .await?;
        log(&mut tx, ctx, event, id, json!({})).await?;
        tx.commit().await?;
        Ok(())
    }

    async fn release_hold(&self, ctx: &Ctx, hold_id: Option<i64>) {
        if let Some(h) = hold_id
            && let Err(e) =
                wallet::release(&WalletCtx::new(&self.pool, &system_ctx(ctx)), HoldId(h)).await
        {
            tracing::warn!("storage: releasing wallet hold failed: {e}");
        }
    }

    /// Captures the upload's hold for the real size. The hold may have
    /// expired during a long upload; then a fresh hold is taken and
    /// captured. Metering never fails a finished upload: a refusal is logged.
    async fn charge_upload(&self, ctx: &Ctx, id: &str, hold_id: Option<i64>, size: u64) {
        let sys = system_ctx(ctx);
        let w = WalletCtx::new(&self.pool, &sys);
        let price = match self.prices().await {
            Ok(p) => p.unit_charge(CAPABILITY, UNIT_UPLOAD, gb(size)),
            Err(e) => {
                tracing::warn!("storage: price lookup failed: {e}");
                return;
            }
        };
        let provider = self.blob.id();
        if let Some(h) = hold_id
            && wallet::capture(&w, HoldId(h), price, UNIT_UPLOAD, gb(size), provider)
                .await
                .is_ok()
        {
            return;
        }
        let late = async {
            let h =
                wallet::hold(&w, CAPABILITY, &format!("storage:upload:{id}:late"), price).await?;
            wallet::capture(&w, h, price, UNIT_UPLOAD, gb(size), provider).await
        };
        if let Err(e) = late.await {
            tracing::warn!("storage: metering upload {id} failed: {e}");
        }
    }

    /// Aborts an unfinished upload and frees its reservation.
    pub async fn abort_upload(
        &self,
        ctx: &Ctx,
        id: &str,
        scope: Scope<'_>,
    ) -> Result<(), StorageError> {
        let r = self.row(id, scope).await?;
        if r.7 != "uploading" {
            return Err(StorageError::Invalid("not an unfinished upload".into()));
        }
        self.abort_row(ctx, id, &r.3, "storage.aborted").await
    }

    async fn abort_row(
        &self,
        ctx: &Ctx,
        id: &str,
        key: &str,
        event: &str,
    ) -> Result<(), StorageError> {
        let (upload_id, hold_id): (Option<String>, Option<i64>) =
            sqlx::query_as("SELECT upload_id, hold_id FROM storage_object WHERE id = ?")
                .bind(id)
                .fetch_one(&self.pool)
                .await?;
        let key = BlobKey::parse(key)?;
        if let Some(u) = upload_id {
            self.blob.abort_multipart(&key, &u).await?;
        }
        self.blob.delete(&key).await?; // a small upload has no id, only the object
        self.mark_deleted(ctx, id, event).await?;
        self.release_hold(ctx, hold_id).await;
        Ok(())
    }

    /// The server-side path for small files the server must process before storing:
    /// at most `max_small_bytes`, the declared type normalised, and images re-encoded
    /// with all metadata (EXIF, GPS) removed. Counts against the same quota and is
    /// metered like an upload. Returns the file; [`Storage::read`] reads it back.
    pub async fn put_small(
        &self,
        ctx: &Ctx,
        subject: &str,
        kind: Kind,
        filename: &str,
        content_type: &str,
        bytes: Vec<u8>,
    ) -> Result<FileView, StorageError> {
        if !valid_subject(subject) {
            return Err(StorageError::Invalid("bad subject".into()));
        }
        if bytes.len() as u64 > self.limits.max_small_bytes {
            return Err(StorageError::TooLarge {
                max: self.limits.max_small_bytes,
            });
        }
        let ct = content::normalize_type(content_type);
        let is_image = content::IMAGE_TYPES.contains(&ct.as_str());
        if kind == Kind::Media && !content::public_type(&ct) {
            return Err(StorageError::Invalid(NOT_PUBLIC.into()));
        }
        if kind == Kind::Media && !is_image {
            public_file(&bytes, &ct)?;
        }
        let bytes = if is_image {
            let ct2 = ct.clone();
            tokio::task::spawn_blocking(move || media::strip_metadata(&bytes, &ct2))
                .await
                .map_err(|e| StorageError::Other(e.into()))?
                .map_err(|e| StorageError::Invalid(e.to_string()))?
        } else {
            bytes
        };
        let size = bytes.len() as u64;
        let now = ctx.clock.now();
        let id = ctx.ids.new_id();
        let key = BlobKey::object(&id)?;
        let mut tx = self.pool.begin_with("BEGIN IMMEDIATE").await?;
        let q = self.quota_on(&mut tx, subject, now).await?;
        if size > q.available() {
            return Err(StorageError::QuotaExceeded {
                needed: size,
                available: q.available(),
            });
        }
        // Reserved as an upload while the bytes are written.
        sqlx::query(
            "INSERT INTO storage_object (id, subject_id, kind, blob_key, filename, content_type,
                                         declared_bytes, state, created_at)
             VALUES (?, ?, ?, ?, ?, ?, ?, 'uploading', ?)",
        )
        .bind(&id)
        .bind(subject)
        .bind(kind.as_str())
        .bind(key.as_str())
        .bind(content::safe_filename(filename))
        .bind(&ct)
        .bind(size as i64)
        .bind(to_db(now))
        .execute(&mut *tx)
        .await?;
        tx.commit().await?;
        let est = self
            .prices()
            .await?
            .unit_charge(CAPABILITY, UNIT_UPLOAD, gb(size));
        let hold = match wallet::hold(
            &WalletCtx::new(&self.pool, &system_ctx(ctx)),
            CAPABILITY,
            &format!("storage:upload:{id}"),
            est,
        )
        .await
        {
            Ok(h) => h,
            Err(e) => {
                self.mark_deleted(ctx, &id, "storage.aborted").await?;
                return Err(e.into());
            }
        };
        let stored = async {
            self.blob.put(&key, bytes, &ct).await?;
            if kind == Kind::Media && is_image {
                self.make_variants(&id, &key, &ct).await?;
            }
            Ok::<(), StorageError>(())
        };
        if let Err(e) = stored.await {
            let _ = self.blob.delete(&key).await;
            self.mark_deleted(ctx, &id, "storage.aborted").await?;
            self.release_hold(ctx, Some(hold.0)).await;
            return Err(e);
        }
        self.mark_ready(ctx, &id, size).await?;
        self.charge_upload(ctx, &id, Some(hold.0), size).await;
        self.get(&id, Scope::All).await
    }

    /// The bytes of a ready file, for other capabilities (e.g. attaching a
    /// stored photo to a message). Refuses files over `max_bytes`.
    pub async fn read(
        &self,
        id: &str,
        scope: Scope<'_>,
        max_bytes: u64,
    ) -> Result<(FileView, Vec<u8>), StorageError> {
        let r = self.row(id, scope).await?;
        if r.7 != "ready" {
            return Err(StorageError::NotFound);
        }
        let bytes = self.blob.get(&BlobKey::parse(&r.3)?, max_bytes).await?;
        Ok((view(&r), bytes))
    }

    // ---- listing, download, delete ----------------------------------------

    /// Newest first; `before` is the last id of the previous page. Returns at
    /// most 201 rows: a 200-row page plus the one extra a caller fetches to
    /// learn whether another page exists.
    pub async fn list(
        &self,
        scope: Scope<'_>,
        kind: Option<Kind>,
        before: Option<&str>,
        limit: u32,
    ) -> Result<Vec<FileView>, StorageError> {
        let subject = match scope {
            Scope::All => None,
            Scope::Subject(s) => Some(s),
        };
        let rows: Vec<ObjectRow> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
            "SELECT {OBJECT_COLS} FROM storage_object
             WHERE state = 'ready'
               AND (?1 IS NULL OR subject_id = ?1)
               AND (?2 IS NULL OR kind = ?2)
               AND (?3 IS NULL OR id < ?3)
             ORDER BY id DESC LIMIT ?4"
        )))
        .bind(subject)
        .bind(kind.map(Kind::as_str))
        .bind(before)
        .bind(i64::from(limit.clamp(1, 201)))
        .fetch_all(&self.pool)
        .await?;
        Ok(rows.iter().map(view).collect())
    }

    /// A short-lived download for the owner (always an attachment, unless
    /// a raster image).
    pub async fn download(
        &self,
        id: &str,
        scope: Scope<'_>,
        now: DateTime<Utc>,
    ) -> Result<PresignedRequest, StorageError> {
        let r = self.row(id, scope).await?;
        if r.7 != "ready" {
            return Err(StorageError::NotFound);
        }
        self.presign_download(&r, now)
    }

    fn presign_download(
        &self,
        r: &ObjectRow,
        now: DateTime<Utc>,
    ) -> Result<PresignedRequest, StorageError> {
        let disposition = if content::inline_safe(&r.5) {
            Disposition::Inline
        } else {
            Disposition::Attachment
        };
        Ok(self.blob.presign_get(
            &BlobKey::parse(&r.3)?,
            &r.4,
            content::served_type(&r.5),
            disposition,
            now,
            Duration::minutes(GET_URL_MINUTES),
        )?)
    }

    pub async fn delete(&self, ctx: &Ctx, id: &str, scope: Scope<'_>) -> Result<(), StorageError> {
        let r = self.row(id, scope).await?;
        if r.7 == "uploading" {
            return self.abort_row(ctx, id, &r.3, "storage.aborted").await;
        }
        self.remove_ready(ctx, id, &r.3, "storage.deleted").await
    }

    async fn remove_ready(
        &self,
        ctx: &Ctx,
        id: &str,
        key: &str,
        event: &str,
    ) -> Result<(), StorageError> {
        let variants: Vec<String> =
            sqlx::query_scalar("SELECT blob_key FROM storage_variant WHERE object_id = ?")
                .bind(id)
                .fetch_all(&self.pool)
                .await?;
        for v in variants {
            self.blob.delete(&BlobKey::parse(&v)?).await?;
        }
        self.blob.delete(&BlobKey::parse(key)?).await?;
        sqlx::query("DELETE FROM storage_variant WHERE object_id = ?")
            .bind(id)
            .execute(&self.pool)
            .await?;
        self.mark_deleted(ctx, id, event).await
    }

    // ---- share links ------------------------------------------------------

    /// A public link to a ready file. Returns the view and the token, which
    /// is shown once (only its hash is stored).
    pub async fn create_share(
        &self,
        ctx: &Ctx,
        id: &str,
        scope: Scope<'_>,
        expires_in_hours: u32,
        max_downloads: Option<u32>,
    ) -> Result<(ShareView, String), StorageError> {
        if ctx.actor.kind == ActorKind::Agent {
            return Err(StorageError::Forbidden);
        }
        let r = self.row(id, scope).await?;
        if r.7 != "ready" {
            return Err(StorageError::Invalid("the file is not uploaded yet".into()));
        }
        if expires_in_hours == 0 || i64::from(expires_in_hours) > MAX_SHARE_DAYS * 24 {
            return Err(StorageError::Invalid(format!(
                "a link lasts 1 hour to {MAX_SHARE_DAYS} days"
            )));
        }
        if max_downloads == Some(0) {
            return Err(StorageError::Invalid(
                "the download limit must be at least 1".into(),
            ));
        }
        let mut raw = [0u8; 32];
        rand::rng().fill_bytes(&mut raw);
        let token = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(raw);
        let now = ctx.clock.now();
        let share_id = ctx.ids.new_id();
        let expires_at = to_db(now + Duration::hours(i64::from(expires_in_hours)));
        let mut tx = self.pool.begin_with("BEGIN IMMEDIATE").await?;
        sqlx::query(
            "INSERT INTO storage_share (id, object_id, token_hash, created_at, expires_at,
                                        max_downloads)
             VALUES (?, ?, ?, ?, ?, ?)",
        )
        .bind(&share_id)
        .bind(id)
        .bind(token_hash(&token))
        .bind(to_db(now))
        .bind(&expires_at)
        .bind(max_downloads.map(i64::from))
        .execute(&mut *tx)
        .await?;
        log(
            &mut tx,
            ctx,
            "storage.shared",
            id,
            json!({ "share": share_id, "expires_at": expires_at, "max_downloads": max_downloads }),
        )
        .await?;
        tx.commit().await?;
        let s = self.shares(id, Scope::All).await?;
        let v = s
            .into_iter()
            .find(|s| s.id == share_id)
            .ok_or(StorageError::NotFound)?;
        Ok((v, token))
    }

    pub async fn shares(&self, id: &str, scope: Scope<'_>) -> Result<Vec<ShareView>, StorageError> {
        self.row(id, scope).await?;
        let rows: Vec<ShareRow> = sqlx::query_as(
            "SELECT id, object_id, created_at, expires_at, max_downloads, downloads, revoked_at
                 FROM storage_share WHERE object_id = ? ORDER BY created_at DESC",
        )
        .bind(id)
        .fetch_all(&self.pool)
        .await?;
        Ok(rows
            .into_iter()
            .map(|r| ShareView {
                id: r.0,
                object_id: r.1,
                created_at: r.2,
                expires_at: r.3,
                max_downloads: r.4.map(|v| v as u32),
                downloads: r.5 as u32,
                revoked: r.6.is_some(),
            })
            .collect())
    }

    pub async fn revoke_share(
        &self,
        ctx: &Ctx,
        share_id: &str,
        scope: Scope<'_>,
    ) -> Result<(), StorageError> {
        let object: Option<String> =
            sqlx::query_scalar("SELECT object_id FROM storage_share WHERE id = ?")
                .bind(share_id)
                .fetch_optional(&self.pool)
                .await?;
        let object = object.ok_or(StorageError::NotFound)?;
        self.row(&object, scope).await?;
        let mut tx = self.pool.begin_with("BEGIN IMMEDIATE").await?;
        sqlx::query("UPDATE storage_share SET revoked_at = COALESCE(revoked_at, ?) WHERE id = ?")
            .bind(to_db(ctx.clock.now()))
            .bind(share_id)
            .execute(&mut *tx)
            .await?;
        log(
            &mut tx,
            ctx,
            "storage.unshared",
            &object,
            json!({ "share": share_id }),
        )
        .await?;
        tx.commit().await?;
        Ok(())
    }

    /// Spends one download of a share link and returns where to send the
    /// visitor. The count is taken atomically, so a link limited to N
    /// downloads hands out at most N URLs, however many arrive at once.
    /// Each use is metered (`gb_downloaded`); a prepaid wallet without funds
    /// refuses it, and the download is given back.
    pub async fn redeem_share(
        &self,
        token: &str,
        clock: &dyn Clock,
    ) -> Result<(FileView, PresignedRequest), StorageError> {
        if token.is_empty() || token.len() > 100 {
            return Err(StorageError::LinkGone);
        }
        let now = clock.now();
        let hash = token_hash(token);
        let mut tx = self.pool.begin_with("BEGIN IMMEDIATE").await?;
        let spent: Option<(String, String, i64)> = sqlx::query_as(
            "UPDATE storage_share SET downloads = downloads + 1
             WHERE token_hash = ? AND revoked_at IS NULL AND expires_at > ?
               AND (max_downloads IS NULL OR downloads < max_downloads)
             RETURNING id, object_id, downloads",
        )
        .bind(&hash)
        .bind(to_db(now))
        .fetch_optional(&mut *tx)
        .await?;
        let Some((share_id, object_id, n)) = spent else {
            return Err(StorageError::LinkGone);
        };
        let r: Option<ObjectRow> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
            "SELECT {OBJECT_COLS} FROM storage_object WHERE id = ? AND state = 'ready'"
        )))
        .bind(&object_id)
        .fetch_optional(&mut *tx)
        .await?;
        let Some(r) = r else {
            return Err(StorageError::LinkGone);
        };
        tx.commit().await?;
        let size = r.6.unwrap_or(0) as u64;
        let sys = Ctx {
            lang: None,
            actor: Actor::system(),
            clock: Arc::new(crate::clock::FixedClock(now)),
            ids: Arc::new(UuidV7),
            cause: Some(format!("storage.share:{share_id}")),
        };
        let w = WalletCtx::new(&self.pool, &sys);
        let price = self
            .prices()
            .await?
            .unit_charge(CAPABILITY, UNIT_DOWNLOAD, gb(size));
        let metered = async {
            let h = wallet::hold(
                &w,
                CAPABILITY,
                &format!("storage:download:{share_id}:{n}"),
                price,
            )
            .await?;
            wallet::capture(&w, h, price, UNIT_DOWNLOAD, gb(size), self.blob.id()).await
        };
        if let Err(e) = metered.await {
            sqlx::query(
                "UPDATE storage_share SET downloads = downloads - 1 WHERE id = ? AND downloads > 0",
            )
            .bind(&share_id)
            .execute(&self.pool)
            .await?;
            return Err(e.into());
        }
        let url = self.presign_download(&r, now)?;
        Ok((view(&r), url))
    }

    // ---- media ------------------------------------------------------------

    /// A published file that is not a picture is what it says it is, and a
    /// video says nothing of where it was recorded.
    async fn check_public_file(&self, key: &BlobKey, ct: &str) -> Result<(), StorageError> {
        let bytes = self
            .blob
            .get(key, media::MAX_SOURCE_BYTES)
            .await
            .map_err(|e| match e {
                BlobError::Invalid(_) => StorageError::TooLarge {
                    max: media::MAX_SOURCE_BYTES,
                },
                e => e.into(),
            })?;
        public_file(&bytes, ct)
    }

    /// The public door for a published file that is not a picture: a
    /// short-lived URL for the file itself, a document as a download, a
    /// video or a sound to play in place. Only ready `media` objects of
    /// [`content::FILE_TYPES`]: a private file can never be reached here,
    /// and a picture keeps its own door ([`Self::media_url`]).
    pub async fn file_url(
        &self,
        id: &str,
        now: DateTime<Utc>,
    ) -> Result<PresignedRequest, StorageError> {
        let (key, name, ct) = self.public_file_row(id).await?;
        let disposition = if content::playable(&ct) {
            Disposition::Inline
        } else {
            Disposition::Attachment
        };
        Ok(self.blob.presign_get(
            &BlobKey::parse(&key)?,
            &name,
            &ct,
            disposition,
            now,
            Duration::minutes(GET_URL_MINUTES),
        )?)
    }

    /// `(content type, size)` of a published file, for the page that offers it.
    pub async fn file_facts(&self, id: &str) -> Result<(String, u64), StorageError> {
        let row: Option<(String, Option<i64>)> = sqlx::query_as(
            "SELECT content_type, size_bytes FROM storage_object
             WHERE id = ? AND kind = 'media' AND state = 'ready'",
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await?;
        match row {
            Some((ct, size)) if content::FILE_TYPES.contains(&ct.as_str()) => {
                Ok((ct, size.unwrap_or(0) as u64))
            }
            _ => Err(StorageError::NotFound),
        }
    }

    async fn public_file_row(&self, id: &str) -> Result<(String, String, String), StorageError> {
        let row: Option<(String, String, String)> = sqlx::query_as(
            "SELECT blob_key, filename, content_type FROM storage_object
             WHERE id = ? AND kind = 'media' AND state = 'ready'",
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await?;
        row.filter(|r| content::FILE_TYPES.contains(&r.2.as_str()))
            .ok_or(StorageError::NotFound)
    }

    async fn make_variants(&self, id: &str, key: &BlobKey, ct: &str) -> Result<(), StorageError> {
        let bytes = self
            .blob
            .get(key, media::MAX_SOURCE_BYTES)
            .await
            .map_err(|e| match e {
                BlobError::Invalid(_) => StorageError::TooLarge {
                    max: media::MAX_SOURCE_BYTES,
                },
                e => e.into(),
            })?;
        let ct = ct.to_owned();
        let vs = tokio::task::spawn_blocking(move || media::variants(bytes, &ct))
            .await
            .map_err(|e| StorageError::Other(e.into()))?
            .map_err(|e| StorageError::Invalid(e.to_string()))?;
        for v in vs {
            let vkey = BlobKey::variant(id, &v.name)?;
            let size = v.bytes.len() as i64;
            self.blob.put(&vkey, v.bytes, v.content_type).await?;
            sqlx::query(
                "INSERT OR REPLACE INTO storage_variant
                   (object_id, name, blob_key, width, height, size_bytes, content_type)
                 VALUES (?, ?, ?, ?, ?, ?, ?)",
            )
            .bind(id)
            .bind(&v.name)
            .bind(vkey.as_str())
            .bind(v.width)
            .bind(v.height)
            .bind(size)
            .bind(v.content_type)
            .execute(&self.pool)
            .await?;
        }
        Ok(())
    }

    /// The variants of a ready media object, `(name, width)`.
    pub async fn variants(&self, id: &str) -> Result<Vec<(String, u32)>, StorageError> {
        Ok(self
            .variant_rows(id, true)
            .await?
            .into_iter()
            .map(|(n, w, _)| (n, w))
            .collect())
    }

    /// `(name, width, content_type)` of a ready object's variants; only
    /// `media` ones when `media_only`.
    async fn variant_rows(
        &self,
        id: &str,
        media_only: bool,
    ) -> Result<Vec<(String, u32, String)>, StorageError> {
        let rows: Vec<(String, i64, String)> = sqlx::query_as(
            "SELECT v.name, v.width, v.content_type FROM storage_variant v
             JOIN storage_object o ON o.id = v.object_id
             WHERE v.object_id = ? AND o.state = 'ready' AND (o.kind = 'media' OR NOT ?)",
        )
        .bind(id)
        .bind(media_only)
        .fetch_all(&self.pool)
        .await?;
        Ok(rows.into_iter().map(|(n, w, c)| (n, w as u32, c)).collect())
    }

    /// A short-lived inline URL for the variant of `id` closest to `width`.
    fn variant_url(
        &self,
        id: &str,
        rows: &[(String, u32, String)],
        width: u32,
        now: DateTime<Utc>,
    ) -> Result<PresignedRequest, StorageError> {
        let names: Vec<(String, u32)> = rows.iter().map(|(n, w, _)| (n.clone(), *w)).collect();
        let name = media::pick(&names, width).ok_or(StorageError::NotFound)?;
        let ct = rows
            .iter()
            .find(|(n, _, _)| n == name)
            .map(|(_, _, c)| c.as_str())
            .unwrap_or("image/webp");
        Ok(self.blob.presign_get(
            &BlobKey::variant(id, name)?,
            name,
            content::served_type(ct),
            Disposition::Inline,
            now,
            Duration::minutes(GET_URL_MINUTES),
        )?)
    }

    /// Public site media: a short-lived inline URL for the variant closest
    /// to `width`. Only `media` objects are served this way, so private
    /// files can never be reached (their preview sizes included).
    pub async fn media_url(
        &self,
        id: &str,
        width: u32,
        now: DateTime<Utc>,
    ) -> Result<PresignedRequest, StorageError> {
        let rows = self.variant_rows(id, true).await?;
        self.variant_url(id, &rows, width, now)
    }

    /// The owner's preview of an image (any kind), for the Files screen: a
    /// short-lived inline URL for the variant closest to `width`. An image
    /// stored before previews existed gets its sizes made on first view;
    /// anything that is not a decodable image is `NotFound` (a type icon).
    pub async fn preview_url(
        &self,
        id: &str,
        scope: Scope<'_>,
        width: u32,
        now: DateTime<Utc>,
    ) -> Result<PresignedRequest, StorageError> {
        let r = self.row(id, scope).await?;
        if r.7 != "ready" || !content::IMAGE_TYPES.contains(&r.5.as_str()) {
            return Err(StorageError::NotFound);
        }
        let mut rows = self.variant_rows(id, false).await?;
        if rows.is_empty() {
            if r.6.unwrap_or(0) as u64 > media::MAX_SOURCE_BYTES {
                return Err(StorageError::NotFound);
            }
            self.make_variants(id, &BlobKey::parse(&r.3)?, &r.5)
                .await
                .map_err(|_| StorageError::NotFound)?;
            rows = self.variant_rows(id, false).await?;
        }
        self.variant_url(id, &rows, width, now)
    }

    // ---- retention ----------------------------------------------------------

    /// Deletes files past `expires_at` (bytes, variants, links), aborts
    /// uploads unfinished after [`UPLOAD_HOURS`], and drops the rows of
    /// files and links gone for [`TOMBSTONE_DAYS`]. Failures on one file are
    /// logged and retried at the next sweep.
    pub async fn sweep(&self, clock: Arc<dyn Clock>) -> Result<SweepReport, StorageError> {
        let now = clock.now();
        let ctx = Ctx {
            lang: None,
            actor: Actor::system(),
            clock,
            ids: Arc::new(UuidV7),
            cause: Some("retention".to_owned()),
        };
        let mut report = SweepReport::default();
        let expired: Vec<(String, String)> = sqlx::query_as(
            "SELECT id, blob_key FROM storage_object
             WHERE state = 'ready' AND expires_at IS NOT NULL AND expires_at <= ?",
        )
        .bind(to_db(now))
        .fetch_all(&self.pool)
        .await?;
        for (id, key) in expired {
            match self.remove_ready(&ctx, &id, &key, "storage.expired").await {
                Ok(()) => report.expired_files += 1,
                Err(e) => tracing::warn!("storage sweep: file {id}: {e}"),
            }
        }
        let stale: Vec<(String, String)> = sqlx::query_as(
            "SELECT id, blob_key FROM storage_object WHERE state = 'uploading' AND created_at <= ?",
        )
        .bind(to_db(now - Duration::hours(UPLOAD_HOURS)))
        .fetch_all(&self.pool)
        .await?;
        for (id, key) in stale {
            match self.abort_row(&ctx, &id, &key, "storage.abandoned").await {
                Ok(()) => report.abandoned_uploads += 1,
                Err(e) => tracing::warn!("storage sweep: upload {id}: {e}"),
            }
        }
        let cutoff = to_db(now - Duration::days(TOMBSTONE_DAYS));
        let mut tx = self.pool.begin().await?;
        let shares = sqlx::query(
            "DELETE FROM storage_share WHERE expires_at <= ?1 OR revoked_at <= ?1
               OR object_id IN (SELECT id FROM storage_object WHERE state = 'deleted' AND deleted_at <= ?1)",
        )
        .bind(&cutoff)
        .execute(&mut *tx)
        .await?
        .rows_affected();
        let objects = sqlx::query(
            "DELETE FROM storage_object WHERE state = 'deleted' AND deleted_at <= ?
               AND id NOT IN (SELECT object_id FROM storage_share)",
        )
        .bind(&cutoff)
        .execute(&mut *tx)
        .await?
        .rows_affected();
        tx.commit().await?;
        report.tombstones = shares + objects;
        Ok(report)
    }
}

fn system_ctx(ctx: &Ctx) -> Ctx {
    Ctx {
        lang: None,
        actor: Actor::system(),
        clock: ctx.clock.clone(),
        ids: ctx.ids.clone(),
        cause: Some(format!("storage:{}", ctx.actor.sub)),
    }
}

async fn log(
    tx: &mut SqliteConnection,
    ctx: &Ctx,
    event: &str,
    entity_id: &str,
    after: serde_json::Value,
) -> Result<(), StorageError> {
    eventlog::append(
        tx,
        ctx,
        Some(event),
        NewEvent {
            entity_type: "storage_object",
            entity_id,
            event,
            before: None,
            after: Some(after),
            changed: None,
        },
    )
    .await?;
    Ok(())
}
