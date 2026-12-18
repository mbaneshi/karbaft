//! Licences: a read-only reference catalogue of licence types (spec
//! `docs/superpowers/specs/2026-12-17-rah-andaz-on-karbaft-design.md`).
//! The data lives in side tables, not entities: thousands of rows need no
//! dashboard editing. The `licenses.import` batch command fills them and
//! public pages (ADR 0026) show them.
//!
//! Uses the engine only through `karb_core::sdk` (the boundary test
//! enforces it).

mod import;
mod pages;

pub use import::{Import, ImportInput, ItemIn, LicenseIn};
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
    CREATE INDEX IF NOT EXISTS licenses_item_by_license ON licenses_item (license_id, kind, seq);
    -- v2 (additive: the tables above are never altered). Who answers an inquiry,
    -- through which gateway, online or offline; who may apply; the family a
    -- licence belongs to once `licenses.derive` has run.
    CREATE TABLE IF NOT EXISTS licenses_item_meta (
        license_id TEXT NOT NULL,
        kind TEXT NOT NULL,
        seq INTEGER NOT NULL,
        gateway TEXT,
        mode TEXT,
        answered_by TEXT,
        PRIMARY KEY (license_id, kind, seq)
    );
    CREATE TABLE IF NOT EXISTS licenses_license_meta (
        license_id TEXT PRIMARY KEY,
        receiver_types TEXT,
        for_person INTEGER NOT NULL DEFAULT 0,
        for_company INTEGER NOT NULL DEFAULT 0,
        for_foreign INTEGER NOT NULL DEFAULT 0,
        family_id TEXT
    );
    CREATE INDEX IF NOT EXISTS licenses_license_meta_family ON licenses_license_meta (family_id);";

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
