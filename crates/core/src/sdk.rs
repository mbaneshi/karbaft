//! The module SDK: everything a Karb (a module crate under `crates/modules/`)
//! may use from the engine. A module imports `karb_core::sdk::...` and
//! nothing else from `karb_core`; `tests/sdk_boundary.rs` fails the build
//! otherwise. What is not re-exported here is engine-internal and may change
//! without notice.
//!
//! # Declaring a module
//! A crate with a `module.toml` manifest, a type implementing [`Module`], and
//! one or more [`Entity`] types registered through [`ModuleBuilder::entity`].
//! Each entity becomes a table `<module>_<type>`, a validated store and the
//! generated commands `<type>.create|update|delete` (plus `<type>.intake` and
//! `<type>.erase` when declared). Guide: `docs/guides/new-karb.md`; scaffold:
//! `just new-karb <name>`.
//!
//! # Schema extensions
//! Entity fields carry dashboard and engine annotations through
//! `#[schemars(extend(...))]`:
//!
//! | key            | on       | meaning |
//! |----------------|----------|---------|
//! | `x-label`      | field    | Persian label |
//! | `x-widget`     | field    | `text`, `textarea`, `markdown`, `datetime`, `image`, `link`, `color`, ... |
//! | `x-hint`       | field    | one plain line under the field |
//! | `x-hidden`     | field    | kept and saved, never shown on the form |
//! | `x-show-when`  | field    | shown only while other fields hold given values |
//! | `x-labels`     | enum     | Persian label per `enum` value, same order |
//! | `x-type`       | field    | a semantic type the engine normalizes, e.g. [`PHONE`] |
//! | `x-ref`        | field    | the id of a row of another entity type (see below) |
//! | `x-order`      | struct   | the visible fields in form order |
//! | `x-icon`       | struct   | the menu icon of the entity's list (else a folder) |
//! | `x-section`    | struct   | the menu section id: `content` (default), `audience`, `money`, ... |
//! | `x-description`| struct   | one plain Persian line on what it holds (Daftar) |
//!
//! # References between entities (`x-ref`)
//! A field `#[schemars(extend("x-ref" = "lead"))] pub lead: String` (or
//! `Option<String>` for an optional reference) holds the id of a `lead` row.
//! The engine checks on every create and update that a changed, non-null
//! reference names an existing row (error code `ref` at `/data/<field>`),
//! refuses to delete a row something still points at
//! ([`CommandError::EntityReferenced`], HTTP 409 `entity.referenced`), and
//! the dashboard renders a searchable picker and the target's title in
//! lists. Single references only, no cascades; erasure of personal data
//! (`<type>.erase`, retention purge) is never blocked by a reference.
//!
//! # Retention
//! `Entity::RETENTION_DAYS` purges rows created before the cutoff (daily
//! sweep, event `<type>.purged` with cause `retention`, no values logged).
//! `Entity::RETENTION_WHERE` narrows it with an SQL condition ANDed on (`t` =
//! the row, `?1` = the cutoff), e.g. `"t.updated_at < ?1"`; it is compiled
//! against the schema at boot, so a typo stops the boot.
//!
//! # Tests
//! With the `testkit` feature (a module's dev-dependency),
//! `testkit::TestSite::new` builds a throwaway site with the given modules
//! and an owner in one call.

pub use crate::auth::{Actor, ActorKind};
pub use crate::command::{Autonomy, Command, CommandError, FieldErrors};
pub use crate::ctx::Ctx;
pub use crate::entity::Entity;
pub use crate::module::{Module, ModuleBuilder};
pub use crate::types::PHONE;

/// The connection an entity hook (`Entity::on_created`) writes through: the
/// create's own transaction.
pub use sqlx::SqliteConnection;

/// Re-exported so a module needs no direct dependency for these.
pub use anyhow;
pub use async_trait::async_trait;
pub use serde_json::{Value, json};

/// Owner notifications, queued on the caller's transaction.
pub mod notify {
    pub use crate::notify::owner;
}

/// A throwaway site for module tests (feature `testkit`).
#[cfg(feature = "testkit")]
pub use crate::testkit;
