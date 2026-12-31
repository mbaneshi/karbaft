//! The errors of a command and the field errors an invalid input carries.
//! Their own file so the database layer can return them without needing the
//! command pipeline; `crate::command` re-exports them under their old paths.

use serde_json::Value;

pub use karb_base::field_errors::FieldErrors;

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
    /// Why, when the error is about what one row holds; the words are safe for
    /// a log. `None`: it is not the row's, and whoever goes through rows stops
    /// there, for the database's own error is no bad row.
    ///
    /// The row's are a record that is refused, a record it names that is gone
    /// or still named, a text that doesn't parse, and words of our own
    /// (`anyhow!("slot.taken")`). For whoever writes such words:
    ///
    /// - Never the database's error in them (`{e}`): it would pass for the
    ///   row's. `.context("…")` keeps it what it is; `error_words.rs` watches.
    /// - A value with `{:?}`, not `{}`: what is quoted is taken out here.
    /// - A row that can hit a unique key: turn that error into words of our own
    ///   where it happens, as `slot.taken`. Left as the database's, that one
    ///   row stops every round.
    pub fn row_fault(&self) -> Option<String> {
        match self {
            CommandError::Invalid(errors) => {
                // An address is made of the data's own keys, which may be free.
                let of =
                    |(field, code): (&String, &String)| format!("{} {code}", without_values(field));
                let all: Vec<String> = errors.codes.iter().map(of).collect();
                Some(all.join(", "))
            }
            CommandError::EntityNotFound | CommandError::EntityReferenced { .. } => {
                Some(self.code().to_owned())
            }
            CommandError::ChangesetOp { source, .. } => source.row_fault(),
            CommandError::Other(e) => {
                // A hook's error comes wrapped.
                if let Some(inner) = e.downcast_ref::<CommandError>() {
                    return inner.row_fault();
                }
                // Words alone: a remark put before the database's error is not.
                let words = e.chain().count() == 1 && (e.is::<String>() || e.is::<&'static str>());
                let unread = e.is::<serde_json::Error>() || e.is::<chrono::ParseError>();
                (words || unread).then(|| without_values(&e.to_string()))
            }
            CommandError::Forbidden { .. }
            | CommandError::NeedsApproval
            | CommandError::ConfirmationNeeded { .. }
            | CommandError::NoPreview
            | CommandError::Conflict { .. }
            | CommandError::NotFound(_)
            | CommandError::UnknownGroup
            | CommandError::EntityConflict { .. }
            | CommandError::ModuleDisabled
            | CommandError::SubscriptionEnded
            | CommandError::ModuleUnknown
            | CommandError::CapabilityMissing(_)
            | CommandError::EntitlementMissing(_)
            | CommandError::ChangesetNotFound
            | CommandError::ChangesetDecided
            | CommandError::ChangesetStale
            | CommandError::PaymentUnavailable
            | CommandError::Busy => None,
        }
    }
}

/// An error's words without what a person may have written. It may quote a
/// value: from the first quotation mark to the last all goes, to the end when
/// it stands alone, and so does every word with more than three digits.
fn without_values(words: &str) -> String {
    let mark = |c| c == '"' || c == '`';
    let words = match (words.find(mark), words.rfind(mark)) {
        (Some(first), Some(last)) if first < last => {
            format!("{}…{}", &words[..first], &words[last + 1..])
        }
        (Some(only), _) => format!("{}…", &words[..only]),
        _ => words.to_owned(),
    };
    let number = |w: &str| w.chars().filter(|c| c.is_numeric()).count() > 3;
    let plain = words.split(' ').map(|w| if number(w) { "…" } else { w });
    plain.collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;
    use anyhow::anyhow;

    fn other(e: impl Into<anyhow::Error>) -> CommandError {
        CommandError::Other(e.into())
    }

    #[test]
    fn the_reason_holds_nothing_a_person_wrote() {
        let of = |words: &str| other(anyhow!(words.to_owned())).row_fault().unwrap();
        assert_eq!(of("slot.taken"), "slot.taken");
        assert_eq!(
            of("invalid type: string \"مریم \\\"م\\\" الف\", expected u32 at line 1"),
            "invalid type: string …, expected u32 at line 1"
        );
        assert_eq!(
            of("invalid type: integer `912`, expected a string"),
            "invalid type: integer …, expected a string"
        );
        assert_eq!(of("cut short: \"مریم الف"), "cut short: …");
        assert_eq!(of("to 09121234567 or ۰۹۱۲۱۲۳ now"), "to … or … now");
        let mut refused = FieldErrors::default();
        let message = "912 is not of type \"string\"".to_owned();
        refused.insert("/data/mobile".into(), "type".into(), message);
        let free = "/data/answers/09121234567".to_owned();
        refused.insert(free, "type".into(), "is not a text".into());
        let refused = CommandError::Invalid(refused);
        assert_eq!(refused.row_fault().unwrap(), "… type, /data/mobile type");
    }

    #[test]
    fn a_rows_own_error_has_a_reason() {
        let taken = || other(anyhow!("slot.taken"));
        let unread = serde_json::from_str::<u8>("x").unwrap_err();
        let late = "x".parse::<chrono::DateTime<chrono::Utc>>().unwrap_err();
        for e in [
            taken(),
            other(taken()),
            other(unread),
            other(late),
            CommandError::Invalid(FieldErrors::default()),
            CommandError::EntityNotFound,
            other(CommandError::EntityNotFound),
        ] {
            assert!(e.row_fault().is_some(), "{e:?}");
        }
    }

    /// Bare, with a remark before it, and out of a hook.
    #[test]
    fn the_databases_error_is_no_rows() {
        let disk = || sqlx::Error::PoolTimedOut;
        let said = anyhow::Error::from(disk()).context("the event");
        let format = anyhow::Error::from(disk()).context(format!("row {}", 7));
        for e in [
            other(disk()),
            other(said),
            other(format),
            other(other(disk())),
            CommandError::Busy,
            CommandError::EntityConflict { current: 2 },
            CommandError::ModuleDisabled,
        ] {
            assert_eq!(e.row_fault(), None, "{e:?}");
        }
    }
}
