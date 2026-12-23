//! The shared contract: what a program needs to know to talk to a karb site.
//!
//! Plain data types with their JSON form, the paths a client calls and the
//! error codes it may branch on. No I/O, no database, no async runtime: a
//! dashboard, a desktop or phone app, a device and an adapter all read these
//! same definitions.
//!
//! The types follow the API's version (`/v1`, ADR 0007): a field is added,
//! never renamed or removed. So every type reads past a field it does not
//! know, and `Autonomy`, `Kind` and `Shape` read a new value as `Unknown`: an
//! older client keeps working against a newer site.
//! `crates/server/tests/contract_matches.rs` reads a running site's answers
//! with these types and fails on a field they do not carry, so a field added
//! to an answer it reads fails the build until this crate has it. A field
//! that is optional here may still be removed there without it noticing.
//!
//! Where a type's doc line says "personal data", its content may name a
//! person: a client does not log it.

pub mod command;
pub mod inbox;
pub mod problem;
pub mod view;

pub use command::{Autonomy, CommandInfo, Tool, ToolFunction, Tools};
pub use inbox::{Call, InboxItem, InboxView};
pub use problem::Problem;
pub use view::{
    Definition, Kind, ModuleInfo, Node, ReadDecl, SettingsGroup, SettingsSchemas, Shape, SlotDecl,
    VariantInfo, Views,
};

/// The API version these types describe, and the prefix of every path.
pub const API: &str = "/v1";
