# Revenue Circulation S2: Find (find-clinic into the CRM import) Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** The founder's private clinic map (`find-clinic`, about 555 Fars dentists) becomes provenance-tagged CRM import rows through the CRM's existing audited CSV import, with certain duplicates dropped and possible ones reported, without leaking mobile numbers, sales status or private notes.

**Architecture:** `tools/lead-scout` (userland, already in the repo, already emits the CRM import contract and the duplicate rule) gains a second input: it reads `find-clinic`'s SQLite file read-only and maps clinics to the same `BusinessRow`. Output is the same `out/leads.csv` plus `report.json`. The dashboard's existing CSV import (preview, dedupe, audited creates) does the writing. No server change, no kernel change.

**Tech Stack:** Bun + TypeScript + Zod + `bun:sqlite` in `tools/lead-scout` (`bun test` is the gate; no `tsc` in the loop). `bun`, never `npm`.

**Spec:** `docs/superpowers/specs/2026-12-17-revenue-circulation-design.md` §5.1 Find, §6 S2 (amended in this PR). Tracking issue #415.

## Ruling that changes the spec (founder approved the build on 2026-12-17; this ruling is mine, recorded here)

The spec's S2 said "the finder writes through the API with an import-only token". The repo has no machine-auth: server auth is cookie sessions and one bearer path used only by the Bale bot (`crates/server/src/api/bot.rs`). The duplicate rule also exists only in the dashboard's browser code. Building headless API auth is a server change and a security decision. So S2 uses the path that already exists and is audited: lead-scout produces the contract CSV, and the dashboard imports it. API push moves to a later slice, behind an auth decision. The spec is amended in this PR.

## Global Constraints

- Everything is under `tools/lead-scout` (plus the spec amendment). No change in `crates/`, none in `web/`.
- The output is the CRM import contract exactly: header `BUSINESS_COLUMNS` then `CONTACT_COLUMNS` as in `src/schema.ts`; contact columns stay empty.
- `phone` is the business **landline only**, E.164. A mobile number is personal data and never goes into the CSV (`normalizePhone(...).kind === "landline"`).
- `find-clinic`'s `status` and `notes` columns (sales tracking, private) are never read into the output.
- The database is opened **read-only**; the tool never writes to it, and never prints a name, phone or address to the console (only counts).
- `.cache/` and `out/` stay gitignored; no generated list enters git.
- Row shape: `source` = `import`; `source_ref` = `find-clinic:<clinics.id>`; `verification` = `unverified`; `collected_at` = the clinic's `updated_at` as an ISO instant; `category` = `dental clinic` for the kinds listed in Task 1.
- `usage_restrictions` names every upstream source found in `source_records` (OSM rows carry "ODbL: attribution required (© OpenStreetMap contributors)"), so licence terms travel with the row.
- Existing `bun test` for lead-scout stays green; OSM mode behaves exactly as before.

## Review Focus

1. A clinic whose only phone is a mobile gets an empty `phone`, not the mobile. [Task 1]
2. A clinic whose name starts with `=`, `+`, `-` or `@` is neutralised by the existing `csvField` (no spreadsheet formula injection). [Task 1]
3. The private `status` and `notes` values never appear in the CSV or the report, even when a clinic has both. [Task 1]
4. Two `find-clinic` rows that share a landline or a website domain are reported as possible duplicates and both kept; the same `source_ref` twice is dropped as certain. [Task 2]
5. A missing, empty or wrong-schema database file fails with a clear message and exit code 2, creates no file, and prints no row data. [Task 2]
6. Kinds that are not practices (labs, suppliers, faculties) are excluded by default and counted in the report. [Task 1]

---

### Task 1: Map `find-clinic` rows to `BusinessRow`

**Files:**
- Create: `tools/lead-scout/src/clinicdb.ts`
- Test: `tools/lead-scout/test/clinicdb.test.ts`

**Interfaces:**
- Consumes: `normalizePhone`, `cleanWebsite`, `cleanText` from `src/normalize.ts`; `BusinessRow` from `src/schema.ts`; `bun:sqlite`.
- Produces:
  - `interface ClinicRecord { id: number; name: string; name_en: string | null; kind: string; city: string; province: string | null; address: string | null; website: string | null; instagram: string | null; lat: number | null; lon: number | null; updated_at: string }`
  - `function clinicToRow(c: ClinicRecord, phones: string[], sources: string[]): BusinessRow | null` (null when the name is empty)
  - `interface ClinicDbOptions { city?: string; province?: string; kinds?: string[] }`
  - `interface ClinicDbResult { rows: BusinessRow[]; skipped: { no_name: number; other_kind: number }; mobile_only: number }`
  - `function readClinicRows(dbPath: string, opts?: ClinicDbOptions): ClinicDbResult`
  - `const DEFAULT_KINDS: string[]` (the `clinics.kind` values that mean a dental practice; read the classification in `~/find-clinic/src/normalize.ts` and copy exactly those values, record them in the report).

Mapping: `notes` carries `name_en`, `instagram` (when present) and `lat,lon` as plain `key=value` pairs separated by `; ` (the lead-scout convention; no find-clinic `notes` text). `district` is empty. `phone` = the first phone that normalises to a landline, else empty (and when phones exist but none is a landline, that clinic counts toward `mobile_only`). `usage_restrictions` = `find-clinic export; upstream: <sorted unique sources joined by ", ">`, plus the ODbL sentence when `osm` is among them.

- [ ] **Step 1: Write the failing tests** in `test/clinicdb.test.ts`. Build a temporary SQLite file in the test (`mkdtemp`, `new Database(path)`, create the three find-clinic tables from the schema in `~/find-clinic/src/db.ts`, lines 56-86), insert fixtures, then call `readClinicRows`:
  - `maps_a_clinic_with_provenance`: row has `source` `import`, `source_ref` `find-clinic:7`, `verification` `unverified`, `category` `dental clinic`, `collected_at` a valid ISO instant, and `usage_restrictions` containing `ODbL` for a clinic that has an `osm` source record.
  - `landline_only_in_phone`: a clinic with phones `09121234567` and `07132345678` gets `+987132345678`; a clinic with only the mobile gets `""` and `mobile_only` is 1.
  - `private_columns_never_exported`: a clinic with `status` `"replied"` and `notes` `"SECRET-NOTE"`: neither string appears anywhere in `JSON.stringify(rows)`.
  - `formula_names_are_neutralised`: a clinic named `=HYPERLINK("x")` passes through `toCsv` (from `src/csv.ts`) with a leading `'` on the name field.
  - `other_kinds_are_excluded_and_counted`: a lab-kind clinic is absent and `skipped.other_kind` is 1; passing `kinds` that include it brings it back.
  - `filters_by_city_and_province`: only matching rows return.
  - `opens_read_only`: after `readClinicRows`, the database file's bytes (size and mtime) are unchanged, and calling it on a path that does not exist throws an `Error` whose message does not contain any row data.

- [ ] **Step 2: Run to verify they fail**
  Run: `cd tools/lead-scout && bun test test/clinicdb.test.ts`
  Expected: FAIL (module not found).

- [ ] **Step 3: Implement `src/clinicdb.ts`.** Open with `new Database(path, { readonly: true })`; select clinics (filters in SQL with bound parameters, never string interpolation), then phones and distinct sources per clinic with two bound queries; map with `clinicToRow`, validating each row with `BusinessRow.parse`. Reuse `normalizePhone` and `cleanWebsite`; do not copy their logic.

- [ ] **Step 4: Run to verify they pass**
  Run: `cd tools/lead-scout && bun test`
  Expected: PASS, including the existing OSM tests.

- [ ] **Step 5: Commit**
  `git add tools/lead-scout && git commit -m "feat(lead-scout): map find-clinic rows to the CRM import contract (#415)"`

### Task 2: `--from-clinic-db` in the CLI, with the duplicate report

**Files:**
- Modify: `tools/lead-scout/src/cli.ts` (options near line 22, an early branch after the `--scope` check at line 47)
- Test: `tools/lead-scout/test/clinicdb-cli.test.ts`

**Interfaces:**
- Consumes: `readClinicRows`, `DEFAULT_KINDS` (Task 1); `dedupe`, `toCsv`, `BusinessRow` as in the OSM path.
- Produces: new options `--from-clinic-db <path>`, `--city <name>`, `--province <name>`, `--kinds <a,b>`; with `--from-clinic-db` the tool writes `out/leads.csv` and `out/report.json` and never calls Overpass. `report.json` keeps the OSM report's keys that apply (`generated_at`, `counts`, `certain_duplicates`, `possible_duplicates`) and a `source` object `{ name: "find-clinic export", path_basename }`; `counts` adds `skipped_no_name`, `skipped_other_kind`, `mobile_only`, `csv_rows`, `with_phone`, `with_website`.

- [ ] **Step 1: Write the failing tests** (spawn `bun src/cli.ts` with `Bun.spawn`, a fixture database built as in Task 1, `--out` a temp dir):
  - `writes_csv_and_report`: exit 0; the CSV header equals `CSV_COLUMNS`; `report.json` counts match the fixture (3 clinics, one a lab, one mobile-only).
  - `reports_possible_duplicates`: two clinics sharing a website domain both stay in the CSV and appear in `possible_duplicates`; two with the same `source_ref` collapse to one and appear in `certain_duplicates`.
  - `console_shows_counts_only`: stdout and stderr contain none of the fixture's clinic names or phone numbers.
  - `bad_database_fails_cleanly`: a missing path, an empty file and a database without the `clinics` table each exit 2, create no `out/leads.csv`, and name the problem on stderr without row data.

- [ ] **Step 2: Run to verify they fail**
  Run: `cd tools/lead-scout && bun test test/clinicdb-cli.test.ts`
  Expected: FAIL (unknown option / no output).

- [ ] **Step 3: Implement in `cli.ts`.** Add the four options and one help line; when `from-clinic-db` is set, branch before the Overpass load: call `readClinicRows`, run `dedupe`, write the CSV and report through the same helpers the OSM path uses (factor the shared "write CSV and report" lines into one small local function rather than duplicating them), print the counts as one JSON line. Catch database errors, print one line to stderr, `process.exit(2)`.

- [ ] **Step 4: Run to verify they pass**
  Run: `cd tools/lead-scout && bun test`
  Expected: PASS.

- [ ] **Step 5: Commit**
  `git add tools/lead-scout && git commit -m "feat(lead-scout): --from-clinic-db writes the CRM import CSV from find-clinic (#415)"`

### Task 3: Docs and the real run

**Files:**
- Modify: `tools/lead-scout/README.md` (a "From find-clinic" section after "Usage")

- [ ] **Step 1: Document** in the README: the command (`bun run scout --from-clinic-db ~/find-clinic/data/clinics.db --city شیراز`), what is exported and what never is (mobiles, status, notes), the read-only guarantee, and the import steps (dashboard CSV import preview, certain duplicates skipped, possible ones decided by a person).

- [ ] **Step 2: Run on the real database, counts only.**
  Run: `cd tools/lead-scout && bun run scout --from-clinic-db ~/find-clinic/data/clinics.db --out out-clinicdb`
  Expected: one JSON line of counts; `out-clinicdb/leads.csv` exists; nothing else printed. Do not open or paste the CSV into any message; it holds business contact data. `out*` stays gitignored (verify with `git status`).

- [ ] **Step 3: Commit and open the PR** titled `feat(lead-scout): find-clinic export into the CRM import (S2, #415)`; body states the ruling above, the counts from step 2, and `Refs #415`. The import into the live karbaft.ir CRM is a production data action: it waits for the founder's go and is not part of this PR.

---

## Self-review

- **Spec coverage:** §5.1 Find (provenance, CRM import, finder export) is Tasks 1 to 3; certain/possible duplicate rules come from lead-scout's `dedupe` and the dashboard import; the API path is explicitly deferred by the ruling. Score and demo are other slices.
- **Names:** `ClinicRecord`, `clinicToRow`, `readClinicRows`, `DEFAULT_KINDS` are identical in Tasks 1 and 2.
- **Proportion:** no function bodies; each step is one checkable action.
