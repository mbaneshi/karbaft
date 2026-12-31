//! The kernel's own named reads, asked as a module's are: a closed list. No
//! module asks its neighbours one by one, and none reads a table of the kernel.

use crate::command::{CommandError, FieldErrors};
use crate::module_db::Read;
use crate::named_read::{Answering, OwnReads};
use crate::public_page::Sitemap;
use crate::text::Lang;
use crate::translation;
use anyhow::anyhow;
use serde_json::{Value, json};

const NAMES: [&str; 2] = ["kernel.sitemap", "kernel.translation"];
/// Each read that one program alone may ask.
const ONLY: [(&str, &str); 1] = [("kernel.translation", "translations")];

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

    fn may_ask(&self, asker: &str, name: &str) -> bool {
        ONLY.iter()
            .all(|(read, only)| *read != name || *only == asker)
    }

    async fn answer(
        &self,
        read: &mut Read,
        name: &str,
        narrow: Value,
        on: &Answering,
    ) -> Result<Value, CommandError> {
        match name {
            "kernel.sitemap" => Ok(json!({ "entries": self.sitemap(read, on).await })),
            "kernel.translation" => translated(read, &narrow).await,
            _ => Err(anyhow!("{name}: no such read").into()),
        }
    }
}

/// One record in one language: the base text with each field's hash, and what
/// has been said of it. `enabled` false: the site does not have the language,
/// and nothing else is read.
async fn translated(read: &mut Read, narrow: &Value) -> Result<Value, CommandError> {
    let word = |key: &str| narrow[key].as_str().unwrap_or_default();
    let (target_type, id) = (word("type"), word("id"));
    let lang: Option<Lang> = serde_json::from_value(narrow["lang"].clone()).ok();
    let enabled = translation::languages_in(read.conn()).await?.enabled;
    let Some(lang) = lang.filter(|l| enabled.contains(l)) else {
        return Ok(json!({"enabled": false, "published": false, "base": [], "told": []}));
    };
    let base = translation::base_fields(read.conn(), target_type, id)
        .await
        .map_err(|e| match e {
            // The command says it of `target_type`; an address calls it `type`.
            CommandError::Invalid(_) => {
                let mut errors = FieldErrors::default();
                errors.insert(
                    "/type".to_owned(),
                    "translation.target".to_owned(),
                    "translate a `page`, or `settings` `site` / `chrome`".to_owned(),
                );
                CommandError::Invalid(errors)
            }
            other => other,
        })?;
    let said = translation::get(read.conn(), target_type, id, lang)
        .await?
        .unwrap_or_default();
    let of = |(path, text): &(String, String)| json!({"path": path, "text": text, "hash": translation::source_hash(text)});
    let told: Vec<Value> = said
        .fields
        .iter()
        .map(|(path, f)| json!({"path": path, "text": f.text, "source_hash": f.source_hash}))
        .collect();
    let base: Vec<Value> = base.iter().map(of).collect();
    Ok(json!({"enabled": true, "published": said.published, "base": base, "told": told}))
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
