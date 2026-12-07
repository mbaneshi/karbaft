-- Unique slugs for the site module's page and post entities. Migrations run
-- before module registration, so the tables are created here with the same
-- DDL the entity engine uses (its CREATE TABLE IF NOT EXISTS then no-ops).
-- Index names follow `<table>_<field>_uq`, which the entity store maps to a
-- `<field>.taken` validation error.
CREATE TABLE IF NOT EXISTS site_page (
    id TEXT PRIMARY KEY, data TEXT NOT NULL, version INTEGER NOT NULL,
    search_key TEXT NOT NULL, created_at TEXT NOT NULL, updated_at TEXT NOT NULL,
    created_by TEXT, updated_by TEXT);
CREATE TABLE IF NOT EXISTS site_post (
    id TEXT PRIMARY KEY, data TEXT NOT NULL, version INTEGER NOT NULL,
    search_key TEXT NOT NULL, created_at TEXT NOT NULL, updated_at TEXT NOT NULL,
    created_by TEXT, updated_by TEXT);
CREATE UNIQUE INDEX IF NOT EXISTS site_page_slug_uq ON site_page (json_extract(data, '$.slug'));
CREATE UNIQUE INDEX IF NOT EXISTS site_post_slug_uq ON site_post (json_extract(data, '$.slug'));
