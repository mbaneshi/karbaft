//! The errors of a command and the field errors an invalid input carries.
//! Their own file so the database layer can return them without needing the
//! command pipeline; `crate::command` re-exports them under their old paths.

use serde_json::Value;
use std::collections::BTreeMap;

/// Validation failures keyed by JSON pointer (`""` for the root): English
/// messages for developers, and the failing JSON-Schema keyword (or
/// `invalid`) for machines. Derefs to the messages.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FieldErrors {
    pub messages: BTreeMap<String, String>,
    pub codes: BTreeMap<String, String>,
}

impl FieldErrors {
    pub fn root(code: &str, message: String) -> FieldErrors {
        let mut e = FieldErrors::default();
        e.insert(String::new(), code.to_owned(), message);
        e
    }

    /// Keeps the first error seen for a pointer.
    pub fn insert(&mut self, pointer: String, code: String, message: String) {
        if !self.messages.contains_key(&pointer) {
            self.codes.insert(pointer.clone(), code);
            self.messages.insert(pointer, message);
        }
    }
}

impl std::ops::Deref for FieldErrors {
    type Target = BTreeMap<String, String>;
    fn deref(&self) -> &Self::Target {
        &self.messages
    }
}

#[derive(Debug, thiserror::Error)]
pub enum CommandError {
    #[error("forbidden: {reason}")]
    Forbidden { reason: String },
    #[error("needs approval")]
    NeedsApproval,
    /// Not confirmed, or changed since: what would happen now, and what confirms it.
    #[error("needs the person's confirmation")]
    ConfirmationNeeded { preview: Value, confirm: String },
    /// The command must be confirmed and cannot say what it would do.
    #[error("cannot be confirmed: no preview")]
    NoPreview,
    #[error("version conflict (current {current})")]
    Conflict { current: i64 },
    #[error("invalid input: {0:?}")]
    Invalid(FieldErrors),
    #[error("not found: {0}")]
    NotFound(String),
    #[error("unknown settings group")]
    UnknownGroup,
    #[error("entity not found")]
    EntityNotFound,
    #[error("entity version conflict (current {current})")]
    EntityConflict { current: i64 },
    /// A delete of a row that `count` rows of `by` still point at (`x-ref`).
    #[error("referenced by {count} {by} row(s) through {field}")]
    EntityReferenced {
        by: String,
        field: String,
        count: i64,
    },
    #[error("module is disabled")]
    ModuleDisabled,
    /// A module that is off because what was paid for it has ended.
    #[error("subscription ended")]
    SubscriptionEnded,
    #[error("unknown module")]
    ModuleUnknown,
    #[error("missing capability: {0}")]
    CapabilityMissing(String),
    /// A module that is sold on this site, with no entitlement for it.
    #[error("not entitled: {0}")]
    EntitlementMissing(String),
    #[error("changeset not found")]
    ChangesetNotFound,
    #[error("changeset already decided")]
    ChangesetDecided,
    #[error("a page changed after the changeset was proposed")]
    ChangesetStale,
    /// The payment gateway could not open a payment (C4).
    #[error("payment gateway unavailable")]
    PaymentUnavailable,
    /// One op of an approved changeset failed, so none was applied. The
    /// code is the op's own.
    #[error("operation {op} ({command}) failed, nothing was applied: {source}")]
    ChangesetOp {
        op: usize,
        command: String,
        source: Box<CommandError>,
    },
    /// No turn at the database's write lock within the wait limit
    /// (`db::begin_write`): nothing was done, the same request can be sent
    /// again.
    #[error("the server is busy; try again")]
    Busy,
    #[error(transparent)]
    Other(#[from] anyhow::Error),
}

impl CommandError {
    /// Stable, machine-readable; part of the public API contract.
    pub fn code(&self) -> &'static str {
        match self {
            CommandError::Forbidden { .. } => "auth.forbidden",
            CommandError::NeedsApproval => "command.needs_approval",
            CommandError::ConfirmationNeeded { .. } => "command.confirmation_needed",
            CommandError::NoPreview => "command.no_preview",
            CommandError::Conflict { .. } => "settings.conflict",
            CommandError::Invalid(_) => "validation.failed",
            CommandError::NotFound(_) => "command.not_found",
            CommandError::UnknownGroup => "settings.unknown_group",
            CommandError::EntityNotFound => "entity.not_found",
            CommandError::EntityConflict { .. } => "entity.conflict",
            CommandError::EntityReferenced { .. } => "entity.referenced",
            CommandError::ModuleDisabled => "module.disabled",
            CommandError::SubscriptionEnded => "subscription.ended",
            CommandError::ModuleUnknown => "module.unknown",
            CommandError::CapabilityMissing(_) => "capability.missing",
            CommandError::EntitlementMissing(_) => "entitlement.missing",
            CommandError::ChangesetNotFound => "changeset.not_found",
            CommandError::ChangesetDecided => "changeset.decided",
            CommandError::ChangesetStale => "changeset.stale",
            CommandError::PaymentUnavailable => "payment.unavailable",
            CommandError::ChangesetOp { source, .. } => source.code(),
            CommandError::Busy => "server.busy",
            CommandError::Other(_) => "internal",
        }
    }
}
