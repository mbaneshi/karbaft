//! Licences: a read-only reference catalogue of licence types (spec
//! `docs/superpowers/specs/2026-12-17-rah-andaz-on-karbaft-design.md`).
//! The data lives in side tables, not entities: thousands of rows need no
//! dashboard editing. The `licenses.import` batch command fills them and
//! public pages (ADR 0026) show them.
//!
//! Uses the engine only through `karb_core::sdk` (the boundary test
//! enforces it).

mod import;
mod items;
mod pages;

pub use import::{Import, ImportInput, ItemIn, LicenseIn};
pub use items::{LicenseItem, LicenseItems, items};
pub use pages::{PAGE_SIZE, addresses, detail_page, list_page};

use karb_core::sdk::{Module, ModuleBuilder};

const SETUP: &str = "
    CREATE TABLE IF NOT EXISTS licenses_license (
        id TEXT PRIMARY KEY,
        code TEXT,
        title TEXT NOT NULL,
        official_title TEXT,
        issuer TEXT,
        sector TEXT NOT NULL,
        introduction TEXT,
        guide TEXT,
        receive_method TEXT,
        issue_duration TEXT,
        validity TEXT,
        source_url TEXT NOT NULL,
        retrieved_at TEXT NOT NULL
    );
    CREATE TABLE IF NOT EXISTS licenses_item (
        license_id TEXT NOT NULL,
        kind TEXT NOT NULL,
        seq INTEGER NOT NULL,
        label TEXT NOT NULL,
        description TEXT,
        amount TEXT,
        PRIMARY KEY (license_id, kind, seq)
    );
    CREATE INDEX IF NOT EXISTS licenses_license_title ON licenses_license (title, id);
    CREATE INDEX IF NOT EXISTS licenses_item_by_license ON licenses_item (license_id, kind, seq);";

pub struct Licenses;

impl Module for Licenses {
    fn manifest(&self) -> &'static str {
        include_str!("../module.toml")
    }
    fn register(&self, m: &mut ModuleBuilder) {
        m.setup(SETUP);
        m.command_with(|db| Import { db });
        pages::register(m);
    }
}
