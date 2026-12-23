//! Content: a drafted post waits for its owner (#389).
//!
//! What the writer itself needs: the checked shape of a draft, the refusals
//! a request answers with, and the engine files under `engine/`. The
//! commands that use them are not here yet.

pub mod claims;
pub mod draft;
pub mod refusal;
