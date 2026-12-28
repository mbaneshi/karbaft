//! Changesets: every write an AI agent asks for is queued here, simulated
//! against the stored pages, previewed privately and applied only when a
//! person approves it (rulings S2-R2, S2-R3).
//!
//! Simulation replays page ops through the same pure functions and the same
//! entity validation the commands use, so the preview is what approval does.
//! Approval applies every op or none (audit delta 2026-12-13, item 1): the
//! ops, the `applied` status and its event share one `BEGIN IMMEDIATE`
//! transaction. Each op passes [`Commands::authorize`] as the approver, then
//! is written through the stores' `*_in` functions. `Changesets` holds a
//! late-bound, weak handle to that registry, set by [`Changesets::bind`].
//! `partial` is no longer written; older rows keep it (CHECK in 0008).

use crate::command::{Autonomy, Command, CommandError, Commands, FieldErrors};
use crate::ctx::Ctx;
use crate::entity::{self, EntityDef, EntityStore};
use crate::eventlog::{self, NewEvent};
use crate::inbox::{Call, InboxItem, InboxSource};
use crate::settings::{SettingsError, SettingsStore};
use crate::site::Page;
use crate::site::change::{
    AddBlockInput, ApplyRules, PageChangeInput, SetBlockInput, apply_with, set_block,
};
use crate::site::composition::{PieceDef, with_drafts};
use crate::site::library::{self, Composition, SaveInput};
use crate::text::Lang;
use anyhow::anyhow;
use async_trait::async_trait;
use schemars::JsonSchema;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::{AssertSqlSafe, SqliteConnection, SqlitePool};
use std::collections::BTreeMap;
use std::sync::{Arc, OnceLock, Weak};
use tokio::sync::Mutex;

/// The commands a changeset may queue: exactly the ops simulation replays,
/// so the preview shows everything approval will do.
pub const SIMULATED_COMMANDS: [&str; 6] = [
    "page.change",
    "page.set_block",
    "page.add_block",
    "page.update",
    "page.create",
    "composition.save",
];

/// Settings commands a changeset may queue besides page ops. Only the
/// `theme` group: it is the only settings group the preview renders, so
/// anything else would be approved unseen. Not offered to the agent yet
/// (its tools stay [`SIMULATED_COMMANDS`]).
pub const SETTINGS_GROUPS: [&str; 1] = ["theme"];

/// The staleness key of a settings group in a changeset's `base`.
fn settings_key(group: &str) -> String {
    format!("settings:{group}")
}

pub use crate::changeset_op::Op;

/// A page as the changeset would leave it. `before` is `None` for a page
/// the changeset creates; its `page_id` is then the placeholder `new-<op>`
/// and its `base_version` 0.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct PageChange {
    pub page_id: String,
    pub slug: String,
    pub base_version: i64,
    pub before: Option<Page>,
    pub after: Page,
}

/// A settings group as the changeset would leave it.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct SettingsChange {
    pub group: String,
    pub base_version: i64,
    pub before: Value,
    pub after: Value,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Simulation {
    /// In the order the ops first touch each page.
    pub pages: Vec<PageChange>,
    /// In the order the ops first touch each group.
    pub settings: Vec<SettingsChange>,
    /// Pieces it would save, with their versions, in op order.
    pub pieces: Vec<PieceDef>,
}

impl Simulation {
    /// The draft value of `group`, when the changeset changes it.
    pub fn setting(&self, group: &str) -> Option<&Value> {
        self.settings
            .iter()
            .find(|s| s.group == group)
            .map(|s| &s.after)
    }
}

/// The first failing op (0-based) and its errors, keyed by pointer into
/// that op's `input` (`/command` when the command itself is refused).
#[derive(Debug, Clone, PartialEq)]
pub struct FieldErrorsAt {
    pub op: usize,
    pub errors: FieldErrors,
}

impl FieldErrorsAt {
    /// As a command error, pointers rewritten to `/ops/<op>/input<pointer>`.
    pub fn into_command_error(self) -> CommandError {
        let mut out = FieldErrors::default();
        for (ptr, code) in &self.errors.codes {
            let base = if ptr == "/command" { "" } else { "/input" };
            out.insert(
                format!("/ops/{}{base}{ptr}", self.op),
                code.clone(),
                self.errors.messages[ptr].clone(),
            );
        }
        CommandError::Invalid(out)
    }
}

/// A stored changeset plus, while it is `proposed`, the page changes it
/// would make now (empty once decided, or when it no longer simulates).
#[derive(Debug, Clone, Serialize)]
pub struct ChangesetView {
    pub id: String,
    pub status: String,
    pub summary: String,
    pub ops: Vec<Op>,
    pub base: BTreeMap<String, i64>,
    pub proposed_by: String,
    pub conversation_id: Option<String>,
    pub created_at: String,
    pub decided_at: Option<String>,
    pub decided_by: Option<String>,
    pub result: Option<Value>,
    pub changes: Vec<PageChange>,
    /// Settings groups it would change (same rule as `changes`).
    pub settings: Vec<SettingsChange>,
    /// Pieces it would save (same rule as `changes`).
    pub pieces: Vec<PieceDef>,
    /// True while proposed and a base page has changed since (approval
    /// would give `changeset.stale`).
    pub stale: bool,
}

enum Fail {
    At(FieldErrorsAt),
    Other(anyhow::Error),
}

impl Fail {
    fn into_command_error(self) -> CommandError {
        match self {
            Fail::At(e) => e.into_command_error(),
            Fail::Other(e) => CommandError::Other(e),
        }
    }
}

impl From<sqlx::Error> for Fail {
    fn from(e: sqlx::Error) -> Fail {
        Fail::Other(e.into())
    }
}

fn one(pointer: &str, code: &str, message: impl Into<String>) -> FieldErrors {
    let mut e = FieldErrors::default();
    e.insert(pointer.to_owned(), code.to_owned(), message.into());
    e
}

fn at(op: usize, errors: FieldErrors) -> Fail {
    Fail::At(FieldErrorsAt { op, errors })
}

fn parse<T: DeserializeOwned>(op: usize, input: &Value) -> Result<T, Fail> {
    serde_json::from_value(input.clone()).map_err(|e| {
        at(
            op,
            FieldErrors::root(
                "invalid",
                format!("input does not match the command's schema: {e}"),
            ),
        )
    })
}

/// An op's input for [`Changesets::apply_op`] (already checked by `replay`).
fn input<T: DeserializeOwned>(op: &Op) -> Result<T, CommandError> {
    parse(0, &op.input).map_err(|f| match f {
        Fail::At(e) => CommandError::Invalid(e.errors),
        Fail::Other(e) => CommandError::Other(e),
    })
}

#[derive(Deserialize)]
struct CreateIn {
    data: Value,
}

#[derive(Deserialize)]
struct SettingsIn {
    group: String,
    value: Value,
    version: i64,
}

/// Rewrites schema error pointers to sit under `base` (`/primary` →
/// `/value/primary`).
fn prefix(errors: FieldErrors, base: &str) -> FieldErrors {
    let mut out = FieldErrors::default();
    for (ptr, code) in &errors.codes {
        out.insert(
            format!("{base}{ptr}"),
            code.clone(),
            errors.messages[ptr].clone(),
        );
    }
    out
}

#[derive(Deserialize)]
struct UpdateIn {
    id: String,
    data: Value,
    version: i64,
}

/// One page while ops are replayed: `version` is what the next op on it
/// must carry (each applied op bumps it, as the real update does).
struct Draft {
    page_id: String,
    base_version: i64,
    version: i64,
    before: Option<Page>,
    page: Page,
}

type Row = (
    String,
    String,
    String,
    String,
    String,
    String,
    Option<String>,
    String,
    Option<String>,
    Option<String>,
    Option<String>,
);

const COLUMNS: &str = "id, status, summary, ops, base, proposed_by, conversation_id, created_at, \
                       decided_at, decided_by, result";

fn stored(r: Row) -> anyhow::Result<ChangesetView> {
    let corrupt = |e: serde_json::Error| anyhow!("stored changeset corrupt: {e}");
    Ok(ChangesetView {
        id: r.0,
        status: r.1,
        summary: r.2,
        ops: serde_json::from_str(&r.3).map_err(corrupt)?,
        base: serde_json::from_str(&r.4).map_err(corrupt)?,
        proposed_by: r.5,
        conversation_id: r.6,
        created_at: r.7,
        decided_at: r.8,
        decided_by: r.9,
        result: r
            .10
            .map(|t| serde_json::from_str(&t))
            .transpose()
            .map_err(corrupt)?,
        changes: vec![],
        settings: vec![],
        pieces: vec![],
        stale: false,
    })
}

#[derive(Clone)]
pub struct Changesets {
    pool: SqlitePool,
    /// Announces approved page writes after commit.
    entities: EntityStore,
    /// The `page` entity; `None` when the site module is not installed
    /// (page ops are then unknown commands).
    page: Option<Arc<EntityDef>>,
    /// Validates queued settings ops; `None` refuses them.
    settings: Option<SettingsStore>,
    commands: Arc<OnceLock<Weak<Commands>>>,
    /// Serializes approve/reject in this process, so one changeset is never
    /// applied twice by concurrent approvals.
    decide: Arc<Mutex<()>>,
}

impl Changesets {
    pub fn new(entities: EntityStore, page: Option<Arc<EntityDef>>) -> Changesets {
        Changesets {
            pool: entities.pool().clone(),
            entities,
            page,
            settings: None,
            commands: Arc::new(OnceLock::new()),
            decide: Arc::new(Mutex::new(())),
        }
    }

    /// Lets changesets queue `settings.update` for [`SETTINGS_GROUPS`].
    pub fn with_settings(mut self, settings: SettingsStore) -> Changesets {
        self.settings = Some(settings);
        self
    }

    /// Registers `changeset.approve` and `changeset.reject`.
    pub fn register_commands(&self, commands: &mut Commands) {
        commands.register(Approve(self.clone()));
        commands.register(Reject(self.clone()));
    }

    /// Late-binds the registry approval runs ops through. Panics when called
    /// twice: a wiring bug, caught at startup.
    pub fn bind(&self, commands: &Arc<Commands>) {
        let fresh = self.commands.set(Arc::downgrade(commands)).is_ok();
        assert!(fresh, "changesets bound to commands twice");
    }

    fn registry(&self) -> anyhow::Result<Arc<Commands>> {
        self.commands
            .get()
            .and_then(Weak::upgrade)
            .ok_or_else(|| anyhow!("changesets are not bound to a command registry"))
    }

    /// Replays `ops` in order against the stored pages; writes nothing.
    pub async fn simulate(&self, ops: &[Op]) -> Result<Simulation, FieldErrorsAt> {
        let result = async {
            let mut conn = self.pool.acquire().await?;
            self.replay(&mut conn, ops, true).await
        }
        .await;
        result.map_err(|f| match f {
            Fail::At(e) => e,
            // Storage trouble, not the ops' fault: reported on the first op.
            Fail::Other(e) => FieldErrorsAt {
                op: 0,
                errors: FieldErrors::root("internal", format!("simulation failed: {e:#}")),
            },
        })
    }

    /// Simulates, stores the changeset as `proposed` and logs
    /// `changeset.proposed`, all under one write lock.
    pub async fn propose(
        &self,
        ctx: &Ctx,
        summary: &str,
        ops: Vec<Op>,
        conversation_id: Option<&str>,
    ) -> Result<String, CommandError> {
        if ops.is_empty() {
            return Err(CommandError::Invalid(one(
                "/ops",
                "minItems",
                "a changeset needs at least one op",
            )));
        }
        let mut tx = crate::db::begin_write_in(&self.pool)
            .await
            .map_err(anyhow::Error::from)?;
        let sim = self
            .replay(&mut tx, &ops, true)
            .await
            .map_err(Fail::into_command_error)?;
        let mut base: BTreeMap<String, i64> = sim
            .pages
            .iter()
            .filter(|p| p.before.is_some())
            .map(|p| (p.page_id.clone(), p.base_version))
            .collect();
        for s in &sim.settings {
            base.insert(settings_key(&s.group), s.base_version);
        }
        let id = ctx.ids.new_id();
        let now = crate::clock::to_db(ctx.clock.now());
        let ops_json = serde_json::to_value(&ops).map_err(|e| anyhow!(e))?;
        sqlx::query(
            "INSERT INTO changeset (id, status, summary, ops, base, proposed_by, conversation_id,
                                    created_at)
             VALUES (?, 'proposed', ?, ?, ?, ?, ?, ?)",
        )
        .bind(&id)
        .bind(summary)
        .bind(ops_json.to_string())
        .bind(json!(base).to_string())
        .bind(&ctx.actor.sub)
        .bind(conversation_id)
        .bind(&now)
        .execute(&mut *tx)
        .await
        .map_err(anyhow::Error::from)?;
        eventlog::append(
            &mut tx,
            ctx,
            None,
            NewEvent {
                entity_type: "changeset",
                entity_id: &id,
                event: "changeset.proposed",
                before: None,
                // The summary is chat text (S2-R4): it stays on the
                // deletable changeset row, the log gets its length only.
                after: Some(json!({
                    "id": id,
                    "ops": ops_json,
                    "summary_len": summary.chars().count(),
                })),
                changed: None,
            },
        )
        .await?;
        tx.commit().await.map_err(anyhow::Error::from)?;
        Ok(id)
    }

    pub async fn get(&self, id: &str) -> anyhow::Result<Option<ChangesetView>> {
        let mut conn = self.pool.acquire().await?;
        let row: Option<Row> = sqlx::query_as(AssertSqlSafe(format!(
            "SELECT {COLUMNS} FROM changeset WHERE id = ?"
        )))
        .bind(id)
        .fetch_optional(&mut *conn)
        .await?;
        match row {
            Some(r) => Ok(Some(self.view(&mut conn, stored(r)?).await?)),
            None => Ok(None),
        }
    }

    /// Newest first, at most 100; `status` filters when given.
    pub async fn list(&self, status: Option<&str>) -> anyhow::Result<Vec<ChangesetView>> {
        let mut conn = self.pool.acquire().await?;
        let rows: Vec<Row> = sqlx::query_as(AssertSqlSafe(format!(
            "SELECT {COLUMNS} FROM changeset WHERE (?1 IS NULL OR status = ?1)
             ORDER BY created_at DESC, id DESC LIMIT 100"
        )))
        .bind(status)
        .fetch_all(&mut *conn)
        .await?;
        let mut out = Vec::with_capacity(rows.len());
        for r in rows {
            out.push(self.view(&mut conn, stored(r)?).await?);
        }
        Ok(out)
    }

    /// Proposed changesets, oldest first, at most `limit`, as stored: no
    /// preview is built, so reading costs nothing beyond the rows.
    async fn oldest_proposed(&self, limit: u32) -> anyhow::Result<Vec<ChangesetView>> {
        let rows: Vec<Row> = sqlx::query_as(AssertSqlSafe(format!(
            "SELECT {COLUMNS} FROM changeset WHERE status = 'proposed'
             ORDER BY created_at ASC, id ASC LIMIT ?"
        )))
        .bind(i64::from(limit))
        .fetch_all(&self.pool)
        .await?;
        rows.into_iter().map(stored).collect()
    }

    async fn view(
        &self,
        conn: &mut SqliteConnection,
        mut view: ChangesetView,
    ) -> anyhow::Result<ChangesetView> {
        if view.status == "proposed" {
            view.stale = self.is_stale(conn, &view.base).await?;
            match self.replay(conn, &view.ops, false).await {
                Ok(sim) => {
                    view.changes = sim.pages;
                    view.settings = sim.settings;
                    view.pieces = sim.pieces;
                }
                Err(Fail::At(_)) => {}
                Err(Fail::Other(e)) => return Err(e),
            }
        }
        Ok(view)
    }

    async fn load_row(&self, id: &str) -> Result<ChangesetView, CommandError> {
        let row: Option<Row> = sqlx::query_as(AssertSqlSafe(format!(
            "SELECT {COLUMNS} FROM changeset WHERE id = ?"
        )))
        .bind(id)
        .fetch_optional(&self.pool)
        .await
        .map_err(anyhow::Error::from)?;
        let row = row.ok_or(CommandError::ChangesetNotFound)?;
        Ok(stored(row)?)
    }

    async fn page_row(
        &self,
        conn: &mut SqliteConnection,
        def: &EntityDef,
        id: &str,
    ) -> anyhow::Result<Option<(i64, String)>> {
        Ok(sqlx::query_as(AssertSqlSafe(format!(
            "SELECT version, data FROM {} WHERE id = ?",
            def.table
        )))
        .bind(id)
        .fetch_optional(&mut *conn)
        .await?)
    }

    /// Any base page whose stored version moved on (or that is gone), or
    /// a base settings group saved since.
    async fn is_stale(
        &self,
        conn: &mut SqliteConnection,
        base: &BTreeMap<String, i64>,
    ) -> anyhow::Result<bool> {
        for (key, version) in base {
            let Some(group) = key.strip_prefix("settings:") else {
                continue;
            };
            let Some(store) = &self.settings else {
                return Ok(true);
            };
            if store
                .version_in_tx(conn, group)
                .await
                .map_err(anyhow::Error::from)?
                != *version
            {
                return Ok(true);
            }
        }
        let pages = base.iter().filter(|(k, _)| !k.starts_with("settings:"));
        let Some(def) = self.page.as_deref() else {
            return Ok(pages.count() > 0);
        };
        for (id, version) in pages {
            match self.page_row(conn, def, id).await? {
                Some((v, _)) if v == *version => {}
                _ => return Ok(true),
            }
        }
        Ok(false)
    }

    /// Validates a page the way the entity store would on save and returns
    /// the canonical form that would be stored.
    /// Draft `pieces` of the changeset are visible to the checks.
    fn canonical(
        def: &EntityDef,
        op: usize,
        data: Value,
        lang: Lang,
        pieces: &[PieceDef],
        before: Option<&Page>,
    ) -> Result<Page, Fail> {
        let refused = |e| match e {
            CommandError::Invalid(errors) => at(op, errors),
            other => Fail::Other(anyhow!(other)),
        };
        let data = with_drafts(pieces, || def.validate(data, lang, Default::default()));
        let data = data.map_err(refused)?;
        let before: Vec<Value> = before.map(|p| json!(p)).into_iter().collect();
        entity::refuse_place_keys(&def.type_, &data, &before).map_err(refused)?;
        serde_json::from_value(data).map_err(|e| Fail::Other(e.into()))
    }

    /// The index of `page_id` in `drafts`, loading it on first touch; the
    /// op's `version` must be the one the page will have at that point.
    #[allow(clippy::too_many_arguments)]
    async fn draft(
        &self,
        conn: &mut SqliteConnection,
        def: &EntityDef,
        drafts: &mut Vec<Draft>,
        op: usize,
        id_ptr: &str,
        page_id: &str,
        version: i64,
    ) -> Result<usize, Fail> {
        let i = match drafts.iter().position(|d| d.page_id == page_id) {
            Some(i) => i,
            None => {
                let Some((v, data)) = self
                    .page_row(conn, def, page_id)
                    .await
                    .map_err(Fail::Other)?
                else {
                    return Err(at(
                        op,
                        one(id_ptr, "entity.not_found", "no page with this id"),
                    ));
                };
                let page: Page = serde_json::from_str(&data)
                    .map_err(|e| Fail::Other(anyhow!("stored page corrupt: {e}")))?;
                drafts.push(Draft {
                    page_id: page_id.to_owned(),
                    base_version: v,
                    version: v,
                    before: Some(page.clone()),
                    page,
                });
                drafts.len() - 1
            }
        };
        let expected = drafts[i].version;
        if version != expected {
            return Err(at(
                op,
                one(
                    "/version",
                    "entity.conflict",
                    format!("the page will be at version {expected} when this op runs"),
                ),
            ));
        }
        Ok(i)
    }

    /// A slug another stored page (or another page of this changeset) uses.
    async fn slug_taken(
        &self,
        conn: &mut SqliteConnection,
        def: &EntityDef,
        drafts: &[Draft],
        slug: &str,
        own_id: &str,
    ) -> Result<bool, Fail> {
        if drafts
            .iter()
            .any(|d| d.page_id != own_id && d.page.slug == slug)
        {
            return Ok(true);
        }
        let other: Option<String> = sqlx::query_scalar(AssertSqlSafe(format!(
            "SELECT id FROM {} WHERE json_extract(data, '$.slug') = ? AND id <> ?",
            def.table
        )))
        .bind(slug)
        .bind(own_id)
        .fetch_optional(&mut *conn)
        .await?;
        // A stored page this changeset renames away frees its slug.
        Ok(other.is_some_and(|id| {
            drafts
                .iter()
                .find(|d| d.page_id == id)
                .is_none_or(|d| d.page.slug == slug)
        }))
    }

    fn slug_error(op: usize) -> Fail {
        at(op, one("/data/slug", "slug.taken", "slug is already taken"))
    }

    /// A `settings.update` op on the draft settings: the group's version
    /// is the staleness base, and each op bumps it as a save would.
    async fn replay_settings(
        &self,
        conn: &mut SqliteConnection,
        drafts: &mut Vec<(SettingsChange, i64)>,
        n: usize,
        input: &Value,
    ) -> Result<(), Fail> {
        let i: SettingsIn = parse(n, input)?;
        let store = match &self.settings {
            Some(s) if SETTINGS_GROUPS.contains(&i.group.as_str()) => s,
            _ => {
                return Err(at(
                    n,
                    one(
                        "/command",
                        "command.forbidden",
                        "only the theme settings can be queued in a changeset",
                    ),
                ));
            }
        };
        let d = match drafts.iter().position(|(d, _)| d.group == i.group) {
            Some(d) => d,
            None => {
                let (before, version) = store
                    .get_in_tx(conn, &i.group)
                    .await
                    .map_err(|e| Fail::Other(anyhow!(e)))?;
                drafts.push((
                    SettingsChange {
                        group: i.group.clone(),
                        base_version: version,
                        before: before.clone(),
                        after: before,
                    },
                    version,
                ));
                drafts.len() - 1
            }
        };
        let expected = drafts[d].1;
        if i.version != expected {
            return Err(at(
                n,
                one(
                    "/version",
                    "entity.conflict",
                    format!("the settings will be at version {expected} when this op runs"),
                ),
            ));
        }
        let lang = crate::settings::base_lang_in(conn)
            .await
            .map_err(Fail::Other)?;
        let after = store.check(&i.group, i.value, lang).map_err(|e| match e {
            SettingsError::Invalid(errors) => at(n, prefix(errors, "/value")),
            other => Fail::Other(anyhow!(other)),
        })?;
        drafts[d].0.after = after;
        drafts[d].1 += 1;
        Ok(())
    }

    /// The page builder's switch on the caller's connection.
    async fn rules(conn: &mut SqliteConnection) -> anyhow::Result<ApplyRules> {
        let layout = crate::settings::layout_on_in(conn).await?;
        Ok(ApplyRules { layout })
    }

    /// With `measure`, each page change is asked what its save would ask; the
    /// card of a waiting proposal asks without, to keep its preview.
    async fn replay(
        &self,
        conn: &mut SqliteConnection,
        ops: &[Op],
        measure: bool,
    ) -> Result<Simulation, Fail> {
        let lang = crate::settings::base_lang_in(conn)
            .await
            .map_err(Fail::Other)?;
        let mut drafts: Vec<Draft> = Vec::new();
        let mut settings: Vec<(SettingsChange, i64)> = Vec::new();
        let mut pieces: Vec<PieceDef> = Vec::new();
        for (n, op) in ops.iter().enumerate() {
            let page_def = self.page.as_deref();
            // The draft this op changed, with what it was.
            let mut touched: Option<(usize, Option<Page>)> = None;
            match (op.command.as_str(), page_def) {
                ("settings.update", _) => {
                    self.replay_settings(conn, &mut settings, n, &op.input)
                        .await?;
                }
                ("page.change", Some(def)) => {
                    let i: PageChangeInput = parse(n, &op.input)?;
                    let d = self
                        .draft(conn, def, &mut drafts, n, "/page_id", &i.page_id, i.version)
                        .await?;
                    let rules = Self::rules(conn).await.map_err(Fail::Other)?;
                    let page = with_drafts(&pieces, || {
                        apply_with(&drafts[d].page, &i.ops, i.page.as_ref(), rules)
                    })
                    .map_err(|e| at(n, e))?;
                    let page =
                        Self::canonical(def, n, json!(page), lang, &pieces, Some(&drafts[d].page))?;
                    if i.page.as_ref().is_some_and(|f| f.slug.is_some())
                        && self
                            .slug_taken(conn, def, &drafts, &page.slug, &i.page_id)
                            .await?
                    {
                        return Err(at(
                            n,
                            one("/page/slug", "slug.taken", "slug is already taken"),
                        ));
                    }
                    touched = Some((d, Some(std::mem::replace(&mut drafts[d].page, page))));
                    drafts[d].version += 1;
                }
                ("page.set_block", Some(def)) => {
                    let i: SetBlockInput = parse(n, &op.input)?;
                    let d = self
                        .draft(conn, def, &mut drafts, n, "/page_id", &i.page_id, i.version)
                        .await?;
                    let page =
                        set_block(&drafts[d].page, &i.block_id, &i.props).map_err(|e| at(n, e))?;
                    let page =
                        Self::canonical(def, n, json!(page), lang, &pieces, Some(&drafts[d].page))?;
                    touched = Some((d, Some(std::mem::replace(&mut drafts[d].page, page))));
                    drafts[d].version += 1;
                }
                ("page.add_block", Some(def)) => {
                    let i: AddBlockInput = parse(n, &op.input)?;
                    let d = self
                        .draft(conn, def, &mut drafts, n, "/page_id", &i.page_id, i.version)
                        .await?;
                    let page = i.add(&drafts[d].page).map_err(|e| at(n, e))?;
                    let page =
                        Self::canonical(def, n, json!(page), lang, &pieces, Some(&drafts[d].page))?;
                    touched = Some((d, Some(std::mem::replace(&mut drafts[d].page, page))));
                    drafts[d].version += 1;
                }
                ("page.update", Some(def)) => {
                    let i: UpdateIn = parse(n, &op.input)?;
                    let d = self
                        .draft(conn, def, &mut drafts, n, "/id", &i.id, i.version)
                        .await?;
                    let page =
                        Self::canonical(def, n, i.data, lang, &pieces, Some(&drafts[d].page))?;
                    if self
                        .slug_taken(conn, def, &drafts, &page.slug, &i.id)
                        .await?
                    {
                        return Err(Self::slug_error(n));
                    }
                    touched = Some((d, Some(std::mem::replace(&mut drafts[d].page, page))));
                    drafts[d].version += 1;
                }
                ("page.create", Some(def)) => {
                    let i: CreateIn = parse(n, &op.input)?;
                    let page = Self::canonical(def, n, i.data, lang, &pieces, None)?;
                    let page_id = format!("new-{n}");
                    if self
                        .slug_taken(conn, def, &drafts, &page.slug, &page_id)
                        .await?
                    {
                        return Err(Self::slug_error(n));
                    }
                    drafts.push(Draft {
                        page_id,
                        base_version: 0,
                        // No later op can name the new page (its id is not
                        // known until it is created).
                        version: -1,
                        before: None,
                        page,
                    });
                    touched = Some((drafts.len() - 1, None));
                }
                ("composition.save", Some(_)) => {
                    let i: SaveInput = parse(n, &op.input)?;
                    let piece = library::prepare(conn, &i, &pieces).await;
                    let p = piece.map_err(|e| save_fail(n, e))?;
                    let kind = EntityDef::of::<Composition>("site");
                    let mut before = entity::piece_versions(conn, &kind, &p)
                        .await
                        .map_err(|e| save_fail(n, e))?;
                    before.extend(
                        pieces
                            .iter()
                            .filter(|d| d.type_ == p["type"])
                            .map(|d| json!(d)),
                    );
                    entity::refuse_place_keys(&kind.type_, &p, &before)
                        .map_err(|e| save_fail(n, e))?;
                    // As the write validates it, with this changeset's pieces seen.
                    let p = with_drafts(&pieces, || library::validate(p, lang));
                    pieces.push(p.map_err(|e| save_fail(n, e))?);
                }
                (name, _) if name.starts_with("changeset.") => {
                    return Err(at(
                        n,
                        one(
                            "/command",
                            "command.forbidden",
                            "changesets cannot be decided from a changeset",
                        ),
                    ));
                }
                // Anything simulation does not replay would be approved
                // without the owner seeing its effect.
                _ => {
                    return Err(at(
                        n,
                        one(
                            "/command",
                            "command.forbidden",
                            "only page and theme edits can be queued in a changeset",
                        ),
                    ));
                }
            }
            if let (true, Some(def), Some((d, was))) = (measure, page_def, touched) {
                let draft = &drafts[d];
                let id = was.is_some().then_some(draft.page_id.as_str());
                let was = was.map(|p| json!(p));
                entity::refuse_change(def, conn, id, was.as_ref(), &json!(draft.page))
                    .await
                    .map_err(|e| save_fail(n, e))?;
            }
        }
        Ok(Simulation {
            pages: drafts
                .into_iter()
                .map(|d| PageChange {
                    page_id: d.page_id,
                    slug: d.page.slug.clone(),
                    base_version: d.base_version,
                    before: d.before,
                    after: d.page,
                })
                .collect(),
            settings: settings.into_iter().map(|(s, _)| s).collect(),
            pieces,
        })
    }

    /// Sets the decision on a still-proposed row and logs `event`, on the
    /// caller's transaction (which holds the write lock).
    #[allow(clippy::too_many_arguments)]
    async fn decide(
        &self,
        tx: &mut SqliteConnection,
        ctx: &Ctx,
        id: &str,
        status: &str,
        result: Option<Value>,
        command: &str,
        event: &str,
        after: Value,
    ) -> Result<(), CommandError> {
        let now = crate::clock::to_db(ctx.clock.now());
        let affected = sqlx::query(
            "UPDATE changeset SET status = ?, decided_at = ?, decided_by = ?, result = ?
             WHERE id = ? AND status = 'proposed'",
        )
        .bind(status)
        .bind(&now)
        .bind(&ctx.actor.sub)
        .bind(result.map(|r| r.to_string()))
        .bind(id)
        .execute(&mut *tx)
        .await
        .map_err(anyhow::Error::from)?
        .rows_affected();
        if affected == 0 {
            return Err(CommandError::ChangesetDecided);
        }
        eventlog::append(
            tx,
            ctx,
            Some(command),
            NewEvent {
                entity_type: "changeset",
                entity_id: id,
                event,
                before: None,
                after: Some(after),
                changed: None,
            },
        )
        .await?;
        Ok(())
    }

    async fn begin(&self) -> Result<crate::db::WriteTx, CommandError> {
        crate::db::begin_write(&self.pool).await
    }

    /// All ops, the `applied` status and its event in one transaction, or
    /// nothing: on any error the transaction is dropped (rolled back), the
    /// changeset stays `proposed` and the error names the failing op.
    /// A changeset that saves a piece re-reads the library after it is
    /// decided either way: the approval puts each saved piece in the registry
    /// on its transaction, so the ops after it can place it.
    async fn approve(&self, ctx: &Ctx, id: &str) -> Result<Value, CommandError> {
        let out = self.approve_in(ctx, id).await;
        let saves = |r: &ChangesetView| r.ops.iter().any(|o| o.command == "composition.save");
        if self.load_row(id).await.is_ok_and(|r| saves(&r)) {
            library::sync(&mut *self.pool.acquire().await.map_err(anyhow::Error::from)?).await?;
        }
        out
    }

    async fn approve_in(&self, ctx: &Ctx, id: &str) -> Result<Value, CommandError> {
        let _one_at_a_time = self.decide.lock().await;
        let row = self.load_row(id).await?;
        if row.status != "proposed" {
            return Err(CommandError::ChangesetDecided);
        }
        let commands = self.registry()?;
        // Each op runs as the approver, and its events say why (H0-3).
        let op_ctx = Ctx {
            cause: Some(format!("changeset:{id}")),
            ..ctx.clone()
        };
        let mut tx = self.begin().await?;
        // Under the write lock, so nothing can change between the check,
        // the simulation and the writes.
        if self.is_stale(&mut tx, &row.base).await? {
            return Err(CommandError::ChangesetStale);
        }
        self.replay(&mut tx, &row.ops, true)
            .await
            .map_err(Fail::into_command_error)?;
        let mut results = Vec::with_capacity(row.ops.len());
        let mut announce = Vec::with_capacity(row.ops.len());
        for (n, op) in row.ops.iter().enumerate() {
            let applied = async {
                commands.authorize(&op_ctx, &op.command)?;
                self.apply_op(&mut tx, &op_ctx, op).await
            }
            .await;
            let (out, changed) = applied.map_err(|e| match e {
                CommandError::Invalid(errors) => {
                    FieldErrorsAt { op: n, errors }.into_command_error()
                }
                e => CommandError::ChangesetOp {
                    op: n,
                    command: op.command.clone(),
                    source: Box::new(e),
                },
            })?;
            results.push(out);
            announce.push(changed);
        }
        self.decide(
            &mut tx,
            ctx,
            id,
            "applied",
            Some(json!({"results": results})),
            Approve::NAME,
            "changeset.applied",
            json!({"id": id, "proposed_by": row.proposed_by, "results": results}),
        )
        .await?;
        tx.commit().await.map_err(anyhow::Error::from)?;
        for changed in announce {
            match (changed, &self.page, &self.settings) {
                (Changed::Page(id, event), Some(def), _) => self.entities.changed(def, &id, event),
                (Changed::Settings(group), _, Some(store)) => store.changed(&group),
                (Changed::Piece(id), Some(_), _) => {
                    let def = EntityDef::of::<Composition>("site");
                    self.entities.changed(&def, &id, "created")
                }
                _ => {}
            }
        }
        Ok(json!({"id": id, "status": "applied", "results": results}))
    }

    /// One op's write on the approval's transaction, with the output its
    /// command returns. Exactly the commands [`Self::replay`] accepts.
    async fn apply_op(
        &self,
        tx: &mut SqliteConnection,
        ctx: &Ctx,
        op: &Op,
    ) -> Result<(Value, Changed), CommandError> {
        let unknown = || CommandError::NotFound(op.command.clone());
        if op.command == "settings.update" {
            let store = self.settings.as_ref().ok_or_else(unknown)?;
            let i: SettingsIn = input(op)?;
            let cmd = Some("settings.update");
            let version = store
                .put_in_tx(tx, ctx, cmd, &i.group, i.value, i.version)
                .await?;
            return Ok((json!({"version": version}), Changed::Settings(i.group)));
        }
        let def = self.page.as_deref().ok_or_else(unknown)?;
        if op.command == "composition.save" {
            let piece = library::prepare(tx, &input(op)?, &[]).await?;
            let out = json!({"type": piece["type"], "version": piece["version"]});
            let pieces = EntityDef::of::<Composition>("site");
            let (id, _) = entity::create_in(tx, ctx, &pieces, piece, &op.command).await?;
            // The ops after it may place it (re-read after the decision).
            library::sync(tx).await?;
            return Ok((out, Changed::Piece(id)));
        }
        // Block edits save through the page update, so their events carry
        // `page.update`, as when `page.set_block` runs on its own.
        // A `page.change` keeps its ops with the page's new version.
        let mut ops = None;
        let (id, data, version) = match op.command.as_str() {
            "page.change" => {
                let i: PageChangeInput = input(op)?;
                let page = Self::load_page(tx, def, &i.page_id).await?;
                let rules = Self::rules(tx).await?;
                let page = apply_with(&page, &i.ops, i.page.as_ref(), rules)
                    .map_err(CommandError::Invalid)?;
                ops = Some(i.ops.raw().clone());
                (i.page_id, json!(page), i.version)
            }
            "page.set_block" => {
                let i: SetBlockInput = input(op)?;
                let page = Self::load_page(tx, def, &i.page_id).await?;
                let page =
                    set_block(&page, &i.block_id, &i.props).map_err(CommandError::Invalid)?;
                (i.page_id, json!(page), i.version)
            }
            "page.add_block" => {
                let i: AddBlockInput = input(op)?;
                let page = Self::load_page(tx, def, &i.page_id).await?;
                let page = i.add(&page).map_err(CommandError::Invalid)?;
                (i.page_id, json!(page), i.version)
            }
            "page.update" => {
                let i: UpdateIn = input(op)?;
                let version =
                    entity::update_in(tx, ctx, def, &i.id, i.data, i.version, None, "page.update")
                        .await?;
                return Ok((json!({"version": version}), Changed::Page(i.id, "updated")));
            }
            "page.create" => {
                let i: CreateIn = input(op)?;
                let (id, version) = entity::create_in(tx, ctx, def, i.data, "page.create").await?;
                return Ok((
                    json!({"id": id, "version": version}),
                    Changed::Page(id, "created"),
                ));
            }
            // `replay` refuses anything else before this point.
            _ => return Err(unknown()),
        };
        let version = entity::update_in(
            tx,
            ctx,
            def,
            &id,
            data,
            version,
            ops.as_ref(),
            "page.update",
        )
        .await?;
        Ok((
            json!({"id": id, "version": version}),
            Changed::Page(id, "updated"),
        ))
    }

    async fn load_page(
        tx: &mut SqliteConnection,
        def: &EntityDef,
        id: &str,
    ) -> Result<Page, CommandError> {
        let sql = format!("SELECT data FROM {} WHERE id = ?", def.table);
        let data: Option<String> = sqlx::query_scalar(AssertSqlSafe(sql))
            .bind(id)
            .fetch_optional(&mut *tx)
            .await
            .map_err(anyhow::Error::from)?;
        let data = data.ok_or(CommandError::EntityNotFound)?;
        Ok(serde_json::from_str(&data).map_err(|e| anyhow!("stored page corrupt: {e}"))?)
    }

    async fn reject(&self, ctx: &Ctx, id: &str) -> Result<Value, CommandError> {
        let _one_at_a_time = self.decide.lock().await;
        let row = self.load_row(id).await?;
        if row.status != "proposed" {
            return Err(CommandError::ChangesetDecided);
        }
        let mut tx = self.begin().await?;
        self.decide(
            &mut tx,
            ctx,
            id,
            "rejected",
            None,
            Reject::NAME,
            "changeset.rejected",
            json!({"id": id, "proposed_by": row.proposed_by}),
        )
        .await?;
        tx.commit().await.map_err(anyhow::Error::from)?;
        Ok(json!({"id": id, "status": "rejected"}))
    }
}

/// What an applied op announces once the approval commits.
enum Changed {
    Page(String, &'static str),
    Settings(String),
    Piece(String),
}

/// A refusal of `composition.save` in a replay, at its op.
fn save_fail(n: usize, e: CommandError) -> Fail {
    match e {
        CommandError::Invalid(errors) => at(n, errors),
        CommandError::EntityConflict { .. } => {
            at(n, one("/base_version", "entity.conflict", "not the latest"))
        }
        e => Fail::Other(anyhow!(e)),
    }
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DecideInput {
    pub id: String,
}

/// `changeset.approve`: applies a proposed changeset as the approver.
pub struct Approve(Changesets);

/// `changeset.reject`: closes a proposed changeset without applying it.
pub struct Reject(Changesets);

#[async_trait]
impl Command for Approve {
    const NAME: &'static str = "changeset.approve";
    const DESCRIPTION: &'static str =
        "Approve a proposed changeset: run its ops as the approving person.";
    const PERMISSION: &'static str = "changeset:approve";
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = DecideInput;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, input: DecideInput) -> Result<Value, CommandError> {
        self.0.approve(ctx, &input.id).await
    }
}

#[async_trait]
impl Command for Reject {
    const NAME: &'static str = "changeset.reject";
    const DESCRIPTION: &'static str = "Reject a proposed changeset; nothing is applied.";
    const PERMISSION: &'static str = "changeset:approve";
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = DecideInput;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, input: DecideInput) -> Result<Value, CommandError> {
        self.0.reject(ctx, &input.id).await
    }
}

#[async_trait]
impl InboxSource for Changesets {
    fn name(&self) -> &'static str {
        "changeset"
    }

    async fn waiting(&self, ctx: &Ctx, limit: u32) -> anyhow::Result<Vec<InboxItem>> {
        if !ctx.actor.can("changeset:read") {
            return Ok(Vec::new());
        }
        // The rows first, then one connection for the previews: never two at once.
        let proposed = self.oldest_proposed(limit).await?;
        let mut conn = self.pool.acquire().await?;
        let mut out = Vec::new();
        for stored in proposed {
            let id = stored.id.clone();
            // One unreadable changeset is still listed, without its preview;
            // the log names its id only.
            let v = match self.view(&mut conn, stored.clone()).await {
                Ok(v) => v,
                Err(_) => {
                    tracing::warn!(changeset = %id, "changeset preview failed");
                    stored
                }
            };
            out.push(v);
        }
        // Each call only for a reader who holds its command's permission.
        let call = |command: &str, permission: &str, id: &str| {
            ctx.actor.can(permission).then(|| Call {
                command: command.to_owned(),
                input: json!({"id": id}),
            })
        };
        Ok(out
            .into_iter()
            .map(|v| InboxItem {
                source: "changeset",
                approve: call(Approve::NAME, Approve::PERMISSION, &v.id),
                reject: call(Reject::NAME, Reject::PERMISSION, &v.id),
                detail: json!({
                    "stale": v.stale,
                    "pages": v.changes.iter().map(|c| c.slug.as_str()).collect::<Vec<_>>(),
                }),
                id: v.id,
                summary: v.summary,
                created_at: v.created_at,
                expires_at: None,
                href: "/agent",
            })
            .collect())
    }

    async fn count(&self) -> anyhow::Result<u64> {
        let n: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM changeset WHERE status = 'proposed'")
            .fetch_one(&self.pool)
            .await?;
        Ok(u64::try_from(n)?)
    }
}
