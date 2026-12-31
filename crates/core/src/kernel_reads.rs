//! The kernel's own named reads, asked as a module's are: a closed list. No
//! module asks its neighbours one by one, and none reads a table of the kernel.

use crate::command::CommandError;
use crate::module_db::Read;
use crate::named_read::{Answering, OwnReads};
use crate::public_page::Sitemap;
use anyhow::anyhow;
use serde_json::{Value, json};

const NAMES: [&str; 2] = ["kernel.packs", "kernel.sitemap"];

/// What they answer from.
pub(crate) struct KernelReads {
    /// Each module, whose rows its pages show, and what it lists.
    pub sitemaps: Vec<(String, Vec<String>, Vec<Sitemap>)>,
}

#[async_trait::async_trait]
impl OwnReads for KernelReads {
    fn has(&self, name: &str) -> bool {
        NAMES.contains(&name)
    }

    async fn answer(
        &self,
        read: &mut Read,
        name: &str,
        on: &Answering,
    ) -> Result<Value, CommandError> {
        match name {
            "kernel.packs" => Ok(json!({ "ids": packs(read).await? })),
            "kernel.sitemap" => Ok(json!({ "entries": self.sitemap(read, on).await })),
            _ => Err(anyhow!("{name}: no such read").into()),
        }
    }
}

/// The ids of the packs this site was made from; nothing of what they brought.
async fn packs(read: &mut Read) -> Result<Vec<String>, CommandError> {
    let ids = sqlx::query_scalar("SELECT DISTINCT pack_id FROM pack_seed ORDER BY 1");
    Ok(ids
        .fetch_all(read.conn())
        .await
        .map_err(anyhow::Error::from)?)
}

impl KernelReads {
    /// `{path, lastmod}` of what the modules a visitor may see list; one that
    /// fails is logged and left out. They read with nothing of their own.
    async fn sitemap(&self, read: &mut Read, on: &Answering) -> Vec<Value> {
        let mine = std::mem::take(&mut read.hand);
        let mut out = Vec::new();
        for (module, shown, listed) in &self.sitemaps {
            if !on(module, false) || !shown.iter().all(|other| on(other, true)) {
                continue;
            }
            for f in listed {
                match f(read).await {
                    Ok(all) => {
                        let row = |e: crate::public_page::SitemapEntry| json!({"path": e.path, "lastmod": e.lastmod});
                        out.extend(all.into_iter().map(row));
                    }
                    Err(e) => tracing::warn!(error = ?e, "a module's sitemap failed; left out"),
                }
            }
        }
        read.hand = mine;
        out
    }
}
