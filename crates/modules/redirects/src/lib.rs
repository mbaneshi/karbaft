//! Redirects for old addresses (NC-14, #438). When a site moves onto karb
//! its old addresses keep answering: 301 to the new address, or 410 when the
//! page is gone for good. A rule is only looked at where the site would
//! otherwise answer 404, so a live page can never be hidden by one.

pub mod matching;

use karb_core::sdk::sqlx::SqlitePool;
use karb_core::sdk::{Ctx, Entity, Module, ModuleBuilder, SqliteConnection, sqlx};
use matching::{Rule, Verdict};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[schemars(inline, extend("x-labels" = ["منتقل شده (۳۰۱)", "برای همیشه حذف شده (۴۱۰)"]))]
pub enum Kind {
    #[default]
    Moved,
    Gone,
}

/// One old address and what a visitor on it gets.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[schemars(extend(
    "x-order" = ["from", "to", "kind", "note"],
    "x-icon" = "arrow-forward",
    "x-description" = "نشانی‌های قدیمی سایت و جایی که باید بروند؛ جستجوگرها و پیوندهای قدیمی به همین ترتیب سالم می‌مانند."
))]
pub struct RedirectRule {
    /// The old address, e.g. `/articles/old-post`; one trailing `/*` makes it
    /// a prefix rule.
    #[schemars(
        length(min = 1, max = 500),
        extend("x-label" = "نشانی قدیمی", "x-widget" = "text")
    )]
    pub from: String,
    /// An address on this site (`/blog/new-post`); empty when the page is gone.
    #[serde(default)]
    #[schemars(
        length(max = 500),
        extend("x-label" = "نشانی تازه", "x-widget" = "text")
    )]
    pub to: String,
    #[serde(default)]
    #[schemars(extend("x-label" = "نوع"))]
    pub kind: Kind,
    #[serde(default)]
    #[schemars(
        length(max = 300),
        extend("x-label" = "یادداشت", "x-widget" = "text")
    )]
    pub note: String,
}

impl RedirectRule {
    fn rule(&self) -> Rule {
        Rule {
            from: self.from.clone(),
            to: self.to.clone(),
            gone: self.kind == Kind::Gone,
        }
    }
}

impl Entity for RedirectRule {
    const TYPE: &'static str = "redirects_rule";
    const LABEL: &'static str = "نشانی قدیمی";
    const LABEL_PLURAL: &'static str = "نشانی‌های قدیمی";
    const TITLE_FIELD: &'static str = "from";
    /// Site addresses, not personal data.
    const AUDIT_VALUES: &'static [&'static str] = &["from", "to", "kind"];

    /// Shape of the two addresses; loops are checked against the other rules
    /// in the save transaction (`on_created`, `on_updated`).
    fn check(data: &Value) -> Vec<(String, String)> {
        let mut errors = vec![];
        let from = data["from"].as_str().unwrap_or_default();
        if matching::key_of_from(from).is_none() {
            errors.push(("/from".to_owned(), "pattern".to_owned()));
        }
        let to = data["to"].as_str().unwrap_or_default();
        if data["kind"] == "gone" {
            if !to.is_empty() {
                errors.push(("/to".to_owned(), "pattern".to_owned()));
            }
        } else if !is_site_address(to) {
            errors.push(("/to".to_owned(), "pattern".to_owned()));
        }
        errors
    }

    async fn on_created(
        tx: &mut SqliteConnection,
        _ctx: &Ctx,
        _id: &str,
        data: &Value,
    ) -> karb_core::sdk::anyhow::Result<()> {
        refuse_loop(tx, data).await
    }

    async fn on_updated(
        tx: &mut SqliteConnection,
        _ctx: &Ctx,
        _id: &str,
        data: &Value,
    ) -> karb_core::sdk::anyhow::Result<()> {
        refuse_loop(tx, data).await
    }
}

/// A target is an address on this site: one leading slash, no scheme, no
/// host, no backslash, no query or fragment, and a star only as a final `/*`.
pub fn is_site_address(to: &str) -> bool {
    let Some(readable) = matching::readable(to) else {
        return false;
    };
    let body = readable.strip_suffix('*').unwrap_or(&readable);
    readable.starts_with('/')
        && !readable.starts_with("//")
        && !readable.contains(['\\', '?', '#'])
        && !readable.chars().any(char::is_control)
        && (body.len() == readable.len() || body.ends_with('/'))
        && !body.contains('*')
}

/// The rules after this save lead nowhere in a circle.
async fn refuse_loop(
    tx: &mut SqliteConnection,
    saved: &Value,
) -> karb_core::sdk::anyhow::Result<()> {
    let rules = all_rules(&mut *tx).await?;
    let rule: RedirectRule = serde_json::from_value(saved.clone())?;
    if rule.kind == Kind::Gone {
        return Ok(());
    }
    // A star stands for what the visitor typed: probe with a made-up word.
    let own = rule
        .from
        .strip_suffix('*')
        .map_or_else(|| rule.from.clone(), |prefix| format!("{prefix}probe"));
    if matching::resolve(&rules, &own) == Some(Verdict::Loop) {
        karb_core::sdk::anyhow::bail!("redirect loop: {} leads back to itself", rule.from);
    }
    Ok(())
}

async fn all_rules(conn: &mut SqliteConnection) -> karb_core::sdk::anyhow::Result<Vec<Rule>> {
    let rows: Vec<(String,)> = sqlx::query_as("SELECT data FROM redirects_redirects_rule")
        .fetch_all(conn)
        .await?;
    Ok(parse(rows))
}

fn parse(rows: Vec<(String,)>) -> Vec<Rule> {
    rows.into_iter()
        .filter_map(|(d,)| match serde_json::from_str::<RedirectRule>(&d) {
            Ok(r) => Some(r.rule()),
            Err(e) => {
                tracing::warn!(error = %e, "stored redirect rule unreadable; skipped");
                None
            }
        })
        .collect()
}

/// What the server does with an address it has no page for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    Moved(String),
    Gone,
}

/// The answer for an old address, or `None` (the site answers 404 as before).
/// Reads only; a failing read is logged and answers `None`, never an error
/// page where a 404 was expected.
pub async fn lookup(pool: &SqlitePool, path: &str) -> Option<Outcome> {
    let loaded = match pool.acquire().await {
        Ok(mut conn) => all_rules(&mut conn).await,
        Err(e) => Err(e.into()),
    };
    let rules = match loaded {
        Ok(rules) => rules,
        Err(e) => {
            tracing::warn!(error = %e, "redirect rules failed to load");
            return None;
        }
    };
    match matching::resolve(&rules, path)? {
        Verdict::Moved(to) => Some(Outcome::Moved(to)),
        Verdict::Gone => Some(Outcome::Gone),
        Verdict::Loop => None,
    }
}

pub struct Redirects;

impl Module for Redirects {
    fn manifest(&self) -> &'static str {
        include_str!("../module.toml")
    }
    fn register(&self, m: &mut ModuleBuilder) {
        m.entity::<RedirectRule>();
    }
}
