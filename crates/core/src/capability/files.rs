//! The site's own files, lent to a module's command
//! ([`Db::files`](crate::module_db::Db::files)): keep one, take back one just
//! kept, read a public picture. No list, and no other file of the site.

use crate::ctx::Ctx;
use async_trait::async_trait;
use std::sync::Arc;

/// Why the files said no, in the shape an address answers with.
#[derive(Debug, thiserror::Error)]
#[error("{code}: {text}")]
pub struct FilesRefused {
    pub status: u16,
    pub code: &'static str,
    pub text: String,
}

/// A file as it is kept.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeptFile {
    pub id: String,
    pub name: String,
    pub size: u64,
}

/// Who holds the site's files. The site's room is theirs to ask.
#[async_trait]
pub trait SiteFiles: Send + Sync {
    async fn keep(
        &self,
        ctx: &Ctx,
        name: &str,
        content_type: &str,
        bytes: Vec<u8>,
    ) -> Result<KeptFile, FilesRefused>;
    async fn delete(&self, ctx: &Ctx, id: &str) -> Result<(), FilesRefused>;
    /// The bytes of a picture the site shows to anyone; another file is
    /// not found.
    async fn picture(&self, id: &str, max: u64) -> Result<Vec<u8>, FilesRefused>;
}

/// The files as one run of a command holds them. Not inside a `Tx`: keeping a
/// file writes, and would wait for the lock that the `Tx` has.
pub struct Files {
    pub(super) held_by: Arc<dyn SiteFiles>,
    pub(super) kept: Vec<String>,
}

impl Files {
    /// Keeps a file of the site; the caller needs `storage:write`. If your
    /// work fails after this, the file stays: take it back yourself.
    pub async fn keep(
        &mut self,
        ctx: &Ctx,
        name: &str,
        content_type: &str,
        bytes: Vec<u8>,
    ) -> Result<KeptFile, FilesRefused> {
        if !ctx.actor.can("storage:write") {
            return Err(FilesRefused {
                status: 403,
                code: "auth.forbidden",
                text: "you do not have permission".into(),
            });
        }
        let file = self.held_by.keep(ctx, name, content_type, bytes).await?;
        self.kept.push(file.id.clone());
        Ok(file)
    }

    /// Takes back a file this handle kept; any other is not found.
    pub async fn take_back(&mut self, ctx: &Ctx, id: &str) -> Result<(), FilesRefused> {
        let Some(at) = self.kept.iter().position(|kept| kept == id) else {
            return Err(FilesRefused {
                status: 404,
                code: "storage.not_found",
                text: "file not found".into(),
            });
        };
        self.held_by.delete(ctx, id).await?;
        self.kept.swap_remove(at);
        Ok(())
    }

    pub async fn picture(&self, id: &str, max: u64) -> Result<Vec<u8>, FilesRefused> {
        self.held_by.picture(id, max).await
    }
}
