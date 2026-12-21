//! `karb pages flatten`: the back-out tool of layout (UI primitives stage
//! 5b, #670). Every container on every page is unwrapped, deepest first, so
//! a binary from before layout reads every page whole. Each page changes
//! through `page.change` (one new version, revision and event per page,
//! the same checks as any edit), as the system actor.

use crate::app::AppState;
use karb_core::auth::Actor;
use karb_core::ctx::Ctx;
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
