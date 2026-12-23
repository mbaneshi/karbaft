//! Old addresses that keep answering with content (NC-19, #449): a row says
//! "this path serves that page or post", so a site moved from another stack
//! keeps its addresses (with Persian letters, slashes and dots, which a slug
//! cannot hold) and its canonicals, instead of redirecting every visitor.
//!
//! Consulted only where the site would answer 404, like the redirects
//! module: a live page, post or module page always wins and an alias can never
//! hide content. No kernel change; the server asks `lookup` on a 404.
//!
//! **Keys.** A path is stored in its matching form (readable UTF-8, NFC, ASCII
//! lowercase, no trailing slash, one leading slash), which the database indexes
//! and keeps unique, so a lookup is one indexed read however many aliases a
//! site has (the 5,000 licences of one site are the size to expect).

pub mod address;

use karb_core::sdk::sqlx::SqlitePool;
use karb_core::sdk::{Ctx, Entity, Module, ModuleBuilder, SqliteConnection, sqlx};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Indexed and unique on the stored path: a lookup never scans, and two rows
/// for one path cannot exist even if a hook were skipped.
pub const SETUP: &str = "
CREATE UNIQUE INDEX IF NOT EXISTS aliases_alias_path
    ON aliases_alias (json_extract(data,'$.path'));
";

/// What an alias points at.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[schemars(inline, extend("x-labels" = ["صفحه", "نوشته"]))]
pub enum Kind {
    #[default]
    Page,
    Post,
}

/// An address that serves a page or a post.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[schemars(extend(
    "x-order" = ["path", "kind", "target"],
    "x-icon" = "copy",
    "x-description" = "نشانی قدیمی که همان‌جا محتوای یک صفحه یا نوشته را نشان می‌دهد (بدون انتقال)."
))]
pub struct Alias {
    /// The path in its plain form: readable letters, lower-case Latin, one
    /// leading slash, no trailing slash, no query.
    #[schemars(length(min = 2, max = 500), extend("x-label" = "نشانی", "x-widget" = "text", "x-hint" = "مثلاً ‎/articles/authority/بانک‌مرکزی‎؛ حروف لاتین کوچک، بدون ‎/‎ پایانی."))]
    pub path: String,
    #[serde(default)]
    #[schemars(extend("x-label" = "نوع"))]
    pub kind: Kind,
    /// The slug of the page or post (`[a-z0-9-]`).
    #[schemars(length(min = 1, max = 60), extend("x-label" = "نشانیِ صفحه یا نوشته", "x-widget" = "text"))]
    pub target: String,
}

fn slug_ok(s: &str) -> bool {
    (1..=60).contains(&s.len())
        && s.bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

impl Entity for Alias {
    const TYPE: &'static str = "alias";
    const LABEL: &'static str = "نشانی قدیمی با محتوا";
    const LABEL_PLURAL: &'static str = "نشانی‌های قدیمی با محتوا";
    const TITLE_FIELD: &'static str = "path";
    const AUDIT_VALUES: &'static [&'static str] = &["path", "kind", "target"];

    fn check(data: &Value) -> Vec<(String, String)> {
        let mut e = vec![];
        let path = data["path"].as_str().unwrap_or_default();
        // Stored in the matching form, so the index finds it.
        if address::key(path).as_deref() != Some(path) || path == "/" {
            e.push(("/path".to_owned(), "pattern".to_owned()));
        }
        if !slug_ok(data["target"].as_str().unwrap_or_default()) {
            e.push(("/target".to_owned(), "pattern".to_owned()));
        }
        e
    }

    async fn on_created(
        tx: &mut SqliteConnection,
        _ctx: &Ctx,
        id: &str,
        data: &Value,
    ) -> karb_core::sdk::anyhow::Result<()> {
        refuse_duplicate(tx, id, data).await
    }

    async fn on_updated(
        tx: &mut SqliteConnection,
        _ctx: &Ctx,
        id: &str,
        data: &Value,
    ) -> karb_core::sdk::anyhow::Result<()> {
        refuse_duplicate(tx, id, data).await
    }
}

/// One alias per path (the unique index is the backstop).
async fn refuse_duplicate(
    tx: &mut SqliteConnection,
    id: &str,
    data: &Value,
) -> karb_core::sdk::anyhow::Result<()> {
    let path = data["path"].as_str().unwrap_or_default();
    let other: Option<String> = sqlx::query_scalar(
        "SELECT id FROM aliases_alias WHERE json_extract(data,'$.path') = ? AND id != ?",
    )
    .bind(path)
    .bind(id)
    .fetch_optional(&mut *tx)
    .await?;
    if other.is_some() {
        karb_core::sdk::anyhow::bail!("this address already has an alias");
    }
    Ok(())
}

/// What a request path serves.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Target {
    pub kind: Kind,
    pub slug: String,
}

/// The alias for a request path, if any. One indexed read; `None` for a path
/// that is not a plain site address.
pub async fn lookup(pool: &SqlitePool, path: &str) -> Option<Target> {
    let key = address::key(path)?;
    let row: Option<(Option<String>, Option<String>)> = sqlx::query_as(
        "SELECT json_extract(data,'$.kind'), json_extract(data,'$.target')
         FROM aliases_alias WHERE json_extract(data,'$.path') = ?",
    )
    .bind(&key)
    .fetch_optional(pool)
    .await
    .ok()
    .flatten();
    let (kind, slug) = row?;
    Some(Target {
        kind: if kind.as_deref() == Some("post") {
            Kind::Post
        } else {
            Kind::Page
        },
        slug: slug.filter(|s| slug_ok(s))?,
    })
}

pub struct Aliases;

impl Module for Aliases {
    fn manifest(&self) -> &'static str {
        include_str!("../module.toml")
    }
    fn register(&self, m: &mut ModuleBuilder) {
        m.entity::<Alias>();
        m.setup(SETUP);
    }
}
