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
//! `#[schemars(extend(...))]`. The full list is `VOCABULARY` in
//! `crates/core/src/definition.rs`; an unknown keyword, a wrong value or an
//! unknown widget stops the boot.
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
//! # Side tables, hooks and custom commands
//! - `ModuleBuilder::setup(sql)`: idempotent DDL (`IF NOT EXISTS`) for the
//!   module's own tables, FTS5 indexes and triggers, run at every boot after
//!   its entity tables exist; every object named `<module>_...`, checked at
//!   boot (`reserved::check_module_ddl`).
//! - `Entity::on_created` / `on_updated` / `on_deleted`: run inside the write
//!   transaction (an `Err` rolls everything back); `on_deleted` also runs on
//!   erase and retention purge.
//! - `ModuleBuilder::command_with(|db| MyCommand { db })`: a command holding
//!   a [`Db`]. `db.write(NAME)` gives a [`Tx`]: entity writes
//!   (`create`/`update`/`delete`, own types only), `conn()` for side tables,
//!   and `audit(ctx, Audit { .. })` (field names only) or `audit_values`
//!   (ids, days, declared words, numbers; free text is refused). `commit` refuses a
//!   transaction that changed rows without logging an event (K1), unless every
//!   one of them is in a side table declared `.unlogged("why")`.
//!   `db.read()` is a snapshot that is always rolled back; `db.get`/`db.list`
//!   read the module's entities.
//!
//! # Public sources (UI primitives stage 4, Binding)
//! `ModuleBuilder::source(SourceDecl { .. })` declares a named public read a
//! page block may show: its record (no personal data: not an intake record,
//! no retention rule), the fields a visitor may see, the filters and a
//! maximum. A module block that reads names its own module's source in
//! `BlockDef.data.reads`. Checked at boot; the kernel keeps only the declared
//! fields and never returns more than the limit.
//!
//! # Public pages (ADR 0026)
//! `ModuleBuilder::address(PublicPage { .. })` mounts a page whose loader
//! reads through a read-only [`Read`]; `templates` ships its templates
//! (`<module>/<name>.html`), `sitemap` lists its addresses. Checked at boot.
//!
//! # App mounts (ADR 0027)
//! `ModuleBuilder::app_mount(AppMount { prefix })` reserves a first path
//! segment for a built browser app. The site config names its directory in
//! `[apps] <module id>`; without it nothing is served.
//!
//! # The base catalogue (UI primitives stage 5a)
//! The page blocks every site has are not kernel code: `crates/modules/blocks`
//! declares them as one [`catalogue::Catalogue`] and the server installs it
//! at boot with [`catalogue::install`], before any module registers its
//! blocks. The kernel checks every entry and keeps one table of every block
//! with its owner (the base catalogue, its own header and footer, modules).
//!
//! # Run-once jobs
//! `at(conn, ctx, module, Once { .. })` schedules a command to run once at a
//! set time, on the caller's own transaction; `cancel_key` cancels it while
//! it is pending. The command must be safe to run twice. A long one calls
//! `progress(pool, ctx, done, total, step)`, which renews its lease and returns
//! `karb_core::jobs::Flow::Stop` once a person has asked it to stop or the job is no longer
//! running. To end a job a person stopped as cancelled,
//! the command then returns an error; a command that returns `Ok` is recorded
//! `done` with the outcome `ok_after_stop`.
//!
//! # Subscriptions
//! `ModuleBuilder::on(SubscriptionDecl { .. })` runs a command when an event
//! is committed, now or after a delay, exactly once per event. The command
//! gets `{entity_type, entity_id, event, at}` and must be safe to run twice.
//!
//! # Tests
//! With the `testkit` feature (a module's dev-dependency),
//! `testkit::TestSite::new` builds a throwaway site with the given modules
//! and an owner in one call.

pub use crate::address::{Address, Answer, KeyHolder, Method, Refuse, Request, Takes, Who};
pub use crate::agent_door::{Offered, Refused as AgentRefused};
pub use crate::auth::{Actor, ActorKind};
/// The stored text of a time: fixed width, so text order is time order.
pub use crate::clock::to_db;
pub use crate::command::{Autonomy, Caller, Command, CommandError, Effect, FieldErrors, OnceBy};
pub use crate::ctx::Ctx;
pub use crate::customer::Customer;
pub use crate::entity::{Entity, PublicRule};
pub use crate::hash::Secret;
pub use crate::inbox_item::{Call, InboxItem, InboxSource};
pub use crate::jobs::{JobDecl, Lane, Once, at, cancel_key, progress};
pub use crate::module::{AppMount, Module, ModuleBuilder};
pub use crate::module_db::{Audit, Db, Read, Tx};
pub use crate::money::{
    Currency, Money, display as display_money, parse_major, toman, toman_number,
};
pub use crate::named_read::NamedRead;
pub use crate::owner_work::{Missing, OwnerStep, Readiness, WaitingCount, WaitingCounts, Waits};
pub use crate::portuguese;
pub use crate::proposal::{Provenance, Submitted, Why};
pub use crate::public_page::{
    PageError, PageFuture, PageInput, PublicPage, SitemapEntry, SitemapFuture,
};
pub use crate::record_hook::RecordHook;
pub use crate::records::{Find, Records};
pub use crate::settings::{SettingsGroup, base_lang_in};
pub use crate::settings::{country_in, currency_in, mobile_in, zone_in};
pub use crate::shape_change::Change;
pub use crate::side_table::{Column, SideTable};
pub use crate::site::action::BlockAct;
pub use crate::site::source::{BlockRead, SourceDecl, SourceQuery};
pub use crate::site::{Accepts, BlockData, BlockDef, Layout, ModuleBlock, Slot, Variant};
pub use crate::site_facts::Site;
pub use crate::subscription::SubscriptionDecl;
pub use crate::text::Lang;
pub use crate::types::PHONE;
/// The canonical Iranian mobile (`0912…`) of any accepted spelling; the
/// normalizer behind `x-type phone`.
pub use crate::types::phone::normalize_ir_mobile;
pub use crate::types::phone::{Country, local_mobile};

/// The connection an entity hook (`Entity::on_created`) writes through: the
/// create's own transaction.
pub use sqlx::SqliteConnection;

/// Re-exported so a module needs no direct dependency for these.
pub use anyhow;
pub use async_trait::async_trait;
pub use serde_json::{Value, json};
/// For queries on `Tx::conn()` / `Read::conn()` (`sdk::sqlx::query(..)`).
pub use sqlx;

/// Owner notifications, queued on the caller's transaction.
pub mod notify {
    pub use crate::notify::{owner, owner_via};
}

/// The transactional outbox: `enqueue(tx, ctx, "sms" | "bale", recipient,
/// body)` queues a message that exists only if the caller's transaction
/// commits. Commands never call a provider themselves (K5).
pub mod outbox {
    pub use crate::outbox::{Progress, Stage, enqueue, not_gone_out, progress, withdraw};
}

/// Bindings and the read through a source, as the renderer runs them (for a
/// module's tests of its own sources).
pub mod source {
    pub use crate::site::source::{Bind, bind_errors, binding_of, read, source};
}

/// The base block catalogue: the page blocks every site has
/// (`crates/modules/blocks`). Installed once at boot; a module adds its own
/// blocks with `ModuleBuilder::block`.
pub mod catalogue {
    pub use crate::site::blocks::{Catalogue, install};
}

/// The Jalali calendar and Persian digits.
pub use crate::jalali;

/// A throwaway site for module tests (feature `testkit`).
#[cfg(feature = "testkit")]
pub use crate::testkit;
