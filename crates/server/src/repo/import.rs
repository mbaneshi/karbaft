//! A change that arrives as files becomes one changeset a person approves
//! (ADR 0808, decision 6). Nothing here writes a page or a setting.

use super::{Snapshot, Tree, from_tree, snapshot};
use crate::app::AppState;
use anyhow::anyhow;
use karb_core::auth::Actor;
use karb_core::changeset::Op;
use karb_core::command::CommandError;
use karb_core::ctx::Ctx;
use serde_json::{Value, json};

/// The actor a repository change is proposed by. It holds no permission:
/// proposing needs none, and the approver executes with their own.
pub const REPO_ACTOR: &str = "system:repo";

/// What an import did.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ImportReport {
    /// The changeset waiting in the inbox, when anything was proposed.
    pub changeset: Option<String>,
    /// What the changeset holds, e.g. `~ page about`.
    pub proposed: Vec<String>,
    /// What differs but was left out, each with the reason.
    pub left_out: Vec<String>,
}

fn ctx(state: &AppState) -> Ctx {
    let mut actor = Actor::system();
    actor.sub = REPO_ACTOR.into();
    actor.perms.clear();
    Ctx {
        lang: None,
        actor,
        clock: state.clock.clone(),
        ids: state.ids.clone(),
        cause: None,
    }
}

/// The ops that turn the site into `want`, and what they leave out.
fn plan(have: &Snapshot, want: &crate::pack::Pack) -> anyhow::Result<(Vec<Op>, ImportReport)> {
    let mut ops = Vec::new();
    let mut report = ImportReport::default();
    let now = &have.pack;

    for page in &want.pages {
        let data = serde_json::to_value(page)?;
        match have.pages.get(&page.slug) {
            None => {
                ops.push(Op {
                    command: "page.create".into(),
                    input: json!({"data": data}),
                });
                report.proposed.push(format!("+ page {}", page.slug));
            }
            Some((id, version)) => {
                let current = now
                    .pages
                    .iter()
                    .find(|p| p.slug == page.slug)
                    .map(serde_json::to_value)
                    .transpose()?;
                if current.as_ref() != Some(&data) {
                    ops.push(Op {
                        command: "page.update".into(),
                        input: json!({"id": id, "version": version, "data": data}),
                    });
                    report.proposed.push(format!("~ page {}", page.slug));
                }
            }
        }
    }
    for page in &now.pages {
        if !want.pages.iter().any(|p| p.slug == page.slug) {
            report.left_out.push(format!(
                "- page {}: a page is removed in the dashboard, not from a repository",
                page.slug
            ));
        }
    }

    let theme = serde_json::to_value(&want.theme)?;
    if theme != serde_json::to_value(&now.theme)? {
        ops.push(Op {
            command: "settings.update".into(),
            input: json!({"group": "theme", "value": theme, "version": have.theme_version}),
        });
        report.proposed.push("~ theme".into());
    }

    let other: [(&str, Value, Value); 8] = [
        (
            "settings site",
            serde_json::to_value(&want.site)?,
            serde_json::to_value(&now.site)?,
        ),
        (
            "settings chrome",
            serde_json::to_value(&want.chrome)?,
            serde_json::to_value(&now.chrome)?,
        ),
        (
            "settings languages",
            serde_json::to_value(&want.languages)?,
            serde_json::to_value(&now.languages)?,
        ),
        (
            "settings brain",
            serde_json::to_value(&want.brain)?,
            serde_json::to_value(&now.brain)?,
        ),
        ("settings layout", json!(want.layout), json!(now.layout)),
        ("modules", json!(want.modules), json!(now.modules)),
        (
            "posts",
            serde_json::to_value(&want.posts)?,
            serde_json::to_value(&now.posts)?,
        ),
        ("pieces", json!(want.compositions), json!(now.compositions)),
    ];
    for (what, wanted, current) in other {
        if wanted != current {
            report.left_out.push(format!(
                "~ {what}: only pages and the theme are imported in this version"
            ));
        }
    }
    Ok((ops, report))
}

/// Compares `tree` with the site and proposes the difference as one
/// changeset. `source` names where the tree came from (a commit, a folder)
/// and becomes the changeset's summary. A tree equal to the site proposes
/// nothing. A change that does not pass the page or theme checks is refused
/// whole, with the field errors.
pub async fn import(state: &AppState, tree: &Tree, source: &str) -> anyhow::Result<ImportReport> {
    let want = from_tree(tree)?;
    let have = snapshot(state).await?;
    let (ops, mut report) = plan(&have, &want)?;
    if ops.is_empty() {
        return Ok(report);
    }
    let summary = format!("تغییر از مخزن: {source}");
    let id = state
        .changesets
        .propose(&ctx(state), &summary, ops, None)
        .await
        .map_err(|e| match e {
            CommandError::Invalid(errors) => {
                anyhow!("the change does not pass the checks: {errors:?}")
            }
            other => anyhow!("proposing the change: {other}"),
        })?;
    report.changeset = Some(id);
    Ok(report)
}
