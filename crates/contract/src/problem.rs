//! The API's one error shape: RFC 9457 problem+json with a stable `code`.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;

/// The content type of every error answer.
pub const CONTENT_TYPE: &str = "application/problem+json";

/// An error answer. A client branches on `code`, never on `detail`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Problem {
    /// `/errors/<code>`.
    #[serde(rename = "type")]
    #[schemars(rename = "type")]
    pub type_: String,
    /// Stable: codes are added, never renamed (ADR 0007).
    pub code: String,
    pub title: String,
    /// The HTTP status.
    pub status: u16,
    /// English, for developers. Not shown to a person as it is.
    pub detail: String,
    /// With a `*.conflict` code: the version the write found.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub current_version: Option<i64>,
    /// With a one-time code: how many tries are left.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub left: Option<i64>,
    /// With `validation.failed`: JSON pointer to message (`""` is the root).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub errors: Option<BTreeMap<String, String>>,
    /// With `validation.failed`: JSON pointer to the failing keyword. With
    /// `entity.referenced`: a reason that has words of its own, at `""`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error_codes: Option<BTreeMap<String, String>>,
    /// With `command.confirmation_needed`: what the command would do now, in
    /// its own form, by convention `{"before": .., "after": ..}`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub preview: Option<Value>,
    /// With `command.confirmation_needed`: send the same request again with
    /// this in the header [`crate::command::CONFIRM_HEADER`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub confirm: Option<String>,
}

impl Problem {
    pub fn is(&self, code: &str) -> bool {
        self.code == code
    }

    /// `type` names the same code as `code`.
    pub fn well_formed(&self) -> bool {
        self.type_.strip_prefix("/errors/") == Some(self.code.as_str())
    }
}

/// Codes a client commonly branches on. The site may answer others.
pub mod codes {
    pub const UNAUTHENTICATED: &str = "auth.unauthenticated";
    pub const FORBIDDEN: &str = "auth.forbidden";
    pub const VALIDATION_FAILED: &str = "validation.failed";
    pub const MALFORMED: &str = "request.malformed";
    pub const RATE_LIMITED: &str = "rate_limited";
    pub const COMMAND_NOT_FOUND: &str = "command.not_found";
    /// An agent asked for a command a person must approve.
    pub const COMMAND_NEEDS_APPROVAL: &str = "command.needs_approval";
    /// A person confirms what `preview` says, or it has changed since.
    pub const COMMAND_CONFIRMATION_NEEDED: &str = "command.confirmation_needed";
    /// The command must be confirmed and has no preview: it does not run.
    pub const COMMAND_NO_PREVIEW: &str = "command.no_preview";
    pub const ENTITY_NOT_FOUND: &str = "entity.not_found";
    pub const ENTITY_CONFLICT: &str = "entity.conflict";
    pub const ENTITY_REFERENCED: &str = "entity.referenced";
    pub const MODULE_DISABLED: &str = "module.disabled";
    pub const INTERNAL: &str = "internal";
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_problem_reads_and_reads_past_an_unknown_field() {
        let p: Problem = serde_json::from_str(
            r#"{"type":"/errors/entity.conflict","code":"entity.conflict","title":"Conflict",
                "status":409,"detail":"changed","current_version":3}"#,
        )
        .unwrap();
        assert!(p.is(codes::ENTITY_CONFLICT) && p.well_formed());
        assert_eq!(p.current_version, Some(3));
        let extra =
            r#"{"type":"/errors/x","code":"x","title":"t","status":400,"detail":"d","new":1}"#;
        assert_eq!(serde_json::from_str::<Problem>(extra).unwrap().code, "x");
    }
}
