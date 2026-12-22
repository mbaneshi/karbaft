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
//! Drawing and storing files is not here: the server calls
//! [`crate::PageRenderer`] and writes to the site's own storage.

use karb_core::sdk::{
    Autonomy, Command, CommandError, Ctx, Db, Entity, FieldErrors, Module, ModuleBuilder, Value,
    async_trait, json,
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
        let mut data = row["data"].clone();
        let composition: Composition =
            serde_json::from_value(data["document"].clone()).map_err(|_| {
                CommandError::Other(karb_core::sdk::anyhow::anyhow!(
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
        if let Some(first) = refused.first() {
            return Err(invalid("/ops".into(), first.code, words(&refused)));
        }
        let pages = next.page_count();
        data["document"] =
            serde_json::to_value(&next).map_err(|e| CommandError::Other(e.into()))?;
        let mut tx = self.db.write(Self::NAME).await?;
        // The lock is the record's own: a save that slipped in since the
        // read above makes this update a conflict.
        let version = tx.update(ctx, TYPE, &input.id, data, input.base).await?;
        tx.commit().await?;
        Ok(json!({"id": input.id, "version": version, "pages": pages}))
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
    }
}
