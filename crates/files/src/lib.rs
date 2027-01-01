//! File storage (#90): uploads straight to the blob store, per-subject
//! quotas, share links, retention and image variants, metered through the
//! wallet. An engine capability (FD-24): first consumers are a file-transfer
//! site and site media.
//!
//! - [`blob`]: the seam ([`BlobStore`]) and safe object keys;
//!   `karb-provider-disk` is the on-prem adapter, `karb-provider-s3` the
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

pub use karb_core::storage::{
    Backend, BlobError, BlobKey, BlobStore, CompletedPart, Disposition, PresignedRequest, S3Config,
    StorageConfig, blob, content,
};
pub use karb_media as media;

mod address;
mod caller;
mod shelf;
mod store;
mod upload;

pub use address::{Files, OWN};
pub use caller::{Caller, KeepError, MEMBER_LIMITS, MemberLimits, Sees, SubjectRefused};
pub use karb_core::capability::files::FilesRefused;
pub use shelf::SiteShelf;
pub use upload::{BodyError, MemberTurn, MemberTurns, UploadTimeouts, read_body};

use chrono::{DateTime, Duration, Utc};
use karb_core::capability::Picture;
use karb_core::clock::Clock;
use karb_core::eventlog::{self, NewEvent};
use karb_core::ids::UuidV7;
use karb_core::sdk::{Actor, ActorKind, Ctx, Secret, json, to_db};
use karb_core::wallet::{self, HoldId, PriceList, WalletCtx, WalletError};
use serde::Serialize;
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
/// The longest edge of a picture a model is sent.
pub const PICTURE_EDGE: u32 = 1280;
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

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    #[default]
    File,
    Media,
}

impl std::str::FromStr for Kind {
    type Err = ();

    fn from_str(s: &str) -> Result<Kind, ()> {
        let of = |kind: &Kind| kind.as_str() == s;
        [Kind::File, Kind::Media].into_iter().find(of).ok_or(())
    }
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

/// The subject of the files a person uploads in their assistant chats:
/// `chat:<user id>`. Who sees them is the server's rule.
pub const CHAT_SUBJECT: &str = "chat:";

/// A subject id is opaque but bounded: 1..=128 of `[A-Za-z0-9._:-]`.
pub fn valid_subject(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 128
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b':' | b'-'))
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

    /// The same store, with `bytes` as the quota of a subject that has none set.
    pub fn with_quota(&self, bytes: u64) -> Storage {
        let mut storage = self.clone();
        storage.limits.default_quota_bytes = bytes;
        storage
    }

    // ---- quota ----------------------------------------------------------

    async fn quota_on(
        &self,
        conn: &mut SqliteConnection,
        subject: &str,
        now: DateTime<Utc>,
    ) -> Result<Quota, StorageError> {
        let max: Option<i64> = sqlx::query_scalar(store::quota::LIMIT)
            .bind(subject)
            .fetch_optional(&mut *conn)
            .await?;
        let (used, reserved): (i64, i64) = sqlx::query_as(store::object::ROOM_TAKEN)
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
            ActorKind::Human => ctx.actor.can(QUOTA_PERMISSION),
            ActorKind::Agent | ActorKind::Visitor => false,
        };
        if !allowed {
            return Err(StorageError::Forbidden);
        }
        if !valid_subject(subject) || max_bytes > i64::MAX as u64 {
            return Err(StorageError::Invalid("bad subject or size".into()));
        }
        let now = to_db(ctx.clock.now());
        let mut tx = karb_core::db::begin_write_in(&self.pool).await?;
        sqlx::query(store::quota::SET)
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
        if req.kind == Kind::Media && !content::IMAGE_TYPES.contains(&content_type.as_str()) {
            return Err(StorageError::Invalid(
                "media must be a JPEG, PNG, WebP or GIF image".into(),
            ));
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
        let mut tx = karb_core::db::begin_write_in(&self.pool).await?;
        let q = self.quota_on(&mut tx, &req.subject_id, now).await?;
        if req.size_bytes > q.available() {
            return Err(StorageError::QuotaExceeded {
                needed: req.size_bytes,
                available: q.available(),
            });
        }
        sqlx::query(store::object::START)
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
        sqlx::query(store::object::UPLOAD_IS)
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

    /// Bytes the site holds, over every subject and kind: ready files plus the
    /// declared size of recent unfinished uploads. One scan of the table.
    pub async fn bytes_held(&self, now: DateTime<Utc>) -> Result<u64, sqlx::Error> {
        let since = to_db(now - Duration::hours(UPLOAD_HOURS));
        let used: i64 = sqlx::query_scalar(store::object::BYTES_HELD)
            .bind(since)
            .fetch_one(&self.pool)
            .await?;
        Ok(used.max(0) as u64)
    }

    /// How many files `subject` has, unfinished uploads included.
    pub async fn count_of(&self, subject: &str) -> Result<u64, sqlx::Error> {
        let kept: i64 = sqlx::query_scalar(store::object::COUNT_OF)
            .bind(subject)
            .fetch_one(&self.pool)
            .await?;
        Ok(kept as u64)
    }

    /// The ids of `subject`'s files, unfinished uploads included.
    pub async fn ids_of(&self, subject: &str) -> Result<Vec<String>, sqlx::Error> {
        sqlx::query_scalar(store::object::IDS_OF)
            .bind(subject)
            .fetch_all(&self.pool)
            .await
    }

    /// Drops a row that never got an upload started.
    async fn forget(&self, id: &str) -> Result<(), StorageError> {
        sqlx::query(store::object::FORGET)
            .bind(id)
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    async fn row(&self, id: &str, scope: Scope<'_>) -> Result<ObjectRow, StorageError> {
        let r: Option<ObjectRow> = sqlx::query_as(store::object::BY_ID)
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

    /// Joins the parts, then confirms the real size: any other than declared
    /// (the quota reservation) deletes the object and fails. Charges the
    /// wallet hold for the real size. Media also gets its variants.
    pub async fn complete_upload(
        &self,
        ctx: &Ctx,
        id: &str,
        scope: Scope<'_>,
        parts: &[CompletedPart],
    ) -> Result<FileView, StorageError> {
        let done = self.complete(ctx, id, scope, parts).await;
        if done.is_err() {
            self.clear_deleted(id).await;
        }
        done
    }

    async fn complete(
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
        let (declared, upload_id, hold_id): (i64, Option<String>, Option<i64>) =
            sqlx::query_as(store::object::UPLOAD)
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
        if size != declared as u64 {
            let than = if size > declared as u64 {
                "larger"
            } else {
                "smaller"
            };
            let why = format!("the uploaded file is {than} than declared");
            let why = StorageError::Invalid(why);
            return self.reject(ctx, id, hold_id, why).await;
        }
        if r.2 == "media"
            && let Err(e) = self.make_variants(id, &key, &r.5).await
        {
            return self.reject(ctx, id, hold_id, e).await;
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
        match self.mark_ready(ctx, id, size).await {
            Ok(()) => self.charge_upload(ctx, id, hold_id, size).await,
            // Finished by another meanwhile: it counted and charged the file.
            // One deleted meanwhile is not found below.
            Err(StorageError::NotFound) => {}
            Err(e) => return Err(e),
        }
        self.get(id, Scope::All).await
    }

    /// Refuses an upload that is still open; its bytes go with the error
    /// ([`Self::complete_upload`]). One that another finished meanwhile is a
    /// file, and stays.
    async fn reject(
        &self,
        ctx: &Ctx,
        id: &str,
        hold_id: Option<i64>,
        why: StorageError,
    ) -> Result<FileView, StorageError> {
        let open = Some("uploading");
        if !self.mark_from(open, ctx, id, "storage.rejected").await? {
            return self.get(id, Scope::All).await;
        }
        self.release_hold(ctx, hold_id).await;
        Err(why)
    }

    /// Bytes that came after their row was deleted go too, best effort.
    async fn clear_deleted(&self, id: &str) {
        let clear = async {
            let state: Option<String> = sqlx::query_scalar(store::object::STATE)
                .bind(id)
                .fetch_optional(&self.pool)
                .await?;
            if state.as_deref() == Some("deleted") {
                self.drop_bytes(id, &BlobKey::object(id)?).await?;
            }
            Ok::<(), StorageError>(())
        };
        if let Err(e) = clear.await {
            tracing::warn!("storage: clearing deleted upload {id} failed: {e}");
        }
    }

    /// Removes a file's bytes, and the sizes made of it.
    async fn drop_bytes(&self, id: &str, key: &BlobKey) -> Result<(), StorageError> {
        let variants: Vec<String> = sqlx::query_scalar(store::variant::KEYS)
            .bind(id)
            .fetch_all(&self.pool)
            .await?;
        for v in variants {
            self.blob.delete(&BlobKey::parse(&v)?).await?;
        }
        self.blob.delete(key).await?;
        sqlx::query(store::variant::REMOVE)
            .bind(id)
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    /// `NotFound`: the upload is no longer open.
    async fn mark_ready(&self, ctx: &Ctx, id: &str, size: u64) -> Result<(), StorageError> {
        let mut tx = karb_core::db::begin_write_in(&self.pool).await?;
        let (kind, ct): (String, String) = sqlx::query_as(store::object::KIND)
            .bind(id)
            .fetch_one(&mut *tx)
            .await?;
        let made = sqlx::query(store::object::READY)
            .bind(size as i64)
            .bind(size as i64)
            .bind(to_db(ctx.clock.now()))
            .bind(id)
            .execute(&mut *tx)
            .await?;
        if made.rows_affected() == 0 {
            return Err(StorageError::NotFound);
        }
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
        self.mark_from(None, ctx, id, event).await?;
        Ok(())
    }

    /// Marks a file deleted, with its event; false: it is not in state `from`.
    async fn mark_from(
        &self,
        from: Option<&str>,
        ctx: &Ctx,
        id: &str,
        event: &str,
    ) -> Result<bool, StorageError> {
        let mut tx = karb_core::db::begin_write_in(&self.pool).await?;
        let marked = sqlx::query(store::object::DELETED)
            .bind(to_db(ctx.clock.now()))
            .bind(id)
            .bind(from)
            .execute(&mut *tx)
            .await?;
        if marked.rows_affected() == 0 {
            return Ok(false);
        }
        sqlx::query(store::share::CLOSE_ALL)
            .bind(to_db(ctx.clock.now()))
            .bind(id)
            .execute(&mut *tx)
            .await?;
        log(&mut tx, ctx, event, id, json!({})).await?;
        tx.commit().await?;
        Ok(true)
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
            sqlx::query_as(store::object::OPEN)
                .bind(id)
                .fetch_one(&self.pool)
                .await?;
        let key = BlobKey::parse(key)?;
        if let Some(u) = upload_id.filter(|u| !u.is_empty()) {
            self.blob.abort_multipart(&key, &u).await?;
        }
        self.drop_bytes(id, &key).await?; // a small upload has no id, only the object
        self.mark_deleted(ctx, id, event).await?;
        self.clear_deleted(id).await; // what arrived between the two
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
        if kind == Kind::Media && !is_image {
            return Err(StorageError::Invalid(
                "media must be a JPEG, PNG, WebP or GIF image".into(),
            ));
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
        let mut tx = karb_core::db::begin_write_in(&self.pool).await?;
        let q = self.quota_on(&mut tx, subject, now).await?;
        if size > q.available() {
            return Err(StorageError::QuotaExceeded {
                needed: size,
                available: q.available(),
            });
        }
        // Reserved as an upload while the bytes are written.
        sqlx::query(store::object::PUT)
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
            if kind == Kind::Media {
                self.make_variants(&id, &key, &ct).await?;
            }
            // A file that can't be said to be there is taken back as well.
            self.mark_ready(ctx, &id, size).await
        };
        if let Err(e) = stored.await {
            let _ = self.drop_bytes(&id, &key).await;
            self.mark_deleted(ctx, &id, "storage.aborted").await?;
            self.release_hold(ctx, Some(hold.0)).await;
            return Err(e);
        }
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

    /// A stored image as a model may be shown it: a copy re-encoded at
    /// [`PICTURE_EDGE`], never the original, so nothing hidden in the file
    /// (its location) leaves.
    pub async fn picture(&self, id: &str, scope: Scope<'_>) -> Result<Picture, StorageError> {
        let (file, bytes) = self.read(id, scope, media::MAX_SOURCE_BYTES).await?;
        let ct = file.content_type;
        if !content::IMAGE_TYPES.contains(&ct.as_str()) {
            return Err(StorageError::Invalid(
                "only a JPEG, PNG, WebP or GIF image can be attached".into(),
            ));
        }
        let (content_type, bytes) =
            tokio::task::spawn_blocking(move || media::shrink(bytes, &ct, PICTURE_EDGE))
                .await
                .map_err(|e| StorageError::Other(e.into()))?
                .map_err(|e| StorageError::Invalid(e.to_string()))?;
        Ok(Picture {
            file: file.id,
            content_type: content_type.to_owned(),
            bytes,
        })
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
        let rows: Vec<ObjectRow> = sqlx::query_as(store::object::PAGE)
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
        self.drop_bytes(id, &BlobKey::parse(key)?).await?;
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
        let secret = Secret::generate();
        let now = ctx.clock.now();
        let share_id = ctx.ids.new_id();
        let expires_at = to_db(now + Duration::hours(i64::from(expires_in_hours)));
        let mut tx = karb_core::db::begin_write_in(&self.pool).await?;
        sqlx::query(store::share::CREATE)
            .bind(&share_id)
            .bind(id)
            .bind(&secret.hash)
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
        Ok((v, secret.text))
    }

    pub async fn shares(&self, id: &str, scope: Scope<'_>) -> Result<Vec<ShareView>, StorageError> {
        self.row(id, scope).await?;
        let rows: Vec<ShareRow> = sqlx::query_as(store::share::OF_FILE)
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
        let object: Option<String> = sqlx::query_scalar(store::share::FILE)
            .bind(share_id)
            .fetch_optional(&self.pool)
            .await?;
        let object = object.ok_or(StorageError::NotFound)?;
        self.row(&object, scope).await?;
        let mut tx = karb_core::db::begin_write_in(&self.pool).await?;
        sqlx::query(store::share::CLOSE)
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
        ctx: &Ctx,
        token: &str,
    ) -> Result<(FileView, PresignedRequest), StorageError> {
        if token.is_empty() || token.len() > 100 {
            return Err(StorageError::LinkGone);
        }
        let now = ctx.clock.now();
        let hash = Secret::hash_of(token);
        let mut tx = karb_core::db::begin_write_in(&self.pool).await?;
        let spent: Option<(String, String, i64)> = sqlx::query_as(store::share::SPEND)
            .bind(&hash)
            .bind(to_db(now))
            .fetch_optional(&mut *tx)
            .await?;
        let Some((share_id, object_id, n)) = spent else {
            return Err(StorageError::LinkGone);
        };
        let r: Option<ObjectRow> = sqlx::query_as(store::object::READY_BY_ID)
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
            actor: Actor::job(&[]),
            clock: ctx.clock.clone(),
            ids: ctx.ids.clone(),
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
            sqlx::query(store::share::GIVE_BACK)
                .bind(&share_id)
                .execute(&self.pool)
                .await?;
            return Err(e.into());
        }
        let url = self.presign_download(&r, now)?;
        Ok((view(&r), url))
    }

    // ---- media ------------------------------------------------------------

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
            sqlx::query(store::variant::KEEP)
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
        let rows: Vec<(String, i64, String)> = sqlx::query_as(store::variant::OF_PICTURE)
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
    /// logged and retried at the next sweep; when of the expired files or of
    /// the unfinished uploads none went, the rest is done and the sweep fails.
    pub async fn sweep(&self, clock: Arc<dyn Clock>) -> Result<SweepReport, StorageError> {
        let now = clock.now();
        let ctx = Ctx {
            lang: None,
            actor: Actor::job(&[]),
            clock,
            ids: Arc::new(UuidV7),
            cause: Some("retention".to_owned()),
        };
        let mut report = SweepReport::default();
        let expired: Vec<(String, String)> = sqlx::query_as(store::object::EXPIRED)
            .bind(to_db(now))
            .fetch_all(&self.pool)
            .await?;
        let due = expired.len();
        for (id, key) in expired {
            match self.remove_ready(&ctx, &id, &key, "storage.expired").await {
                Ok(()) => report.expired_files += 1,
                Err(e) => tracing::warn!("storage sweep: file {id}: {e}"),
            }
        }
        let old = to_db(now - Duration::hours(UPLOAD_HOURS));
        // A sweep was cut off at these: they are open uploads again.
        let taken: Vec<String> = sqlx::query_scalar(store::object::TAKEN)
            .bind(to_db(now - Duration::hours(1)))
            .fetch_all(&self.pool)
            .await?;
        for id in taken {
            self.take(&id, false, now, &old).await?;
        }
        let stale: Vec<(String, String)> = sqlx::query_as(store::object::STALE)
            .bind(&old)
            .fetch_all(&self.pool)
            .await?;
        let mut unfinished = stale.len();
        for (id, key) in stale {
            // Finished since the question was asked: then it stays.
            if !self.take(&id, true, now, &old).await? {
                unfinished -= 1;
                continue;
            }
            match self.abort_row(&ctx, &id, &key, "storage.abandoned").await {
                Ok(()) => report.abandoned_uploads += 1,
                Err(e) => {
                    tracing::warn!("storage sweep: upload {id}: {e}");
                    self.take(&id, false, now, &old).await?;
                }
            }
        }
        let cutoff = to_db(now - Duration::days(TOMBSTONE_DAYS));
        let mut tx = karb_core::db::begin_write_in(&self.pool).await?;
        let shares = sqlx::query(store::share::SWEEP)
            .bind(&cutoff)
            .execute(&mut *tx)
            .await?
            .rows_affected();
        let objects = sqlx::query(store::object::SWEEP)
            .bind(&cutoff)
            .execute(&mut *tx)
            .await?
            .rows_affected();
        tx.commit().await?;
        report.tombstones = shares + objects;
        for (what, due, went) in [
            ("expired files", due, report.expired_files),
            ("unfinished uploads", unfinished, report.abandoned_uploads),
        ] {
            if due > 0 && went == 0 {
                let e = anyhow::anyhow!("not one of {due} {what} could be removed");
                return Err(StorageError::Other(e));
            }
        }
        Ok(report)
    }
}

/// Deletes a file; one that is already gone is what was wanted.
pub async fn delete_if_there(
    storage: &Storage,
    ctx: &Ctx,
    id: &str,
    scope: Scope<'_>,
) -> Result<(), StorageError> {
    match storage.delete(ctx, id, scope).await {
        Err(StorageError::NotFound | StorageError::Blob(BlobError::NotFound)) => Ok(()),
        done => done,
    }
}

impl Storage {
    /// Takes an open upload older than `old` for the sweep, or gives it back.
    /// One write: whoever finishes the upload comes before it or finds it gone.
    /// False when it isn't there to take.
    async fn take(
        &self,
        id: &str,
        take: bool,
        now: DateTime<Utc>,
        old: &str,
    ) -> Result<bool, StorageError> {
        let (from, to) = if take {
            ("uploading", "deleted")
        } else {
            ("deleted", "uploading")
        };
        let done = sqlx::query(store::object::TAKE)
            .bind(to)
            .bind(take.then(|| to_db(now)))
            .bind(id)
            .bind(from)
            .bind(old)
            .execute(&self.pool)
            .await?;
        Ok(done.rows_affected() > 0)
    }
}

fn system_ctx(ctx: &Ctx) -> Ctx {
    Ctx {
        lang: None,
        actor: Actor::job(&[]),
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
