# Licences module, stage 1 Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** `sample-customer-7.karbaft.ir` lists all 4,902 licence types and shows each one's detail, from its own SQLite, at the old addresses.

**Architecture:** A new module crate `licenses` keeps its data in side tables (not entities: 168k rows need no dashboard CRUD). A batch command `licenses.import` fills them; a generic operator subcommand feeds it from a JSONL file exported from `~/sample-customer-7`. Two public pages (ADR 0026) render it.

**Tech Stack:** Rust, sqlx/SQLite, minijinja, Python 3 (exporter only).

**Spec:** `docs/superpowers/specs/2026-12-17-sample-customer-7-on-karbaft-design.md`

## Global Constraints

- The module imports `karb_core::sdk` only; no edit to `crates/core` (no kernel change).
- Module id `licenses`; tables `licenses_license`, `licenses_item`; all DDL `IF NOT EXISTS`.
- Addresses `/licenses` and `/licenses/{id}`, where `id` is the source `license_types.id`.
- Persian, RTL, Persian digits (`fa_digits`), Jalali dates; no script, no foreign asset.
- Licence data only. Never read `data/events*.sqlite`.
- Module licence `Apache-2.0`, as the other modules.
- Disk is tight: build with `CARGO_TARGET_DIR=/Users/bm/svelte-rust-stack/target`.

## Review Focus

- A site with the module but no data: `/licenses` and `/licenses/x` are 404, sitemap adds nothing.
- Importing the same file twice leaves counts unchanged; a licence's removed item disappears.
- `?page=abc`, `?page=0` show page 1; `?page=999999` is 404.
- Source text containing `<script>` or `&` is shown as text.
- A licence with no items, sector guide or issuer renders without empty headings or "None".

## Scope note

Spec stage 1 only. Search, compare, sectors, authorities, articles, the look and the guided flow are later plans. `/licenses/compare` (stage 2) must be mounted so it is not read as an id.

---

### Task 1: Module, tables and import command

**Files:**
- Create: `crates/modules/licenses/{Cargo.toml,module.toml,src/lib.rs,src/import.rs,tests/import.rs}`
- Modify: `crates/modules/all/{Cargo.toml,src/lib.rs}`, `crates/server/Cargo.toml` (feature `licenses`, in `default`)

**Interfaces:**
- Produces: `karb_module_licenses::Licenses`; command `licenses.import`, permission `licenses.manage`, `Autonomy::Never`, input `{"licenses":[LicenseIn]}`, output `{"imported": n}`.
- `LicenseIn { id, code: Option<String>, title, official_title: Option<String>, issuer: Option<String>, sector, introduction: Option<String>, guide: Option<String>, receive_method: Option<String>, issue_duration: Option<String>, validity: Option<String>, source_url, retrieved_at, items: Vec<ItemIn> }`
- `ItemIn { kind: "condition"|"document"|"inquiry"|"cost", seq: i64, label, description: Option<String>, amount: Option<String> }`

- [ ] **Step 1:** Run `scripts/new-karb licenses`, then delete the scaffold entity and its test. Move the module behind an optional dependency as `shop` is.
- [ ] **Step 2: Failing tests** in `tests/import.rs`, with `TestSite::new(vec![Box::new(Licenses)])`:
  - `imports_a_license_with_items`: one licence, two items; counts in the tables are 1 and 2.
  - `reimport_replaces_and_does_not_duplicate`: same id again with one item and a new title; counts 1 and 1, title is new.
  - `bad_kind_rolls_back_the_batch`: second licence has `kind: "x"`; `Invalid`, both tables empty.
  - `agent_and_visitor_cannot_import`: `run_as` with `agent()` and `visitor()` is an error.
- [ ] **Step 3:** `cargo test -p karb-module-licenses` — expect FAIL.
- [ ] **Step 4:** Implement in `src/import.rs`: one `db.write` transaction per batch; upsert by id, delete then insert its items; one `audit` per batch (`entity_type: "licenses_license"`, `event: "licenses_license.imported"`), because `commit` refuses unlogged writes. Index `licenses_license(title)` and `licenses_item(license_id, kind, seq)`.
- [ ] **Step 5:** Tests pass; `cargo test -p karb-core --test sdk_boundary` passes.
- [ ] **Step 6:** Commit `feat(licenses): module, tables and batch import`.

### Task 2: Operator import command

**Files:**
- Modify: `crates/server/src/main.rs` (`DataCommand`, `data_command`)
- Test: `crates/server/tests/cli.rs`

**Interfaces:**
- Produces: `karb data import --config <F> --command <name>.import --input <file.jsonl>`; each line is one command input. Prints `imported <lines> batches`.

- [ ] **Step 1: Failing tests:** `data_import_runs_each_line` (two lines, both applied); `data_import_refuses_other_commands` (`--command modules.set_enabled` exits non-zero, nothing changed); `data_import_stops_at_a_bad_line` (error names the line number; earlier lines stay).
- [ ] **Step 2:** Run `cargo test -p karb-server --test cli data_import` — expect FAIL.
- [ ] **Step 3:** Implement. Refuse a name not ending `.import`. Run through `Commands::run` with `Ctx::system` and an actor holding only `<module>.manage`. Read the file line by line.
- [ ] **Step 4:** Tests pass. Commit `feat(server): operator import for module data`.

### Task 3: Exporter

**Files:**
- Create: `scripts/export-licenses.py`, `scripts/test_export_licenses.py`

**Interfaces:**
- Consumes: `LicenseIn`/`ItemIn` from Task 1.
- Produces: `export-licenses.py <sample-customer-7.sqlite> <out.jsonl> [--batch 200]`.

- [ ] **Step 1: Failing test** on a three-licence SQLite built in the test with the source columns: two lines with `--batch 2`; `title` from `title_fa`, `issuer` from `org1_name`, `sector` from `license_facts`, items ordered by `(kind, seq)`; `issue_duration` joins value and unit; a NULL stays null.
- [ ] **Step 2:** Run `python3 -m unittest scripts/test_export_licenses.py` — expect FAIL.
- [ ] **Step 3:** Implement with the standard library only, opening the source with `?mode=ro`.
- [ ] **Step 4:** Test passes. Export the real file to a temp folder; expect 25 lines and 4,902 licences.
- [ ] **Step 5:** Commit `feat(scripts): export licence data to JSONL`.

### Task 4: Public pages and sitemap

**Files:**
- Create: `crates/modules/licenses/{src/pages.rs,templates/list.html,templates/detail.html,tests/pages.rs}`
- Modify: `crates/server/tests/h0_safety.rs` (`REVIEWED_PUBLIC_PAGES`)

**Interfaces:**
- Produces: `list_page`, `detail_page: fn(&mut Read, PageInput) -> PageFuture<'_>`; `addresses: fn(&mut Read) -> SitemapFuture<'_>`. Follow `crates/modules/shop/src/pages.rs`.

- [ ] **Step 1: Failing tests:** `empty_store_is_not_found`; `list_pages_thirty_at_a_time` (31 rows: page 1 has 30 in title order, page 2 has 1); `bad_page_numbers` (per Review Focus); `detail_groups_items_by_kind`; `unknown_id_is_not_found`; `sitemap_lists_index_and_every_license`; `detail_escapes_source_text` (render through the server test harness, title `<script>x</script>`).
- [ ] **Step 2:** `cargo test -p karb-module-licenses --test pages` — expect FAIL.
- [ ] **Step 3:** Implement. Templates extend `base.html`. Detail headings: «شرایط», «مدارک», «استعلام‌ها», «هزینه‌ها», omitted when empty; show the source link and the Jalali retrieval date. `intake: None`.
- [ ] **Step 4:** Add to `REVIEWED_PUBLIC_PAGES`: `("licenses", "/licenses", None, cfg!(feature = "licenses"))` and the `{id}` row, each with a one-line reason.
- [ ] **Step 5:** `cargo test -p karb-module-licenses && cargo test -p karb-server --test h0_safety` pass.
- [ ] **Step 6:** Commit `feat(licenses): public list, detail and sitemap`.

### Task 5: Pull request, then load the preview

**Files:**
- Modify: `.claude/CLAUDE.md` (record the 2026-12-16 priority: own sites onto KarBaft first)

- [ ] **Step 1:** `cargo test --workspace` passes. Open a PR to `dev`; CI green; merge.
- [ ] **Step 2 (founder's go):** release with `FEATURES=leads,appointments,shop,licenses the notes file vX.Y.Z "licences module"`. This also deploys to karbaft.ir, so read the script's feature guard first.
- [ ] **Step 3 (founder, sudo):** copy the binary and JSONL to the host; `sudo karb-ctl upgrade sample-customer-7 <binary>`; then `sudo karb-ctl exec sample-customer-7 -- data import --config /etc/karb/sample-customer-7.toml --command licenses.import --input <file>` (the file must be readable by the site's service user).
- [ ] **Step 4: Verify** on `https://sample-customer-7.karbaft.ir`: `/licenses` loads; the sitemap has 4,902 `/licenses/` addresses; 20 random licences match sample-customer-7.example in title, issuer and item counts; record memory use and page time in `docs/metrics.md`.
