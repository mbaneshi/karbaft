//! Starter packs: a theme, pages, posts and plans that seed a new site.
//!
//! Packs seed, the dashboard owns. `apply` only adds what is missing: a page
//! or post whose slug already exists is kept as the owner left it, and the
//! pack theme is applied only while the `theme` settings group has never
//! been saved (version 0); once anyone saves a theme, even one equal to the
//! defaults, it is the owner's and is kept. Plans are seeded **archived**
//! (not for sale), whatever the pack says: a price is money, so the owner
//! reviews it and puts the plan on sale in the dashboard. Every write goes through
//! `Commands::run` as the system actor, so it lands in the event log.

use crate::app::AppState;
use anyhow::{Context, anyhow};
use karb_core::{
    agent::Brain,
    auth::Actor,
    clock::to_db,
    ctx::Ctx,
    settings::{SettingsGroup, site::SiteSettings},
    site::{ChromeSettings, Page, Post, theme::ThemeSettings},
};
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Pack {
    pub id: String,
    pub version: u32,
    /// v1 themes (`primary`, `accent`, `radius`, `scale`) are upgraded.
    #[serde(deserialize_with = "theme_any_version")]
    pub theme: ThemeSettings,
    #[serde(default)]
    pub brain: Option<Brain>,
    /// Site name and tagline; seeded only on a site that never set them.
    #[serde(default)]
    pub site: Option<SiteSettings>,
    /// Header, menu and footer; seeded only on a site that never set them.
    #[serde(default)]
    pub chrome: Option<ChromeSettings>,
    pub pages: Vec<Page>,
    pub posts: Vec<Post>,
    /// Plans for `/plans`, added by slug when missing, always archived.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub plans: Vec<PackPlan>,
}

/// A plan in a pack: what `plans.save` takes, minus `active` (seeded plans
/// are never on sale until the owner says so) and the edit fields.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PackPlan {
    pub slug: String,
    pub name: String,
    #[serde(default)]
    pub description: String,
    pub price_rial: i64,
    pub duration_days: i64,
    #[serde(default)]
    pub quotas: std::collections::BTreeMap<String, i64>,
    #[serde(default)]
    pub position: i64,
}

fn theme_any_version<'de, D: serde::Deserializer<'de>>(d: D) -> Result<ThemeSettings, D::Error> {
    let v = serde_json::Value::deserialize(d)?;
    serde_json::from_value(ThemeSettings::upgrade_value(v)).map_err(serde::de::Error::custom)
}

/// One line of the plan: `kind` is `theme`, a settings group, `page`,
/// `post` or `plan`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PackChange {
    Added { kind: String, slug: String },
    Kept { kind: String, slug: String },
}

impl std::fmt::Display for PackChange {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            PackChange::Added { kind, slug } => write!(f, "+ {kind} {slug}"),
            PackChange::Kept { kind, slug } => write!(f, "= {kind} {slug}"),
        }
    }
}

/// Generic starter packs only (box 1, FD-24): a customer's own pack, ours
/// included, lives outside the binary and is applied by path.
const PACKS: &[(&str, &str)] = &[(
    "professional",
    include_str!("../../../packs/professional/pack.json"),
)];

/// Names of the built-in packs.
pub fn names() -> Vec<&'static str> {
    PACKS.iter().map(|(n, _)| *n).collect()
}

/// A built-in pack by name; `None` if there is no such pack.
pub fn by_name(name: &str) -> Option<Pack> {
    let (_, text) = PACKS.iter().find(|(n, _)| *n == name)?;
    Some(serde_json::from_str(text).expect("built-in pack parses"))
}

/// The system actor with a one-off grant of exactly what seeding needs.
fn seeder(state: &AppState) -> Ctx {
    let mut actor = Actor::system();
    actor.perms = ["page:write", "post:write", "settings:write", "plans:write"]
        .map(String::from)
        .to_vec();
    Ctx {
        actor,
        clock: state.clock.clone(),
        ids: state.ids.clone(),
        cause: None,
    }
}

async fn slug_exists(state: &AppState, table: &str, slug: &str) -> anyhow::Result<bool> {
    // `table` is one of two literals below, never input.
    let sql = format!("SELECT COUNT(*) FROM {table} WHERE json_extract(data, '$.slug') = ?");
    let n: i64 = sqlx::query_scalar(sqlx::AssertSqlSafe(sql))
        .bind(slug)
        .fetch_one(&state.pool)
        .await?;
    Ok(n > 0)
}

async fn run(
    state: &AppState,
    ctx: &Ctx,
    name: &str,
    input: serde_json::Value,
) -> anyhow::Result<()> {
    state
        .commands
        .run(ctx, name, input)
        .await
        .map_err(|e| anyhow!("{name}: {e}"))?;
    Ok(())
}

/// Every form block must target an enabled intake entity in this build, or
/// it would render and silently store nothing (for example the professional
/// pack in a build without the leads module). Checked before any write.
fn check_form_targets(state: &AppState, pack: &Pack) -> anyhow::Result<()> {
    let accepted = state.modules.intake_perms();
    for page in &pack.pages {
        let doc = serde_json::to_value(page)?;
        let mut stack = vec![&doc];
        while let Some(v) = stack.pop() {
            match v {
                serde_json::Value::Object(o) => {
                    if o.get("type").and_then(|t| t.as_str()) == Some("form") {
                        let target = o
                            .get("props")
                            .and_then(|p| p.get("target"))
                            .and_then(|t| t.as_str())
                            .unwrap_or("");
                        if !accepted.iter().any(|p| *p == format!("{target}:intake")) {
                            return Err(anyhow!(
                                "page `{}`: form block targets `{target}`, which this build cannot accept \
                                 (no enabled intake entity of that type); remove the form or build with that module",
                                page.slug
                            ));
                        }
                    }
                    stack.extend(o.values());
                }
                serde_json::Value::Array(a) => stack.extend(a.iter()),
                _ => {}
            }
        }
    }
    Ok(())
}

/// Adds what the site lacks; with `dry_run`, writes nothing and reports
/// what would be added or kept. Returns one change per theme, page and post.
pub async fn apply(
    state: &AppState,
    pack: &Pack,
    dry_run: bool,
) -> anyhow::Result<Vec<PackChange>> {
    check_form_targets(state, pack)?;
    let ctx = seeder(state);
    let mut out = Vec::new();

    let group = ThemeSettings::GROUP;
    let (_, version) = state
        .settings
        .get(group)
        .await
        .map_err(|e| anyhow!("reading theme settings: {e}"))?;
    let theme = group.to_owned();
    if version == 0 {
        if !dry_run {
            let input = json!({"group": group, "value": pack.theme, "version": 0});
            run(state, &ctx, "settings.update", input).await?;
        }
        out.push(PackChange::Added {
            kind: "theme".into(),
            slug: theme,
        });
    } else {
        out.push(PackChange::Kept {
            kind: "theme".into(),
            slug: theme,
        });
    }

    let groups = [
        (
            "site",
            SiteSettings::GROUP,
            pack.site.as_ref().map(serde_json::to_value),
        ),
        (
            "brain",
            Brain::GROUP,
            pack.brain.as_ref().map(serde_json::to_value),
        ),
        (
            "chrome",
            ChromeSettings::GROUP,
            pack.chrome.as_ref().map(serde_json::to_value),
        ),
    ];
    for (kind, group, value) in groups {
        let Some(value) = value.transpose()? else {
            continue;
        };
        let (_, version) = state
            .settings
            .get(group)
            .await
            .map_err(|e| anyhow!("reading {group} settings: {e}"))?;
        if version == 0 {
            if !dry_run {
                let input = json!({"group": group, "value": value, "version": 0});
                run(state, &ctx, "settings.update", input).await?;
            }
            out.push(PackChange::Added {
                kind: kind.into(),
                slug: group.into(),
            });
        } else {
            out.push(PackChange::Kept {
                kind: kind.into(),
                slug: group.into(),
            });
        }
    }

    for page in &pack.pages {
        let change = if slug_exists(state, "site_page", &page.slug).await? {
            PackChange::Kept {
                kind: "page".into(),
                slug: page.slug.clone(),
            }
        } else {
            if !dry_run {
                run(state, &ctx, "page.create", json!({"data": page})).await?;
            }
            PackChange::Added {
                kind: "page".into(),
                slug: page.slug.clone(),
            }
        };
        out.push(change);
    }

    for post in &pack.posts {
        let change = if slug_exists(state, "site_post", &post.slug).await? {
            PackChange::Kept {
                kind: "post".into(),
                slug: post.slug.clone(),
            }
        } else {
            if !dry_run {
                let mut post = post.clone();
                // A published post without a date is dated when it is seeded.
                if post.published && post.published_at.is_none() {
                    post.published_at = Some(to_db(state.clock.now()));
                }
                run(state, &ctx, "post.create", json!({"data": post})).await?;
            }
            PackChange::Added {
                kind: "post".into(),
                slug: post.slug.clone(),
            }
        };
        out.push(change);
    }

    for plan in &pack.plans {
        let exists: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM plan WHERE slug = ?")
            .bind(&plan.slug)
            .fetch_one(&state.pool)
            .await?;
        let change = if exists > 0 {
            PackChange::Kept {
                kind: "plan".into(),
                slug: plan.slug.clone(),
            }
        } else {
            if !dry_run {
                let mut input = serde_json::to_value(plan)?;
                input["active"] = json!(false);
                run(state, &ctx, "plans.save", input).await?;
            }
            PackChange::Added {
                kind: "plan".into(),
                slug: plan.slug.clone(),
            }
        };
        out.push(change);
    }
    Ok(out)
}

/// A pack from a directory holding `pack.json`, or from that file itself.
pub fn from_path(path: &Path) -> anyhow::Result<Pack> {
    let file = if path.is_dir() {
        path.join("pack.json")
    } else {
        path.to_path_buf()
    };
    let text =
        std::fs::read_to_string(&file).with_context(|| format!("reading {}", file.display()))?;
    serde_json::from_str(&text).with_context(|| format!("parsing {}", file.display()))
}

/// Loads a pack for the CLI: a built-in name, or else a path to a directory
/// with a `pack.json` (or the file itself). A miss lists the built-in names.
pub fn load(name_or_path: &str) -> anyhow::Result<Pack> {
    if let Some(pack) = by_name(name_or_path) {
        return Ok(pack);
    }
    let path = Path::new(name_or_path);
    if path.exists() {
        return from_path(path);
    }
    anyhow::bail!(
        "unknown pack {name_or_path:?}: not a built-in pack ({}) and no such directory",
        names().join(", ")
    )
}
