//! One queued command call: the unit a changeset holds. Its own file so the
//! piece library can build one without needing the changeset code.

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// One queued command call.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Op {
    pub command: String,
    pub input: Value,
}
