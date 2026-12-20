# UI Primitives Stage 2: Node and Change Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Anything visible on a page has one envelope, a `Node`, walked in one way; and a page is edited through one list of operations on the server, used by the dashboard's page editor and by the assistant alike, so a person and the AI have the same powers over a page. Every existing page renders byte for byte the same and every stored page stays valid.

**Architecture:** A new kernel file, `crates/core/src/site/node.rs`, holds `Node`, its `Style`, the walk, the rule of which child a parent accepts, the limits, the id rule for sections that have none, and the two conversions between today's stored page (`PageDoc`: sections holding blocks) and a tree. The stored and served shape of a page does not change in this stage, except that a section may now carry an optional `id`. A second new file, `crates/core/src/site/change.rs`, holds `ChangeOp` (Add, Remove, Move, Set, Style, Variant), a pure `apply` that edits the tree and checks the result once at the end, and the command `page.change`; `page.set_block` and `page.add_block` become aliases that translate to operations. Changesets replay `page.change` like any page op. The dashboard editor keeps editing its local copy exactly as today (drag, live preview, history) and, on save, sends the operations that turn the saved page into the edited one instead of the whole page.

**Tech Stack:** Rust 2024, schemars 1, serde_json (no `preserve_order`), jsonschema; SvelteKit 2 with Svelte 5 runes, vitest, Playwright. No new dependency.

**Spec:** `docs/superpowers/plans/2026-12-20-ui-primitives.md` (the map: primitives 2 and 3, "Rules the program carries", the stage table, decisions U4, U5, U8, U12), on the branch `docs/ui-primitives-plan`; the inventory `docs/research/2026-12-20-ui-primitives-inventory.md` §1 and §8 (draft PR #659, UI primitives inventory); the AI program `docs/superpowers/plans/2026-12-20-ai-native-primitives.md` on `dev` (decision P3); `KERNEL.md`.
**Status:** approved to build (the founder, 2026-12-20: "go till the end"); U4 and U5 stand at their defaults. The five choices this plan makes inside the stage are listed under "Decisions this plan takes" with their defaults; they wait for his eye on his return. **Issue:** #670 (UI primitives program).

## Two pull requests, stacked

The stage is cut in two, each a kernel pull request that leaves the system working and can stop there:

| Part | Branch | Base | What it does | Behaviour |
|---|---|---|---|---|
| 2a Node | `feat/ui-node-change` (this branch) | `feat/ui-definition` (stage 1, draft PR #679, Definition) | The envelope, the walk, section ids, one reader, one check, every walker moved, the chrome slots as nodes | None changes. Proved by new snapshots taken before any code moves |
| 2b Change | `feat/ui-change` | `feat/ui-node-change` | The operation list, `page.change`, changesets, the assistant, the editor | New: move, remove and variant for the assistant; the editor sends operations |

Why two: 2a touches how every page is read, checked, translated and rendered, and must prove "nothing changed"; 2b adds powers and moves two live editors. Reviewed together they are about 1,500 changed lines (estimate) across the kernel, the server and the dashboard, and a reviewer cannot tell a behaviour-preserving move from a behaviour change in one diff. Apart, 2a is judged by byte-identical snapshots alone and 2b by its new tests, and 2a can merge and ship while 2b is still in review. The cost is a second `core-change` label.

## Global Constraints

- Both parts are kernel changes, each with the founder's `core-change` label. Never add the label yourself. Under decision U12's default both are opened as drafts and marked ready only after the AI program's stage 1 pull request has merged, or when the founder says so; 2b is marked ready only after 2a has merged.
- **Never merge, never update a branch from `dev`, never run `gh pr update-branch`.** Only the session `release-agent` merges. Stage 1 is not on `dev` yet; this branch stacks on it. If stage 1's branch moves, rebase this branch onto `origin/feat/ui-definition` (never onto `dev`), and 2b onto 2a.
- Issue and pull request comments and edits go only through `~/.local/share/karbaft-ops/gh-karbaft` (`pr-comment`, `pr-edit`, `pr-ready`; body files under the scratch directory or `.claude-drafts/`). The raw `gh pr edit|comment` and `gh issue comment|edit|close` commands are denied on purpose.
- The kernel line limit (`CORE_LINE_BUDGET` in `crates/core/tests/architecture.rs`; 27,441 on `feat/ui-definition`, with 27,419 used; this branch also carries `origin/dev` at `ef224bee`, so it starts at 27,436 used against 27,441) rises by exactly what each part adds, measured against that part's base. Tasks 6 and 12 set the numbers. Estimates: 2a about +300, 2b about +200, together about +500 (all estimates; see "The kernel line limit").
- **Behaviour does not change for existing pages.** The golden files (`crates/server/tests/fixtures/golden/home.html`, `page.html`, `not_found.html`) and the new snapshots of Task 1 pass without `UPDATE_GOLDEN` at every commit after Task 1. Translation output is identical. Never refresh a golden file in this stage; a golden diff is a bug to fix, not a baseline to update.
- **Stored pages stay valid and keep their shape.** No stored page is rewritten in place and no migration runs. The only new stored key is an optional `id` on a section, written when a page is next saved through an operation and only where the derived id would differ (Task 2). A binary from before this stage ignores it (Task 3 proves the schema allows it).
- `bind` and `on` exist on `Node` and are refused (`node.bind`, `node.on`) until map stage 4. `style` accepts only `surface` and `space_block`, and only on a section (today's band and spacing), until map stage 3.
- Modules use `karb_core::sdk` only (`crates/core/tests/sdk_boundary.rs`). Nothing in this stage is exported through the SDK.
- PR #664 (linked cards and section anchors) **is on this branch**: the founder's session merged `origin/dev` (`ef224bee`) into it before any 2a code, so that the snapshots of Task 1 are taken on a base that already has it. `Section.anchor` exists. In every task take the case "the anchor exists": it rides as the section node's `props.anchor` (Task 2), and it is never the node's id.
- Local runs: only the named test binaries, with `export CARGO_BUILD_JOBS=3` and `export CARGO_TARGET_DIR=/Users/bm/.cache/karbaft-ui-stages-target` (shared by the stage builds, one after another; leave it in place); check `df -h /` first and do not cold-build Rust under 60 GB free. Building any `karb-server` test in a new worktree needs `pnpm -C web/dashboard install --frozen-lockfile && pnpm -C web/dashboard build` first (`crates/server/build.rs` embeds the dashboard). CI is the gate for the workspace and for Playwright; do not run Docker e2e locally unless asked, and then only under the lock in the brief's rules.
- Plain English in code comments and documents, no em dashes. Dashboard wording goes in `web/dashboard/src/lib/messages/*.ts` with its English counterpart in `web/dashboard/src/lib/messages/en/*.ts`.

## Review Focus

1. **Nothing renders or translates differently** (2a). The snapshots of Task 1 are taken on the unchanged code and never refreshed: every block type in every variant with every band and spacing, every page of every pack, and every pack page's translatable paths. Tests in Tasks 1, 3 and 4.
2. **Section ids are stable and invisible.** A section without an id gets one by a fixed rule (`section-<position>`, suffixed when taken), the same in Rust and TypeScript (one case file, read by both); an id equal to its derived value is never written, so a page that only changes props is stored exactly as before. Tests in Tasks 2, 7 and 11.
3. **The operations are complete for the editor.** For every pair of documents the editor can produce, the operations its diff emits rebuild the second from the first on the server. One shared case file (`crates/core/tests/fixtures/page_ops.json`) is asserted by `cargo test` (apply) and by vitest (diff). Tests in Tasks 7 and 11.
4. **The contracts that must survive**, each with a named test: translation paths (`block:<id>/<prop>`, `block:<id>/<list>/<prop>#<hash>`, chrome through `chrome_fields`); the changeset preview; pack manifests and `karb pack apply`; the golden files; the assistant's chat-to-changeset contract (`POST /v1/agent/chat` returns a changeset id, which PR #654, conversation-first page editing, relies on). The table in "Contracts and their tests" lists them.
5. **The assistant and the editor have the same operations.** One list of kinds in the shared case file; the server's tool schema and the dashboard's diff are each checked against it (`the_assistant_and_the_editor_offer_the_same_ops`). Test in Tasks 10 and 11.

## Decisions this plan takes (defaults, for the founder's eye)

| # | Question | Default taken | Other option | Why the default |
|---|---|---|---|---|
| N1 | Is the tree shape stored in this stage? | **(a)** No. A page is stored as today (sections holding blocks) plus an optional section `id`; the tree is how the kernel reads, checks and edits it | (b) Store the tree behind a per-site switch now, as the map said | In this stage only the page holds sections and only a section holds blocks (point 2 below), so every valid tree has exactly one form in today's shape. Writing a second shape would add risk and buy nothing. The tree shape and the per-site switch arrive with the first node type that holds children of its own (map stage 5). The back-out becomes simpler than the map's: revert; stored data keeps its shape |
| N2 | Are the header and footer stored as nodes? | **(a)** No. They are read as nodes (`SlotBlock` goes) and stay stored as the flat `chrome` settings fields the settings form edits | (b) Store them as nodes now, with a settings migration and a new editor | The settings form is the editor the owner uses, translation of the chrome is keyed on those fields (`chrome_fields`), and the header and footer have no inner structure yet. They become editable trees when the menu becomes nodes (map stage 5) |
| N3 | Are the old operation names still offered to the assistant? | **(a)** Yes, for one release, as aliases that run through `apply`, beside `page.change` | (b) Offer only `page.change` now | Seven test files and the hub's real-site test script `page__set_block` calls; the aliases keep them valid and prove the alias path. The release after this stage drops them, as the map says |
| N4 | Do creating a page and restoring a revision still send the whole page? | **(a)** Yes | (b) Express them as operations | A new page has nothing to diff against; a restore is a whole-page write by meaning. Every other save sends operations |
| N5 | One pull request or two | **(a)** Two, stacked (above) | (b) One | Reviewability and a safe stopping point after 2a |

## The seven points of the brief, settled

1. **One pull request or two:** two, stacked (2a Node, behaviour-preserving; 2b Change). See "Two pull requests, stacked".
2. **What "any depth" means now.** `Node`, its walk, `find`, `apply` and the limits work at any depth, and Task 7 proves a move four levels down using a test-only container type. On a real page in this stage exactly two node types hold children: the page root accepts sections, and a section accepts page blocks (built-in or module). Blocks hold none; their repeated items (cards, gallery, services, ...) stay lists in props, as today. The renderer is unchanged: it draws the root's sections and their blocks through `page.html`, exactly as now, because no other container exists to draw. Layout primitives (stack, grid, columns, box), a recursive renderer and a parent declaring accepted children in its Definition (`slots`) wait for map stage 5.
3. **Where ids come from.** Blocks keep their ids. The page root's id is the empty string (no block or section id can be empty, so it cannot collide). A section may carry `id` (`[a-z0-9-]`, 1 to 40, unique across the whole page with block ids); a section without one gets `section-<its 1-based position>`, or `section-<n>-<k>` with the smallest `k` from 2 when that is taken. The same rule runs in Rust (`node::section_ids`) and TypeScript (`pageOps.ts`, `withSectionIds`), checked by one case file. When a page is saved through an operation, a section's id is written only if it differs from what the rule would derive at its new position, so a props-only change stores the page exactly as before, and after a move the ids that would shift are pinned. Translation paths name blocks only (`block:<id>/...`), and block ids never change, so every path keeps resolving; sections carry no translatable text. `Section.anchor` (PR #664) is a visible link target the owner may rename, not an identity, so it is not used as the id; when it is on the branch it rides as `props.anchor` of the section node.
4. **The header and footer:** inside Node now as values (the chrome's `header_block()` and `footer_block()` return `Node`, `SlotBlock` goes), stored as flat settings fields as today (decision N2).
5. **The editor.** It keeps editing its local copy exactly as today, so the live preview (which posts the draft to `POST /v1/theme/preview`), undo by history (the revisions panel loads a revision into the form) and the drag behaviour (`Blocks.svelte`) do not change. On save, the page route computes `diffDoc(saved, edited)` and sends `page.change` through `POST /v1/commands/page.change` instead of `PUT /v1/entities/page/{id}`; creating and restoring stay whole-page (decision N4). Proved by `pageOps.test.ts` (the shared cases), `entity.test.ts` (the route sends operations, a restore sends the page), `Blocks.test.ts` (a new section gets an id) and the Playwright test `page editor: saving sends operations, not the page`; the existing `page-editor` screenshots stay unchanged. Nothing depends on PR #654: its `POST /v1/agent/chat` contract and the changeset preview route are kept, and `load_page_by_id` keeps its signature, which #654 calls.
6. **What the assistant is told.** Its tools gain `page__change`, whose parameters carry the operation schema and the block catalogue (`x-blocks`); its instructions name the six operations and say to read the page first for ids and to put all edits to one page in one call; `read__page` shows every section's id. Proved by `the_assistant_can_move_and_remove_a_block` and `the_assistant_and_the_editor_offer_the_same_ops` (`crates/core/tests/agent_turn.rs`). The page schema's catalogue is also fixed to include module blocks (Task 10, a timing gap found while reading).
7. **Packs:** unchanged. `Pack.pages` is `Vec<Page>`, and `Page` and `PageDoc` keep their shape; a section id is optional. Proved by `every_pack_applies_on_the_demo_build_and_twice_adds_nothing` (`crates/server/tests/demo_packs.rs`), `pack_apply_seeds_then_keeps` (`crates/server/tests/cli.rs`) and the new `every_pack_page_renders_unchanged` (Task 1).

## Contracts and their tests

| Contract | Proved by (file: test) | Task |
|---|---|---|
| Golden files | `crates/server/tests/language_public.rs: persian_site_renders_unchanged` (never refreshed) | every task |
| Every block, variant, band and spacing renders the same | `crates/server/tests/page_snapshots.rs: every_block_layout_renders_unchanged` | 1 |
| Every pack page renders the same | `crates/server/tests/page_snapshots.rs: every_pack_page_renders_unchanged` | 1 |
| Translation paths | `crates/server/tests/page_snapshots.rs: every_pack_page_translates_to_the_same_paths`; `crates/core/tests/translatable.rs: the_schema_marks_match_the_table_they_replace` (stage 1, unchanged); `crates/core/tests/node.rs: section_ids_do_not_touch_translation_paths` | 1, 2, 4 |
| Translated pages | `crates/server/tests/language_public.rs` (all), `crates/server/tests/booking_language.rs` (all) | 4 |
| Changeset preview | `crates/server/tests/changesets_api.rs: preview_renders_after_with_banner_and_noindex` (unchanged), `a_page_change_previews_the_moved_block` (new) | 9 |
| Old changesets still preview and apply | `crates/core/tests/changeset.rs: a_stored_set_block_changeset_still_previews_and_applies` | 9 |
| Chat to changeset (PR #654 depends on it) | `crates/server/tests/agent_api.rs: chat_roundtrip_returns_reply_and_changeset` (unchanged), `crates/server/tests/s2_exit.rs` (unchanged script) | 10 |
| Pack manifests | `crates/server/tests/demo_packs.rs: every_pack_applies_on_the_demo_build_and_twice_adds_nothing`, `crates/server/tests/cli.rs: pack_apply_seeds_then_keeps`, `crates/server/tests/pack_targets.rs` (all) | 3, 8 |
| A reverted binary accepts stored section ids | `crates/core/tests/node.rs: a_stored_section_id_is_allowed_by_the_page_schema` | 3 |

## File Structure

| File | Part | Responsibility |
|---|---|---|
| `crates/server/tests/page_snapshots.rs` (create) | 2a | The snapshots taken before any code moves |
| `crates/server/tests/fixtures/golden/every_block.html`, `packs.txt`, `pack_fields.txt` (create) | 2a | Their golden files |
| `crates/core/src/site/node.rs` (create) | 2a | `Node`, `Style`, `Path`, `ROOT_ID`, limits, walk, `find`, `page_accepts`, `styled`, `check_limits`, `section_ids`, `PageDoc::to_node`, `PageDoc::from_node`, `doc_blocks`, `doc_blocks_mut`, `fill_section_ids` |
| `crates/core/src/site/page.rs` (modify) | 2a, 2b | `Section.id`; `PageDoc::blocks`, `PageDoc::block`; `Page::lenient`; `Page::check` through the helpers; `refresh_catalogue` (2b) |
| `crates/core/src/site/mod.rs` (modify) | 2a, 2b | `pub mod node;`, `pub mod change;` (2b), `pub mod edit;` removed (2b) |
| `crates/core/src/site/translatable.rs`, `chrome.rs` (modify) | 2a | Walk through `doc_blocks`; `SlotBlock` replaced by `Node` |
| `crates/server/src/public.rs`, `language.rs`, `booking.rs`, `forms.rs`, `api/onboarding.rs`, `api/theme.rs` (modify) | 2a | The walkers and the reader moved |
| `crates/core/src/site/change.rs` (create) | 2b | `ChangeOp`, `apply_tree`, `apply`, `PageFields`, `PageChangeInput`, the command `page.change`, the aliases `set_block`, `add_block` and their commands |
| `crates/core/src/site/edit.rs` (delete) | 2b | Replaced by `change.rs` |
| `crates/core/src/changeset.rs` (modify) | 2b | Replay and apply `page.change`; `SIMULATED_COMMANDS` |
| `crates/core/src/agent/turn.rs` (modify) | 2b | `PAGE_OPS`, `INSTRUCTIONS`, `read__page` with section ids |
| `crates/core/src/module.rs` (modify) | 2b | The page schema's catalogue refreshed after every module block is registered |
| `crates/core/tests/fixtures/page_ops.json` (create) | 2b | The shared cases: ids, operations, kinds |
| `crates/core/tests/node.rs`, `crates/core/tests/page_change.rs` (create) | 2a, 2b | The new kernel tests |
| `crates/server/tests/page_catalogue.rs` (create) | 2b | The catalogue timing test, alone in its binary |
| `web/dashboard/src/lib/pageOps.ts`, `pageOps.test.ts` (create) | 2b | `withSectionIds`, `diffDoc`, `pageBlocks`, the TypeScript `PageOp` |
| `web/dashboard/src/routes/e/[type]/[id]/+page.svelte`, `web/dashboard/src/lib/widgets/Blocks.svelte`, `web/dashboard/src/lib/ChangesetCard.svelte`, `web/dashboard/src/lib/types.ts`, `web/dashboard/src/lib/messages/agent.ts`, `web/dashboard/src/lib/messages/en/agent.ts` (modify) | 2b | The editor sends operations; the card shows removes and moves |
| `web/dashboard/e2e/content.spec.ts` (modify) | 2b | The Playwright test of the save |
| `KERNEL.md`, `docs/PRIMITIVES.md`, `docs/adr/0033-node.md`, `docs/adr/0034-change.md`, `docs/adr/README.md`, `crates/core/tests/architecture.rs` (modify, create) | 2a, 2b | The records and the limits |

---

## Part 2a: Node (branch `feat/ui-node-change`)

### Task 1: Freeze what pages look like today

No code changes in this task. It takes snapshots on the unchanged code so every later task is judged against them.

**Files:**
- Create: `crates/server/tests/page_snapshots.rs`, `crates/server/tests/fixtures/golden/every_block.html`, `crates/server/tests/fixtures/golden/packs.txt`, `crates/server/tests/fixtures/golden/pack_fields.txt`
- Modify: `crates/core/tests/architecture.rs` (`CORE_LINE_BUDGET` to `27_841` for now: 27,441 plus 400 working room; Task 6 sets the measured number)

**Interfaces:**
- Consumes: `karb_server::app::{build_app, build_app_with}`, `karb_server::pack::{self, PackVars}`, `karb_core::site::{all_blocks, builtin_blocks}`, `karb_core::site::translatable::page_fields`, the `golden` helper pattern of `crates/server/tests/language_public.rs:113-124` (copy it; do not share it).
- Produces: three tests and three golden files. The file starts with `#![cfg(all(feature = "leads", feature = "appointments", feature = "shop"))]` as `crates/server/tests/demo_packs.rs` does, and copies its `demo_site` and `pack_dirs` helpers (lines 14 to 39).

- [x] **Step 1: Write the tests**

```rust
#[tokio::test]
async fn every_block_layout_renders_unchanged() {
    // An admin creates one published page `every-block` through POST /v1/entities/page:
    // for each b in builtin_blocks() and each v in b.variants (deprecated ones too), one section
    // holding one block {id: "<type>-<variant>", type, variant: v.id, props: b.fixture()};
    // the sections cycle band [None, light, muted, brand, inverse] and spacing [None, tight, normal, loose]
    // by index, so every band and every spacing appears. GET /every-block is 200;
    // golden("every_block", &body).
}

#[tokio::test]
async fn every_pack_page_renders_unchanged() {
    // For each pack dir (sorted): a fresh demo_site, pack::apply(.., &vars, false) with the vars of
    // demo_packs.rs; for each page of the pack (by slug, sorted): GET /<slug> ("/" for home);
    // one line "<pack>/<slug> <status> <sha256 hex of the body>". The lines, joined with "\n",
    // equal golden "packs.txt" (written with UPDATE_GOLDEN=1, like the other goldens).
}

#[tokio::test]
async fn every_pack_page_translates_to_the_same_paths() {
    // For each pack page: page_fields(&serde_json::to_value(page)) as lines "<pack>/<slug> <path>";
    // equal golden "pack_fields.txt". (The paths, not the texts: a text hash is in the path.)
}
```

- [x] **Step 2: Generate the goldens on the unchanged code, twice**

Run: `export CARGO_BUILD_JOBS=3 CARGO_TARGET_DIR=$PWD/target; UPDATE_GOLDEN=1 cargo test -p karb-server --test page_snapshots`, then right after, without `UPDATE_GOLDEN`: `cargo test -p karb-server --test page_snapshots`.
Expected: the second run passes against the files the first wrote. If a pack page differs between the two runs (a page whose HTML reads the clock, such as a booking block's free times), do not loosen the hash: replace that page's line with `<pack>/<slug> skipped <reason>` and list it in the test as a `const UNSTABLE: &[(&str, &str)]` (pack, slug), with the reason in a comment, and name it in the pull request. Open `every_block.html` and look at it: every block type and variant must be there.

- [x] **Step 3: Commit (the snapshots alone)**

```bash
git add crates/server/tests/page_snapshots.rs crates/server/tests/fixtures/golden crates/core/tests/architecture.rs
git commit -m "test(site): snapshots of every block layout and every pack page, taken before Node (#670)"
```

### Task 2: The Node, its walk and the section ids

**Files:**
- Create: `crates/core/src/site/node.rs`, `crates/core/tests/node.rs`
- Modify: `crates/core/src/site/mod.rs` (`pub mod node;` after `pub mod edit;`; re-export `Node`, `Style`), `crates/core/src/site/page.rs` (`Section.id`; `Section::of` sets `id: None`), `crates/server/src/public.rs` (the one `Section { .. }` literal in `lenient_page`, line 500, gains `id: s["id"].as_str().map(str::to_owned)`; Task 3 moves the function)

**Interfaces:**
- Produces:

```rust
// crates/core/src/site/page.rs
pub struct Section {
    /// Stable within the page (`[a-z0-9-]`, 1..=40, unique with block ids). Absent on
    /// pages saved before UI stage 2: the id is then derived (`node::section_ids`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(length(min = 1, max = 40))]
    pub id: Option<String>,
    /* band, spacing, (anchor if PR #664 is on the branch), blocks: unchanged */
}

// crates/core/src/site/node.rs
/// The id of a page's root node. No block or section id can be empty.
pub const ROOT_ID: &str = "";
pub const PAGE: &str = "page";
pub const SECTION: &str = "section";
/// RFC §5.4 limits, checked by `check_limits`.
pub const MAX_DEPTH: usize = 8;
pub const MAX_NODES: usize = 400;
pub const MAX_CHILDREN: usize = 48;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Node {
    pub id: String,
    #[serde(rename = "type")]
    #[schemars(rename = "type")]
    pub type_: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub variant: Option<String>,
    #[serde(default)]
    pub props: Value,                  // an object; `{}` for the root and a section
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub style: Option<Style>,
    /// Map stage 4. Refused until then (`node.bind`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bind: Option<Value>,
    /// Map stage 4. Refused until then (`node.on`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub on: Option<Value>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub children: Vec<Node>,
}

/// A section's look, in today's two choices. Map stage 3 opens the other keys.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Style {
    /// Today's section `band`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub surface: Option<Band>,
    /// Today's section `spacing`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub space_block: Option<Spacing>,
}

/// Child indices from the root; the root's path is empty.
pub type Path = Vec<usize>;

impl Node {
    /// Every node, root first, depth first, in document order.
    pub fn walk(&self) -> impl Iterator<Item = (Path, &Node)>;
    pub fn find(&self, id: &str) -> Option<(Path, &Node)>;
    pub fn at(&self, path: &[usize]) -> Option<&Node>;
    pub fn at_mut(&mut self, path: &[usize]) -> Option<&mut Node>;
}

/// Which child a parent accepts on a page in this stage: the root accepts a section;
/// a section accepts a page block (built in, `Slot::Page`, or a module block); nothing else
/// holds children. Stage 5 moves this into the parent's Definition.
pub fn page_accepts(parent: &str, child: &str) -> bool;
/// Whether a node of this type may carry `style`: a section only, in this stage.
pub fn styled(type_: &str) -> bool;
/// Depth, node count and children per node: `(pointer, code)` with codes
/// "node.depth", "node.count", "node.children"; the pointer is "/doc".
pub fn check_limits(root: &Node) -> Vec<(String, String)>;

/// Each section's id, in order: its own, or derived. Derived: "section-<1-based position>";
/// when that is taken by any explicit section id or any block id on the page,
/// "section-<position>-<k>" with the smallest k from 2 not taken. Explicit ids are
/// reserved before any id is derived.
pub fn section_ids(doc: &PageDoc) -> Vec<String>;

impl PageDoc {
    /// The tree: a root (`ROOT_ID`, `PAGE`, props {}) holding one `SECTION` node per section
    /// (id from `section_ids`, props {} or {"anchor": ..} when the section has one,
    /// style from band and spacing, None when both are absent), each holding its blocks
    /// (id, type, variant, props).
    pub fn to_node(&self) -> Node;
    /// The inverse. A section's id is written only when it differs from the id
    /// `section_ids` would derive for it at its position in the result.
    /// Errors (FieldErrors, pointer "/doc", message naming the node id):
    /// "node.parent" (a child the parent does not accept), "style.not_allowed",
    /// "node.props" (a section prop other than `anchor`), "node.bind", "node.on".
    pub fn from_node(root: &Node) -> Result<PageDoc, FieldErrors>;
}

/// Every block of a stored page's `doc` value, in order, with its pointer under the doc
/// ("/sections/{i}/blocks/{j}"). Tolerates any malformed part by skipping it.
pub fn doc_blocks(doc: &Value) -> Vec<(String, &Value)>;
pub fn doc_blocks_mut(doc: &mut Value) -> Vec<&mut Value>;
/// Writes every derived section id into a `doc` value (for readers that need ids,
/// such as the assistant's `read__page`). Leaves a malformed doc as it is.
pub fn fill_section_ids(doc: &mut Value);
```

- [x] **Step 1: Write the failing tests** in `crates/core/tests/node.rs`

```rust
#[test] fn a_two_level_page_is_a_three_level_tree() {
    // PageDoc { sections: [ {band: muted, blocks: [hero h1]}, {spacing: loose, blocks: [text t1, text t2]} ] }
    // to_node(): root id "" type "page"; children ids ["section-1","section-2"];
    // section 1 style Some(Style{surface: Some(Muted), space_block: None}); section 2 children ids ["t1","t2"]
}
#[test] fn the_round_trip_is_exact() {
    // for each page of every pack (read packs/*/pack.json, path from CARGO_MANIFEST_DIR as
    // crates/core/tests/definition.rs reads the dashboard): PageDoc::from_node(&doc.to_node()) == doc
}
#[test] fn walk_is_depth_first_in_document_order() {
    // ids in walk order == ["", "section-1", "h1", "section-2", "t1", "t2"]; paths [], [0], [0,0], [1], [1,0], [1,1]
}
#[test] fn find_returns_the_path() { /* find("t2") -> path [1,1]; find("nope") -> None; find("") -> root */ }
#[test] fn derived_ids_skip_taken_ones() {
    // sections: [no id, id "section-1", no id], a block with id "section-3":
    // section_ids == ["section-1-2", "section-1", "section-3-2"]
}
#[test] fn from_node_writes_only_ids_that_differ_from_the_derived_ones() {
    // to_node of a 3-section page with no ids, swap the first two section nodes, from_node:
    // sections[0].id == Some("section-2"), sections[1].id == Some("section-1"), sections[2].id == None
}
#[test] fn from_node_refuses_what_todays_shape_cannot_hold() {
    // a block directly under the root -> node.parent; a section inside a section -> node.parent;
    // style on a block -> style.not_allowed; bind Some -> node.bind; on Some -> node.on;
    // a section prop "x" -> node.props
}
#[test] fn page_accepts_only_todays_nesting() {
    // ("page","section") true; ("section","hero") true; ("section","header") false;
    // ("hero","text") false; ("page","hero") false
}
#[test] fn limits_are_counted() {
    // a root with 49 sections -> ("/doc","node.children"); 401 nodes -> node.count;
    // a test-built chain 9 deep -> node.depth
}
#[test] fn doc_blocks_tolerates_a_malformed_doc() {
    // {"sections":[{"blocks":[{"id":"a"}]}, "x", {"blocks":"y"}]} -> one block at "/sections/0/blocks/0"
}
#[test] fn section_ids_do_not_touch_translation_paths() {
    // page_fields of a page with three sections, before and after fill_section_ids: equal
}
#[test] fn a_style_has_only_todays_two_keys() {
    // serde_json::from_value::<Style>(json!({"gap":"m"})) is Err; {"surface":"brand"} is Ok
}
```

If PR #664 is on the branch (`Section.anchor` exists), add `an_anchor_is_a_section_prop`: a section with `anchor: "contact"` becomes a node with `props == {"anchor":"contact"}` and back.

- [x] **Step 2: Run them and see them fail**

Run: `cargo test -p karb-core --test node`
Expected: does not compile, `karb_core::site::node` not found.

- [x] **Step 3: Implement** `node.rs` and the `Section.id` field. The module doc comment says what a Node is in two lines, that a page is still stored as sections holding blocks, and points to the map. `walk` may collect into a `Vec` and return its `into_iter()`. `page_accepts` uses `builtin_blocks()` and `module_block(child)`.

- [x] **Step 4: Run them and see them pass, and nothing else move**

Run: `cargo test -p karb-core --test node --test site --test translatable --test architecture && cargo test -p karb-server --test page_snapshots --test language_public`
Expected: all pass; the goldens unchanged.

- [x] **Step 5: Commit**

```bash
git add crates && git commit -m "feat(site): Node, one envelope for anything visible, with its walk and section ids (#670)"
```

### Task 3: One reader and one check

**Files:**
- Modify: `crates/core/src/site/page.rs` (`Page::lenient`, `PageDoc::blocks`, `PageDoc::block`; `Page::check` through `node::doc_blocks`, section ids checked, limits checked), `crates/server/src/public.rs` (delete `lenient_page`; `nav_pages`, `load_page`, `load_page_by_id` call `Page::lenient`; keep `load_page_by_id`'s signature, PR #654 calls it), `crates/server/src/language.rs` (line 6 import and line 516), `crates/server/src/api/onboarding.rs` (line 23 import, line 93), `crates/server/src/api/theme.rs` (line 141)
- Test: `crates/core/tests/node.rs`, `crates/core/tests/site.rs`

**Interfaces:**
- Produces:

```rust
impl Page {
    /// A stored page, block by block: a malformed block is skipped with a warning
    /// instead of failing the page; a bad band or spacing reads as absent. `None`
    /// without a slug. (Was `public::lenient_page`; the only reader of a stored page.)
    pub fn lenient(v: &Value) -> Option<Page>;
}
impl PageDoc {
    /// Every block, in document order. The one walk over a typed page.
    pub fn blocks(&self) -> impl Iterator<Item = &Block>;
    pub fn block(&self, id: &str) -> Option<&Block>;
}
```

`Page::check` keeps every code and pointer it has today (`block.id`, `block.duplicate_id`, `block.unknown`, `block.variant`, props errors under `/doc/sections/{i}/blocks/{j}/props`), reaches blocks through `node::doc_blocks`, and adds: a section `id` that is not `[a-z0-9-]` gives `("/doc/sections/{i}/id", "block.id")`; a section id equal to another section's or a block's id gives `block.duplicate_id` at the later one; the limits of `check_limits` on `Page::lenient(data)`'s tree. Before you add the limits, count the largest page in `packs/` and `sites/` (sections, blocks per section) and put the numbers in the pull request; none is near 48 or 400 on 2026-12-20.

- [x] **Step 1: Write the failing tests**

```rust
// crates/core/tests/node.rs
#[test] fn lenient_skips_a_malformed_block_and_keeps_the_rest() {
    // {"slug":"a","doc":{"sections":[{"id":"top","blocks":[{"id":"x"},{"id":"t","type":"text","props":{}}]}]}}
    // -> one section, id Some("top"), one block "t"
}
#[test] fn lenient_is_what_the_server_read_before() {
    // for every pack page and three hand-made malformed values: Page::lenient(v) equals the old
    // public::lenient_page result, copied into this test as `fn before(v: &Value) -> Option<Page>`
    // from crates/server/src/public.rs:492-523 as it stands on this branch at Task 2
}
#[test] fn a_section_id_is_checked_like_a_block_id() {
    // Page::check: section id "Bad_Id" -> ("/doc/sections/0/id","block.id");
    // section id "hero" with a block "hero" -> block.duplicate_id
}
#[test] fn a_stored_section_id_is_allowed_by_the_page_schema() {
    // EntityDef::of::<Page>("site").schema: the Section definition has no "additionalProperties": false
    // (a binary from before this stage validates with the same rule, so it accepts stored ids)
}
// crates/core/tests/site.rs
#[test] fn page_check_codes_are_unchanged() {
    // the codes and pointers of Page::check for: an unknown type, a bad variant, a duplicate block id,
    // a bad block id, a hero without title: exactly as before (write the expected list from a run
    // on the Task 2 commit before changing Page::check)
}
```

- [x] **Step 2: Run them and see them fail**

Run: `cargo test -p karb-core --test node --test site`
Expected: does not compile, `Page::lenient` not found.

- [x] **Step 3: Implement**, then delete `public::lenient_page` and move its callers.

- [x] **Step 4: Run them and see them pass**

Run: `cargo test -p karb-core --test node --test site --test site_edit --test changeset && cargo test -p karb-server --test page_snapshots --test language_public --test theme_preview --test onboarding --test public --test demo_packs --test pack_targets`
Expected: all pass; the goldens unchanged.

- [x] **Step 5: Commit**

```bash
git add crates && git commit -m "refactor(site): one reader of a stored page and one check, through the node helpers (#670)"
```

### Task 4: Every walker goes through the site model

**Files:**
- Modify: `crates/core/src/site/translatable.rs` (`untranslatable_blocks`, `page_fields` and `apply_page` through `doc_blocks` and `doc_blocks_mut`; delete the local `blocks_mut`), `crates/server/src/language.rs` (`localize_page`, line 140, through `doc_blocks_mut`), `crates/server/src/public.rs` (`module_block_data` line 530, `wants_posts` line 685, the booking loop line 711: `page.doc.blocks()`), `crates/server/src/booking.rs` (line 450: `page.doc.block(block_id)` filtered on type `booking`), `crates/server/src/forms.rs` (line 443: the same, type `form`), `crates/server/src/api/onboarding.rs` (line 94: `page.doc.blocks()`)
- Test: the existing suites

What stays: the render loop in `render_page_in` (`public.rs:724`) keeps iterating `page.doc.sections`, because it renders a section, not a block; it moves when a recursive renderer arrives (map stage 5). The generic JSON walk in `crates/server/src/pack.rs:320` is not a page walker (it looks for any `type: booking` anywhere) and stays. `web/dashboard/src/lib/ChangesetCard.svelte:26` moves in Task 9.

- [x] **Step 1: Add one guard test** in `crates/core/tests/node.rs`:

```rust
#[test] fn no_walker_knows_the_two_levels_by_hand() {
    // for each file in [crates/core/src/site/translatable.rs, crates/server/src/{language,booking,forms}.rs,
    // crates/server/src/api/onboarding.rs] (paths from CARGO_MANIFEST_DIR, "../server/src/..." for the server):
    // the text has no "\"sections\"" literal and no ".sections"; crates/server/src/public.rs has
    // ".sections" exactly once (the render loop) and no "\"sections\"" literal
}
```

- [x] **Step 2: Run it and see it fail**

Run: `cargo test -p karb-core --test node no_walker`
Expected: fails, naming the first file.

- [x] **Step 3: Implement** the moves, one file at a time, running the named suites after each.

- [x] **Step 4: Run everything that reads a page**

Run: `cargo test -p karb-core --test node --test translatable --test translation --test site && cargo test -p karb-server --test page_snapshots --test language_public --test booking_language --test booking_flow --test forms --test onboarding --test public --test module_blocks --test changesets_api --test theme_preview`
Expected: all pass; the goldens and `pack_fields.txt` unchanged.

- [x] **Step 5: Commit**

```bash
git add crates && git commit -m "refactor(site): every page walker goes through the site model (#670)"
```

### Task 5: The chrome slots are nodes

**Files:**
- Modify: `crates/core/src/site/chrome.rs` (delete `SlotBlock`; `header_block` and `footer_block` return `Node` with id `"header"` or `"footer"`, `type_` the same, `variant: Some(..)`, `props`; `check` reads `slot.variant.as_deref()`; the in-file tests read `.variant.as_deref() == Some("bar")`), `crates/server/src/public.rs` (`render_slot(state, slot: &Node, extra)`: `block_def(&slot.type_)`, `def.variant(slot.variant.as_deref())`; the import on line 20)
- Test: in-file tests of `chrome.rs`, `crates/server/tests/blocks_catalogue.rs`, the snapshots

The chrome stays stored as the flat `chrome` settings fields (decision N2); the settings form, `chrome_fields` and `apply_chrome` do not change.

- [ ] **Step 1: Change the in-file tests** of `chrome.rs` to the `Node` fields (`default_is_the_v1_chrome`: `c.header_block().variant.as_deref() == Some("bar")`, `id == "header"`).
- [ ] **Step 2: Run them and see them fail** (`cargo test -p karb-core --lib site::chrome`): does not compile.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run them and see them pass**

Run: `cargo test -p karb-core --lib site::chrome && cargo test -p karb-server --test blocks_catalogue --test page_snapshots --test language_public --test public_site --test auto_menu`
Expected: all pass; the goldens unchanged.

- [ ] **Step 5: Commit**

```bash
git add crates && git commit -m "refactor(site): the header and footer slots are nodes; SlotBlock goes (#670)"
```

### Task 6: Records and the line limit of 2a; the draft pull request

**Files:**
- Create: `docs/adr/0033-node.md` (check the next free number first: `ls docs/adr` here and on `origin/dev`, and `git ls-tree -r --name-only` on every remote branch for `docs/adr/003*`; 0031 and 0032 were taken on 2026-12-20)
- Modify: `KERNEL.md` (a row under Proposed), `docs/PRIMITIVES.md` (row 5, content), `docs/adr/README.md`, `crates/core/tests/architecture.rs`

- [ ] **Step 1: Set the limit to what 2a added.** Run `find crates/core/src -name '*.rs' | xargs cat | wc -l` on this branch and on `origin/feat/ui-definition` (`git worktree` it read only, or `git show` each file). Set `CORE_LINE_BUDGET` to 27,441 (the base's limit) + (this branch's count − the base's count). Comment line above it, in the style of the others: "Raised to N by Node, one envelope for anything visible (UI primitives stage 2a, `core-change`, #670): about M lines (A before, B after)." Put both counts in the pull request. If the base's limit has moved, use the base's number.
- [ ] **Step 2: Write the ADR.** Decision: anything visible on a page is a `Node` (`{id, type, variant, props, style, bind, on, children}`) walked one way; a page is still stored as sections holding blocks, and the tree is how the kernel reads, checks and (from 2b) edits it; a section has an id (its own, or derived by a fixed rule, written only when it differs); limits (depth 8, 400 nodes, 48 children); `bind` and `on` refused until map stage 4; `style` only `surface` and `space_block` on a section until map stage 3; the chrome slots are nodes, stored as flat settings. Consequences: no stored page changes shape; the tree shape and a per-site switch wait for the first container type (map stage 5); a reverted binary ignores section ids.
- [ ] **Step 3: Ledger and primitives.** `KERNEL.md` under Proposed: "Node: one envelope for anything visible, walked one way; a page stays stored as sections holding blocks" ([ADR 0033], #670), consumers "page sections and blocks; the header and footer slots", review by 2027-02-18. `docs/PRIMITIVES.md` row 5: add "pages are read as a tree of nodes (#670)".
- [ ] **Step 4: Run the kernel's own checks**

Run: `cargo test -p karb-core --test architecture --test sdk_boundary --test node --test definition`
Expected: all pass.

- [ ] **Step 5: Commit, push, open the draft**

```bash
git add docs KERNEL.md crates/core/tests/architecture.rs
git commit -m "docs: ADR for Node, ledger row, primitives row 5; kernel limit set to the measured size (#670)"
git push -u origin feat/ui-node-change
gh pr create --draft --base feat/ui-definition --head feat/ui-node-change --title "feat(site): Node, one envelope for anything visible (UI primitives stage 2a) (#670)" --body-file <file under .claude-drafts/>
```

The body follows `.github/pull_request_template.md`: what and why, `Part of #670`, the box (engine), how it was checked (each test binary run and its result, the two line counts, the largest page counted in Task 3, any `UNSTABLE` page of Task 1), and that it stacks on #679 (UI primitives stage 1) and waits for the `core-change` label and, under U12, for AI stage 1. Report the number with a description in parentheses.

---

## Part 2b: Change (branch `feat/ui-change`, from `feat/ui-node-change`)

Create the worktree `.worktrees/ui-stage2b-change` on a new branch `feat/ui-change` from `origin/feat/ui-node-change` (copy `.sid-identity` and `.envrc`, `direnv allow .`, add the lane to `~/.local/share/karbaft-ops/lanes.tsv`). The first commit raises `CORE_LINE_BUDGET` by 300 working room; Task 12 sets the measured number.

### Task 7: The operations, pure, with one case file

**Files:**
- Create: `crates/core/src/site/change.rs`, `crates/core/tests/page_change.rs`, `crates/core/tests/fixtures/page_ops.json`
- Modify: `crates/core/src/site/mod.rs` (`pub mod change;`), `crates/core/tests/architecture.rs` (working room)

**Interfaces:**
- Produces:

```rust
/// One operation on a page tree. Named `ChangeOp` because `changeset::Op` (a queued command
/// call) already exists. `after: None` means first among the parent's children.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "op", rename_all = "snake_case")]
pub enum ChangeOp {
    Add { parent: String, #[serde(default)] after: Option<String>, node: Node },
    Remove { id: String },
    Move { id: String, parent: String, #[serde(default)] after: Option<String> },
    /// Shallow merge into props; a null value removes the key (as `set_block` did).
    Set { id: String, props: Value },
    /// Shallow merge into style; a null value removes the key.
    Style { id: String, style: Value },
    /// `None`: the type's default layout.
    Variant { id: String, #[serde(default)] variant: Option<String> },
}

/// The kinds, in this order; the shared case file lists the same.
pub const KINDS: [&str; 6] = ["add", "remove", "move", "set", "style", "variant"];

/// Applies `ops` in order to a copy of `root`. Pure. `accepts(parent_type, child_type)`
/// and `styled(type)` decide nesting and style. Errors name the first failing op:
/// pointer "/ops/{n}/{field}", codes: "node.not_found" (id, parent or after),
/// "node.root" (remove or move the root), "node.taken" (an added id in use),
/// "node.id" (an added id not [a-z0-9-] 1..=40), "node.parent" (not accepted),
/// "node.cycle" (move into itself), "node.after" (after is not a child of parent, or is the node),
/// "node.variant" (variant on the root or a section), "style.not_allowed", "style.unknown",
/// "style.value", "type" (props or style not an object), "node.bind", "node.on".
/// Then `check_limits`.
pub fn apply_tree(
    root: &Node,
    ops: &[ChangeOp],
    accepts: &dyn Fn(&str, &str) -> bool,
    styled: &dyn Fn(&str) -> bool,
) -> Result<Node, FieldErrors>;

/// Page fields a change may set beside its operations (the editor's title, address and
/// published switch, saved in the same version).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct PageFields {
    #[serde(default, skip_serializing_if = "Option::is_none")] pub title: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")] pub slug: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")] pub published: Option<bool>,
}

/// `page.to_node()`, `apply_tree` with `node::page_accepts` and `node::styled`,
/// `PageDoc::from_node`, the fields, then `Page::check` on the whole page: its errors
/// keep the pointers a whole-page save reports (`/doc/sections/{i}/blocks/{j}/...`, `/slug`).
pub fn apply(page: &Page, ops: &[ChangeOp], fields: Option<&PageFields>) -> Result<Page, FieldErrors>;
```

`crates/core/tests/fixtures/page_ops.json` (the contract between the kernel and the dashboard):

```json
{ "kinds": ["add", "remove", "move", "set", "style", "variant"],
  "ids":   [ { "name": "...", "doc": { "sections": [ ... ] }, "ids": ["section-1", "..."] } ],
  "cases": [ { "name": "...", "before": { "sections": [ ... ] }, "after": { "sections": [ ... ] }, "ops": [ ... ] } ] }
```

`ids`: at least the cases of `derived_ids_skip_taken_ones` (Task 2) and a page with no sections. `cases`: one per editor action and the hard ones, each `ops` written as the dashboard's diff must emit it (the order rule is in Task 11): set a prop; clear a prop (null); set a band; clear a band; set a variant; back to the default variant (`variant: null`); add a section at the end; add a section with a block in the middle; remove a section; add a block; remove a block; move a block up; move a block down; drag a block from last to first; swap two sections; a block's type changed under the same id (remove, then add); a block moved to another section; a page whose sections have no ids (derived ids in `ops`); two changes at once (a move and a prop).

- [ ] **Step 1: Write the failing tests** in `crates/core/tests/page_change.rs`

```rust
#[test] fn every_shared_case_applies() {
    // for each case: apply(&page(before), &ops, None).unwrap().doc.to_node() == page(after).doc.to_node()
    // (page(doc) wraps a doc in {slug:"p", title:"t", published:true}); the message names the case
}
#[test] fn the_kinds_are_the_shared_kinds() { /* KINDS == fixture["kinds"] */ }
#[test] fn every_kind_has_a_case() { /* each kind appears in some case's ops */ }
#[test] fn derived_ids_match_the_shared_cases() { /* node::section_ids(doc) == case.ids, for each "ids" case */ }
#[test] fn add_after_none_is_first() { /* Add {parent: "section-1", after: None} puts the block first */ }
#[test] fn a_move_four_levels_down_works() {
    // a test-only tree root > box a > box b > box c with accepts(_, _) = true and styled = |_| false:
    // Move {id: "x", parent: "c", after: None} from the root; walk shows x under c
}
#[test] fn the_errors_name_the_op() {
    // remove "nope" at op 1 -> ("/ops/1/id","node.not_found"); remove "" -> node.root;
    // add a hero under the root -> ("/ops/0/parent","node.parent"); move a section into itself -> node.cycle;
    // after a block of another section -> node.after; add an existing id -> node.taken; add "Bad_Id" -> node.id;
    // variant on a section -> node.variant; style on a block -> style.not_allowed;
    // style {"gap":"m"} -> style.unknown; style {"surface":"neon"} -> style.value;
    // add a node with bind -> node.bind, with on -> node.on
}
#[test] fn the_end_check_reports_page_pointers() {
    // set hero title to "" -> the error is at "/doc/sections/0/blocks/0/props/title" (as a PUT would report)
    // variant "nope" -> ("/doc/sections/0/blocks/0/variant","block.variant")
}
#[test] fn a_props_change_stores_the_page_exactly_as_before() {
    // a pack home page with no section ids: apply(Set on its first block) -> serde_json::to_value has no
    // section "id" key anywhere (from_node writes only ids that differ)
}
#[test] fn fields_change_with_the_operations() { /* PageFields{title, published} applied; slug "admin" -> ("/slug","slug") */ }
#[test] fn the_tree_is_left_unchanged_on_error() { /* apply on error returns Err and the input page is untouched (pure) */ }
```

- [ ] **Step 2: Run them and see them fail**

Run: `cargo test -p karb-core --test page_change`
Expected: does not compile, `karb_core::site::change` not found.

- [ ] **Step 3: Implement** `apply_tree` (work on a clone; locate by `find`, edit with `at_mut`), then `apply`. Write the case file by hand from the rules; for each case run the test and look at the result rather than copying it.

- [ ] **Step 4: Run them and see them pass**

Run: `cargo test -p karb-core --test page_change --test node`
Expected: all pass.

- [ ] **Step 5: Commit**

```bash
git add crates && git commit -m "feat(site): one list of operations on a page tree, applied and checked on the server (#670)"
```

### Task 8: `page.change`, and the old commands as aliases

**Files:**
- Modify: `crates/core/src/site/change.rs` (the command, the aliases, `commands`), `crates/core/src/site/mod.rs` (drop `pub mod edit;`; `SiteModule::register` calls `m.store_commands(change::commands)`), `crates/core/src/changeset.rs` (line 20 import from `crate::site::change`), `crates/core/tests/site_edit.rs` (line 9 import path only), `crates/server/tests/kernel_invariants.rs` (a `"page.change"` arm in `prepare`, next to `"page.set_block"` at line 1028)
- Delete: `crates/core/src/site/edit.rs`
- Test: `crates/core/tests/page_change.rs`, `crates/core/tests/site_edit.rs`, `crates/server/tests/kernel_invariants.rs`

**Interfaces:**
- Produces:

```rust
#[derive(Debug, Clone, Deserialize, JsonSchema)]
pub struct PageChangeInput {
    pub page_id: String,
    pub version: i64,
    /// Carries the block catalogue (`x-blocks`, `x-block-groups`) as the page schema does,
    /// built when the schema is asked for, so module blocks are in it.
    #[schemars(schema_with = "ops_schema")]
    pub ops: Vec<ChangeOp>,
    #[serde(default)]
    pub page: Option<PageFields>,
}
// Command "page.change": PERMISSION "page:write", AUTONOMY Ask, Output Value {"id","version"}.
// DESCRIPTION: "Edit one page with a list of operations (add, remove, move, set, style, variant),
// applied in order and checked once; optimistic lock by version."
// Saves through the entity update path, as set_block did, so revisions and events are unchanged.

/// Aliases for one release (decision N3): each translates to operations and runs `apply`,
/// keeping its old error pointers and codes.
pub fn set_block(page: &Page, block_id: &str, props: &Value) -> Result<Page, FieldErrors>;
pub fn add_block(page: &Page, after: Option<&str>, block: &Block) -> Result<Page, FieldErrors>;
pub struct SetBlockInput { /* unchanged */ }
pub struct AddBlockInput { /* unchanged */ }
/// "page.change", "page.set_block", "page.add_block"; `defs` must contain the `page` entity.
pub fn commands(store: &EntityStore, defs: &[Arc<EntityDef>]) -> Vec<Box<dyn ErasedCommand>>;
```

The aliases: `set_block` is `Set {id: block_id, props}`; `node.not_found` maps to `("/block_id","block.not_found")` and an end-check error under the block's props maps to `/props<rest>`. `add_block` is `Add {parent: ROOT_ID, after: <the id of the section holding after, or the last section; None on a page with no section>, node: a section with a fresh id (the smallest "section-<n>" not taken) holding the block}`; errors map to `/after` (`block.not_found`), `/block/id` (`block.taken`, `block.id`) and `/block/type` (`block.type`) as today. The old descriptions gain "Alias of page.change; prefer page.change."

What the aliases change in stored data: `set_block` stores a page exactly as before. `add_block` after a middle section stores ids on the sections that moved down (their derived ids would otherwise shift); appended last, it stores exactly as before. A test that compares whole stored documents after a middle `add_block` gains those ids in its expected value; never drop an assertion to make it pass.

- [ ] **Step 1: Write the failing tests**

```rust
// crates/core/tests/page_change.rs (the command, through ModuleRegistry as site_edit.rs:107-145 sets up)
#[tokio::test] async fn page_change_saves_one_version_and_one_revision() {
    // run "page.change" {page_id, version 1, ops: [Move ..., Remove ...]}: output version 2;
    // the stored page has the new order; one revision; the event is "page.update" as for set_block
}
#[tokio::test] async fn page_change_conflicts_on_a_stale_version() { /* version 1 twice -> entity.conflict */ }
#[tokio::test] async fn page_change_needs_page_write() { /* a reader -> forbidden */ }
#[tokio::test] async fn page_change_schema_lists_the_kinds_and_the_catalogue() {
    // commands.list_for(admin): page.change input_schema has "ops"; the op tags == KINDS;
    // "x-blocks" on "ops" lists every builtin page block type
}
```

`crates/core/tests/site_edit.rs` changes only its import (`karb_core::site::change::{add_block, set_block}`) and must pass unchanged: it is the aliases' contract.

- [ ] **Step 2: Run them and see them fail**

Run: `cargo test -p karb-core --test page_change`
Expected: does not compile, `PageChangeInput` not found.

- [ ] **Step 3: Implement**, delete `edit.rs`, move the imports, add the `kernel_invariants.rs` arm: `"page.change" => { let id = create(w, "page").await; json!({"page_id": id, "version": 1, "ops": [{"op": "set", "id": "hero", "props": {"title": "نو"}}]}) }` (`sample("page", n)` at line 474 seeds one section holding a hero with id `hero`).

- [ ] **Step 4: Run them and see them pass**

Run: `cargo test -p karb-core --test page_change --test site_edit --test changeset --test module --test command && cargo test -p karb-server --test kernel_invariants --test commands_api --test demo_packs --test pack_targets --test cli`
Expected: all pass.

- [ ] **Step 5: Commit**

```bash
git add crates && git commit -m "feat(site): page.change runs the operations; set_block and add_block are its aliases (#670)"
```

### Task 9: Changesets replay `page.change`; the card shows removes and moves

**Files:**
- Modify: `crates/core/src/changeset.rs` (`SIMULATED_COMMANDS` becomes `[&str; 5]` with `"page.change"` first; a `("page.change", Some(def))` arm in `replay` beside `page.set_block` at line 716, which also runs `slug_taken` when `page.slug` is set, as `page.update` does at line 743; a `"page.change"` arm in `apply_op` beside line 955), `web/dashboard/src/lib/ChangesetCard.svelte` (`blocks()` through `pageBlocks` of Task 11's `pageOps.ts`, or a local copy until then; `shown()` handles `page.change` like `page.set_block`; `diff()` adds `removed` for a block in `before` and not in `after`, and `moved` for a block whose section or index changed), `web/dashboard/src/lib/messages/agent.ts` and `web/dashboard/src/lib/messages/en/agent.ts` (`removed: 'حذف‌شده'` / `'Removed'`, `moved: 'جابه‌جاشده'` / `'Moved'`), `web/dashboard/src/lib/types.ts` (`PageDoc.doc.sections` items gain `id?: string; band?: string; spacing?: string`)
- Test: `crates/core/tests/changeset.rs`, `crates/server/tests/changesets_api.rs`, `web/dashboard/src/lib/ChangesetCard.test.ts`

The changeset stays a separate, previewable batch (decision U4, AI decision P3); listing it in the AI program's inbox is AI stage 2's work, not this stage's.

- [ ] **Step 1: Write the failing tests**

```rust
// crates/core/tests/changeset.rs
#[tokio::test] async fn a_page_change_previews_and_applies_as_one_op() {
    // propose [page.change {move hero below services, remove footer}]: simulate shows after with the new order;
    // approve: the stored page equals the simulated after; one "changeset.applied" event
}
#[tokio::test] async fn a_stored_set_block_changeset_still_previews_and_applies() {
    // insert a proposed row whose ops are [page.set_block ...] (as a changeset made before this stage):
    // get() shows its change; approve applies it
}
#[tokio::test] async fn a_page_change_that_takes_a_used_slug_is_refused() { /* page: {slug: <another page's>} -> slug error at op 0 */ }
// crates/server/tests/changesets_api.rs
#[tokio::test] async fn a_page_change_previews_the_moved_block() {
    // propose a page.change that moves a text block first; GET /v1/changesets/{id}/preview/{page}:
    // 200, the moved block's text appears before the hero's title in the HTML, noindex as today
}
```

```ts
// web/dashboard/src/lib/ChangesetCard.test.ts
it('shows a removed and a moved block of a page change', ...)   // before/after docs; badges «حذف‌شده», «جابه‌جاشده»
it('counts a page.change op as shown when its page is in the changes', ...)
```

- [ ] **Step 2: Run them and see them fail**

Run: `cargo test -p karb-core --test changeset && cargo test -p karb-server --test changesets_api && pnpm -C web/dashboard test -- ChangesetCard`
Expected: the new tests fail (`command.forbidden` for `page.change`; the card shows nothing for a removal).

- [ ] **Step 3: Implement.**

- [ ] **Step 4: Run them and see them pass**

Run: `cargo test -p karb-core --test changeset --test changeset_theme && cargo test -p karb-server --test changesets_api --test theme_preview --test engine_approval && pnpm -C web/dashboard test -- ChangesetCard && pnpm -C web/dashboard check`
Expected: all pass.

- [ ] **Step 5: Commit**

```bash
git add crates web/dashboard/src && git commit -m "feat(changeset): a page change is one previewable op; the card shows removes and moves (#670)"
```

### Task 10: The assistant gets the same operations

**Files:**
- Modify: `crates/core/src/agent/turn.rs` (`PAGE_OPS` gains `("page.change", "page_id")` and becomes `[(&str, &str); 4]`; `INSTRUCTIONS` gains two sentences, below; `read_tool`'s `"read__page"` arm runs `node::fill_section_ids(&mut row["data"]["doc"])` before `row.to_string()`), `crates/core/src/site/page.rs` (`refresh_catalogue`), `crates/core/src/module.rs` (`ModuleRegistry::build`: right after the phase 1 loop over modules, for every collected entity def whose `type_` is `"page"`, `crate::site::page::refresh_catalogue(&mut def.schema)`), `crates/core/tests/agent_turn.rs`, `crates/server/tests/s2_exit.rs` (the allowed write tools list)
- Create: `crates/server/tests/page_catalogue.rs`

**Interfaces:**
- Produces:

```rust
// site/page.rs
/// Replaces `properties.doc["x-blocks"]` and `["x-block-groups"]` in a page entity schema with
/// the catalogue as it is now. The schema is built when the site module registers, before any
/// other module has registered its blocks; the registry calls this once every block is in.
pub fn refresh_catalogue(schema: &mut Value);
```

The two new sentences of `INSTRUCTIONS`: "Edit a page with page__change: a list of operations (add, remove, move, set, style, variant) applied in order; every section and block has an id in read__page, and the page itself is the parent with the empty id. Put all edits to one page in one page__change call." The old tools stay offered (decision N3).

**A gap found while reading, to prove first:** `SiteModule` registers first (`crates/server/src/app.rs:104`), and `m.entity::<Page>()` builds the page schema at that moment (`crates/core/src/module.rs:138`, `site/page.rs::doc_schema`), so `x-blocks` holds the built-in blocks and whatever module blocks an earlier build in the same process registered. In a fresh server process the shop's `shop_products` block would then be missing from the dashboard's block picker and from what the assistant is told through `page.update` and `page.create`. This was read, not run. Step 2 decides.

- [ ] **Step 1: Write the failing tests**

```rust
// crates/server/tests/page_catalogue.rs: one test only (the module block table is process-wide,
// so a second build in the same binary would hide the gap)
#![cfg(feature = "shop")]
#[tokio::test] async fn the_page_schema_lists_module_blocks_on_a_fresh_boot() {
    // build_app(Config::minimal(dir)); the "page" entity in state.modules.list(): its schema
    // properties.doc["x-blocks"] has an entry with type "shop_products"
}

// crates/core/tests/agent_turn.rs
#[tokio::test] async fn the_assistant_can_move_and_remove_a_block() {
    // script: read__page, then page__change {page_id, ops: [{op:"move", id:<a block>, parent:"section-1", after:null},
    // {op:"remove", id:<another block>}]}, then text. One changeset proposed with ops[0].command "page.change";
    // its simulated after has the block first and the other gone; the version was set by the loop
}
#[tokio::test] async fn the_assistant_and_the_editor_offer_the_same_ops() {
    // the toolbox offers "page__change"; the "op" tags in its parameters (the oneOf of ops.items) ==
    // crates/core/tests/fixtures/page_ops.json "kinds" (the dashboard's diff is checked against the same list)
}
#[tokio::test] async fn read_page_shows_every_section_id() {
    // a page stored without section ids: read__page's JSON has data.doc.sections[i].id == "section-<i+1>"
}
```

Update `turn_includes_brain_and_tools` (line 234) so `"page__change"` is in the required names and in the allowed write list; the same for the list in `crates/server/tests/s2_exit.rs`. Every other test that scripts `page__set_block` stays as it is (decision N3).

- [ ] **Step 2: Run them and see them fail**

Run: `cargo test -p karb-core --test agent_turn && cargo test -p karb-server --test page_catalogue`
Expected: the agent tests fail (`unknown tool` for `page__change`). If `the_page_schema_lists_module_blocks_on_a_fresh_boot` passes here, the gap is not real: keep the test, skip `refresh_catalogue`, and say so in the pull request.

- [ ] **Step 3: Implement.**

- [ ] **Step 4: Run them and see them pass**

Run: `cargo test -p karb-core --test agent_turn --test site && cargo test -p karb-server --test page_catalogue --test agent_api --test agent_tools --test s2_exit --test bot_api --test bot_logs --test vocabulary && cargo test -p karb-hub --test real_site`
Expected: all pass; `chat_roundtrip_returns_reply_and_changeset` unchanged (the contract PR #654 builds on).

- [ ] **Step 5: Commit**

```bash
git add crates && git commit -m "feat(agent): the assistant edits a page with the same operations as the editor (#670)"
```

### Task 11: The editor sends operations

**Files:**
- Create: `web/dashboard/src/lib/pageOps.ts`, `web/dashboard/src/lib/pageOps.test.ts`
- Modify: `web/dashboard/src/routes/e/[type]/[id]/+page.svelte` (on load of a page, `saved.doc = withSectionIds(saved.doc)`; `run` for `type === 'page' && name === 'update' && !restored`: `runCommand('page.change', {page_id: i.id, version: i.version, ops: diffDoc(saved.doc, i.data.doc), page: <the changed ones of title, slug, published>})`, and a 422's error pointers that do not start with `/ops` are re-keyed with a `/data` prefix before the Problem is rethrown, so EntityForm shows them where it does today; a restore and a new page keep `updateEntity` and `createEntity`), `web/dashboard/src/lib/widgets/Blocks.svelte` (`addSection` gives the new section `id: newId('s')`; `newId(prefix = 'b')`; nothing else changes), `web/dashboard/src/lib/widgets/Blocks.test.ts`, `web/dashboard/src/routes/e/entity.test.ts`, `web/dashboard/e2e/content.spec.ts`

**Interfaces:**
- Produces:

```ts
// web/dashboard/src/lib/pageOps.ts
export type PageOp =
	| { op: 'add'; parent: string; after: string | null; node: PageNode }
	| { op: 'remove'; id: string }
	| { op: 'move'; id: string; parent: string; after: string | null }
	| { op: 'set'; id: string; props: Record<string, unknown> }
	| { op: 'style'; id: string; style: Record<string, unknown> }
	| { op: 'variant'; id: string; variant: string | null };
export const KINDS: PageOp['op'][];                    // ['add','remove','move','set','style','variant']
export function withSectionIds(doc: Doc): Doc;          // the rule of node::section_ids; a copy
export function pageBlocks(doc: Doc | undefined): Map<string, PageBlock>;
/** The operations that turn `before` into `after` on the server (both with section ids). */
export function diffDoc(before: Doc, after: Doc): PageOp[];
```

The order rule of `diffDoc` (the case file encodes it; the server does not depend on it): (1) `remove` for each node of `before`, in document order, whose id is not in `after` or whose block type changed, skipping a node whose parent is removed too; (2) walking `after` in document order against a working copy of the id lists, `add` for a new node (a new section carries its blocks inside its node) and `move` when a node's parent or previous sibling differs from the working copy's; (3) for each node of `after` that was in `before`, in document order: `variant` if it differs (`null` for absent), then `style` (`band` as `surface`, `spacing` as `space_block`, only the changed keys, `null` for a removed one), then `set` (only the changed top-level props, `null` for a removed one; lists compare as whole values).

- [ ] **Step 1: Write the failing tests**

```ts
// web/dashboard/src/lib/pageOps.test.ts (the case file read with
// import.meta.glob('../../../../crates/core/tests/fixtures/page_ops.json', { query: '?raw', import: 'default', eager: true }),
// as src/lib/brand-assets.test.ts reads ../../../../brand)
it('emits exactly the operations of every shared case', ...)   // diffDoc(withSectionIds(before), withSectionIds(after)) deep-equals case.ops
it('derives the same section ids as the kernel', ...)          // withSectionIds(doc) ids == case.ids for every "ids" case
it('the editor emits only the kinds the server offers', ...)   // KINDS == fixture.kinds
it('no change, no operations', ...)                            // diffDoc(d, d) == []

// web/dashboard/src/lib/widgets/Blocks.test.ts
it('a new section gets an id', ...)                            // after «افزودن بخش», value.sections.at(-1).id matches /^s-[a-z0-9]{8}$/

// web/dashboard/src/routes/e/entity.test.ts
it('saving a page sends page.change with operations, not the page', ...)  // runCommand mocked; updateEntity not called
it('saving a restored revision sends the whole page', ...)                // updateEntity called; runCommand not called
it('a check error from page.change shows on its field', ...)              // 422 with "/doc/sections/0/blocks/0/props/title" -> the field error
```

```ts
// web/dashboard/e2e/content.spec.ts
test('page editor: saving sends operations, not the page', async ({ page, external }) => {
	// mock(page); a route for POST **/v1/commands/page.change that records the body and answers { id: 'about', version: 3 };
	// a route for PUT **/v1/entities/page/about that fails the test if called.
	// open /e/page/about (the mock's ABOUT: section 1 band muted holding b-hero, section 2 holding b-cards; no section ids);
	// set section 1's band to «رنگ برند»; add a «کارت‌ها» block to section 2 through the picker, as the existing
	// test 'page editor: add a block from the visual picker; page blocks only' does; save.
	// expect body.page_id 'about', body.version 2 and
	// body.ops == [{op:'add', parent:'section-2', after:'b-cards', node:{id: expect.any(String), type:'cards', props:{}}},
	//              {op:'style', id:'section-1', style:{surface:'brand'}}]
	// (the order rule puts structure before style; the new block's id is random); then the success toast.
});
```

The existing `page-editor` screenshots (`content.spec.ts`, 360 and 1280, light and dark) must not change: section ids are not shown.

- [ ] **Step 2: Run them and see them fail**

Run: `pnpm -C web/dashboard test -- pageOps Blocks entity`
Expected: `pageOps.ts` not found; the route still calls `updateEntity`.

- [ ] **Step 3: Implement.** Keep the drag, the move buttons, the live preview and the revisions panel untouched; the only change in `Blocks.svelte` is the new section's id.

- [ ] **Step 4: Run them and see them pass**

Run: `pnpm -C web/dashboard test && pnpm -C web/dashboard check && pnpm -C web/dashboard lint:styles && cargo test -p karb-core --test page_change`
Expected: all pass. Playwright (`e2e`, including the new test and the unchanged screenshots) runs in CI; if you are asked to run it locally, use the Docker lock from the brief's rules.

- [ ] **Step 5: Commit**

```bash
git add web/dashboard crates/core/tests/fixtures && git commit -m "feat(dashboard): the page editor saves operations, not the whole page (#670)"
```

### Task 12: Records and the line limit of 2b; the draft pull request

**Files:**
- Create: `docs/adr/0034-change.md` (the next free number after Task 6's)
- Modify: `KERNEL.md` (a row under Proposed), `docs/adr/README.md`, `crates/core/tests/architecture.rs`

- [ ] **Step 1: Set the limit to what 2b added**, as in Task 6, against `origin/feat/ui-node-change` and its limit. Comment: "Raised to N by Change, one list of operations on a page (UI primitives stage 2b, `core-change`, #670): about M lines (A before, B after)."
- [ ] **Step 2: Write the ADR.** Decision: a page is edited through one list of operations (`ChangeOp`: add, remove, move, set, style, variant) applied in order on the server and checked once at the end; `page.change` is the one command, used by the dashboard editor and the assistant; a page change is one call inside a changeset, which stays a separate previewable batch (U4, AI P3); `page.set_block` and `page.add_block` are aliases for one release; creating a page and restoring a revision stay whole-page writes. Consequences: the editor's operations exist on the server, so a person and the assistant have the same powers; the dashboard's diff and the kernel's apply share one case file; `Wrap`, `Unwrap`, `Pin` and `Detach` arrive with compositions (map stage 5); the aliases go in the release after.
- [ ] **Step 3: Ledger row** under Proposed: "Change: one list of operations on a page, applied and checked on the server" ([ADR 0034], #670), consumers "the dashboard page editor; the assistant's changesets", review by 2027-02-18. Add `page.change` to the consumers of the "Commands + Policy" row.
- [ ] **Step 4: Run the kernel's own checks**

Run: `cargo test -p karb-core --test architecture --test sdk_boundary --test page_change --test node`
Expected: all pass.

- [ ] **Step 5: Commit, push, open the draft**

```bash
git add docs KERNEL.md crates/core/tests/architecture.rs
git commit -m "docs: ADR for Change, ledger row; kernel limit set to the measured size (#670)"
git push -u origin feat/ui-change
gh pr create --draft --base feat/ui-node-change --head feat/ui-change --title "feat(site): Change, one list of page operations for the editor and the assistant (UI primitives stage 2b) (#670)" --body-file <file under .claude-drafts/>
```

The body says it stacks on 2a, lists each test binary run and its result, both line counts, whether the catalogue gap of Task 10 was real, and that it waits for the `core-change` label, for 2a to merge and, under U12, for AI stage 1.

---

## The kernel line limit

| Part | Kernel lines (estimate) | Where they go |
|---|---|---|
| 2a | about +300 | `node.rs` about +250; `page.rs` about +80 (`Page::lenient` moves into the kernel from the server, about +35; the section id check; the limits); `translatable.rs` and `chrome.rs` about −30 |
| 2b | about +200 | `change.rs` about +340; `edit.rs` −218; `changeset.rs` about +35; `agent/turn.rs` about +10; `refresh_catalogue` and its call about +25 |
| Stage 2 | about +500 | |

The map estimated about +240 (Node +210, Change +150 −120). This plan comes out higher because the map did not count the reader moving into the kernel, the section id rule, the Value walkers, the aliases kept for a release, or the page fields beside the operations. Stage 1 was estimated at +190 and measured +341, nearly double; take this table as a floor, not a promise, and expect anywhere from +400 to +700. Each part's last task sets the measured number. The program table in the map should be updated with the measured numbers after both parts land (a documents change, not in this stage's pull requests).

## Not in this stage

- **Waits for map stage 3 (Scale):** any `style` key beyond `surface` and `space_block`; style on a block.
- **Waits for map stage 4 (Binding, Action):** `bind` and `on` are in the shape and refused.
- **Waits for map stage 5 (compositions):** any node type that holds children besides the page root and a section; layout primitives (stack, grid, columns, box); a recursive renderer; the tree as a stored shape and its per-site switch (N1); a parent declaring accepted children in its Definition (`slots`); `Wrap`, `Unwrap`, `Pin`, `Detach`; the header, footer and menu as editable trees (N2).
- **Waits for the AI program's stage 2 (Proposal):** a page changeset listed in the inbox (U4, P3).
- **The release after this stage:** dropping `page.set_block` and `page.add_block` (N3), and the test scripts that use them.
- **Not planned:** an outline view of the tree in the dashboard (the RFC's editing answer; it has no consumer until a page is deeper than sections and blocks); the dashboard's own screens as nodes (map stage 6).
