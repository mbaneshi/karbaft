//! The document commands (stage 7, #725): history, open, revert, keep and
//! unkeep. Each checks the permission of the document's kind (the owner's
//! own, from [`super::KINDS`]) inside `execute`, because a command's static
//! permission cannot vary with its input. The static one is the page's:
//! pages are the kind most people hold, and it is never broader than a
//! kind's own. Events carry kinds, ids, version numbers and hashes, never a
//! body.

use super::{DocError, DocVersion, MAX_HISTORY, VersionMeta, sqlite};
use crate::command::{Autonomy, Command, CommandError, Commands, FieldErrors};
use crate::ctx::Ctx;
use crate::entity::{EntityDef, EntityStore};
use crate::eventlog::{self, NewEvent};
use crate::policy::{Decision, Policy};
use crate::settings::{SettingsError, SettingsStore};
use async_trait::async_trait;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::{SqliteConnection, SqlitePool};
use std::sync::Arc;

/// How many versions `document.history` returns when no limit is given.
pub const DEFAULT_HISTORY: u32 = 20;

/// What the commands reach: the owners' save paths and the actor's policy.
#[derive(Clone)]
pub struct Deps {
    pub pool: SqlitePool,
    pub policy: Arc<dyn Policy>,
    pub entities: EntityStore,
    /// The page entity, when the site module is built in.
    pub page: Option<Arc<EntityDef>>,
    pub settings: SettingsStore,
}

/// Registers the five `document.*` commands.
pub fn register(commands: &mut Commands, deps: Deps) {
    commands.register(History(deps.clone()));
    commands.register(Get(deps.clone()));
    commands.register(Revert(deps.clone()));
    commands.register(Pin(deps.clone()));
    commands.register(Unpin(deps));
}

/// Which permission of the kind a command needs.
#[derive(Clone, Copy)]
enum Need {
    Read,
    Write,
}

/// The kind's permission check. An unknown kind, or an id the kind cannot
/// have (the theme's is `"theme"`), is not found.
fn allow(deps: &Deps, ctx: &Ctx, kind: &str, id: &str, need: Need) -> Result<(), CommandError> {
    let access = super::access(kind).ok_or(CommandError::EntityNotFound)?;
    let permission = match need {
        Need::Read => access.read,
        Need::Write => access.write,
    };
    if let Decision::Deny { reason } = deps.policy.check(&ctx.actor, permission) {
        return Err(CommandError::Forbidden { reason });
    }
    if kind == super::THEME && id != "theme" {
        return Err(CommandError::EntityNotFound);
    }
    if kind == super::PAGE && deps.page.is_none() {
        return Err(CommandError::EntityNotFound);
    }
    Ok(())
}

fn db(e: impl Into<anyhow::Error>) -> CommandError {
    CommandError::Other(e.into())
}

/// A [`DocError`] as the command error a caller sees.
fn doc_error(e: anyhow::Error) -> CommandError {
    match e.downcast::<DocError>() {
        Ok(DocError::NoSuchVersion { .. }) => CommandError::EntityNotFound,
        Ok(DocError::LabelTooLong) => {
            let mut errors = FieldErrors::default();
            errors.insert(
                "/label".into(),
                "label.too_long".into(),
                format!("a label is at most {} characters", super::MAX_LABEL),
            );
            CommandError::Invalid(errors)
        }
        Ok(other) => CommandError::Other(other.into()),
        Err(e) => CommandError::Other(e),
    }
}

fn invalid(pointer: &str, code: &str, message: &str) -> CommandError {
    let mut errors = FieldErrors::default();
    errors.insert(pointer.into(), code.into(), message.into());
    CommandError::Invalid(errors)
}

/// Bidi embedding, override and isolate characters: they can make a label
/// read differently from what it holds.
fn is_bidi_control(c: char) -> bool {
    matches!(c, '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}')
}

/// A pin label as stored: trimmed, `None` when empty; control and bidi
/// control characters are refused.
fn label(raw: Option<&str>) -> Result<Option<String>, CommandError> {
    let Some(text) = raw.map(str::trim).filter(|t| !t.is_empty()) else {
        return Ok(None);
    };
    if text.chars().any(|c| c.is_control() || is_bidi_control(c)) {
        return Err(invalid(
            "/label",
            "label.invalid",
            "a label may not hold control or direction characters",
        ));
    }
    Ok(Some(text.to_owned()))
}

fn document_id(kind: &str, id: &str) -> String {
    format!("{kind}:{id}")
}

async fn append(
    tx: &mut SqliteConnection,
    ctx: &Ctx,
    command: &str,
    entity_id: &str,
    event: &str,
    after: Value,
) -> Result<(), CommandError> {
    eventlog::append(
        tx,
        ctx,
        Some(command),
        NewEvent {
            entity_type: "document",
            entity_id,
            event,
            before: None,
            after: Some(after),
            changed: None,
        },
    )
    .await
    .map_err(db)?;
    Ok(())
}

// ------------------------------------------------------------ history

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct HistoryInput {
    pub kind: String,
    pub id: String,
    /// Only versions older than this one.
    pub before: Option<i64>,
    /// At most this many, newest first (default 20, at most 100).
    pub limit: Option<u32>,
}

#[derive(Serialize)]
pub struct HistoryOutput {
    pub items: Vec<VersionMeta>,
}

struct History(Deps);

#[async_trait]
impl Command for History {
    const NAME: &'static str = "document.history";
    const DESCRIPTION: &'static str =
        "List a document's saved versions, newest first (page or theme); no bodies.";
    const PERMISSION: &'static str = "page:read";
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = HistoryInput;
    type Output = HistoryOutput;

    async fn execute(&self, ctx: &Ctx, i: HistoryInput) -> Result<HistoryOutput, CommandError> {
        allow(&self.0, ctx, &i.kind, &i.id, Need::Read)?;
        let limit = i.limit.unwrap_or(DEFAULT_HISTORY);
        if limit == 0 || limit > MAX_HISTORY {
            let mut errors = FieldErrors::default();
            errors.insert(
                "/limit".into(),
                "limit.range".into(),
                format!("limit is from 1 to {MAX_HISTORY}"),
            );
            return Err(CommandError::Invalid(errors));
        }
        let items = sqlite::history(&self.0.pool, &i.kind, &i.id, i.before, limit)
            .await
            .map_err(CommandError::Other)?;
        Ok(HistoryOutput { items })
    }
}

// ------------------------------------------------------------ get

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct VersionInput {
    pub kind: String,
    pub id: String,
    pub version: i64,
}

struct Get(Deps);

#[async_trait]
impl Command for Get {
    const NAME: &'static str = "document.get";
    const DESCRIPTION: &'static str = "Open one saved version of a document, with its body.";
    const PERMISSION: &'static str = "page:read";
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = VersionInput;
    type Output = DocVersion;

    async fn execute(&self, ctx: &Ctx, i: VersionInput) -> Result<DocVersion, CommandError> {
        allow(&self.0, ctx, &i.kind, &i.id, Need::Read)?;
        sqlite::version(&self.0.pool, &i.kind, &i.id, i.version)
            .await
            .map_err(CommandError::Other)?
            .ok_or(CommandError::EntityNotFound)
    }
}

// ------------------------------------------------------------ revert

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RevertInput {
    pub kind: String,
    pub id: String,
    /// The version to put back.
    pub version: i64,
    /// The document's version the caller last saw (its head).
    pub base: i64,
}

#[derive(Serialize)]
pub struct RevertOutput {
    /// The new version, whose body is the old one's.
    pub version: i64,
}

struct Revert(Deps);

impl Revert {
    /// The owner's save on `tx`; returns the new version.
    async fn save(
        &self,
        tx: &mut SqliteConnection,
        ctx: &Ctx,
        i: &RevertInput,
        body: Value,
    ) -> Result<i64, CommandError> {
        if i.kind == super::PAGE {
            let def = self.0.page.as_deref().ok_or(CommandError::EntityNotFound)?;
            return crate::entity::update_in(tx, ctx, def, &i.id, body, i.base, None, Self::NAME)
                .await;
        }
        // The theme: a stale base is the same conflict a page gives. Checked
        // here because `put_in_tx` with base 0 would take its INSERT path.
        let current = self.0.settings.version_in_tx(tx, "theme").await?;
        if current != i.base {
            return Err(CommandError::EntityConflict { current });
        }
        self.0
            .settings
            .put_in_tx(tx, ctx, Some(Self::NAME), "theme", body, i.base)
            .await
            .map_err(|e| match e {
                SettingsError::Conflict { current } => CommandError::EntityConflict { current },
                other => other.into(),
            })
    }
}

#[async_trait]
impl Command for Revert {
    const NAME: &'static str = "document.revert";
    const DESCRIPTION: &'static str = "Put an old version of a document back as a new version \
         (optimistic lock by base); the owner's checks apply.";
    const PERMISSION: &'static str = "page:write";
    const AUTONOMY: Autonomy = Autonomy::Ask;
    type Input = RevertInput;
    type Output = RevertOutput;

    async fn execute(&self, ctx: &Ctx, i: RevertInput) -> Result<RevertOutput, CommandError> {
        allow(&self.0, ctx, &i.kind, &i.id, Need::Write)?;
        let mut tx = self
            .0
            .pool
            .begin_with("BEGIN IMMEDIATE")
            .await
            .map_err(db)?;
        let old = sqlite::version(&mut *tx, &i.kind, &i.id, i.version)
            .await
            .map_err(CommandError::Other)?
            .ok_or(CommandError::EntityNotFound)?;
        let head = sqlite::head(&mut *tx, &i.kind, &i.id)
            .await
            .map_err(CommandError::Other)?;
        if head == Some(i.version) {
            return Err(invalid(
                "/version",
                "version.is_head",
                "this version is already the current one",
            ));
        }
        // Dropping `tx` on error rolls back the owner's row, its event and
        // its version.
        let to = self.save(&mut tx, ctx, &i, old.body).await?;
        let written = sqlite::version(&mut *tx, &i.kind, &i.id, to)
            .await
            .map_err(CommandError::Other)?
            .ok_or_else(|| db(anyhow::anyhow!("the owner's save wrote no version")))?;
        let after = json!({"kind": i.kind, "id": i.id, "from": i.version, "to": to,
                           "hash": written.meta.hash});
        let entity_id = document_id(&i.kind, &i.id);
        append(
            &mut tx,
            ctx,
            Self::NAME,
            &entity_id,
            "document.reverted",
            after,
        )
        .await?;
        tx.commit().await.map_err(db)?;
        match self.0.page.as_deref() {
            Some(def) if i.kind == super::PAGE => self.0.entities.changed(def, &i.id, "updated"),
            _ => self.0.settings.changed("theme"),
        }
        Ok(RevertOutput { version: to })
    }
}

// ------------------------------------------------------------ pin, unpin

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PinInput {
    pub kind: String,
    pub id: String,
    pub version: i64,
    /// A short name for the kept version (at most 60 characters).
    pub label: Option<String>,
}

#[derive(Serialize)]
pub struct PinOutput {
    pub version: i64,
}

struct Pin(Deps);

#[async_trait]
impl Command for Pin {
    const NAME: &'static str = "document.pin";
    const DESCRIPTION: &'static str =
        "Keep one version of a document: retention never deletes it. Optional short label.";
    const PERMISSION: &'static str = "page:write";
    const AUTONOMY: Autonomy = Autonomy::Ask;
    type Input = PinInput;
    type Output = PinOutput;

    async fn execute(&self, ctx: &Ctx, i: PinInput) -> Result<PinOutput, CommandError> {
        allow(&self.0, ctx, &i.kind, &i.id, Need::Write)?;
        let label = label(i.label.as_deref())?;
        let mut tx = self
            .0
            .pool
            .begin_with("BEGIN IMMEDIATE")
            .await
            .map_err(db)?;
        super::pin_in(&mut tx, ctx, &i.kind, &i.id, i.version, label.as_deref())
            .await
            .map_err(doc_error)?;
        let meta = sqlite::version(&mut *tx, &i.kind, &i.id, i.version)
            .await
            .map_err(CommandError::Other)?
            .ok_or(CommandError::EntityNotFound)?
            .meta;
        let mut after = json!({"kind": i.kind, "id": i.id, "version": i.version,
                               "hash": meta.hash});
        if let Some(label) = &label {
            after["label"] = json!(label);
        }
        let entity_id = document_id(&i.kind, &i.id);
        append(
            &mut tx,
            ctx,
            Self::NAME,
            &entity_id,
            "document.pinned",
            after,
        )
        .await?;
        tx.commit().await.map_err(db)?;
        Ok(PinOutput { version: i.version })
    }
}

struct Unpin(Deps);

#[async_trait]
impl Command for Unpin {
    const NAME: &'static str = "document.unpin";
    const DESCRIPTION: &'static str =
        "Stop keeping a version of a document; retention may then delete it.";
    const PERMISSION: &'static str = "page:write";
    const AUTONOMY: Autonomy = Autonomy::Ask;
    type Input = VersionInput;
    type Output = PinOutput;

    async fn execute(&self, ctx: &Ctx, i: VersionInput) -> Result<PinOutput, CommandError> {
        allow(&self.0, ctx, &i.kind, &i.id, Need::Write)?;
        let mut tx = self
            .0
            .pool
            .begin_with("BEGIN IMMEDIATE")
            .await
            .map_err(db)?;
        let version = sqlite::version(&mut *tx, &i.kind, &i.id, i.version)
            .await
            .map_err(CommandError::Other)?
            .ok_or(CommandError::EntityNotFound)?;
        if !super::unpin_in(&mut tx, &i.kind, &i.id, i.version)
            .await
            .map_err(CommandError::Other)?
        {
            return Err(CommandError::EntityNotFound);
        }
        let after = json!({
            "kind": i.kind,
            "id": i.id,
            "version": i.version,
            "hash": version.meta.hash,
        });
        let entity_id = document_id(&i.kind, &i.id);
        append(
            &mut tx,
            ctx,
            Self::NAME,
            &entity_id,
            "document.unpinned",
            after,
        )
        .await?;
        tx.commit().await.map_err(db)?;
        Ok(PinOutput { version: i.version })
    }
}
