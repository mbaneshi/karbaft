//! The inbox: everything that waits for a person's decision.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// `GET`: what waits for the signed-in person ([`InboxView`]). Never cached.
pub const INBOX: &str = "/v1/inbox";

/// A command and its input, as a screen would run it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Call {
    pub command: String,
    pub input: Value,
}

/// One waiting decision. Personal data: `summary` and `detail` may hold a
/// draft or a proposal's input.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct InboxItem {
    /// `proposal`, `changeset`, or a module's source name.
    pub source: String,
    pub id: String,
    /// What the person reads.
    pub summary: String,
    pub created_at: String,
    pub expires_at: Option<String>,
    /// The dashboard path of this source's own screen.
    pub href: String,
    /// Run it to approve. Absent: the person must open `href`.
    pub approve: Option<Call>,
    pub reject: Option<Call>,
    /// Facts the source's screen shows; their shape is the source's.
    pub detail: Value,
}

/// The answer of [`INBOX`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct InboxView {
    /// Oldest first.
    pub items: Vec<InboxItem>,
    /// Sources that could not be read this time.
    pub failed: Vec<String>,
}
