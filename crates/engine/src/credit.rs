//! What model calls cost, in USD micro-dollars.

use karb_core::capability::AiUsage;

/// Prices a model call. The runner asks for `estimate` before the call (for
/// the budget preflight) and `charge` after it (for the spend record and the
/// step's cost).
pub trait CostModel: Send + Sync {
    /// Conservative pre-call estimate in USD micro-dollars.
    fn estimate(&self) -> i64;
    /// What a finished call cost: (usd_micros, rial when known).
    fn charge(&self, usage: Option<&AiUsage>) -> (i64, Option<i64>);
}
