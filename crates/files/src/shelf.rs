//! The site's files as the kernel lends them to a module's command, and the
//! words a refusal is answered with.

use crate::{BlobError, Kind, SITE_SUBJECT, Scope, Storage, StorageError};
use karb_core::capability::files::{FilesRefused, KeptFile, SiteFiles};
use karb_core::ctx::Ctx;

/// Files of the subject `site`, within `cap` bytes for the whole site (0 = no
/// cap).
pub struct SiteShelf {
    pub storage: Storage,
    pub cap: u64,
}

fn site_full() -> FilesRefused {
    said(
        507,
        "storage.site_full",
        "this site has no room for more files; free some space or ask the owner",
    )
}

impl Storage {
    /// Refuses when `incoming` more bytes would pass the site's `cap`.
    pub async fn ask_room(
        &self,
        cap: u64,
        incoming: u64,
        now: chrono::DateTime<chrono::Utc>,
    ) -> Result<(), FilesRefused> {
        let room = self.has_room(cap, incoming, now).await;
        if room.map_err(|e| internal(&e.into()))? {
            Ok(())
        } else {
            Err(site_full())
        }
    }
}

#[async_trait::async_trait]
impl SiteFiles for SiteShelf {
    async fn keep(
        &self,
        ctx: &Ctx,
        name: &str,
        content_type: &str,
        bytes: Vec<u8>,
    ) -> Result<KeptFile, FilesRefused> {
        let (storage, size) = (&self.storage, bytes.len() as u64);
        storage.ask_room(self.cap, size, ctx.clock.now()).await?;
        let file = storage
            .put_small(ctx, SITE_SUBJECT, Kind::File, name, content_type, bytes)
            .await?;
        Ok(KeptFile {
            size: file.size_bytes.unwrap_or(size),
            id: file.id,
            name: file.filename,
        })
    }

    async fn delete(&self, ctx: &Ctx, id: &str) -> Result<(), FilesRefused> {
        let site = Scope::Subject(SITE_SUBJECT);
        Ok(self.storage.delete(ctx, id, site).await?)
    }

    async fn picture(&self, id: &str, max: u64) -> Result<Vec<u8>, FilesRefused> {
        let site = Scope::Subject(SITE_SUBJECT);
        let file = self.storage.get(id, site).await?;
        if file.kind != Kind::Media {
            return Err(StorageError::NotFound.into());
        }
        Ok(self.storage.read(id, site, max).await?.1)
    }
}

fn said(status: u16, code: &'static str, text: impl Into<String>) -> FilesRefused {
    FilesRefused {
        status,
        code,
        text: text.into(),
    }
}

/// Logged here, and never told to whoever asked.
fn internal(e: &anyhow::Error) -> FilesRefused {
    tracing::error!(error = ?e, "internal server error");
    said(500, "internal", "internal server error")
}

impl From<StorageError> for FilesRefused {
    fn from(e: StorageError) -> FilesRefused {
        use StorageError as E;
        match e {
            E::NotFound | E::Blob(BlobError::NotFound) => {
                said(404, "storage.not_found", "file not found")
            }
            E::Forbidden => said(403, "auth.forbidden", "you do not have permission"),
            E::QuotaExceeded { needed, available } => said(
                409,
                "storage.quota_exceeded",
                format!("the quota is full: needed {needed} bytes, {available} available"),
            ),
            E::TooLarge { max } => said(
                413,
                "storage.too_large",
                format!("the file is larger than {max} bytes"),
            ),
            E::Invalid(m) | E::Blob(BlobError::Invalid(m)) => said(422, "storage.invalid", m),
            E::LinkGone => said(
                410,
                "storage.link_gone",
                "the link has expired or been used up",
            ),
            E::InsufficientFunds => said(
                402,
                "wallet.insufficient_funds",
                "the wallet cannot cover this",
            ),
            E::Blob(BlobError::Unavailable(m)) => {
                tracing::warn!(error = %m, "blob store unavailable");
                said(
                    502,
                    "storage.unavailable",
                    "file storage is unavailable; try again shortly",
                )
            }
            E::Blob(BlobError::Other(e)) | E::Other(e) => internal(&e),
        }
    }
}
