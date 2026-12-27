# Stage 7: the versioned Document Implementation Plan

> **Number (2026-12-27):** where this plan names `docs/adr/0042-documents.md`, the record was filed as `docs/adr/0043-documents.md`; 0042 is run-once jobs.

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** One kernel store for versioned documents, used by pages and the site's theme. Every applied change makes one stored version, and a person can see the history, open an old version, put it back, and mark a version to keep.

**Architecture:** A new kernel store `Documents` (`crates/core/src/document.rs`) keeps one row per version beside the record that owns it. Pages and the theme keep their own rows as the head, so the public site, the slug index and validation do not move. Each save of a page or the theme also writes a version row in the same transaction. All SQL for documents lives in one file (`document/sqlite.rs`), reached through `*_in` functions that join the caller's transaction. Modules get no new access in this stage. Revert is a new version whose body is an old one, written through the owner's normal save path and its checks.

**Tech Stack:** Rust (sqlx on SQLite, tokio, serde_json), SvelteKit dashboard.

**Spec:** `docs/superpowers/plans/2026-12-20-ai-native-primitives.md`: row 7 of "Added to the program", decisions R1 and R3, and Revision 3. Founder principle (2026-12-21, issue #719): storage behind ports, SQLite is one adapter; the SDK must not show modules more `sqlx` than it does now.

## Global Constraints

- One version per applied change. A change that fails validation writes no version.
- A document's version number is its owner's row version: page `version`, settings group `version`. One counter, never two.
- Revert never rewinds a counter. It writes version N+1 whose body equals version K, through the owner's save path (`EntityStore` update for a page, `SettingsStore` save for the theme), so today's checks and the owner's own event apply.
- Events from document commands carry kind, id, version numbers and content hashes only, never a body (the proposal rule, `crates/core/src/proposal.rs:1-4`).
- Content hash: `proposal::canonical_hash` of the body (sorted-key canonical JSON, SHA-256, hex).
- All `sqlx` use for documents is in `crates/core/src/document/sqlite.rs`. No new `pub use` in `crates/core/src/sdk.rs`.
- Write commands are `Autonomy::Ask`; reads are listed in `READS` in `crates/server/tests/kernel_invariants.rs`.
- Permissions are the owner kind's, never a blanket `document:*`: a page uses `page:read` and `page:write`, the theme uses the permissions the theme settings group already checks.
- Retention: a version is kept if it is pinned, or is one of the newest 20 of its document, or is younger than 90 days. Everything else is deleted by the daily retention sweep. Deleting a page deletes its versions and pins in the same transaction.
- Numbers, both provisional: migration `0030_document.sql`, ADR `0042`. Re-check `dev` and open PRs before the PR opens.
- Copy in the dashboard is Persian, with Jalali dates, using the dashboard's existing date helper.
- `CARGO_BUILD_JOBS=3` on every cargo command, and this branch's own build folder: `CARGO_TARGET_DIR=$HOME/.cargo-target/doc-versions`.

## Decisions (the founder accepted all eight defaults on 2026-12-21)

| # | Question | Options, default first |
|---|---|---|
| S7-1 | Where versions live | **(a)** a new store beside the existing ones; the page and theme rows stay the head. (b) generalise the `revisions` table. (c) keep reading history from the event log |
| S7-2 | The two consumers the kernel rule requires | **(a)** pages and the theme. Both are on `dev`, and changesets already treat them alike (`changeset.rs:46-55`). The piece library (#711) and the studio move on later in their own lanes. (b) pages and the piece library, waiting for #711 |
| S7-3 | What a version stores | **(a)** the full body every time, plus the change's ops when there were ops. Pages are a few KB and ops cannot be inverted. (b) ops only, with a full body every N versions (the studio may need this later; the table allows it, because the ops column is optional and the body column can later become optional) |
| S7-4 | What revert is | **(a)** a new version whose body is an old one, through the normal save path. (b) moving the head back |
| S7-5 | What a pin is in this stage | **(a)** "keep this version": a person marks a version, with an optional short label, and retention never deletes it. The same table serves consumer pins later (a page pinning a piece version). (b) a draft/live pointer |
| S7-6 | Retention | **(a)** keep pinned versions, the newest 20, and anything younger than 90 days; a page's versions go when the page goes. (b) keep everything |
| S7-7 | Storage shape (#719) | **(a)** a concrete store plus `*_in` functions that join the caller's transaction, all SQL in one file, nothing new in the SDK. (b) a trait object like `BlobStore`. It cannot join a changeset approval's transaction without a unit-of-work type, which is #719's later step |
| S7-8 | Older history | **(a)** history before the upgrade stays where it is (the event log), and the dashboard panel shows the new store's versions with a link to "older changes". (b) copy the old history into the new store at upgrade |

## Review Focus

1. A changeset that changes two pages and the theme, approved once: all three versions are written or none (the approval is one transaction, `changeset.rs:905-935`). Owner: Task 2.
2. Revert to a version whose body no longer passes today's checks (for example, a slug now taken by another page): it is refused with the owner's own error, and no version is written. Owner: Task 3.
3. Two people revert the same page at once from the same base: one wins, the other gets `entity.conflict` with the current version. Owner: Task 3.
4. A page deleted and created again with the same slug: the new page starts a new history, and the old page's versions are gone. Owner: Task 2.
5. A site upgraded with pages and a theme already saved: each gets exactly one starting version at boot, and a second boot adds none. Owner: Task 2.

---

### Task 1: The store

**Files:**
- Create: `crates/core/migrations/0030_document.sql`, plus its line in `crates/core/migrations/FROZEN.sha256`
- Create: `crates/core/src/document.rs` (types, kinds, the public functions), `crates/core/src/document/sqlite.rs` (every query)
- Modify: `crates/core/src/lib.rs` (module), `crates/core/src/module.rs` (reserve the three table names)
- Test: `crates/core/tests/document.rs`

**Interfaces:**
- Produces:
  - Tables: `document (kind TEXT, id TEXT, head INTEGER, created_at TEXT, PRIMARY KEY (kind, id))`; `document_version (kind, id, version INTEGER, body TEXT NOT NULL, ops TEXT NULL, hash TEXT NOT NULL, author TEXT, cause TEXT, at TEXT, PRIMARY KEY (kind, id, version))`; `document_pin (kind, id, version, label TEXT NULL, by TEXT, at TEXT, PRIMARY KEY (kind, id, version))`. No triggers that block delete.
  - `pub struct VersionMeta { pub version: i64, pub hash: String, pub author: String, pub at: String, pub has_ops: bool, pub pinned: Option<Pin> }`, `pub struct Pin { pub label: Option<String>, pub by: String, pub at: String }`, `pub struct DocVersion { pub meta: VersionMeta, pub body: Value }`
  - `pub struct DocWrite<'a> { pub kind: &'a str, pub id: &'a str, pub version: i64, pub body: &'a Value, pub ops: Option<&'a Value> }`
  - `pub(crate) async fn record_in(conn: &mut SqliteConnection, ctx: &Ctx, w: DocWrite<'_>) -> anyhow::Result<()>`: inserts the version and moves `head`. It refuses a version at or below `head` (or below 1 for a new document); a higher version is accepted when the owner moved without versioning. Callers already hold the write lock.
  - `pub(crate) async fn erase_in(conn, kind, id) -> anyhow::Result<u64>`: deletes the document, its versions and its pins.
  - `pub(crate) async fn pin_in(conn, ctx, kind, id, version, label: Option<&str>)` and `unpin_in(conn, kind, id, version)`. A label is at most 60 characters.
  - `Documents { pool, clock }` with `head(kind, id)`, `history(kind, id, before: Option<i64>, limit: u32) -> Vec<VersionMeta>` (newest first, at most 100), and `version(kind, id, v) -> Option<DocVersion>`.
  - `pub(crate) async fn prune(conn, now) -> anyhow::Result<u64>` with the S7-6 rule.

- [ ] **Step 1: Write the failing tests** in `crates/core/tests/document.rs`:
  - `a_version_is_stored_with_its_hash`: `record_in` versions 1 and 2, then `history` gives `[2, 1]`, and `version(..,1).body` equals what was written. `hash` equals `proposal::canonical_hash(body)`.
  - `a_repeat_is_refused_and_a_gap_follows_the_owner`: after version 1, writing version 1 again is an error; writing version 3 is accepted and moves the head to 3.
  - `a_rolled_back_write_leaves_nothing`: `record_in` inside a transaction that is dropped, then `head` is `None`.
  - `history_pages_newest_first`: 130 versions, `limit 100`, then `before` gives the next 30.
  - `prune_keeps_pinned_newest_and_recent`: 40 versions, the first 30 at 200 days old, version 3 pinned. After `prune`, the kept versions are 3 and 21 to 40.
  - `erase_removes_versions_and_pins`.
- [ ] **Step 2: Run** `cargo test -p karb-core --test document`. Expected: FAIL (module missing).
- [ ] **Step 3: Implement** the migration, then `document.rs` and `document/sqlite.rs` to the interfaces above. `head`, `history` and `version` are on `Documents`. Writers are `*_in` functions only.
- [ ] **Step 4: Run** the same command, then `cargo test -p karb-core --test frozen_migrations`. Expected: PASS.
- [ ] **Step 5: Commit** `feat(core): a versioned document store, one row per version, beside its owner (#725)`.

### Task 2: Pages and the theme write versions

**Files:**
- Modify: `crates/core/src/entity/mod.rs` (`create_in`, `update_in`, `delete_in`; a new `Entity::VERSIONED: bool = false`), `crates/core/src/site/page.rs` (`VERSIONED = true`), `crates/core/src/site/change.rs` (pass the applied ops to the version), `crates/core/src/settings/mod.rs` (the theme group writes a version beside its `revisions` row), `crates/server/src/app.rs` (boot pass)
- Test: `crates/core/tests/document_pages.rs`, plus one case in `crates/server/tests/` for the boot pass

**Interfaces:**
- Consumes: `record_in`, `erase_in` (Task 1).
- Produces: document kinds `"page"` (id = page id) and `"settings:theme"` (id = `"theme"`). The version number equals the row's version after the save. `pub async fn backfill(pool, ctx) -> anyhow::Result<u64>` in `document.rs` writes a starting version for every versioned page and the theme group that has no document yet.

- [ ] **Step 1: Write the failing tests:**
  - `each_page_save_is_one_version`: create a page, then update it twice through `entity.update`. History is `[3, 2, 1]` and each body equals the page's `data` at that version.
  - `page_change_records_its_ops`: `page.change` with two ops. The new version's `ops` equals those ops.
  - `a_refused_save_writes_no_version`: a `page.change` that breaks `check_limits`, and a stale base version. History is unchanged.
  - `a_changeset_with_two_pages_and_the_theme_is_all_or_nothing` (Review Focus 1): approve a changeset whose third op fails. No new version on any of the three. Approve a good one: one new version on each.
  - `deleting_a_page_removes_its_history` (Review Focus 4): then recreate a page with the same slug. Its history starts at 1.
  - `the_theme_save_is_a_version`: save the theme twice. Kind `settings:theme` has versions 1 and 2 (matching `settings.version`).
  - `backfill_runs_once` (Review Focus 5): rows saved with the versioning switched off by writing SQL directly, then `backfill` twice. Exactly one version each, numbered with the row's current version.
- [ ] **Step 2: Run** `cargo test -p karb-core --test document_pages`. Expected: FAIL.
- [ ] **Step 3: Implement.** `create_in` and `update_in` call `record_in` after the row write when `VERSIONED`. `update_in` takes `ops: Option<&Value>`, passed by `page.change` and `None` elsewhere. `delete_in` calls `erase_in`. The theme save calls `record_in` beside its existing `revisions` insert, and that insert stays as it is. The server runs `backfill` once at boot, before the lanes start (`app.rs`, beside the wallet boot pass).
- [ ] **Step 4: Run** the tests above, then `cargo test -p karb-core` and `cargo test -p karb-server --test kernel_invariants`. Expected: PASS. Add `document`, `document_version` and `document_pin` to the K1 lists as business data written under the owner's event: they need no own event, because the page or settings event covers the write.
- [ ] **Step 5: Commit** `feat(core): pages and the theme keep every saved version (#725)`.

### Task 3: Commands: history, open, revert, keep

**Files:**
- Create: `crates/core/src/document/commands.rs`
- Modify: `crates/server/src/app.rs` (register), `crates/server/tests/kernel_invariants.rs` (fixtures; `READS`), `crates/server/tests/h0_safety.rs` (if a list must name them), `docs/architecture/SYSTEM_MAP.md` (regenerated)
- Test: `crates/core/tests/document_commands.rs`

**Interfaces:**
- Consumes: Tasks 1 and 2. For a page: the entity update path with base version. For the theme: `SettingsStore` save with base version.
- Produces commands:
  - `document.history {kind, id, before?, limit?}` returns `{items: [VersionMeta]}`. Read; the kind's read permission.
  - `document.get {kind, id, version}` returns `DocVersion`. Read; the kind's read permission.
  - `document.revert {kind, id, version, base}` returns `{version}` (the new version). `Ask`; the kind's write permission. It writes through the owner's save path, so the owner's event (`page.updated` or the settings event) carries the cause, and it adds `document.reverted` with `{kind, id, from: version, to: new version, hash}`.
  - `document.pin {kind, id, version, label?}` and `document.unpin {kind, id, version}`. `Ask`; the kind's write permission. Events `document.pinned` and `document.unpinned` with ids, version and hash.
  - Kinds are known to the kernel by a fixed table in `document.rs`: `page` → `page:read`, `page:write`; `settings:theme` → the permissions the theme settings route checks today. An unknown kind is `not_found`.

- [ ] **Step 1: Write the failing tests:**
  - `revert_writes_a_new_version_equal_to_the_old_one`: versions 1, 2, 3, then revert to 1 with base 3. The result is version 4, its body hash equals version 1's, and the page row's `data` equals version 1's body.
  - `revert_runs_todays_checks` (Review Focus 2): page A at version 1 has slug `x`. A's slug changes to `y`, then page B takes `x`. Reverting A to 1 fails with the entity's own conflict error, and history is unchanged.
  - `two_reverts_from_one_base` (Review Focus 3): both from base 3. One gets version 4, the other `entity.conflict {current: 4}`.
  - `pins_survive_prune_and_unpin_releases`.
  - `an_agent_gets_needs_approval` for `document.revert` and `document.pin`.
  - `reads_need_the_kinds_read_permission`: a user without `page:read` is refused `document.history` for a page.
  - `events_carry_no_body`: after a revert and a pin, no `document.*` event's `before` or `after` contains a key from the body.
- [ ] **Step 2: Run** `cargo test -p karb-core --test document_commands`. Expected: FAIL.
- [ ] **Step 3: Implement** the five commands. Revert reads version K, then calls the owner's update with `base`, then writes `document.reverted` in the same transaction.
- [ ] **Step 4: Run** the tests above, `cargo test -p karb-server --test kernel_invariants --test h0_safety`, and `KARB_UPDATE_MAP=1 cargo test -p karb-modules --test system_map`. Expected: PASS.
- [ ] **Step 5: Commit** `feat(core): document history, open, revert and keep as commands (#725)`.

### Task 4: Retention

**Files:**
- Modify: `crates/core/src/retention.rs` (a `document_versions` field in `Report`; the sweep calls `prune`)
- Test: `crates/core/tests/retention.rs` (one case)

- [ ] **Step 1: Write the failing test** `retention_prunes_document_versions`: the Task 1 prune case run through `retention::sweep`, with the report counting 19.
- [ ] **Step 2: Run** `cargo test -p karb-core --test retention`. Expected: FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run** the same command. Expected: PASS.
- [ ] **Step 5: Commit** `feat(core): old document versions are pruned daily, kept ones stay (#725)`.

### Task 5: The dashboard

**Files:**
- Create: `web/dashboard/src/lib/api/documents.ts`, `web/dashboard/src/lib/DocHistory.svelte`
- Modify: `web/dashboard/src/routes/e/[type]/[id]/+page.svelte` (a page uses `DocHistory`; other entity types keep `Revisions`), and the theme screen (find it under `web/dashboard/src/routes/`; it saves the `theme` settings group)
- Test: `web/dashboard/src/lib/DocHistory.test.ts`; one case in `web/dashboard/src/lib/api/api.test.ts`

**Interfaces:**
- Consumes: the Task 3 commands, through the dashboard's existing command call helper.
- Produces: `DocHistory` with props `{kind: string, id: string, head: number, onreverted: (version: number) => void}`.

- [ ] **Step 1: Write the failing tests:**
  - The panel lists versions newest first, with a Jalali date and the author, and a «نگه‌داشته‌شده» mark on pinned ones.
  - «مشاهده» opens a version read-only.
  - «بازگرداندن این نسخه» asks for confirmation, then calls `document.revert` with `base = head`. On `entity.conflict` it shows «این صفحه در این فاصله تغییر کرده است؛ صفحه را دوباره باز کنید.» and calls nothing else.
  - «نگه داشتن این نسخه» calls `document.pin`.
  - The link «تغییرات قدیمی‌تر» shows the old `Revisions` list from the event log (S7-8).
- [ ] **Step 2: Run** `pnpm -C web/dashboard test -- DocHistory`. Expected: FAIL.
- [ ] **Step 3: Implement**, using the dashboard kit's existing components. No new dependency.
- [ ] **Step 4: Run** `pnpm -C web/dashboard check` (0 errors) and `pnpm -C web/dashboard test`. Expected: PASS.
- [ ] **Step 5: Commit** `feat(dashboard): page and theme history, with revert and keep (#725)`.

### Task 6: Record, limit, full run

**Files:**
- Create: `docs/adr/0042-documents.md` (form of `docs/adr/0037-proposals-and-the-inbox.md`; title ends `· two-way`)
- Modify: `docs/adr/README.md`, `KERNEL.md` (a Document row: two consumers, pages and the theme, so it enters), `docs/PRIMITIVES.md`, `docs/superpowers/plans/2026-12-20-ai-native-primitives.md` (the measured kernel lines in the ledger), `crates/core/tests/architecture.rs` (`CORE_LINE_BUDGET`)

- [ ] **Step 1:** Rebase on `dev`. Re-check the migration and ADR numbers and renumber if taken.
- [ ] **Step 2:** Write the ADR: S7-1 to S7-8 as decided, the storage rule from #719, which kinds exist, and what is stored about a person (author ids on versions and pins, page bodies) and how it is erased (with the page, by retention). Plain English, short sentences, no list of weaknesses.
- [ ] **Step 3:** Measure the kernel lines. Set `CORE_LINE_BUDGET` = the limit on `dev` + (measured − the count on `dev`), with a comment line in the existing form.
- [ ] **Step 4: Run** in this branch's build folder: `pnpm -C web/dashboard build`, `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, `cargo test -p karb-server --no-default-features --features leads`, `cargo test -p karb-server --no-default-features`. Expected: all pass.
- [ ] **Step 5: Commit** `docs: ADR 0042, ledger rows and the measured kernel limit for documents (#725)`.
