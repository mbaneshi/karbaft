# UI Primitives Stage 6: Motion as Data, and the Dashboard on the Tree (index)

**Date:** 2026-12-21 · **Status:** stage 6 approved by the founder on 2026-12-21 ("a yes, 5 go (we have no limit on kernel anymore)"); the decisions X1 to X18 below are this index's defaults and wait for his eye. **Issue:** #670 (UI primitives program).
**Map:** `docs/superpowers/plans/2026-12-20-ui-primitives.md`, stage table row 6, decisions U9 (the dashboard's own descriptions take a JSON Schema from the Definition) and U10 (one catalogue for the public site and the dashboard), "What is not hidden".
**Builds on:** the stage 5 index (`2026-12-21-ui-primitives-stage5.md`: "Stage 6: motion as data; the dashboard's own screens on Node"), the 5c and 5d plans (shape), the page-model RFC (`docs/superpowers/specs/2026-12-20-page-model-layout-as-data-rfc.md`, §5.5 guarantees, §5.10 one document shape), the descriptor spec (`docs/superpowers/specs/2026-12-20-ui-descriptor-design.md`, merged in #645 (UI catalog foundation)), the AI program (`docs/superpowers/plans/2026-12-20-ai-native-primitives.md` on `origin/dev`, Revisions 1 to 3), and the generative-UI lessons in `.claude-drafts/ui-program/STATE.md` ("Decisions as they stand", agent Q).
**Code read:** `/Users/bm/svelte-rust-stack/.worktrees/ui-stage5d-packs` at `724f8dce` (branch `feat/ui-pieces-packs`: everything up to part 5d-2; kernel limit 32,128), the 5e worktree `.worktrees/ui-stage5e-proof` (branch `feat/ui-proof`, head `5b00413a`, five commits on 5d-2, uncommitted work in flight; limit 32,128 unchanged, no kernel line), and `origin/dev` at `ca98708a` for the AI program. Reading and `grep` only; nothing compiled.
**Part 6a in full:** `2026-12-21-ui-primitives-stage6a-motion.md` (beside this file).

## What the founder gets

1. **Motion as data (6a).** A block on a public page can carry an entrance (`fade`, `rise`, `zoom`) and a hover effect (`lift`, `glow`), named steps sized by the site's existing motion scale. An owner picks them in the page editor's new «حرکت» fold, the assistant can set them through `page.change`, a pack or piece can carry them. Nothing moves for a visitor who asked their system for less motion, nothing moves on a site whose motion choice is «بدون حرکت», no script is added, and no stored page changes.
2. **One catalogue for both surfaces (6b-1).** The dashboard's composable entries (stat card, report panel, list and detail, entity form, data table, the charts, plain layout) are described by the same Definition format as a site block (`kind: "view"`, region `dashboard`), checked by the same vocabulary; the dashboard renders a Node tree of them with one renderer. `EntityDescription` is built from the record's Definition; `CatalogEntry` points at its Definition instead of restating props in prose.
3. **The first dashboard screens from a document (6b-2).** The Bazdid overview (stat cards and the trend report panel) and the Daftar table screen (list and detail with the entity form in its sheet) render from Node documents. Today's Svelte routes stay; each screen switches only when its named switch is on, and the proof is that today's screenshot baselines pass unrefreshed with the switch on.
4. **The assistant answers with UI (6b-3).** In the assistant screen (`/agent`), a reply can carry a small view (a few stat cards, a chart, a list of records) built only from catalogue entries, checked by the server like a page, with every figure read at render time through a declared read as the signed-in person, never written by the model. The text reply stays (Bale and the hub get only the text).

## The parts and pull requests

| Part | Branch | Base | What | Behaviour | Kernel | `core-change` |
|---|---|---|---|---|---|---|
| **6a** Motion | `feat/ui-motion` | the last branch of stage 5: `feat/ui-proof` once 5e is built and its draft is open; until then `feat/ui-pieces-packs` | Two style keys (`enter`, `hover`) on every page block as Scale steps; their CSS from the server, gated by reduced motion and the site's motion choice; reduced motion as a test over every page's emitted CSS; the editor's motion fold; the assistant's sentence; `karb pages unmotion` | New only on a block an owner, a pack or the assistant gives a motion key | about +35 | yes |
| **6b-1** One catalogue | `feat/ui-views` | `feat/ui-motion` | `Kind::View`; a view registry with install and remove; `check_view`; the keyword `x-fact`; declared dashboard reads; the view Definitions as data; `GET /v1/views`; the dashboard's `ViewTree` renderer and registry; `CatalogEntry.definition`; `describeRecord` | None: nothing renders a view tree yet except the gallery's new tree tab and tests | about +300 | yes |
| **6b-2** Screens on the tree | `feat/ui-screens` | `feat/ui-views` | The Bazdid overview and the Daftar table screen as Node documents; their switch (off); the same baselines pass with it on | None until a switch is turned on | 0 | no |
| **6b-3** The assistant answers with UI | `feat/ui-answers` | `feat/ui-screens` | The tool `view.show` (ops by id on an empty root, or on the last answer); the check with the assistant's stricter rules; the stored view per message; `ChatReply.view`; the conversation renders it; repair by field errors | New only in `/agent` replies that carry a view | about +350 | yes (a kernel file and a migration) |

Each part lands useful on its own and can stop there. 6a needs nothing from 6b. 6b-2 and 6b-3 each need 6b-1; 6b-3 does not need 6b-2 (decision X3 orders them).

## Why this order

Motion first (X1): it is small, self-contained, finishes the public-site half of the program, touches only code that stages 3b and 5b already shaped (`node.rs`, `scale.rs`, `style.rs`), and needs nothing from the AI program. The dashboard half is larger, depends on decisions the founder may change (X5 to X12), and its assistant part meets the AI program's unmerged stages. Doing motion first gives the founder a visible result while 6b's plan is checked.

## Global constraints (every part)

- Kernel pull requests need the founder's `core-change` label; never add it. **Never merge, never update a branch from `dev`, never `gh pr update-branch`**; only the session `release-agent` merges. Issue and pull request comments and edits only through `~/.local/share/karbaft-ops/gh-karbaft`. Do not rebase a pushed branch; if the base moves, report it.
- **The kernel has no line limit any more** (the founder, 2026-12-21). Design is not shaped to save kernel lines. The test `crates/core/tests/architecture.rs: f20_core_stays_within_its_line_budget` still exists: each commit re-measures (`find crates/core/src -name '*.rs' | xargs cat | wc -l`) and moves `CORE_LINE_BUDGET` by exactly what it added, with both counts in the commit message and the pull request, so the test keeps passing and the growth stays visible.
- **No existing page, screen or screenshot changes until its owner or a named switch opts in.** At every commit, without `UPDATE_GOLDEN` or `--update-snapshots`, every rendering golden (`crates/server/tests/fixtures/golden/*`, `crates/core/tests/fixtures/derived_css.txt`) and every screenshot under `web/dashboard/e2e/__screenshots__/` and `web/dashboard/e2e-site/__screenshots__/` passes untouched. Schema fixtures move only as a named refresh with the diff read and pasted into the pull request.
- **The program's rules for anything the assistant builds:** catalogue entries only (a type with a Definition); no markup, CSS or script written by a model, sandboxed or not; style only as steps; facts (a price, a count, a stock figure, any number shown as a fact) only through a binding read at render time, never from text the assistant wrote; the same checks as a page (`Node` limits, ids, nesting, props against the Definition's schema). Expressions stay paths (`{{item.x}}`), conditions stay one comparison.
- **The Dockerfile rule** (`deploy/Dockerfile`; CI does not build the image): any file read outside `crates/`, `themes/` or `packs/` by `include_str!`, `include_bytes!` or `build.rs` needs its `COPY`. 6b-1's view Definitions live under `crates/server/src/views/` for this reason; the screen documents of 6b-2 are read by the dashboard build and by tests only.
- Local runs: named test binaries, `export CARGO_BUILD_JOBS=3`, the shared `CARGO_TARGET_DIR=/Users/bm/.cache/karbaft-ui-stages-target` (the builder's alone while it builds), `df -h /` before a cold build (not under 60 GB free: take the dashboard-only steps and say so), the dashboard built before any `karb-server` test in a new worktree. Docker e2e only under the standing lock, as one shell command: `until mkdir ~/.local/share/karbaft-ops/e2e.lock 2>/dev/null; do sleep 20; done; trap 'rmdir ~/.local/share/karbaft-ops/e2e.lock' EXIT; <command>; rmdir ~/.local/share/karbaft-ops/e2e.lock`.
- zsh is the shell: quote globs, absolute paths. `pnpm`, never `npm`. Plain English, no em dashes; dashboard wording in `web/dashboard/src/lib/messages/*.ts` with its English counterpart under `messages/en/`. Test passwords made at run time (CodeQL). Every e2e test of the page editor presses «فرم» first (since #654, conversation-first page editing).

## Decisions (defaults, for the founder's eye)

The first option is the default. 6a's own decisions (M1 to M12) are in its plan.

| # | Question | Default | Other option(s) | Why the default |
|---|---|---|---|---|
| X1 | Order | **(a)** 6a motion first, then 6b-1, 6b-2, 6b-3 | (b) The dashboard first. (c) Both in parallel on two branches off 5e | (a) above. (c) would put two kernel pull requests that both edit `definition.rs` and `node.rs` side by side, the conflict the one-merger rule exists to avoid |
| X2 | How many pull requests | **(a)** Four: 6a, 6b-1, 6b-2, 6b-3 | (b) Three (6b-2 folded into 6b-1). (c) Two (motion, dashboard) | 6b-2 needs no kernel label and is judged by screenshots; 6b-3 is the only part that touches the assistant and its storage, and the founder should be able to stop after 6b-2 |
| X3 | 6b-2 before 6b-3 | **(a)** Yes: screens before the assistant | (b) The assistant first | A renderer proven against today's baselines (6b-2) is the safest ground for model-built trees; the assistant's views then reuse a renderer that already draws real screens identically |
| X4 | Motion keys on sections | **(a)** No: page blocks at any depth only (a section's content is its blocks; a box can wrap a whole section's content) | (b) Sections too | A section renders through `page.html`, not a block template, so it would need a second selector family; nothing a section entrance does cannot be done with a box |
| X5 | Where dashboard view Definitions live | **(a)** Data files `crates/server/src/views/<type>.json`, installed at boot through a kernel registry `view::register(owner, ..)` with install and remove (a module may later add its own through `ModuleBuilder::view`) | (b) Generated from the dashboard's `*.catalog.ts` at build time and embedded. (c) Hand-written Rust | The server must check a tree the assistant writes, so it must own the descriptions; (b) makes the Rust build depend on the dashboard build and on files outside `crates/` (the Dockerfile rule); (a) keeps one format (Definition JSON, as the 5d twins are data) and a vitest proves each has a catalog entry and a renderer |
| X6 | A view type's name | **(a)** The dashboard catalog id, kebab-case (`stat-card`, `report-panel`, `list-detail`, `entity-form`, `data-table`, `line-chart`, `bar-chart`, `donut-chart`, plus `view-stack` and `view-grid` for layout); block types stay snake_case, so the two never collide | (b) A prefix (`dash.stat_card`) | The catalog ids already exist, are unique (`catalog.ts`: "Kebab-case, unique across the catalog") and are what the gallery, the conformance tests and the descriptor spec name |
| X7 | U9 for `EntityDescription` | **(a)** Built only from a record Definition by `describeRecord(def, table?)`; `schema` becomes required; the kit-control path (`fields` with `FieldKind`) stays as an internal rendering of a schema whose fields all map to kit controls, derived by `fieldsOf(schema)`, so the two pattern fixtures and their screenshots do not change; `FieldKind` leaves the public type | (b) Remove `fields` and render every form with `SchemaForm` | (b) changes the 16 `patterns.spec.ts` baselines (kit controls and `SchemaForm` differ) and the rial field has no schema keyword yet (a money kind is code, by the program's boundary); (a) gives one description (the schema) without a visible change |
| X8 | U10 for `CatalogEntry` | **(a)** A composable entry gains `definition: '<type>'`; its `props` prose is replaced by the Definition's schema in the gallery; a vitest `every_view_definition_has_one_catalog_entry_and_a_renderer` compares them both ways; non-composable kit entries (button, field, date picker) keep `CatalogEntry` as it is | (b) Every kit entry becomes a Definition | The assistant and a screen document compose patterns and data views, not text fields; describing 40 kit controls as Definitions now has no consumer (two consumers to enter) |
| X9 | Where a screen document lives | **(a)** `web/dashboard/src/lib/screens/<screen>.json`, shipped with the dashboard; a server test checks every file with `check_view` at test time (no `include_str!`) | (b) Stored per site and editable by the owner and the assistant | (b) is "the dashboard as data the owner edits", a product decision with its own editor; (a) proves the renderer and the format first, and (b) can follow without changing the format |
| X10 | The switch for a screen | **(a)** A developer switch per screen in `web/dashboard/src/lib/screens/index.ts` (`TREE_SCREENS`, all off on merge), overridable in the browser by `localStorage['karb.screens.tree'] = '1'` for the e2e; turning one on for everyone is a later one-line pull request after the founder looks | (b) A settings group per site. (c) Turn them on at merge | The screens must stay identical until someone opts in; a per-site setting would put an implementation detail on the owner's settings page |
| X11 | How a view gets data | **(a)** A view's Definition names the read it uses, and a container may `bind {from, where, limit}` and repeat its child (stage 5c's repeat, `{{item.x}}`); `from` names either a **public source** (`site.posts`, `shop.products`, read through a new `GET /v1/sources/{name}` as the signed-in person) or a **dashboard read** declared on the server (`daftar.browse`, `daftar.row`, `bazdid.overview`, `bazdid.report`), each served by the existing route that already checks the person's permission and masks fields; the dashboard fetches, the server never sends values to the model | (b) Wait for the AI program's Read projection (`<type>.find`, stage 3b) and bind records only through it | Read projection is the door for the **model** to read data (its values reach the model, redacted); a view's values never reach the model, they go from the existing routes to the person who could open those screens anyway. When Read projection merges, `<type>.find` becomes a dashboard read like the others (one more declared name, no format change); the map's "Binding shares the field-permission rule with Read projection" holds because Daftar's masks are the rule the person already sees |
| X12 | Actions (`on`) in dashboard views | **(a)** Allowed in screen documents (a person's press runs as the person, as the screens do today: `entity-form` runs its commands); refused in the assistant's views (`view.on`) until `Proposals::submit` (AI stage 2b) is merged, after which a press in an assistant's view becomes the person's own command call with a confirmation | (b) Allowed for the assistant now, run as the person | The model choosing a command and its input is what a proposal exists for (ADR 0025); without `submit` on the base there is no reviewed door |
| X13 | The assistant's message shape | **(a)** The tool `view.show {ops, on?: "last"}`: stage 2's operations (`add`, `remove`, `move`, `set`, `variant`, `bind`; `style`, `on`, `wrap`, `pin`, `detach` refused) applied by id to an empty root, or with `on: "last"` to the previous answer's tree; checked once at the end by `check_view` with the assistant's rules; stored as one tree per assistant message | (b) The tool takes a whole tree. (c) The compact line form of the operations (generative-UI lesson 1) | One operation vocabulary for people and the assistant (the map's rule); ops by id let a follow-up ("make it a chart") change one node instead of rewriting the tree; the compact form waits for a measurement (the lesson itself says "measure first") |
| X14 | Streaming | **(a)** None in 6b-3: today's chat is one `POST /v1/agent/chat` that returns whole, and the tree arrives with the reply; the contract for later is written and tested on the pure function: a prefix of operations is shown only if every operation in it parsed and applied, naming keys are held back until whole (`view_prefix`) | (b) Build streaming now | Streaming needs a streamed chat turn, which is the AI program's stage 6 (the assistant as a run); building it twice would define the transport twice |
| X15 | Repair | **(a)** A refused `view.show` returns its field errors to the model as `{code, path, message}` in the tool result (as `page.change` errors are returned today), within the turn's `MAX_MODEL_CALLS` (6); after the last call the reply goes out without a view and says so | (b) Fix lossless errors on the server | The lesson's "lossless fixes applied" would make the server rewrite model output, which the program refuses for anything that is not a step |
| X16 | Facts in an assistant's view | **(a)** A new vocabulary keyword `x-fact: true` on a view prop (a stat card's `value`, a chart's points, a table's cells): written by the assistant, it must be a path from a binding (`{{item.x}}`) or come from the view's declared read, never a literal (`view.fact`); also every text prop inside a repeat is a path or a literal without digits (`view.fact`, Persian and Latin digits both) | (b) Only the repeat rule | The stat card shows a fact without a repeat; (a) closes both doors; the digit rule is blunt on purpose (a label may not carry a number the model made up) |
| X17 | Where the assistant's views show | **(a)** The assistant screen (`/agent`) only; the page editor's conversation (#654, conversation-first page editing) keeps proposing page changes, and Bale and the hub send the text reply only | (b) Everywhere the conversation pattern is used | The page editor's turns are about the page; a chart there is noise. Bale cannot render a view |
| X18 | Limits of a view tree | **(a)** `Node` limits with a smaller node count: depth 8, at most 60 nodes, 24 children a node for an assistant's view; a screen document uses the page limits (400) | (b) The page limits everywhere | A chat answer is a glance, not a page; a small bound keeps a model from drawing a dashboard per question and keeps the check and the render cheap |

## Part 6a: motion as data

In full in `2026-12-21-ui-primitives-stage6a-motion.md`. Summary: `Enter { fade, rise, zoom }` and `Hover { lift, glow }` as step enums in `crates/core/src/theme/scale.rs`; `Style.enter`, `Style.hover`; a new style kind `motion` (`MOTION_STYLE`) allowed on every page block, served as `x-style.motion` so the existing section and block forms stay byte for byte; the server emits each used step's rules once, keyed by block id, entrance as a CSS scroll-driven animation inside `@media (prefers-reduced-motion:no-preference)` and `@supports (animation-timeline:view())`, hover inside `@media (hover:hover)`, nothing at all when the site's motion base step is zero; a checker over every page's whole emitted CSS refuses any animation or transition whose durations are not the derived motion variables or that is not gated; no script; the editor's «حرکت» fold; one sentence for the assistant; `karb pages unmotion` as the back-out. Nine tasks, one pull request, about +35 kernel lines.

## Part 6b-1: one catalogue for the public site and the dashboard

**Goal.** The dashboard's composable entries become Definitions of kind `view`, region `dashboard`, in the same format, vocabulary check and serializer as blocks and records (U10); a Node tree of them is checked by one kernel function and rendered by one dashboard component. `EntityDescription` is built from a record Definition and `CatalogEntry` points at a Definition (U9).

**Interfaces (sketch; the part's plan fixes them against the base):**

```rust
// crates/core/src/definition.rs
pub enum Kind { Block, Record, Composition, View }
// VOCABULARY gains: "x-fact", Field, Bool, "a value shown as a fact: from a binding or the view's read, never a literal the assistant wrote";

// crates/core/src/view.rs (create; exported through crates/core/src/sdk.rs)
pub struct ViewDecl {            // parsed from crates/server/src/views/<type>.json
    pub type_: String,           // kebab-case, `[a-z][a-z0-9-]{1,39}`, never a block type
    pub label: String, pub hint: String, pub description: String, pub group: String,
    pub schema: Value,           // the props a document may set; checked by definition::ensure_schema
    pub variants: Vec<VariantInfo>,
    pub accepts: ViewAccepts,    // Nothing | Views (view-stack, view-grid, report-panel's slot)
    pub reads: Option<String>,   // the dashboard read or public source it uses
    pub fixtures: Vec<Value>,
}
pub struct ReadDecl { pub name: &'static str, pub label: &'static str,
    pub shape: Shape /* scalar | series | ranking | records */, pub args: Value /* schema */,
    pub route: &'static str /* the existing route the dashboard calls */, pub permission: &'static str }
pub fn register(owner: &str, v: ViewDecl) -> anyhow::Result<()>;   pub fn remove(owner: &str);
pub fn register_read(owner: &str, r: ReadDecl) -> anyhow::Result<()>;
pub fn view(type_: &str) -> Option<ViewDecl>;  pub fn views_json() -> Vec<Value>;  // Definition::to_json, kind "view"
pub enum Writer { Person, Assistant }
/// Node limits (X18 by writer), ids, nesting by `accepts`, props against the schema,
/// `bind.from` a declared read or a public source with literal `where`, repeats as in 5c
/// (`{{item.x}}` only, one level), no `style` (`style.not_allowed`), `on` only for Person
/// (X12), `x-fact` and the digit rule for Assistant (X16). Whole-tree pointers.
pub fn check_view(root: &Node, by: Writer) -> Vec<(String, String)>;
```

`change::apply_tree` already takes `accepts` and `style_allowed` as functions; 6b-1 widens its third gate (`check_new` asks `may_bind`, `acts_of` and `is_instance` of the page registry) into one `TreeRules` value so a view tree reuses the same operations (X13) without page-only answers.

**Files (sketch).** Kernel: `definition.rs`, `view.rs` (create), `sdk.rs`, `module.rs` (`ModuleBuilder::view`, the boot install and the check that a view's `reads` exists), `site/change.rs` (`TreeRules`). Server: `crates/server/src/views/*.json` (create: the eleven Definitions of X6), `crates/server/src/views.rs` (create: installs them and the four dashboard reads), `crates/server/src/api/views.rs` (create: `GET /v1/views`, `GET /v1/sources/{name}`). Dashboard: `src/lib/view/ViewTree.svelte`, `registry.ts`, `reads.ts`, `adapters.ts` (create: type to component, props and reads to the component's props and loaders; a `ReadProvider` so the gallery passes fixture loaders and screens pass API loaders), `src/lib/components/catalog.ts` (`definition?: string`), the eleven `*.catalog.ts`, `src/lib/components/patterns/types.ts` (`EntityDescription.schema` required, `FieldKind` internal), `src/routes/daftar/describe.ts` (`describeRecord`), `src/routes/dev-kit/catalog/[id]/+page.svelte` (a «درخت» tab that renders each fixture through `ViewTree`).

**Tests by name (sketch).** `crates/core/tests/view.rs` (create): `every_view_definition_passes_the_vocabulary`, `a_view_tree_is_checked_like_a_page` (limits, ids, nesting), `a_view_type_never_names_a_block_type`, `style_is_refused_on_a_view`, `a_bind_names_a_declared_read`, `an_assistant_view_has_no_on`, `an_assistant_fact_is_a_path`, `digits_in_a_repeat_are_refused_for_the_assistant`, `install_and_remove_at_run_time`; `crates/core/tests/page_change.rs: the_operations_apply_to_a_view_tree_too` (shared cases unchanged); `crates/server/tests/views.rs` (create): `the_views_route_lists_every_view_as_a_definition`, `a_public_source_reads_for_a_signed_in_person`, `a_dashboard_read_keeps_its_route_permission`; dashboard vitest: `view/ViewTree.test.ts` (`renders each fixture through its registered component`, `an unknown type renders nothing and logs`), `components/catalog.test.ts: every view definition has one catalog entry and a renderer`, `routes/daftar/daftar.test.ts: describeRecord takes the schema of the Definition` (the existing file), `patterns/patterns.test.ts: fieldsOf keeps the kit controls of today's fixtures`; e2e `catalog.spec.ts`: the tree tab of each composable entry equals its gallery fixture (same screenshot name, no new baseline).

**Kernel:** about +300 (a guess; no limit). **Behaviour:** none outside the gallery's new tab.

## Part 6b-2: the first screens on the tree

**Goal.** Two of today's screens render from a Node document through `ViewTree`, identical to today, behind their switch (X10).

**Which and why.** (1) **The Bazdid overview** (`src/routes/bazdid/+page.svelte`: four `StatCard`s and one `ReportPanel` over `overview()`): read-only, one read, both data patterns, 14 baselines in `e2e/__screenshots__/bazdid.spec.ts`. (2) **The Daftar table screen** (`src/routes/daftar/t/[table]/+page.svelte`: `ListDetail` with `EntityForm` in its sheet): the main records pattern, with an action (save) the person runs. Its visual proof is `e2e/patterns.spec.ts` (16 baselines: the sales and case fixtures in the gallery), because no e2e screenshot covers `/daftar/t/<table>` today (the `daftar-*` baselines of `content.spec.ts` show the table list at `/daftar`). The record list `/e/[type]` uses `DataTable` directly and its editor uses `EntityForm`; they follow once these two hold.

**How the renderer reads the tree.** `ViewTree` walks the document root first; each node's type finds its registered component; its adapter maps the node's props and, for a view with a read, the read named in its Definition plus the node's arguments to the component's props and loaders; a container renders its children in order; a repeat expands on the client from the read's items (the same `{{item.x}}` paths, a single level); loading, empty and error states are the component's own, as today. Function props (`load`, `loadRow`, `run`) are never data: the adapter builds them from the read and the person's session.

**Files (sketch).** `src/lib/screens/bazdid-overview.json`, `daftar-table.json`, `index.ts` (`TREE_SCREENS`, `useTree(screen)`), the two routes (an `{#if useTree(..)}<ViewTree ..>{:else}` today's markup `{/if}`), `playwright.config.ts` (a second project `chromium-tree` that sets the local switch and shares `snapshotPathTemplate`, which holds no project name), `crates/server/tests/screens.rs` (create: reads `web/dashboard/src/lib/screens/*.json` at test time).

**Tests by name (sketch).** `crates/server/tests/screens.rs: every_screen_document_passes_check_view`; vitest `screens/screens.test.ts: each screen document names only registered views`, `the switch is off for every screen on merge`; e2e: `bazdid.spec.ts` and `patterns.spec.ts` run under the `chromium-tree` project against the same baselines, no `--update-snapshots`, and must pass; `git status` shows no PNG changed.

**Kernel:** 0 (no label). **Behaviour:** none until a switch is turned on.

## Part 6b-3: the assistant answers with catalogue UI

**Message shape.** The assistant's tool `view__show` (command `view.show`, input `{ops: [ChangeOp], on?: "last"}`) builds a tree under a root of type `view` with the empty id. The turn applies the ops with `apply_tree` and the view rules, then `check_view(tree, Writer::Assistant)`. A valid tree is stored with the assistant message (`agent_view (conversation_id, seq, tree)`, the next free migration number on the base, a kernel migration) and returned as `ChatReply.view` (`{root}`) beside `reply`; `ChatMessage` gains `view?`; `GET /v1/agent/conversations/{id}` returns it with its message. The reply text is always required (X17). `TurnOutcome` gains `view: Option<Value>`.

**What it may bind to.** Public sources and the declared dashboard reads (X11), at render time, in the dashboard, as the signed-in person, through the routes that already enforce that person's permissions and masks. The model never receives the values (nothing is read for it), so the redaction rule (lead and customer data is personal data) is not crossed. Record reads through the AI program's Read projection (`<type>.find`) are **waiting**: Read projection is stage 3b of the AI program and is not on `origin/dev` (`crates/core/src` has `proposal.rs`, `proposal/decide.rs`, `proposal/sweep.rs`, `inbox.rs`, no projection); when it merges, `<type>.find` is declared as one more dashboard read.

**Refusals (codes, each with a test).** An unknown type (`block.unknown`), a block type in a view or a view type on a page (`node.parent`), `style` (`style.not_allowed`), `on` (`view.on`, X12), a literal where `x-fact` is set or digits in a repeat's text (`view.fact`, X16), a read not declared (`bind.source`), a non-literal `where` (`bind.where`), a repeat inside a repeat (`repeat.nested`), over the limits (`node.limit`), raw HTML anywhere in a prop (`type`: props are typed by schema; markdown props are rendered by the dashboard's existing escaping Markdown component, never as HTML).

**Streaming.** Not built (X14); `crates/core/src/view.rs: view_prefix(ops)` and its test `a_prefix_is_shown_only_when_every_op_in_it_applies` fix the contract for the run.

**Seams with the AI program.**

| AI program piece | On `origin/dev` (`ca98708a`) | What 6b uses | Later switch |
|---|---|---|---|
| Job (stage 1) | merged, #677 (jobs as a kernel primitive) | nothing | none |
| Proposal and the inbox (stage 2a) | merged, #701 (proposals and one inbox) | nothing: a view is read-only and needs no approval | none |
| `Proposals::submit` and dry run (stage 2b) | not merged (`proposal.rs` has no `submit`) | nothing | `on` in an assistant's view becomes a confirmed command call by the person (X12) |
| Subscription, Read projection, `engine.run.start` (stage 3b) | not merged | nothing | `<type>.find` becomes a dashboard read (X11) |
| Run, AI gate, the assistant as a run (stages 4 to 6) | not merged | `view.show` is a tool of today's turn in `crates/core/src/agent/turn.rs` | the tool moves with the assistant into the run; streaming of complete ops (X14) |
| Delegated actor | stage 1 and 4 | the turn's actor is `Actor::agent_for` the person, as today | none |

**Files (sketch).** Kernel: `crates/core/src/agent/turn.rs` (the tool, its instructions sentence, storing the view, `TurnOutcome.view`), `crates/core/src/view.rs` (`Writer::Assistant` rules, `view_prefix`), `crates/core/migrations/<next>_agent_view.sql`. Server: `crates/server/src/api/agent.rs` (`view` in the reply and the conversation), `crates/server/src/api/bot.rs` (unchanged behaviour: text only; a test proves it). Dashboard: `src/lib/types.ts` (`ChatMessage.view`, `ChatReply.view`), `src/lib/components/patterns/Conversation.svelte` (a `ViewTree` under an assistant bubble that has one, only in `variant="screen"`), `Conversation.catalog.ts` (a fixture with a view), messages.

**Tests by name (sketch).** `crates/core/tests/agent_turn.rs`: `the_assistant_can_answer_with_a_view`, `a_refused_view_returns_field_errors_and_the_model_repairs_it`, `a_view_never_carries_values_to_the_model`, `the_reply_text_is_required_with_a_view`, `a_follow_up_changes_the_last_view_by_id`; `crates/core/tests/view.rs`: the refusal tests above; `crates/server/tests/agent_api.rs: the_chat_reply_and_the_conversation_carry_the_view`; `crates/server/tests/bot_api.rs: a_bale_reply_is_text_only_when_a_view_was_made`; vitest `Conversation.test.ts: an assistant message with a view renders it under the bubble`; e2e `e2e/conversation.spec.ts` (new, mocked chat route): the view renders at 360 and 1280, light and dark, axe clean (new baselines, opened and looked at).

**Kernel:** about +350 (a guess). **Behaviour:** new only in `/agent` replies that carry a view.

## Contracts and their tests (all parts)

| Contract | Proved by | Part |
|---|---|---|
| No stored page renders differently | `language_public.rs: persian_site_renders_unchanged`; `page_snapshots.rs` (all); `scale_snapshots.rs`, `binding_snapshots.rs`, `catalogue_snapshots.rs`, `layout_render.rs`, `node_style.rs`, `compositions.rs`, `twins.rs` (all, unrefreshed) | every |
| Reduced motion holds on every page | `crates/server/tests/motion.rs: every_page_s_motion_stops_under_reduced_motion`; `web/dashboard/e2e-site/motion.spec.ts: under reduced motion no animation runs on any brand home or the motion page` | 6a |
| The site's motion choice wins | `node_style.rs: a_site_without_motion_emits_no_motion_rules` | 6a |
| No script for motion | `public.rs: public_chrome_icon_switch_and_script_budget` (unchanged); `motion.rs: motion_adds_no_script` | 6a |
| RTL by construction | `node_style.rs: node_css_uses_logical_properties_only` (extended with every motion step) | 6a |
| One catalogue format | `crates/core/tests/view.rs: every_view_definition_passes_the_vocabulary`; vitest `every view definition has one catalog entry and a renderer` | 6b-1 |
| One operation list | `page_change.rs: the_operations_apply_to_a_view_tree_too`; `agent_turn.rs: the_assistant_and_the_editor_offer_the_same_ops` (unchanged) | 6b-1, 6b-3 |
| Screens identical until switched | `bazdid.spec.ts`, `patterns.spec.ts` under `chromium-tree`, unrefreshed; `the switch is off for every screen on merge` | 6b-2 |
| Catalogue only, no model markup | `view.rs: an_unknown_type_is_refused`, `props_are_checked_against_the_schema`; `agent_turn.rs: the_assistant_can_answer_with_a_view` | 6b-3 |
| Facts through Binding | `view.rs: an_assistant_fact_is_a_path`, `digits_in_a_repeat_are_refused_for_the_assistant`; `agent_turn.rs: a_view_never_carries_values_to_the_model` | 6b-3 |
| Repair loop | `agent_turn.rs: a_refused_view_returns_field_errors_and_the_model_repairs_it` | 6b-3 |
| Streaming contract | `view.rs: a_prefix_is_shown_only_when_every_op_in_it_applies` | 6b-3 |
| Kernel size measured, SDK only | `architecture.rs: f20_core_stays_within_its_line_budget`; `sdk_boundary.rs: modules_use_only_the_sdk` | every |

## The founder's look

- 6a: motion does not show in a still. The builder records a short video per brand at 360 px (scrolling the motion page, hovering two boxes) with Playwright's `recordVideo` under the lock, saved under `.claude-drafts/ui-program/motion/` (not committed), and the digest links them. No new screenshot baseline (M10 in the 6a plan).
- 6b-1: the gallery's tree tab, compared side by side with the gallery fixture in one screenshot per entry, opened by the builder.
- 6b-2: the proof is that no baseline moved; the builder opens two baselines and the same screen with the switch on and says so.
- 6b-3: the new `conversation.spec.ts` baselines (an answer with stat cards, a chart, a list), opened and looked at.

## Back-out

- **6a:** run `karb pages unmotion --config <cfg> --dry-run`, then without `--dry-run`, on every site; then revert. Without it, an older binary reads a block style that holds `enter` or `hover` as no style at all (`Style` has `deny_unknown_fields` and `node::lenient_style` drops what does not read), so that block loses its spacing and hiding until the keys are removed.
- **6b-1:** revert; nothing stored.
- **6b-2:** the switch is off; revert removes the documents.
- **6b-3:** revert; the `agent_view` table stays (migrations are not reverted) and is ignored; conversations keep their text.

## The kernel line estimate

| Part | Kernel lines (estimate) | Note |
|---|---|---|
| 6a | about +35 (expect +25 to +60) | `node.rs`, `scale.rs`, `blocks.rs` guard, `turn.rs` sentence |
| 6b-1 | about +300 (expect +200 to +450) | `view.rs`, `definition.rs`, `module.rs`, `sdk.rs`, `change.rs` |
| 6b-2 | 0 | dashboard and tests |
| 6b-3 | about +350 (expect +250 to +500) | `turn.rs`, `view.rs`, a migration |
| **Stage 6** | **about +685** | the map said about +30, for motion alone and before the assistant's part existed |

Measured history (lines in `crates/core/src`): stage 1 +341, stage 2 +830, 3a +276, 3b +624, 4a +490, 4b +331, 5a −516, 5b-1 +391, 5b-2 +167, 5c-1 +1,767, 5c-2 +165, 5d-1 as measured in #713 (version 2 of eight blocks from layout primitives), 5d-2 and 5e 0.

## What is not hidden

- Entrances use CSS scroll-driven animations. Browsers without them (Firefox at the time of writing, older Safari) show the content still, with no entrance; nothing is ever hidden waiting for an animation. Hover effects work everywhere that has a pointer.
- 6b changes no screen anyone sees until a switch is turned on; the founder's visible gain from 6b-1 and 6b-2 is the format, not a new screen.
- The assistant's views read data the person can already see through the same routes; they do not let the assistant read more. They also cannot run a command (X12) until `submit` exists.
- U9 is met for the description (`schema` from the Definition), not for the rendering: the kit-control path stays inside `EntityForm` because changing it would move 16 baselines and needs a money keyword (X7).
- The view Definitions are written by hand beside the Svelte components; the vitest keeps them in step, but a component change still needs its Definition edited.
- The kernel grows by about 685 lines in this stage; the founder lifted the limit, and each pull request states its measured number.

## Where the brief, the map, the RFC and the code disagreed (the code wins)

1. **The brief: "`Definition`, `slots` is `Vec<String>` today".** On the base it is `Vec<SlotDecl>` (`crates/core/src/definition.rs:294`, stage 5c), and `Kind` has `Block`, `Record`, `Composition`.
2. **The brief: "`KINDS` is ten".** It is twelve: `add`, `remove`, `move`, `set`, `style`, `variant`, `bind`, `on`, `unwrap`, `wrap`, `pin`, `detach` (`crates/core/src/site/change.rs:79`).
3. **The brief: "`ROOTS` with `item` refused".** Since 5c `ROOTS` is `form`, `item`, `props` (`crates/core/src/site/action.rs:45`); `item` is the repeat's root and is allowed where a repeat holds it.
4. **The map: stage 6 kernel "about +30".** That covered motion only; the dashboard half needs a view registry and check in the kernel because the assistant, which writes views, lives in the kernel (`crates/core/src/agent/turn.rs`) until AI stage 6.
5. **The map: "Binding shares the field-permission rule with Read projection" and the RFC §5.10 "`style` belongs to public pages; the dashboard needs no `style` yet".** Kept: views refuse `style`; X11 explains why a view's reads are not Read projection's door.
6. **The map's row 6: "AI stage 6 (the assistant as a run reads Nodes) for the assistant's part".** The assistant can answer with views before it is a run (today's turn has tools); only streaming waits for the run (X14).
7. **The RFC §5.10's dashboard document "ordered list of `{type, variant, props}`, `type` a catalog id".** Kept as a subset: a view tree's types are the catalog ids (X6) with `children`.
8. **`docs/adr` numbers.** 5a's ADR is `0037-catalogue-out.md` on the stack and `0041-catalogue-out.md` on its own branch (renumbered for `dev`, where 0037 is proposals and the inbox); the 5e plan names `0041-the-proof-site.md`. Each part of stage 6 takes the next number free on `origin/dev` and on every open stack branch at build time.
9. **The page-editor coverage note in `STATE.md`:** "since #654 no dashboard baseline shows the page editor's form". Confirmed in spirit: the style folds are closed by default (`StyleFields.svelte`: open only when the node holds a style), so a new motion fold moves no baseline.
10. **The descriptor spec's dashboard composition is "none, until a second consumer needs it".** 6b-2's two screens are its first and second consumers, and 6b-3's assistant answers a third.

## How this index was checked

Read on `feat/ui-pieces-packs` (`724f8dce`), reading and `grep` only: `crates/core/src/definition.rs` (`VOCABULARY` 22 keywords, `WIDGETS`, `Kind`, `SlotDecl`, `Definition`), `site/node.rs` (`Node`, `Style` and its sixteen keys, `SECTION_STYLE`, `BLOCK_STYLE`, `STYLE_KEYS`, `STYLE_LABELS`, `style_allowed`, `style_schema`, `lenient_style`, `MAX_DEPTH`, `MAX_NODES`, `MAX_CHILDREN`), `site/change.rs` (`ChangeOp`, `KINDS`, `ApplyRules`, `gate`, `check_new`, `apply_tree`, `apply_with`, `ops_schema`), `site/source.rs` (`SourceDecl`, `register`, `sources_json`, `Bind`, `read`, `check_binds`, `REPEATS`), `site/action.rs` (`Root`, `ROOTS`), `site/blocks.rs` (`Layout`, the own-key check), `theme/scale.rs` (`steps!`, `MotionValues`, `Scales`, `Scales::of`, `set`), `theme/mod.rs` (`Motion`), `theme/derive.rs` (the reduced-motion line), `entity/mod.rs: EntityDef::definition`, `module.rs` (the `/v1/modules` entity JSON, `ModuleBuilder::source`), `agent/turn.rs` (`INSTRUCTIONS`, `TurnOutcome`, the read tools), `agent/tools.rs`; `crates/server/src/style.rs` (all), `public.rs` (`render_node`, `render_container`, `render_block`, `render_page_in`), `api/agent.rs` (routes); `design/tokens/site-scales.json` (motion rows and range); `themes/default/base.html` (motion rules and the reduced-motion block), `looks.html` (no motion), `blocks/box.html`; the dashboard's `components/catalog.ts`, `patterns/types.ts`, `ListDetail.catalog.ts`, `EntityForm.catalog.ts`, `ReportPanel.data.ts`, `Conversation.svelte`, `routes/daftar/describe.ts`, `routes/daftar/t/[table]/+page.svelte`, `routes/bazdid/+page.svelte`, `routes/e/[type]/+page.svelte`, `widgets/registry.ts`, `widgets/StyleFields.svelte`, `widgets/BlockCard.svelte`, `pageOps.ts`, `types.ts`, `playwright.config.ts`; the e2e baseline counts per spec; `crates/server/tests/public.rs: public_chrome_icon_switch_and_script_budget`, `node_style.rs`, `layout_render.rs`, `page_snapshots.rs` (helpers), `crates/core/tests/layout.rs: the_section_and_block_style_forms_are_unchanged`, `node.rs: style_keys_by_node_kind`, `agent_turn.rs: the_style_schema_the_assistant_sees_lists_every_step`, `theme_scale.rs: the_page_and_theme_schemas_are_unchanged`, `reduced_motion_zeroes_own_motion`; `architecture.rs` (`CORE_LINE_BUDGET` 32,128). On `origin/dev` (`ca98708a`): the AI program document (stages and Revisions 1 to 3), `crates/core/src/proposal.rs` (no `submit`), the file list of `crates/core/src`, `docs/adr`. The open pull requests (`gh pr list`).
