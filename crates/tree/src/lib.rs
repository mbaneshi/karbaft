//! The pure part of the page tree, under the kernel: the nodes, the blocks
//! and what checks them. No database, no `karb-core`.

pub mod action;
pub mod blocks;
pub mod composition;
pub mod definition;
pub mod expand;
pub mod layout;
pub mod node;
pub mod page;
pub mod source;
pub mod stored_shapes;
pub mod translatable;
pub mod translation_text;

/// The `format` of a phone field.
pub const PHONE: &str = "phone";
