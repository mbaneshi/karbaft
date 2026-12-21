//! `karb pages flatten`: the back-out tool of layout (UI primitives stage
//! 5b, #670). Every container on every page is unwrapped, deepest first, so
//! a binary from before layout reads every page whole. Each page changes
//! through `page.change` (one new version, revision and event per page,
//! the same checks as any edit), as the system actor.

use crate::app::AppState;
use karb_core::auth::Actor;
use karb_core::ctx::Ctx;
use karb_core::site::change::{ChangeOp, apply};
use karb_core::site::composition::is_instance;
use karb_core::site::{Page, is_container};
use serde_json::{Value, json};

/// What flatten did, or would do, to one page.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Flattened {
    /// The page's containers, in the order they are unwrapped.
    Page {
        slug: String,
        unwrapped: Vec<String>,
    },
}

impl std::fmt::Display for Flattened {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Flattened::Page { slug, unwrapped } => {
                write!(f, "page {slug}: unwrapped {}", unwrapped.len())
            }
        }
    }
}

/// Every page holding a container, in slug order: `page.change` with one
/// `unwrap` per container, children before parents. `dry_run`: report only.
pub async fn flatten(state: &AppState, dry_run: bool) -> anyhow::Result<Vec<Flattened>> {
    let rows: Vec<(String, String, i64)> = sqlx::query_as(
        "SELECT id, data, version FROM site_page ORDER BY json_extract(data, '$.slug'), id",
    )
    .fetch_all(&state.pool)
    .await?;
    let mut actor = Actor::system();
    actor.perms = vec!["page:write".to_owned()];
    let ctx = Ctx {
        lang: None,
        actor,
        clock: state.clock.clone(),
        ids: state.ids.clone(),
        cause: None,
    };
    let mut out = vec![];
    for (id, data, version) in rows {
        let Some(page) = serde_json::from_str::<Value>(&data)
            .ok()
            .as_ref()
            .and_then(Page::lenient)
        else {
            continue;
        };
        let tree = page.doc.to_node();
        let mut unwrapped: Vec<String> = tree
            .walk()
            .filter(|(_, n)| is_container(&n.type_))
            .map(|(_, n)| n.id.clone())
            .collect();
        if unwrapped.is_empty() {
            continue;
        }
        unwrapped.reverse();
        if !dry_run {
            let ops: Vec<Value> = unwrapped
                .iter()
                .map(|c| json!({"op": "unwrap", "id": c}))
                .collect();
            let input = json!({"page_id": id, "version": version, "ops": ops});
            state
                .commands
                .run(&ctx, "page.change", input)
                .await
                .map_err(|e| anyhow::anyhow!("page {}: {e:?}", page.slug))?;
        }
        out.push(Flattened::Page {
            slug: page.slug,
            unwrapped,
        });
    }
    Ok(out)
}

/// What detach-all did, or would do, to one page.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Detached {
    pub slug: String,
    /// The instances detached, outermost first (one a piece inside another
    /// brings out is detached after it).
    pub detached: Vec<String>,
    /// Repeats over a public source on the page: a binary from before
    /// pieces refuses them; replace or unbind them before going back.
    pub repeats: usize,
}

impl std::fmt::Display for Detached {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "page {}: detached {}", self.slug, self.detached.len())?;
        match self.repeats {
            0 => Ok(()),
            n => write!(f, ", source repeats {n}"),
        }
    }
}

/// `karb pages detach-all`, the back-out tool of pieces (UI primitives
/// stage 5c, #670): every piece instance on every page becomes the plain
/// nodes of its expansion, through one `page.change` of `detach` ops per
/// page (one new version, revision and event), as the system actor.
/// `dry_run`: report only.
pub async fn detach_all(state: &AppState, dry_run: bool) -> anyhow::Result<Vec<Detached>> {
    let rows: Vec<(String, String, i64)> = sqlx::query_as(
        "SELECT id, data, version FROM site_page ORDER BY json_extract(data, '$.slug'), id",
    )
    .fetch_all(&state.pool)
    .await?;
    let mut actor = Actor::system();
    actor.perms = vec!["page:write".to_owned()];
    let ctx = Ctx {
        lang: None,
        actor,
        clock: state.clock.clone(),
        ids: state.ids.clone(),
        cause: None,
    };
    let mut out = vec![];
    for (id, data, version) in rows {
        let Some(mut page) = serde_json::from_str::<Value>(&data)
            .ok()
            .as_ref()
            .and_then(Page::lenient)
        else {
            continue;
        };
        let slug = page.slug.clone();
        let repeats = page
            .doc
            .blocks()
            .filter(|b| karb_core::site::source::repeat_source(&b.type_, b.bind.as_ref()).is_some())
            .count();
        // Detach one at a time in memory: a piece inside a body comes out
        // as an instance with a new id, which is detached next.
        let mut detached = vec![];
        loop {
            let next = page
                .doc
                .blocks()
                .find(|b| is_instance(&b.type_, b.version.is_some()))
                .map(|b| b.id.clone());
            let Some(next) = next else { break };
            anyhow::ensure!(detached.len() < 400, "page {slug}: pieces do not end");
            let op = ChangeOp::Detach { id: next.clone() };
            page = apply(&page, &[op], None)
                .map_err(|e| anyhow::anyhow!("page {slug}: {next}: {:?}", e.codes))?;
            detached.push(next);
        }
        if detached.is_empty() && repeats == 0 {
            continue;
        }
        if !dry_run && !detached.is_empty() {
            let ops: Vec<Value> = detached
                .iter()
                .map(|c| json!({"op": "detach", "id": c}))
                .collect();
            let input = json!({"page_id": id, "version": version, "ops": ops});
            state
                .commands
                .run(&ctx, "page.change", input)
                .await
                .map_err(|e| anyhow::anyhow!("page {slug}: {e:?}"))?;
        }
        out.push(Detached {
            slug,
            detached,
            repeats,
        });
    }
    Ok(out)
}
