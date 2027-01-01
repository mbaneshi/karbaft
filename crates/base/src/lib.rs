//! What every layer shares, under the page tree and the kernel.

pub mod field_errors;
pub mod hash;
pub mod slug;
pub mod text;
pub mod validate;

/// The `format` of a phone field.
pub const PHONE: &str = "phone";
