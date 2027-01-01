//! Licences: a read-only reference catalogue of licence types (the rah-andaz
//! design spec of 2026-12-17 in `docs/superpowers/specs/`).
//! The data lives in side tables, not entities: thousands of rows need no
//! dashboard editing. The `licenses.import` batch command fills them and
//! public pages (ADR 0026) show them.
//!
//! Uses the engine only through `karb_core::sdk` (the boundary test
//! enforces it).

mod block;
mod compare_page;
mod derive;
mod derive_cmd;
pub mod facts;
mod import;
mod items;
mod owner;
mod pages;
mod reads;
pub mod search;
mod sector_pages;
pub mod sectors;
pub mod summary;
mod tables;

pub use block::search_section;
pub use compare_page::{MAX_COMPARE, compare_page};
pub use derive::{BASE_KIT_SHARE, CheckRow, Derived, FamilyRow, Recipe, RecipeItem, derive};
pub use derive_cmd::{Derive, DeriveInput};
pub use import::{Import, ImportInput, ItemIn, LicenseIn, SectorIn};
pub use items::{LicenseItem, LicenseItems, has_licences, items};
pub use pages::{PAGE_SIZE, addresses, detail_page, list_page};
pub use sector_pages::{sector_page, sectors_page};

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
    -- Sector pages read one sector at a time.
    CREATE INDEX IF NOT EXISTS licenses_license_sector ON licenses_license (sector);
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
    CREATE INDEX IF NOT EXISTS licenses_license_meta_family ON licenses_license_meta (family_id);
    -- Written by `licenses.derive`.
    CREATE TABLE IF NOT EXISTS licenses_check (
        label TEXT PRIMARY KEY,
        answered_by TEXT,
        offline INTEGER NOT NULL,
        license_count INTEGER NOT NULL,
        is_base_kit INTEGER NOT NULL
    );
    CREATE TABLE IF NOT EXISTS licenses_family (
        id TEXT PRIMARY KEY,
        size INTEGER NOT NULL,
        sample_title TEXT NOT NULL
    );
    -- v3 (additive), written by the import: what the finder on `/licenses`
    -- searches (title, tags and issuer, folded) and filters and orders by; and
    -- the names of the sectors.
    CREATE TABLE IF NOT EXISTS licenses_finder (
        license_id TEXT PRIMARY KEY,
        title_n TEXT NOT NULL,
        tags_n TEXT NOT NULL,
        issuer_n TEXT NOT NULL,
        requirement_count INTEGER NOT NULL,
        offline_check_count INTEGER NOT NULL,
        issue_working_days INTEGER
    );
    CREATE TABLE IF NOT EXISTS licenses_sector (
        slug TEXT PRIMARY KEY,
        name TEXT NOT NULL
    );";

pub struct Licenses;

impl Module for Licenses {
    fn manifest(&self) -> &'static str {
        include_str!("../module.toml")
    }
    fn register(&self, m: &mut ModuleBuilder) {
        m.readiness(|db| owner::Licences { db });
        m.wording(owner::WORDS);
        m.setup(SETUP);
        for table in [
            tables::license(),
            tables::item(),
            tables::item_meta(),
            tables::license_meta(),
            tables::finder(),
            tables::sector(),
            tables::check(),
            tables::family(),
        ] {
            m.setup(table);
        }
        m.command_with(|db| Import { db });
        m.command_with(|db| Derive { db });
        pages::register(m);
        reads::register(m);
    }
}
