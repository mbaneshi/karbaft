# Licences import v2 Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** the licences module carries what the journeys roadmap and sample customer 7's filters still lack: who answers each check, online or offline, the gateway, who may apply, which licences share the same requirements, and which checks make up the base kit.

**Architecture:** raw fields come from the exporter and the import (new optional fields, new side tables, no change to the stage 1 tables). The derived facts (base kit, families) are **computed inside KarBaft** by a pure function behind a new command `licenses.derive`, and proven equal to sample customer 7's own values on the real data. A small read function exposes all of it. No kernel change.

**Tech Stack:** Rust (`karb_core::sdk` only), SQLite side tables, Python 3 standard library (exporter).

**Spec:** the founder approved a licences import v2 on 2026-12-18 (open point 2 of `2026-12-18-journeys-implementation.md`, Task 0 step 3 and the "Founder-gated steps"). Source of the fields: `2026-12-17-sample-customer-7-on-karbaft-design.md` and the real catalogue (findings below). Parent: `2026-12-17-licenses-module-stage1.md`.

## What the data says (checked 2026-12-18 on `sample-customer-7.sqlite`, read-only)
- Every inquiry item (40,363) carries `answer_reference` (the authority), `gateway` and `mode` (`برخط` or `غیر برخط`); the other kinds carry none. 81 distinct authorities = sample customer 7's 81. Each inquiry label has exactly one authority.
- `receiver_types` is set on all 4,902 licences. sample customer 7's applicant flags equal a plain substring rule on it (`اشخاص حقیقی`, `اشخاص حقوقی`, `اتباع خارجی`): 0 differences.
- **Base kit** = the inquiry labels asked by at least 50 % of the 4,896 licences that have a guide: 9 labels. **Family** = licences with the same set of `kind:label` over inquiry, condition and document: 1,931 families, the largest 824. Re-computed outside sample customer 7's code, both match its stored values exactly.
- Hence **compute, do not copy**: after the cut-over KarBaft owns the catalogue and must derive these itself; sample customer 7's stored values become the test oracle.

## Global Constraints
- Modules use only `karb_core::sdk`. **No file under `crates/core` changes; no `core-change` label.** Shared files touched outside `crates/modules/licenses/`: `scripts/export-licenses.py`, `scripts/test_export_licenses.py`, one guide page.
- **Additive and backward compatible:** the stage 1 tables are not altered (SQLite cannot add a column idempotently in module setup), v2 data lives in new side tables created `IF NOT EXISTS`; a stage 1 JSONL (no new fields) still imports; `deny_unknown_fields` stays.
- Text is stored byte for byte. Public catalogue data only; the exporter reads licence tables only, read-only. **Never read `data/events*.sqlite`.**
- K6: audit events name fields and counts, never values. `licenses.import` and `licenses.derive` stay permission `licenses:manage`, `Autonomy::Never`.
- Tests use run-time generated values for any secret-like string. Gate: `cargo test -p karb-module-licenses -p karb-module-journeys`, `cargo clippy -D warnings`, `cargo fmt --check`, `python3 -I -m unittest scripts/test_export_licenses.py`.
- Disk is tight: run only the crates named above; the full workspace runs in CI.
- Only the release-agent merges; open PRs and report numbers.

## Review Focus
1. A stage 1 batch (none of the new fields) still imports as before, and a licence re-imported with different items has its derived facts cleared until `licenses.derive` runs again (tasks 2, 3).
2. `licenses.derive` on an empty catalogue, or one where no licence has a guide, does not divide by zero or fail: it leaves empty tables (task 3).
3. A licence with no inquiry, condition or document items has no family, and several such licences never merge into one family (task 3).
4. New or odd `mode`, `gateway` and authority words are kept as written; offline is exactly "the mode contains `غیر`", online is `برخط`, blank is neither (tasks 2, 3).
5. The read function on a site that never ran `licenses.derive` returns the raw fields and "no family, no base kit", not an error (task 4).

## Task 1: Exporter v2
**Files:** Modify `scripts/export-licenses.py`, `scripts/test_export_licenses.py`.
**Interfaces:** Each item gains `gateway`, `mode`, `answered_by` (from `gateway`, `mode`, `answer_reference`; blank becomes `null`); each licence gains `receiver_types`. New flag `--oracle <file>`: writes JSON `{"families": [[license ids...], ...], "base_kit": [labels], "authorities": [names], "applicant": {id: [person, company, foreign]}}` from sample customer 7's own derived tables (`license_facts`, `license_checks`, `license_authorities`).
- [ ] Failing tests: `new_item_fields_are_exported`, `blank_new_fields_are_null`, `receiver_types_are_exported`, `old_fields_are_unchanged`, `oracle_lists_families_base_kit_authorities_and_flags`, `source_still_opened_read_only`.
- [ ] Implement; tests pass. Commit.

## Task 2: Import v2 and side tables
**Files:** Modify `crates/modules/licenses/src/lib.rs` (`SETUP`), `src/import.rs`; Test `tests/import.rs`.
**Interfaces:** `ItemIn` gains `gateway`, `mode`, `answered_by` and `LicenseIn` gains `receiver_types` (all `Option<String>`, `#[serde(default)]`, each at most 200 characters). New tables `licenses_item_meta (license_id, kind, seq, gateway, mode, answered_by, PRIMARY KEY (license_id, kind, seq))` and `licenses_license_meta (license_id PRIMARY KEY, receiver_types, for_person, for_company, for_foreign, family_id)`. The three applicant flags are set at import by the substring rule above (an unknown text sets none).
- [ ] Failing tests: `a_stage_1_batch_still_imports` (Review Focus 1), `v2_fields_are_stored_as_written`, `reimport_replaces_the_meta_and_clears_the_family_id`, `an_over_long_field_is_refused_and_nothing_is_stored`, `applicant_flags_follow_receiver_types`, `unknown_fields_are_still_refused`.
- [ ] Implement in the existing transaction (delete a licence's meta rows with its items, then insert); tests pass. Commit.

## Task 3: The derive command
**Files:** Create `crates/modules/licenses/src/derive.rs`; Modify `src/lib.rs` (register, `SETUP`); Test `tests/derive.rs`.
**Interfaces:** Pure: `pub fn derive(licences: &[Recipe]) -> Derived` with `Recipe { id, has_guide: bool, items: Vec<(kind, label, answered_by, mode)> }` and `Derived { checks: Vec<CheckRow>, families: Vec<FamilyRow>, family_of: BTreeMap<id, family_id> }`. `pub const BASE_KIT_SHARE: f64 = 0.5`. `family_id` is the smallest member licence id (no hash, no dependency). A check's authority is its most common `answered_by` (ties: the first alphabetically); it is offline when more than half of its rows have a mode containing `غیر`. Command `licenses.derive` (input `{}`): loads the rows, runs `derive`, replaces `licenses_check (label PRIMARY KEY, answered_by, offline, license_count, is_base_kit)` and `licenses_family (id PRIMARY KEY, size, sample_title)` and sets `family_id`, in one transaction, one audit event with counts only.
- [ ] Failing tests on a small invented catalogue: `base_kit_is_the_half_share_of_licences_with_a_guide`, `licences_with_the_same_recipe_share_a_family`, `recipe_ignores_order_duplicates_and_costs`, `an_empty_recipe_has_no_family` (Review Focus 3), `empty_catalogue_and_no_guides_do_not_fail` (Review Focus 2), `offline_is_a_mode_containing_ghayr_and_blank_is_neither` (Review Focus 4), `authority_is_the_most_common_answerer`, `derive_twice_gives_the_same_rows`, `the_audit_event_has_counts_not_labels`.
- [ ] Implement; tests pass. Commit.

## Task 4: The read side
**Files:** Modify `crates/modules/licenses/src/items.rs`; Test `tests/pages.rs` or a new `tests/items.rs`.
**Interfaces:** `LicenseItem` gains `gateway`, `mode`, `answered_by: Option<String>` and `is_base_kit: bool`; `LicenseItems` gains `receiver_types: Option<String>`, `for_person`, `for_company`, `for_foreign: bool` and `family_size: i64` (0 when not derived). Existing fields and the journeys adapter keep compiling.
- [ ] Failing tests: `items_carry_gateway_mode_and_authority`, `base_kit_items_are_flagged_after_derive`, `family_size_counts_the_licence_itself`, `a_site_that_never_derived_returns_raw_fields_and_no_family` (Review Focus 5), `a_missing_licence_is_still_none`.
- [ ] Implement with two extra reads (meta, then check and family by label and id); tests pass. Run `cargo test -p karb-module-journeys` unchanged. Commit.

## Task 5: Parity with sample customer 7 on the real data
**Files:** Create `crates/modules/licenses/tests/sample_customer_7_parity.rs`.
- [ ] A test marked `#[ignore]`, run by hand with `KARB_SAMPLE_CUSTOMER_7_JSONL=<export> KARB_SAMPLE_CUSTOMER_7_ORACLE=<oracle> cargo test -p karb-module-licenses --test sample_customer_7_parity -- --ignored`: imports every batch, runs `licenses.derive`, and asserts: the base kit equals the oracle's 9 labels; the families equal the oracle's 1,931 as a partition (compared by member sets, not ids); the 81 authorities equal; every licence's applicant flags equal; derive runs in a measured time (record it). CI cannot hold the 4,902-licence catalogue, so the small-catalogue tests of task 3 are the CI proof and this run is the real-data proof.
- [ ] Run it; paste the figures into the PR. Expected: base kit 9, families 1,931 with the same partition, authorities 81, applicant flag differences 0. Commit.

## Task 6: Runbook and the next steps (not worker tasks)
**Files:** Create `docs/guides/licenses-import.md` (export, import, derive, the two-step order, what "derived" means, how to re-run after a re-import).
- [ ] Write the page; open the PR(s): one for tasks 1 to 3, one for 4 to 6.
- **Founder-gated:** re-export and import into the sample customer 7 preview on the host, then `licenses.derive`; nothing is applied to a site without the founder's go.
- **Next plans (not here):** the journeys base-kit stage, by-authority checks and "N other licences share these requirements" (a journeys change that reads the new fields); showing answered-by and online/offline badges on the licence pages; the authorities page and the applicant filter (licences stage 2).

## Self-review
Spec coverage: authority, gateway, mode (tasks 1, 2, 4), base-kit flag (3, 4), receiver types and applicant flags (1, 2, 4), family key and sibling count (3, 4), proof on the real catalogue (5), the operator steps (6). Types are consistent: `answered_by` everywhere (the source column is `answer_reference`), `family_id` is the smallest member id. Open for the executor to decide and record: whether `licenses.derive` should also run automatically after the last import batch (this plan keeps it explicit), and the exact timing of derive on the full catalogue.
