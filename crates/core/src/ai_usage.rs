//! What one AI completion cost, as the provider reported it: a plain record
//! the wallet prices and the capability code fills.

use serde::{Deserialize, Serialize};

/// What one completion cost, as the provider reported it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct AiUsage {
    pub prompt_tokens: i64,
    pub completion_tokens: i64,
    /// The provider's own cost estimate in rials, when it sends one
    /// (AvalAI reports toman; the provider converts, x10).
    pub cost_rial: Option<i64>,
    /// The model that answered, as the provider named it.
    pub model: String,
    /// The provider id that answered; filled in by `AiSender`.
    #[serde(default)]
    pub provider: String,
    /// Prompt tokens served from the provider's cache (0 when not reported).
    #[serde(default)]
    pub cached_tokens: i64,
    /// Hidden reasoning tokens (0 when not reported).
    #[serde(default)]
    pub reasoning_tokens: i64,
    /// The provider's request id, for support and cost reconciliation.
    #[serde(default)]
    pub request_id: Option<String>,
}
