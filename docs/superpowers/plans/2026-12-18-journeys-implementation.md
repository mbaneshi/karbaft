# Journeys Implementation Plan (stages 2 and 3 of the spec)

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.
> **Status: APPROVED by the founder on 2026-12-18**, including both open points in the self-review: (1) the single recorded module edge `journeys` to `licenses`, and (2) a licences import v2 as the next licences task. Landed in `docs/superpowers/plans/` by a docs-only PR. A worker starts at Task 0 only after the founder names the worker session.

**Goal:** a new module `journeys` that turns a list of catalogue items plus a few facts about a person into a staged roadmap (a pure function), proves it by rebuilding the sample customer 7 licence roadmap, then serves it on public pages whose state lives in the address.

**Architecture:** the roadmap builder is pure Rust (plain structs in, plain structs out; no database, no `core::sdk`). A thin adapter reads licence items through the `licenses` crate. Public pages follow ADR 0026 (server-rendered, no module script). **No kernel change**, so no `core-change` label and no F20 budget change.

**Tech Stack:** Rust 2024, `karb_core::sdk` only, minijinja templates, sqlx via the SDK, the SDK `testkit`. No new dependency.

**Spec:** `docs/superpowers/specs/2026-12-17-journeys-design.md` (approved by the founder 2026-12-17). Input: the sample customer 7 design `docs/superpowers/specs/2026-12-17-sample-customer-7-on-karbaft-design.md` and sample customer 7's own `docs/superpowers/specs/2026-11-28-assessment-on-catalog.md` (read only).

## Global Constraints
- Modules use only `karb_core::sdk` (boundary test). Module-to-module crate dependencies must be recorded in `ALLOWED_MODULE_EDGES` (`crates/core/tests/architecture.rs`) with a reason (F22).
- Public pages: ADR 0026; **no module script**; every new page gets a reviewed entry in `REVIEWED_PUBLIC_PAGES` (`crates/server/tests/h0_safety.rs`).
- **Nothing is dropped, reworded or hidden**: every catalogue item appears exactly once, text unchanged; an item for another applicant is only **marked** (sample customer 7 rule, kept).
- Persian-first, RTL, Jalali dates, no foreign runtime dependencies.
- Production builds stay `--no-default-features --features leads`. The `journeys` feature is **not** added to production or the ship script without the founder's go.
- Tests use run-time generated values for any secret-like string (CodeQL flags literals). Fixtures contain public catalogue data only, no personal data. Do not read `~/sample-customer-7/data/events*.sqlite`.
- Workflow: one issue = one worktree (copy `.sid-identity` and `.envrc`); `CARGO_TARGET_DIR=$PWD/target CARGO_BUILD_JOBS=3`; `cargo fmt`, `cargo clippy --workspace -- -D warnings` and the module tests pass locally before every push; Docker e2e only under the lock.
- Tag a PR with its meaning (rule in #468); only the release-agent merges.

## Review Focus
The spec is silent on these, and a visitor will meet them. Each is pinned by a test named in the owning task.
1. A licence with **no items** shows an honest empty roadmap, not an error (Task 2).
2. A query string with an unknown applicant, an unknown or empty `l`, a very long value or markup characters never gives a 500: it gives the default view or not-found (Task 6).
3. A label containing `<script>` or `&` renders **escaped** (Task 6).
4. Persian digits, half-spaces and Arabic variants in item text come out **byte for byte** as stored (Task 5).
5. A licence with hundreds of items renders in one page without a visible slowdown; two items with the same kind and sequence number do not crash (Task 5).

## File Structure
| Path | Responsibility |
|---|---|
| `crates/modules/journeys/Cargo.toml`, `module.toml` | The module, like `licenses` |
| `src/lib.rs` | `Journeys` module, wiring only |
| `src/model.rs` | Plain types: `Item`, `Facts`, `Definition`, `Roadmap` |
| `src/engine.rs` | `build`: the pure function |
| `src/definitions.rs` | The licences definition (stage order, kind mapping, audience words) as data |
| `src/source_licenses.rs` | Adapter: licence rows to `Item` |
| `src/pages.rs`, `templates/*.html` | `/assessment`, `/roadmap` |
| `tests/engine.rs`, `tests/licenses_source.rs`, `tests/parity.rs`, `tests/pages.rs`, `tests/fixtures/` | Tests |
| `crates/modules/licenses/src/lib.rs` | One new public function exposing a licence's items |

---

### Task 0: Pre-flight (no product code)
**Files:** read-only; ledger notes only.
- [ ] **Step 1:** Confirm `crates/modules/*` is a workspace glob (it is: new crates join automatically) and that adding a crate does not break the architecture tests: run `cargo test -p karb-core --test architecture` on a clean checkout. Expected: passes.
- [ ] **Step 2:** Find whether a public-page loader can reach another module's data **through the kernel** (a command or read) instead of a crate edge. Read `PageInput`, `Read` and the SDK docs. Expected finding either "no route" (then use the recorded edge below) or a route (then use it and drop Task 4's edge). Record as `Ruling:` in the ledger.
- [ ] **Step 3:** Confirm which fields the stage 1 licence import carries: `kind` in {condition, document, inquiry, cost}, `label`, `description`, `amount`. It does **not** carry authority, gateway, base-kit flag, receiver types or family key. Record: the base-kit stage, the by-authority checks and "N other licences share these requirements" **cannot be rebuilt yet** and are out of this plan (needs a licences import v2).

**Task 0 result (done by the lead session, read-only, 2026-12-18):**
- Step 1: `crates/modules/*` is a workspace glob, so a new crate joins automatically. `dev` CI is green, so the architecture tests pass at HEAD. The worker reruns `cargo test -p karb-core --test architecture` once, after Task 1.
- Step 2: **Ruling: no kernel route exists.** A public-page loader receives only a read-only snapshot (`Read`, `read.conn()`); it has no way to run another module's command. Reading another module's tables directly would be hidden coupling. So the recorded module edge `journeys` to `licenses` (Task 4) stands. Cost if wrong: one allow-list line to remove later.
- Step 3: confirmed. The import carries `kind` (condition, document, inquiry, cost), `label`, `description`, `amount` per item, and `issuer`, `sector`, `receive_method`, `issue_duration`, `validity` per licence. It has no authority, gateway, base-kit flag, applicant types or family key. The licences import v2 (approved) adds them.

### Task 1: Module scaffold and wiring
**Files:** Create `crates/modules/journeys/{Cargo.toml,module.toml,src/lib.rs,tests/engine.rs}`. Modify `crates/modules/all/{Cargo.toml,src/lib.rs}`, `crates/server/Cargo.toml`.
**Interfaces:** Produces `pub struct Journeys;` implementing `Module` (`id = "journeys"`, `label = "سفرها"`, `requires = []`).
- [ ] **Step 1: failing test** `tests/engine.rs::boots_with_no_data`: `Site::new(vec![Box::new(Journeys)])` boots.
- [ ] **Step 2:** `cargo test -p karb-module-journeys` fails (crate missing).
- [ ] **Step 3:** Create the crate on the `licenses` pattern. Add the optional dependency and the `journeys` feature in `modules/all` and `server` (in the dev default features beside `licenses`, **not** in production).
- [ ] **Step 4:** Test passes; `cargo test -p karb-core --test architecture` passes.
- [ ] **Step 5:** Commit.

### Task 2: The pure roadmap builder
**Files:** `src/model.rs`, `src/engine.rs`, `src/definitions.rs`; Test `tests/engine.rs`.
**Interfaces:**
- `pub struct Item { pub key: String, pub kind: String, pub label: String, pub description: Option<String>, pub amount: Option<String> }`
- `pub struct Facts(pub BTreeMap<String, String>)`
- `pub struct StageDef { pub id: &'static str, pub title: &'static str, pub kinds: &'static [&'static str] }`; `pub struct Definition { pub stages: &'static [StageDef], pub audience: &'static [AudienceRule] }`
- `pub struct MarkedItem { pub item: Item, pub for_applicant: bool }`; `pub struct Stage { pub id, pub title, pub items: Vec<MarkedItem> }`; `pub struct Roadmap { pub stages: Vec<Stage>, pub counts: BTreeMap<String, usize> }`
- `pub fn build(def: &Definition, items: &[Item], facts: &Facts) -> Roadmap`
- `pub const LICENSES: Definition` in `definitions.rs`: stage order **checks (inquiry), documents, conditions, costs** (the base-kit and rules stages join when the import carries their data).
- [ ] **Step 1: failing tests** in `tests/engine.rs`: `every_item_lands_once_in_its_kind_stage`, `stage_order_is_fixed`, `empty_item_list_gives_empty_stages_not_an_error`, `unknown_kind_is_kept_in_an_other_stage_not_dropped`, `text_is_unchanged` (digits, ZWNJ, ي and ك come out equal to the input).
- [ ] **Step 2:** Run; all fail (no `build`).
- [ ] **Step 3:** Implement `build` as a single pass: place each item in the first stage whose `kinds` contains its `kind`, else an "other" stage; counts per stage.
- [ ] **Step 4:** Tests pass. **Step 5:** Commit.

### Task 3: Rules: mark, never drop
**Files:** `src/engine.rs`, `src/definitions.rs`; Test `tests/engine.rs`.
**Interfaces:** `pub struct AudienceRule { pub who: &'static str, pub phrases: &'static [&'static str] }`. `build` sets `for_applicant = false` when an item's text contains a phrase of a rule whose `who` differs from `facts["applicant"]` and no rule for the applicant matches.
- [ ] **Step 1: failing tests:** `item_for_another_applicant_is_marked_not_dropped`, `item_with_no_audience_words_is_for_everyone`, `no_applicant_fact_marks_nothing`.
- [ ] **Step 2-4:** Implement with plain substring matching. Seed phrases from sample customer 7's list (foreign: اتباع خارجی، گذرنامه، پروانه کار; company: اشخاص حقوقی، شخص حقوقی، روزنامه رسمی، شناسه ملی، اساسنامه; person: اشخاص حقیقی ایرانی، نظام وظیفه). No regex dependency.
- [ ] **Step 5:** Commit. (`requires` and `applies_if` edges are not built: the first consumer does not need them. They arrive with the export/import consumer.)

### Task 4: Licences as a source
**Files:** Modify `crates/modules/licenses/src/lib.rs` (add `pub async fn items(read: &mut Read, id: &str) -> Result<Option<LicenseItems>, sqlx::Error>` and the type), `crates/modules/journeys/Cargo.toml` (dependency `karb-module-licenses`), `crates/core/tests/architecture.rs` (one allow-list line), `src/source_licenses.rs`; Test `tests/licenses_source.rs`.
**Interfaces:** Produces `pub async fn from_license(read, id) -> Option<(LicenseHeader, Vec<Item>)>`.
- [ ] **Step 1: failing tests:** `a_licence_becomes_items_in_kind_and_seq_order`, `a_missing_licence_is_none`.
- [ ] **Step 2-4:** Implement. Add `("journeys", "licenses")` to `ALLOWED_MODULE_EDGES` with the reason: *the roadmap builder needs a licence's items; the engine takes plain structs, so a second source is a new adapter, not a change here*. (Skip this edge if Task 0 found a kernel route.)
- [ ] **Step 5:** `cargo test -p karb-core --test architecture` and the module tests pass. Commit.

### Task 5: Parity and consistency proof (the stage 2 check)
**Files:** `tests/parity.rs`, `tests/fixtures/sample-licenses.jsonl`; a short `tests/fixtures/README.md` saying how it was sampled.
- [ ] **Step 1:** Create the fixture: 20 licences spanning at least 8 sectors, taken from the existing licence export (public data), including one with no items, one with 100+ items, one with two items sharing `(kind, seq)`, and one whose text has half-spaces and Persian digits.
- [ ] **Step 2: failing tests** (mirror sample customer 7's own consistency test): `roadmap_keeps_every_item_once_for_every_sample`, `stage_counts_equal_kind_counts`, `text_is_byte_identical_to_the_row`, `a_large_licence_builds_under_50_ms`, `duplicate_kind_and_seq_does_not_panic`.
- [ ] **Step 3-4:** Make them pass with no engine change if Tasks 2 and 3 are right; fix the engine if not.
- [ ] **Step 5:** Commit. **Gate M1: stop and report to the founder** (engine proven, no pages yet).

### Task 6: Public pages (stage 3)
**Files:** `src/pages.rs`, `templates/assessment.html`, `templates/roadmap.html`; Modify `crates/server/tests/h0_safety.rs`; Test `tests/pages.rs`.
**Interfaces:** `PublicPage` for `/assessment` and `/roadmap` (no `intake`). `/assessment?l=<id>` shows the choice of applicant (person, company, foreign); `/roadmap?l=<id>&who=<applicant>` shows the staged roadmap; answers are only in the query string, so the address is the save.
- [ ] **Step 1: failing tests:** `roadmap_page_shows_the_stages_for_a_known_licence`, `unknown_licence_is_not_found`, `unknown_applicant_falls_back_to_no_marking`, `overlong_or_markup_query_never_errors`, `label_with_script_tag_is_escaped`, `roadmap_page_is_noindex`, plus `module_public_pages_are_reviewed` updated for both paths.
- [ ] **Step 2-4:** Implement loaders (read only) and templates (no script; Jalali date for the retrieval date; RTL). Mark the roadmap page `noindex`; add both pages to the sitemap only for `/assessment`.
- [ ] **Step 5:** Run `cargo test -p karb-server --features journeys,licenses` and the site e2e for the new pages. Commit.

### Task 7: Docs, ADR and metrics
**Files:** an ADR in `docs/adr/` (take the next free number at PR time), `docs/metrics.md` (RAM line), module doc comment.
- [ ] **Step 1:** ADR: one module, a pure builder, the one recorded module edge, "nothing dropped, only marked".
- [ ] **Step 2:** Measure `karb serve` RSS with `licenses` and `journeys` and 4,902 licences loaded; add the dated row to `docs/metrics.md`.
- [ ] **Step 3:** Commit. Open the PR(s): one for Tasks 1 to 5, one for Tasks 6 and 7 (each named by what it does).

## Founder-gated steps (not worker tasks)
- Adding `journeys` to the ship script or production features.
- A private preview on the host and any customer-facing link.
- The licences import v2 (authority, gateway, base-kit flag, receiver types, family key): needed to rebuild the **base-kit stage, by-authority checks and "licences with the same requirements"**, which this plan does not cover.
- The second consumer (export/import) and the `requires` / `applies_if` rule edges.

## Self-review
- **Spec coverage:** stage 2 (definition, pure builder, parity) is Tasks 2, 3 and 5; stage 3 (assessment, roadmap, shareable link) is Task 6; the approved decision "progress is a shareable link" is the query-string state; "nothing special-cased in the engine" holds because licences is data in `definitions.rs`.
- **Known gap, stated openly:** parity is partial. The stage 1 import lacks the fields for the base-kit and by-authority stages, so "same roadmap as today" is true for conditions, documents, inquiries and costs only.
- **Open points for the founder:** (1) accept the single recorded module edge `journeys` to `licenses`; (2) approve a licences import v2 as the next licences task.
