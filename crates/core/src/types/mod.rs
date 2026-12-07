//! Semantic types: one meaning, one normalizer, used by every layer.
//!
//! A schema property opts in with `x-type`; [`crate::entity::EntityDef`]
//! normalizes it on every write (dashboard, API, intake) and rejects what
//! does not normalize with the type's error code.

pub mod phone;

/// The `x-type` values the core understands.
pub const PHONE: &str = "phone";
