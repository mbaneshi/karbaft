//! The studio as a karb module: a stored composition and the one command
//! that edits it.
//!
//! - Record `studio_composition`: a title and the document. Its generated
//!   `create` / `update` / `delete` check the document with the same rules
//!   as an edit, so nothing invalid is stored whichever command wrote it.
//! - `studio_composition.change`: a list of [`Op`]s applied as a whole on
//!   the version the caller saw (`base`). A stale base is a conflict.
//! - Versions: the record is `VERSIONED`, so every save writes a version to
//!   the kernel's document store (ADR 0043) in the save's own transaction,
//!   numbered by the record's version. There is no second counter.
//!
//! Drawing and storing files is in `addresses.rs`.

use karb_core::sdk::{
    Autonomy, Command, CommandError, Ctx, Db, Entity, FieldErrors, Module, ModuleBuilder, Value,
    anyhow, async_trait, json,
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::{Canvas, Composition, EditError, Issue, Kind, Op, Track, TrackKind, limits};

/// The record type. `composition` alone is the kernel's page-building
/// record, so this one carries the module's name.
pub const TYPE: &str = "studio_composition";

/// An empty carousel a person can start from: the Instagram portrait size,
/// one track for titles and one for bodies.
pub fn starter_carousel() -> Composition {
    let track = |id: &str| Track {
        id: id.to_owned(),
        kind: TrackKind::Visual,
        items: Vec::new(),
    };
    Composition {
        canvas: Some(Canvas {
            width: 1080,
            height: 1350,
        }),
        tracks: vec![track("title"), track("body")],
        ..Composition::new(Kind::Paged)
    }
}

fn starter_value() -> Value {
    serde_json::to_value(starter_carousel()).expect("a composition serialises")
}

/// A stored composition. `document` is a [`Composition`]; it is kept as
/// plain JSON here so the record's form schema stays flat, and checked by
/// [`Entity::check`]. The dashboard's studio screen shows it, so the record
/// has no menu entry of its own (`x-menu`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[schemars(extend(
    "x-order" = ["title", "document"],
    "x-icon" = "images",
    "x-section" = "content",
    "x-menu" = false,
    "x-description" = "کاروسل‌ها و پوسترهایی که در استودیو ساخته می‌شوند؛ هر کدام صفحه‌هایی از متن و رنگ که به تصویر تبدیل می‌شود."
))]
pub struct StoredComposition {
    #[schemars(length(min = 1, max = 200), extend("x-label" = "عنوان", "x-widget" = "text"))]
    pub title: String,
    #[serde(default = "starter_value")]
    #[schemars(extend("x-label" = "سند", "x-hidden" = true))]
    pub document: Value,
}

/// The first broken rule of a document, as `(code, words)`; `None` when it
/// is a valid composition whose props the renderer accepts.
fn first_problem(document: &Value) -> Option<(&'static str, String)> {
    let Ok(composition) = serde_json::from_value::<Composition>(document.clone()) else {
        return Some((
            "studio.document.shape",
            "the document is not a composition of this format".into(),
        ));
    };
    let issues = match composition.validate() {
        Err(issues) => issues,
        Ok(()) => composition.presentation_issues(),
    };
    issues.first().map(|i| (i.code, words(&issues)))
}

fn words(issues: &[Issue]) -> String {
    issues
        .iter()
        .map(Issue::to_string)
        .collect::<Vec<_>>()
        .join("; ")
}

impl Entity for StoredComposition {
    const TYPE: &'static str = TYPE;
    const LABEL: &'static str = "کاروسل";
    const LABEL_PLURAL: &'static str = "استودیو";
    const TITLE_FIELD: &'static str = "title";
    /// Nothing is copied into the event log: a title and a page's text are
    /// the owner's words. An event says that a save happened, and to which id.
    const AUDIT_VALUES: &'static [&'static str] = &[];
    const VERSIONED: bool = true;

    fn check(data: &Value) -> Vec<(String, String)> {
        first_problem(&data["document"])
            .map(|(code, _)| ("/document".to_owned(), code.to_owned()))
            .into_iter()
            .collect()
    }
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ChangeInput {
    pub id: String,
    /// The version the caller last saw.
    pub base: i64,
    /// Applied in order, as a whole.
    #[schemars(length(min = 1, max = 500))]
    pub ops: Vec<Op>,
}

fn invalid(pointer: String, code: &str, message: String) -> CommandError {
    let mut errors = FieldErrors::default();
    errors.insert(pointer, code.to_owned(), message);
    CommandError::Invalid(errors)
}

/// `studio_composition.change`: the only edit of a stored composition that
/// is made of ops. People and the agent use the same one.
pub struct Change {
    db: Db,
}

#[async_trait]
impl Command for Change {
    const NAME: &'static str = "studio_composition.change";
    const DESCRIPTION: &'static str = "Edit a stored composition (a carousel) with a list of \
        ops applied as a whole on the version you last saw. Either every op applies and the \
        result is valid, or nothing changes.";
    const PERMISSION: &'static str = "studio_composition:write";
    /// A write an agent could reach: it waits for a person.
    const AUTONOMY: Autonomy = Autonomy::Ask;
    type Input = ChangeInput;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, input: ChangeInput) -> Result<Value, CommandError> {
        let planned = self.plan(&input).await?;
        let mut tx = self.db.write(Self::NAME).await?;
        // The lock is the record's own: a save that slipped in since the
        // plan was made turns this update into a conflict.
        let version = tx
            .update(ctx, TYPE, &input.id, planned.after, input.base)
            .await?;
        tx.commit().await?;
        Ok(json!({"id": input.id, "version": version, "pages": planned.pages}))
    }

    /// The same checks as `execute`, and nothing written: this is the
    /// preview a proposal carries, so an agent's edit can wait for a person.
    /// `before` is the stored record, only for a caller who may read it.
    async fn dry_run(&self, ctx: &Ctx, input: ChangeInput) -> Result<Option<Value>, CommandError> {
        let planned = self.plan(&input).await?;
        let before = if ctx.actor.can(&format!("{TYPE}:read")) {
            planned.before
        } else {
            Value::Null
        };
        Ok(Some(json!({"before": before, "after": planned.after})))
    }
}

/// A change worked out against the stored record, not yet written.
struct Planned {
    /// The record's data as stored.
    before: Value,
    /// The record's data with the ops applied.
    after: Value,
    pages: u32,
}

impl Change {
    /// Reads the record, checks `base`, applies the ops and checks the
    /// result. Every refusal of the command is decided here.
    async fn plan(&self, input: &ChangeInput) -> Result<Planned, CommandError> {
        if input.ops.is_empty() || input.ops.len() > limits::OPS {
            return Err(invalid(
                "/ops".into(),
                "studio.edit.ops_count",
                format!("a change holds 1 to {} ops", limits::OPS),
            ));
        }
        let row = self
            .db
            .get(TYPE, &input.id)
            .await?
            .ok_or(CommandError::EntityNotFound)?;
        let current = row["version"].as_i64().unwrap_or_default();
        if current != input.base {
            return Err(CommandError::EntityConflict { current });
        }
        let before = row["data"].clone();
        let composition: Composition =
            serde_json::from_value(before["document"].clone()).map_err(|_| {
                CommandError::Other(anyhow::anyhow!(
                    "stored composition {} does not parse",
                    input.id
                ))
            })?;
        let next = composition.apply(&input.ops).map_err(|e| match e {
            EditError::Op {
                index,
                code,
                message,
            } => invalid(format!("/ops/{index}"), code, message),
            EditError::Invalid(issues) => invalid(
                "/ops".into(),
                issues.first().map_or("studio.invalid", |i| i.code),
                words(&issues),
            ),
        })?;
        let refused = next.presentation_issues();
        if !refused.is_empty() {
            // Each refusal under its own place, so a form can name the slot.
            let mut errors = FieldErrors::default();
            for issue in &refused {
                let named = ["studio.slot.", "studio.template."]
                    .iter()
                    .any(|p| issue.code.starts_with(p));
                errors.insert(
                    if named {
                        format!("/ops/{}", issue.at)
                    } else {
                        "/ops".to_owned()
                    },
                    issue.code.to_owned(),
                    issue.message.clone(),
                );
            }
            return Err(CommandError::Invalid(errors));
        }
        let mut after = before.clone();
        after["document"] =
            serde_json::to_value(&next).map_err(|e| CommandError::Other(e.into()))?;
        Ok(Planned {
            before,
            after,
            pages: next.page_count(),
        })
    }
}

pub struct Studio;

impl Module for Studio {
    fn manifest(&self) -> &'static str {
        include_str!("../module.toml")
    }
    fn register(&self, m: &mut ModuleBuilder) {
        m.entity::<StoredComposition>();
        m.command_with(|db| Change { db });
        #[cfg(feature = "takumi")]
        {
            use crate::addresses::{Export, ExportNow, Preview, Starter};
            m.command_with(|db| Export { db });
            m.address(Preview);
            m.address(Starter);
            m.address(ExportNow);
        }
    }
}
