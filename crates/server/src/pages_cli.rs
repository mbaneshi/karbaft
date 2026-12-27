//! `karb pages flatten`: the back-out tool of layout (UI primitives stage
//! 5b, #670). Every container on every page is unwrapped, deepest first, so
//! a binary from before layout reads every page whole. Each page changes
//! through `page.change` (one new version, revision and event per page,
//! the same checks as any edit), as the system actor.

use crate::app::AppState;
use karb_core::auth::Actor;
use karb_core::ctx::Ctx;
use karb_core::site::change::{ChangeOp, apply};
use karb_core::site::composition::{has_template, is_instance};
use karb_core::site::{Block, Page, is_container};
use karb_core::theme::scale::WidthStep;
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
/// `only`: unwrap containers of that block type and keep the others (the
/// back-out of one type, such as `rail`).
pub async fn flatten(
    state: &AppState,
    dry_run: bool,
    only: Option<&str>,
) -> anyhow::Result<Vec<Flattened>> {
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
            .filter(|(_, n)| is_container(&n.type_) && only.is_none_or(|t| n.type_ == t))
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

/// What untwin did, or would do, to one page.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Untwinned {
    pub slug: String,
    /// The twins put back to their template, in page order.
    pub untwinned: Vec<String>,
}

impl std::fmt::Display for Untwinned {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "page {}: untwinned {}", self.slug, self.untwinned.len())
    }
}

/// `karb pages untwin`, the back-out tool of twins (UI primitives stage 5d,
/// #670): every twin on every page (a block of a templated type with a
/// version) goes back to its template through one `page.change` of
/// `pin {id, version: 1}` ops per page, so the page is stored as it was
/// before its owner converted it. `dry_run`: report only.
pub async fn untwin(state: &AppState, dry_run: bool) -> anyhow::Result<Vec<Untwinned>> {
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
        let untwinned: Vec<String> = page
            .doc
            .blocks()
            .filter(|b| is_instance(&b.type_, b.version.is_some()) && has_template(&b.type_))
            .map(|b| b.id.clone())
            .collect();
        if untwinned.is_empty() {
            continue;
        }
        if !dry_run {
            let ops: Vec<Value> = untwinned
                .iter()
                .map(|c| json!({"op": "pin", "id": c, "version": 1}))
                .collect();
            let input = json!({"page_id": id, "version": version, "ops": ops});
            state
                .commands
                .run(&ctx, "page.change", input)
                .await
                .map_err(|e| anyhow::anyhow!("page {}: {e:?}", page.slug))?;
        }
        out.push(Untwinned {
            slug: page.slug,
            untwinned,
        });
    }
    Ok(out)
}

/// What unmotion did, or would do, to one page.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unmotioned {
    pub slug: String,
    /// The blocks whose motion steps were cleared, in page order.
    pub cleared: Vec<String>,
}

impl std::fmt::Display for Unmotioned {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "page {}: unmotion {}", self.slug, self.cleared.len())
    }
}

/// `karb pages unmotion`, the back-out tool of motion steps (UI primitives
/// stage 6a, #670, ADR 0046): every block at any depth whose style holds
/// `enter`, `hover`, `scroll`, `sequence` or `connector` (and a section its
/// `hold`) loses them through one `page.change` of `style` ops
/// per page (one revision); every other style key stays. Run it before
/// going back to an older binary, which reads a style holding a motion key
/// as no style at all. `dry_run`: report only.
pub async fn unmotion(state: &AppState, dry_run: bool) -> anyhow::Result<Vec<Unmotioned>> {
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
        // Each block loses the keys it has and no other: a node refuses a
        // key it does not take, even as null.
        let cleared: Vec<(String, Value)> = page
            .doc
            .blocks()
            .filter_map(|b| {
                let st = b.style?;
                let keys: serde_json::Map<String, Value> = [
                    ("enter", st.enter.is_some()),
                    ("hover", st.hover.is_some()),
                    ("scroll", st.scroll.is_some()),
                    ("sequence", st.sequence.is_some()),
                    ("connector", st.connector.is_some()),
                ]
                .into_iter()
                .filter(|(_, set)| *set)
                .map(|(key, _)| (key.to_owned(), Value::Null))
                .collect();
                (!keys.is_empty()).then(|| (b.id.clone(), Value::Object(keys)))
            })
            .collect();
        // A held section loses `hold` too (the key is flat on the section, its id is derived).
        let mut cleared = cleared;
        let ids = karb_core::site::node::section_ids(&page.doc);
        for (s, id) in page.doc.sections.iter().zip(ids) {
            if s.hold.is_some() {
                cleared.push((id, json!({"hold": null})));
            }
        }
        if cleared.is_empty() {
            continue;
        }
        if !dry_run {
            let ops: Vec<Value> = cleared
                .iter()
                .map(|(id, style)| json!({"op": "style", "id": id, "style": style}))
                .collect();
            let input = json!({"page_id": id, "version": version, "ops": ops});
            state
                .commands
                .run(&ctx, "page.change", input)
                .await
                .map_err(|e| anyhow::anyhow!("page {}: {e:?}", page.slug))?;
        }
        out.push(Unmotioned {
            slug: page.slug,
            cleared: cleared.into_iter().map(|(id, _)| id).collect(),
        });
    }
    Ok(out)
}

/// What unstyle did, or would do, to one page.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unstyled {
    pub slug: String,
    /// The sections and blocks whose named keys were cleared, in page order.
    pub cleared: Vec<String>,
}

impl std::fmt::Display for Unstyled {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "page {}: cleared {}", self.slug, self.cleared.len())
    }
}

/// What `karb pages unstyle` is asked to clear.
#[derive(Debug, Clone, Default)]
pub struct Unstyle {
    pub keys: Vec<String>,
    /// Only on blocks of this type.
    pub only: Option<String>,
    /// Only where a key holds one of these steps, on any screen; empty is any step.
    pub values: Vec<String>,
}

impl Unstyle {
    /// The named keys that a node of this type and stored style loses.
    fn hits(&self, type_: &str, style: &Value) -> Vec<String> {
        if self.only.as_deref().is_some_and(|t| t != type_) {
            return vec![];
        }
        let holds = |v: &Value| match v {
            _ if self.values.is_empty() => true,
            Value::Object(screens) => screens.values().any(|s| {
                s.as_str()
                    .is_some_and(|s| self.values.iter().any(|w| w == s))
            }),
            v => v
                .as_str()
                .is_some_and(|s| self.values.iter().any(|w| w == s)),
        };
        self.keys
            .iter()
            .filter(|k| style.get(k).is_some_and(holds))
            .cloned()
            .collect()
    }
}

/// `karb pages unstyle --key <k>...`, the back-out of any style key or of some
/// of its steps (`--value`): every section and block at any depth whose style
/// holds one of the named keys loses exactly those, through one `page.change`
/// of `style` ops per page (one revision); every other key stays. A name that
/// is not a style key is refused before anything is read. `dry_run`: report only.
pub async fn unstyle(
    state: &AppState,
    ask: &Unstyle,
    dry_run: bool,
) -> anyhow::Result<Vec<Unstyled>> {
    use karb_core::site::node::STYLE_KEYS;
    let keys = &ask.keys;
    anyhow::ensure!(!keys.is_empty(), "name at least one --key");
    if let Some(bad) = keys.iter().find(|k| !STYLE_KEYS.contains(&k.as_str())) {
        anyhow::bail!(
            "`{bad}` is not a style key (one of: {})",
            STYLE_KEYS.join(", ")
        );
    }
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
        let hits: Vec<(String, Vec<String>)> = page
            .doc
            .to_node()
            .walk()
            .filter_map(|(_, n)| {
                let style = serde_json::to_value(n.style?).ok()?;
                let hit = ask.hits(&n.type_, &style);
                (!hit.is_empty()).then(|| (n.id.clone(), hit))
            })
            .collect();
        if hits.is_empty() {
            continue;
        }
        if !dry_run {
            let ops: Vec<Value> = hits
                .iter()
                .map(|(id, keys)| {
                    let clear: serde_json::Map<_, _> =
                        keys.iter().map(|k| (k.clone(), Value::Null)).collect();
                    json!({"op": "style", "id": id, "style": clear})
                })
                .collect();
            let input = json!({"page_id": id, "version": version, "ops": ops});
            state
                .commands
                .run(&ctx, "page.change", input)
                .await
                .map_err(|e| anyhow::anyhow!("page {}: {e:?}", page.slug))?;
        }
        out.push(Unstyled {
            slug: page.slug,
            cleared: hits.into_iter().map(|(id, _)| id).collect(),
        });
    }
    Ok(out)
}

/// The saved pieces (compositions) whose bodies hold one of the named style
/// keys, as `(type, keys found)`. `unstyle` does not change a saved piece (a
/// piece is never edited once saved): it names them. Each version is a row and
/// saving a new one keeps the old row, so the way back is: replace the piece
/// (or detach its uses), remove the old version with `composition.remove`
/// (it refuses while a page or piece still places it), and run `unstyle`
/// again, after any detach, which copies the keys onto the page. An older
/// program cannot read a piece that holds a key and hides it on every page that
/// links it.
pub async fn pieces_holding(
    state: &AppState,
    ask: &Unstyle,
) -> anyhow::Result<Vec<(String, Vec<String>)>> {
    fn walk(v: &Value, ask: &Unstyle, found: &mut std::collections::BTreeSet<String>) {
        match v {
            Value::Object(o) => {
                if let Some(style) = o.get("style") {
                    let type_ = o.get("type").and_then(Value::as_str).unwrap_or_default();
                    found.extend(ask.hits(type_, style));
                }
                o.values().for_each(|x| walk(x, ask, found));
            }
            Value::Array(a) => a.iter().for_each(|x| walk(x, ask, found)),
            _ => {}
        }
    }
    let rows: Vec<String> = sqlx::query_scalar("SELECT data FROM site_composition ORDER BY id")
        .fetch_all(&state.pool)
        .await?;
    let mut out = vec![];
    for data in rows {
        let Ok(piece) = serde_json::from_str::<Value>(&data) else {
            continue;
        };
        let mut found = std::collections::BTreeSet::new();
        walk(&piece["variants"], ask, &mut found);
        if !found.is_empty() {
            let name = piece["type"].as_str().unwrap_or("?").to_owned();
            out.push((
                format!("{name} v{}", piece["version"]),
                found.into_iter().collect(),
            ));
        }
    }
    Ok(out)
}

/// What unfull did, or would do, to one page.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unfulled {
    pub slug: String,
    /// The sections whose full width was cleared, in page order.
    pub cleared: Vec<String>,
}

impl std::fmt::Display for Unfulled {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "page {}: unfull {}", self.slug, self.cleared.len())
    }
}

/// `karb pages unfull`, the back-out tool of the full-width section (UI
/// primitives gap G1, #670, ADR 0670): every section whose `width` is
/// `full` loses it through one `page.change` of `style` ops per page (one
/// revision); every other key of the section stays. Run it before going
/// back to an older binary, which shows such a section on the page's
/// measure but does not know the step when it reads the page to edit it.
/// `dry_run`: report only.
pub async fn unfull(state: &AppState, dry_run: bool) -> anyhow::Result<Vec<Unfulled>> {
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
        let ids = karb_core::site::node::section_ids(&page.doc);
        let cleared: Vec<String> = page
            .doc
            .sections
            .iter()
            .zip(ids)
            .filter(|(s, _)| s.width == Some(WidthStep::Full))
            .map(|(_, id)| id)
            .collect();
        if cleared.is_empty() {
            continue;
        }
        if !dry_run {
            let ops: Vec<Value> = cleared
                .iter()
                .map(|c| json!({"op": "style", "id": c, "style": {"width": null}}))
                .collect();
            let input = json!({"page_id": id, "version": version, "ops": ops});
            state
                .commands
                .run(&ctx, "page.change", input)
                .await
                .map_err(|e| anyhow::anyhow!("page {}: {e:?}", page.slug))?;
        }
        out.push(Unfulled {
            slug: page.slug,
            cleared,
        });
    }
    Ok(out)
}

/// What unbadge did, or would do, to one page.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unbadged {
    pub slug: String,
    /// The badges replaced, in page order.
    pub replaced: Vec<String>,
}

impl std::fmt::Display for Unbadged {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "page {}: unbadged {}", self.slug, self.replaced.len())
    }
}

/// The ops that put a `marker` paragraph where each badge among `blocks`
/// (the children of `parent`) stands, with its id, words, link and every
/// style key a paragraph takes.
fn unbadge_ops(parent: &str, blocks: &[Block], ops: &mut Vec<Value>, replaced: &mut Vec<String>) {
    let mut after: Option<&str> = None;
    for b in blocks {
        if b.type_ == "badge" {
            let mut props = json!({"text": b.props["text"]});
            if let Some(href) = b.props.get("href").filter(|h| !h.is_null()) {
                props["href"] = href.clone();
            }
            let mut node =
                json!({"id": b.id, "type": "paragraph", "variant": "marker", "props": props});
            if let Some(mut style) = b.style {
                style.surface = None;
                node["style"] = json!(style);
            }
            ops.push(json!({"op": "remove", "id": b.id}));
            ops.push(json!({"op": "add", "parent": parent, "after": after, "node": node}));
            replaced.push(b.id.clone());
        }
        unbadge_ops(&b.id, &b.children, ops, replaced);
        after = Some(&b.id);
    }
}

/// `karb pages unbadge`, the back-out tool of the badge (#670 package 2, ADR
/// 0670): every badge becomes a `paragraph` of variant `marker`, through one
/// `page.change` per page (one revision). Run it before going back to an
/// older binary, which has no badge. `dry_run`: report only.
pub async fn unbadge(state: &AppState, dry_run: bool) -> anyhow::Result<Vec<Unbadged>> {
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
        let (mut ops, mut replaced) = (vec![], vec![]);
        let ids = karb_core::site::node::section_ids(&page.doc);
        for (section, sid) in page.doc.sections.iter().zip(&ids) {
            unbadge_ops(sid, &section.blocks, &mut ops, &mut replaced);
        }
        if replaced.is_empty() {
            continue;
        }
        if !dry_run {
            let input = json!({"page_id": id, "version": version, "ops": ops});
            state
                .commands
                .run(&ctx, "page.change", input)
                .await
                .map_err(|e| anyhow::anyhow!("page {}: {e:?}", page.slug))?;
        }
        out.push(Unbadged {
            slug: page.slug,
            replaced,
        });
    }
    Ok(out)
}

/// What unstep did, or would do, to one page, or to the theme.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Unstepped {
    Page {
        slug: String,
        /// The blocks and sections cleared, in page order.
        cleared: Vec<String>,
    },
    Theme,
}

impl std::fmt::Display for Unstepped {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Unstepped::Page { slug, cleared } => {
                write!(f, "page {slug}: cleared {}", cleared.len())
            }
            Unstepped::Theme => write!(f, "theme: palette cleared"),
        }
    }
}

/// `karb pages unstep`, the back-out tool of steps on a node (#670 package
/// 1, ADR 0670): every block loses its `size`, and every section and box
/// whose surface names a tone or a blend loses that surface, through one
/// `page.change` of `style` ops per page (one revision); every other key
/// stays. Then the theme loses `palette` and its own `2xl` type step
/// through one `settings.update` (one theme version). Run it before going
/// back to an older binary, which reads none of these. `dry_run`: report only.
pub async fn unstep(state: &AppState, dry_run: bool) -> anyhow::Result<Vec<Unstepped>> {
    let rows: Vec<(String, String, i64)> = sqlx::query_as(
        "SELECT id, data, version FROM site_page ORDER BY json_extract(data, '$.slug'), id",
    )
    .fetch_all(&state.pool)
    .await?;
    let mut actor = Actor::system();
    actor.perms = vec!["page:write".to_owned(), "settings:write".to_owned()];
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
        let ids = karb_core::site::node::section_ids(&page.doc);
        let sections = page.doc.sections.iter().zip(&ids);
        let mut ops: Vec<Value> = sections
            .filter(|(s, _)| s.band.is_some_and(|b| b.is_palette()))
            .map(|(_, id)| json!({"op": "style", "id": id, "style": {"surface": null}}))
            .collect();
        for b in page.doc.blocks() {
            let st = b.style.unwrap_or_default();
            let mut clear = serde_json::Map::new();
            if st.size.is_some() {
                clear.insert("size".into(), Value::Null);
            }
            if st.text_fill.is_some() {
                clear.insert("text_fill".into(), Value::Null);
            }
            if st.surface.is_some_and(|s| s.is_palette()) {
                clear.insert("surface".into(), Value::Null);
            }
            if !clear.is_empty() {
                ops.push(json!({"op": "style", "id": b.id, "style": clear}));
            }
        }
        if ops.is_empty() {
            continue;
        }
        let cleared = ops
            .iter()
            .filter_map(|o| o["id"].as_str().map(str::to_owned))
            .collect();
        if !dry_run {
            let input = json!({"page_id": id, "version": version, "ops": ops});
            state
                .commands
                .run(&ctx, "page.change", input)
                .await
                .map_err(|e| anyhow::anyhow!("page {}: {e:?}", page.slug))?;
        }
        out.push(Unstepped::Page {
            slug: page.slug,
            cleared,
        });
    }
    let (mut theme, version) = state
        .settings
        .get("theme")
        .await
        .map_err(|e| anyhow::anyhow!("theme: {e:?}"))?;
    let own_2xl = theme["scales"]["type"].get("2xl").is_some();
    if theme.get("palette").is_some() || own_2xl {
        if !dry_run {
            if let Some(o) = theme.as_object_mut() {
                o.remove("palette");
            }
            if let Some(t) = theme["scales"]["type"].as_object_mut() {
                t.remove("2xl");
            }
            let input = json!({"group": "theme", "value": theme, "version": version});
            state
                .commands
                .run(&ctx, "settings.update", input)
                .await
                .map_err(|e| anyhow::anyhow!("theme: {e:?}"))?;
        }
        out.push(Unstepped::Theme);
    }
    Ok(out)
}
