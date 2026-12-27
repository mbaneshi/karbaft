# UI Primitives Stage 6b-1: One Catalogue for the Public Site and the Dashboard, Implementation Plan

> **Number (2026-12-27):** where this plan names `docs/adr/0044-views.md`, the record was filed as `docs/adr/0047-views.md`.

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** The dashboard's composable entries (stat card, report panel, list and detail, entity form, data table, the line, bar and donut charts, and two plain layout views) are described by the same Definition format as a page block and a record: `kind: "view"`, region `dashboard`, checked by the same `x-` vocabulary and serialized by the same `Definition::to_json`. A tree of them (a `Node` tree under a root of type `view`) is checked by one kernel function, `view::check_view`, and edited by the same twelve operations as a page through one `TreeRules` value. The dashboard renders such a tree with one component, `ViewTree`, and the gallery shows each composable entry's fixtures through it, pixel for pixel equal to today's gallery. `EntityDescription` is built from a record Definition (`describeRecord`), and `CatalogEntry` points at its Definition. Nothing anyone sees changes: no page, no screen, no existing screenshot.

**Architecture:** The kernel gains `Kind::View`, the keyword `x-fact`, a new file `crates/core/src/view.rs` (a process-wide registry of view Definitions and of declared dashboard reads, with install and remove; `check_view` by writer; `view::rules` and `view::apply`), and in `site/change.rs` one `TreeRules` value that carries every page-only answer `apply_tree` asks today, so a view tree reuses the operations without page answers. `apply_tree` keeps its signature and builds the page's `TreeRules`, so every page answer is the same function call as before. The server ships the ten view Definitions as JSON under `crates/server/src/views/`, installs them at boot with three declared dashboard reads, serves them at `GET /v1/views`, serves public sources to a signed-in person at `GET /v1/sources/{name}`, and writes a copy of the served list to `web/dashboard/e2e/fixtures/views.json` for the dashboard's tests (the Dockerfile's dashboard stage copies only `web/dashboard/`). The dashboard gains `src/lib/view/` (the registry, the adapters, the read providers, `ViewTree`, `ViewStack`, `ViewGrid`), `CatalogEntry.definition`, `describeRecord`, and a tree mode of the gallery's entry page reached by a query parameter, so no baseline moves.

**Tech Stack:** Rust 2024, serde, serde_json, schemars 1, jsonschema, axum; SvelteKit 2 with Svelte 5 runes, vitest with jsdom and `@testing-library/svelte`, Playwright. No new dependency.

**Spec:** the stage 6 index `2026-12-21-ui-primitives-stage6.md` (part 6b-1; X5 to X8, X11, X12, X16, X18; the contracts table; the Dockerfile note); the map `docs/superpowers/plans/2026-12-20-ui-primitives.md` (U9: the dashboard's own descriptions take a JSON Schema from the Definition; U10: one catalogue for the public site and the dashboard); the page-model RFC §5.10 (one document shape, `type` a catalog id); the descriptor spec `docs/superpowers/specs/2026-12-20-ui-descriptor-design.md` (#645 (UI catalog foundation)); FD-27 (everything visible is a catalog entry; the conformance suite); the generative-UI lessons in `.claude-drafts/ui-program/STATE.md` (agent Q): a flat id-addressed tree with one root and string ids (lesson 2), facts only through Binding (lesson 3), errors as code, path, message (lesson 5), `variant` as meaning never colour, and the refusals (no expression wider than a path, no model-written markup, CSS or script, no raw style value).
**Status:** part of stage 6, approved by the founder on 2026-12-21 (stage 6, then "all yes" to building 6b and to the index's defaults X1 to X14). The decisions Y1 to Y16 below are this plan's defaults and wait for his eye. **Issue:** #670 (UI primitives program).
**Code read:** `/Users/bm/svelte-rust-stack/.worktrees/ui-stage6a-motion` at `fcde9bdc` (branch `feat/ui-motion`, everything up to part 6a; draft PR #727 (motion as data, entrance and hover steps) into `dev`; `CORE_LINE_BUDGET` 32,169, kernel 32,164 lines). Reading and `grep` only; nothing compiled.

## The pull request

| Part | Branch | Base | What it does | Behaviour | Kernel |
|---|---|---|---|---|---|
| 6b-1 One catalogue | `feat/ui-views` | `feat/ui-motion` (PR #727 (motion as data)) | `Kind::View`; `x-fact`; the view and read registry with install and remove; `check_view`; `TreeRules`; ten view Definitions as data; three dashboard reads; `GET /v1/views`; `GET /v1/sources/{name}`; the dashboard's `ViewTree`, registry, adapters and read providers; `CatalogEntry.definition`; `describeRecord`; the gallery's tree mode | None outside the gallery's tree mode (reached only by a link inside the closed facts of an entry page) and the two new gallery entries | Yes, about +390 lines: needs the founder's `core-change` label |

One pull request into `dev`, body saying `Part of #670`, opened as a draft. While PR #727 (motion as data) is not merged, its commits show in this diff too; the body says so and names the first commit of 6b-1.

## Global Constraints

- Kernel changes need the founder's `core-change` label; never add it. **Never merge, never update a branch from `dev`, never run `gh pr update-branch`;** only the session `release-agent` merges. Issue and pull request comments and edits only through `~/.local/share/karbaft-ops/gh-karbaft` (`pr-comment`, `pr-edit`, `pr-ready`; body files under the scratch directory or `.claude-drafts/`). If the base branch moves, report it; do not rebase a pushed branch.
- **The kernel has no line limit any more** (the founder, 2026-12-21): the design is not shaped to save kernel lines. `crates/core/tests/architecture.rs: f20_core_stays_within_its_line_budget` stays: each commit that changes `crates/core/src` counts before and after (`find crates/core/src -name '*.rs' | xargs cat | wc -l`) and moves `CORE_LINE_BUDGET` by exactly what it added, both counts in the commit message. Task 10 checks the end state: `CORE_LINE_BUDGET` equals the measured count plus 5 (the slack 6a left: 32,169 against 32,164).
- **Nothing visible changes.** At every commit, without `UPDATE_GOLDEN`, `UPDATE_FIXTURES` or `--update-snapshots`, these pass with their files untouched: `crates/server/tests/fixtures/golden/*` (`home.html`, `page.html`, `not_found.html`, `every_block.html`, `packs.txt`, `pack_fields.txt`, `packs_v2.txt`, `looks.txt`, `type_pairs.txt`, `choices.txt`, `bound_blocks.txt`, `form_outcomes.txt`, `catalogue.json`, `block_errors.txt`, `layout_catalogue.json`, `layout_block_errors.txt`, `proof.txt`); `crates/core/tests/fixtures/derived_css.txt`, `schemas.json`, `page_ops.json`; `web/dashboard/src/lib/messages/field-codes.json`; `web/dashboard/e2e/fixtures/preview.json`, `settings.json`; every PNG under `web/dashboard/e2e/__screenshots__/` and `web/dashboard/e2e-site/__screenshots__/`. A diff in any of them is a bug to fix (section "Proof that nothing visible changes").
- **Facts only through a read.** A view's value that is a fact (`x-fact`) reaches the screen from a declared read at render time, as the signed-in person, through the route that already serves that screen. The kernel and the server never read row values for a view; `GET /v1/views` serves descriptions only.
- **No new door to data.** The dashboard reads are names for routes that exist today, with their own permission checks (`daftar`: signed in, plus `<type>:read` on an entity table; `bazdid`: signed in). The one new data route, `GET /v1/sources/{name}`, serves public sources (what any visitor of the site sees) to a signed-in person.
- **The Dockerfile rule** (`deploy/Dockerfile`; CI does not build the image): any file read outside `crates/`, `themes/` or `packs/` by `include_str!`, `include_bytes!`, `#[folder]` or `build.rs` needs its `COPY`; and the dashboard stage copies only `web/dashboard/` (lines 9 to 19), so the dashboard's build may not import a file outside `web/dashboard/`. The view Definitions live under `crates/server/src/views/` (server stage: `COPY crates ./crates`); the dashboard gets them from `GET /v1/views` at run time and its tests from the generated `e2e/fixtures/views.json`.
- Local runs: named test binaries; `export CARGO_BUILD_JOBS=3`; `export CARGO_TARGET_DIR=/Users/bm/.cache/karbaft-ui-stages-target` (the builder's alone while it builds); `df -h /` before a cold build (not under 60 GB free: then take the dashboard-only steps and say so); `pnpm -C web/dashboard install --frozen-lockfile && pnpm -C web/dashboard build` before any `karb-server` test in a new worktree. Docker e2e only under the standing lock, as one shell command: `until mkdir ~/.local/share/karbaft-ops/e2e.lock 2>/dev/null; do sleep 20; done; trap 'rmdir ~/.local/share/karbaft-ops/e2e.lock' EXIT; <command>; rmdir ~/.local/share/karbaft-ops/e2e.lock`.
- zsh is the shell: quote globs (`'crates/server/src/views/*.json'`), use absolute paths. Plain English in comments and documents, no em dashes. Dashboard wording in `web/dashboard/src/lib/messages/kit.ts` with its English counterpart in `messages/en/kit.ts`. `pnpm`, never `npm`. Test passwords are made at run time (CodeQL).
- The kernel's Rust carries no industry word (`architecture.rs: f21_no_industry_terms_in_core`): read names and examples in `crates/core/src` stay generic; the fixture data with business words lives in `crates/server/src/views/` and the dashboard.

## Review Focus

1. **Every page answer is unchanged** (Task 2): `apply_tree(root, ops, accepts, style_allowed)` keeps its signature and builds `TreeRules::page(accepts, style_allowed)`, whose other fields are the functions `apply_tree` called directly before (`may_bind`, `acts_of`, `is_container`, `is_instance`, `piece`, `is_piece`, `has_template`, `expand::detached`, the `PAGE`/`SECTION` variant rule, `check_limits`). `page_change.rs` and `layout.rs` pass untouched.
2. **A view can never carry what a page refuses** (Task 4): no `style` (`style.not_allowed`), no `version` (`composition.version`), no `on` on any view in this part (`node.on`; `view.on` for the assistant), no block type in a view and no view type on a page (`node.parent`), `bind` only to the read the view's Definition names or, on a repeat, a public source; every `where` literal.
3. **Facts** (Task 4): for `Writer::Assistant`, an `x-fact` prop is a path (`{{item.<declared field>}}`), never a literal; every text prop inside a repeat is a path or a literal without a digit (Latin, Persian or Arabic-Indic).
4. **The gallery's tree mode is pixel-identical** (Task 9): each composable entry's fixtures drawn through `ViewTree` match today's baselines under the same names, without `--update-snapshots`.
5. **Names never collide** (Task 3): a view type always contains a hyphen; block, module block, piece, record and kernel types never do (section "Name collisions").

## Decisions this part takes (defaults, for the founder's eye)

The first option is the default. Each was taken on the code as it stands on `feat/ui-motion`.

| # | Question | Default | Other option(s) | Why the default |
|---|---|---|---|---|
| Y1 | `ModuleBuilder::view` (index X5: "a module may later add its own") | **(a)** Not in 6b-1: the registry takes an owner string (`view::register("server", ..)`), the server installs the ten at boot; `ModuleBuilder::view` comes with the first module that has a view | (b) Add it now | No module has a view; "two consumers to enter" (`KERNEL.md`); adding the seam later is one method and one boot line |
| Y2 | The shape of a view type's name | **(a)** `^[a-z][a-z0-9]*(-[a-z0-9]+)+$`, at most 40 characters: always at least one hyphen | (b) The index's `[a-z][a-z0-9-]{1,39}` and a deny list | Block types (`[a-z0-9_]`, `check_base_block`, `check_module_block`), pieces (`lib_…` or a block's own type), record types (`[a-z][a-z0-9_]*`, `is_identifier`), the kernel's node types (`header`, `footer`, `page`, `section`, `slot`), the style kinds (`section`, `block`, `motion`) and the view root `view` never hold a hyphen, so no deny list can fall out of date. The index's shape would allow `button`, which is both a catalog id and a block type (`crates/modules/blocks/src/layout.rs:136`) |
| Y3 | How many view Definitions | **(a)** Ten: the eight composable entries of X6 (`stat-card`, `report-panel`, `list-detail`, `entity-form`, `data-table`, `line-chart`, `bar-chart`, `donut-chart`) and the two layout views (`view-stack`, `view-grid`) | (b) Eleven (the index's count) | X6 lists ten names; the index's "eleven" has no eleventh name. `report-panel` is a leaf: its catalog entry has `slots: []` and it takes data, not children |
| Y4 | The two layout views in the catalog | **(a)** Each is a catalog entry (`view-stack`, `view-grid`) whose gallery component is `ViewTreeFixture.svelte` (renders its `node` prop through `ViewTree` with the gallery's reads), so its gallery and its tree mode are one drawing; their layout choices are props with named steps (`gap`: `s`, `m`, `l`; `view-grid.min`: `card`, `wide`), not `style`; eight new baselines (2 entries, 360 and 1280, light and dark), opened and looked at | (b) No catalog entry: `ViewTree` owns them and the both-ways test exempts them | FD-27: everything visible is a catalog entry. Views refuse `style` (index; RFC §5.10), so a layout view's room is a prop drawn from the dashboard's tokens. New baselines change no existing one |
| Y5 | How the dashboard gets the Definitions | **(a)** At run time from `GET /v1/views`; the e2e mock and vitest read `web/dashboard/e2e/fixtures/views.json`, written by `cargo test -p karb-server --test views` under `UPDATE_FIXTURES=1` and checked byte for byte without it (the pattern of `field_messages.rs` and `settings.json`) | (b) The dashboard imports `crates/server/src/views/*.json` at build time | (b) breaks the release image: the dashboard stage of `deploy/Dockerfile` copies only `web/dashboard/`. CI does not build the image, so nothing would catch it before a release |
| Y6 | Where the tree drawing lives in the gallery | **(a)** The same entry page, `/dev-kit/catalog/<id>?view=tree` (each fixture drawn from its Definition fixture through `ViewTree`) and `?view=compare` (both side by side, for the founder only); the two links sit inside the facts `<details>`, which is closed by default; nothing else on the page changes | (b) A visible «درخت» tab (the index) | A visible tab would move all 164 baselines of `catalog.spec.ts` (41 entries at 2 widths and 2 modes): the page is screenshotted whole. Inside the closed facts the links do not draw |
| Y7 | How a fact reaches a view's prop | **(a)** As a path `{{item.<field>}}` (the existing `item` root, one segment): a view that binds a scalar read gives its own props one item; a repeat (`view-stack`, `view-grid` with `bind` to a public source) gives each copy of its child one item. Paths are allowed on `x-fact` props and on text props inside a repeat; schema validation of props leaves out a prop that holds a path (its value is checked at render time against the read's declared field) | (b) A new root (`{{data.x}}`) | No new expression root (the program refuses anything wider than paths; `ROOTS` stays `form`, `item`, `props`); a read declares its item's fields, so `{{item.x}}` is checked as a repeat's is (`repeat.field`) |
| Y8 | Which dashboard reads now | **(a)** Three: `bazdid.overview` (`GET /v1/bazdid/overview`; filters `days` 1..366 and `compare`; one item: `visitors`, `views`, `avg_seconds`, `bounce_rate`, the same four with `previous_`, `visitors_by_day`, `views_by_day`, `days`), `daftar.browse` (`GET /v1/daftar/tables/{table}/rows`; filters `table`, `q`; no item fields: consumed whole by `list-detail` and `data-table`), `daftar.row` (`GET /v1/daftar/tables/{table}/rows/{key}`; filters `table`, `key`; consumed whole by `entity-form`) | (b) The index's four, with `bazdid.report` | There is no `/v1/bazdid/report` route: the reports are six routes (`pages`, `sources`, `devices`, `places`, `clicks`, `paths`) with six row shapes, and the overview screen of 6b-2 reads only `overview`. `bazdid.report` is one more declaration when a screen or the assistant needs it |
| Y9 | The namespace of reads | **(a)** One namespace with public sources (`<owner>.<name>`, `[a-z0-9_.]`): `view::register_read` refuses a name a source holds, and `check_view` resolves `bind.from` as a read, then as a source | (b) Two namespaces with a prefix | A view's `bind.from` names one thing; no module is named `daftar` or `bazdid` today (`crates/modules/*`), and a module that later takes such a name cannot register the source (Task 3 test) |
| Y10 | U9 for `EntityDescription` (index X7) | **(a)** `schema` becomes required; `describeRecord(def?, table?)` builds it from the record Definition (`/v1/modules` already serves record Definitions, `module.rs: list`), or, for a Daftar table with no record (engine tables), a read-only schema of its columns with no command; `fields` stays as an optional kit-control override, used only where a field kind has no schema keyword (the gallery's rial field); `EntityForm` uses `fields` when present, else `SchemaForm`; `describeRecord` never sets `fields`; the two gallery businesses gain a `schema` made by `schemaOf(fields)` | (b) The index's `fieldsOf(schema)` with `FieldKind` internal; (c) a new widget `x-widget: "rial"` in the kernel's `WIDGETS` and `SchemaForm`, then drop `fields` | `fieldsOf` cannot produce `rial` (no keyword names money, by the program's boundary), Daftar's engine tables have no record Definition, and `EntityForm` checks `schema` first today (`EntityForm.svelte:69, 136, 146, 227`), so giving the fixtures a schema without flipping that order would redraw them with `SchemaForm`. (a) gives every description a schema with no visible change; (c) is a kernel and form change for a later part |
| Y11 | `on` in a view tree | **(a)** No view declares `acts` in 6b-1, so `on` is refused on every view node (`node.on` for a person, `view.on` for the assistant); `entity-form` saves through its own commands as it does today, run by the person | (b) A view `acts` now (X12's allowance for screen documents) | X12 allows `on` where a view acts; no view needs it yet (the form's save is the component's own), and the assistant's refusal is in place for 6b-3 |
| Y12 | Error codes of a view tree | **(a)** The page's codes where the meaning is the same (`block.unknown`, `node.parent`, `node.id`, `node.taken`, `node.depth`, `node.count`, `node.children`, `style.not_allowed`, `node.bind`, `node.on`, `bind.shape`, `bind.source`, `bind.where`, `bind.limit`, `repeat.child`, `repeat.nested`, `repeat.field`, `expr.path`, `expr.root`, `composition.version`, and the schema keyword codes of props); five new: `view.root`, `view.variant`, `view.path`, `view.fact`, `view.on` | (b) A `view.*` code for everything | One vocabulary of codes for the assistant's repair loop (X15) and for people |
| Y13 | How a read provider answers | **(a)** `ReadProvider.records(bind)` returns the loaders synchronously (or a promise only where a description must be fetched); `ViewTree` draws at once when the answer is not a promise | (b) Always async | The gallery's fixtures render in the first frame today; an awaited provider would draw nothing for one frame and the screenshot could catch it |
| Y14 | Keeping the Definition fixtures equal to the gallery fixtures | **(a)** The Definition fixtures are written once from today's TypeScript fixtures (a vitest helper prints the data props) and a vitest compares them deeply on every run; no TypeScript fixture is rewritten | (b) The catalog files import their fixtures from `views.json` | (a) leaves every `*.catalog.ts` fixture as it is, so its screenshot cannot move; (b) is a refactor of eleven files for no visible gain |
| Y15 | `view` in the SDK | **(a)** `karb_core::view` is public to the server and tests, not re-exported in `sdk.rs` | (b) Re-export now (the index) | No module uses it (Y1); `sdk_boundary.rs` keeps modules to what they use |
| Y16 | The tree's comparison test | **(a)** In `catalog.spec.ts`, for each of the eight composable entries, at 360 and 1280, light and dark: open `?view=tree` and `toHaveScreenshot('<id>-<width>-<mode>.png')`, the name of today's baseline | (b) A pixel diff of two live pages | Same name, same file (`snapshotPathTemplate` holds no project or test name): the test passes only if the tree draws today's baseline |

## Name collisions

What exists on `feat/ui-motion`, all verified by reading:

| Name space | Rule today | Where |
|---|---|---|
| Base block types | `[a-z0-9_]`, not `header`, `footer`, `page`, `section`, `slot` (`KERNEL_TYPES`), not `block`, `motion` (the style kinds) | `crates/core/src/site/blocks.rs: check_base_block` (lines 301 to 320) |
| Module block types | `<module>_` then `[a-z0-9_]` | `blocks.rs: check_module_block` |
| Pieces | `lib_<name>` (site or pack), or a base block's own type (twins) | `composition.rs: LIB_PREFIX`, `install_twins` |
| Record types and module ids | `^[a-z][a-z0-9_]*$`; module id `lib` refused | `entity/mod.rs: is_identifier`, `module.rs: build` |
| Public sources | `<owner>.<name>`, `[a-z0-9_.]` | `source.rs: register` |
| `x-style` kinds | `section`, `block`, `motion`, then one entry per base container type | `node.rs: style_schema` |
| Dashboard catalog ids | kebab-case, unique; single words exist (`button`, `field`, `link`, `select`, `tabs`, `toggle`, `icon`, `badge`, `avatar`, `ltr`, `lesson`, `conversation`, `sparkline`, `skeleton`, `checkbox`, `combobox`) | `web/dashboard/src/lib/components/*.catalog.ts` |

The rule of Y2 (a hyphen in every view type) keeps a view type out of every space above, including `motion`, `section`, `block`, `page`, `slot`, `header`, `footer` and the view root `view`. `check_view` also refuses a node of type `view` below the root (`node.parent`). View types never reach `style_schema` (views refuse style), so the 6a note about `x-style` keys does not apply to them; the rule refuses those three names anyway. A read name may not equal a source name (Y9). Not a collision but recorded: the catalog id `button` and the block type `button` name two different things today and stay apart because `button` is not a view.

## Contracts and their tests

| Contract | Proved by (file: test) | Task |
|---|---|---|
| Page answers unchanged | `crates/core/tests/page_change.rs` (all, untouched), `layout.rs` (all, untouched), `node.rs` (all, untouched); new `page_change.rs: the_page_rules_answer_as_apply_tree_did` | 2 |
| One vocabulary | `crates/core/tests/definition.rs: every_keyword_is_listed_once_and_starts_with_x` (23 to 24), `x_fact_is_a_field_flag`; `crates/core/tests/view.rs: every_view_definition_passes_the_vocabulary` | 1, 3, 5 |
| One Definition format | `view.rs: a_view_definition_serializes_like_a_block`; server `views.rs: the_views_route_lists_every_view_as_a_definition` | 3, 5 |
| Install and remove | `view.rs: install_and_remove_at_run_time`, `the_same_declaration_again_is_a_no_op` | 3 |
| Names | `view.rs: a_view_type_needs_a_hyphen`, `a_read_name_is_not_a_source_name` | 3 |
| A tree is checked like a page | `view.rs: a_view_tree_is_checked_like_a_page`, `a_block_type_is_not_a_view`, `style_is_refused_on_a_view`, `a_version_is_refused_on_a_view`, `props_are_checked_against_the_schema`, `a_variant_is_one_the_definition_offers` | 4 |
| Bindings | `view.rs: a_bind_names_the_definition_s_read`, `a_repeat_binds_a_public_source_with_literal_where`, `a_path_names_a_declared_field`, `a_repeat_inside_a_repeat_is_refused` | 4 |
| The assistant's rules | `view.rs: an_assistant_view_has_no_on`, `an_assistant_fact_is_a_path`, `digits_in_a_repeat_are_refused_for_the_assistant`, `the_assistant_s_limits_are_smaller` | 4 |
| One operation list | `page_change.rs: the_operations_apply_to_a_view_tree_too` | 4 |
| Routes | `crates/server/tests/views.rs: the_views_route_lists_every_view_as_a_definition`, `the_views_route_carries_no_row_value`, `a_public_source_reads_for_a_signed_in_person`, `a_dashboard_read_names_a_route_that_exists`, `the_dashboard_copy_of_the_views_is_current`; `bot_api.rs: bot_token_works_only_on_chat` (unchanged; sweeps the new routes) | 5 |
| One renderer | vitest `src/lib/view/ViewTree.test.ts` | 6 |
| One catalogue | vitest `src/lib/components/catalog.test.ts: every view definition has one catalog entry and a renderer`, `each view fixture equals its gallery fixture` | 7 |
| U9 | vitest `src/routes/daftar/daftar.test.ts: describeRecord takes the schema of the Definition`, `describeRecord of a table without a record offers no command`; `patterns.test.ts: a description with fields draws kit controls even with a schema` | 8 |
| Gallery tree mode equals the gallery | e2e `catalog.spec.ts: tree: <id> <width> <mode>` against today's baselines | 9 |
| Screens unchanged | every existing e2e baseline, unrefreshed | every task |
| Kernel size measured, SDK only | `architecture.rs: f20_core_stays_within_its_line_budget`; `sdk_boundary.rs: modules_use_only_the_sdk`; `architecture.rs: f21_no_industry_terms_in_core` | every task |

## File Structure

| File | Responsibility | Task |
|---|---|---|
| `crates/core/src/definition.rs` (modify) | `Kind::View`; `"x-fact", Field, Bool, ..` in `VOCABULARY` | 1 |
| `crates/core/src/site/node.rs` (modify) | `Limits`, `PAGE_LIMITS`, `check_limits_with`; `check_limits` calls it | 2 |
| `crates/core/src/site/change.rs` (modify) | `TreeRules`, `TreeRules::page`, `apply_tree_with`; `apply_tree`, `check_new`, `apply_one` read the rules | 2 |
| `crates/core/src/view.rs` (create) | `ViewDecl`, `ViewAccepts`, `ViewFixture`, `ReadDecl`, `Shape`; `register`, `remove`, `register_read`, `remove_reads`, `view`, `read`, `views_json`, `reads_json`; `VIEW_ROOT`; `Writer`; `check_view`; `rules`; `apply` | 3, 4 |
| `crates/core/src/lib.rs` (modify) | `pub mod view;` | 3 |
| `crates/core/tests/definition.rs` (modify) | 23 to 24, `x_fact_is_a_field_flag` | 1 |
| `crates/core/tests/node.rs`, `page_change.rs` (modify) | Task 2 and Task 4 tests | 2, 4 |
| `crates/core/tests/view.rs` (create) | Task 3 and 4 tests | 3, 4 |
| `crates/server/src/views/*.json` (create, ten files) | The view Definitions as data | 5 |
| `crates/server/src/views.rs` (create) | `DEFINITIONS` (ten `include_str!`), `reads()` (three `ReadDecl`), `install()` | 5 |
| `crates/server/src/api/views.rs` (create) | `routes()`: `GET /views`, `GET /sources/{name}` | 5 |
| `crates/server/src/api/mod.rs`, `lib.rs`, `app.rs` (modify) | `pub mod views;`, one `GROUPS` line; `views::install()` after modules build | 5 |
| `crates/server/tests/views.rs` (create) | Task 5 tests and the fixture writer | 5 |
| `web/dashboard/e2e/fixtures/views.json` (create, generated) | The served list for tests and the e2e mock | 5 |
| `web/dashboard/src/lib/api/views.ts` (create) | `views()`, `sourceItems()`; types `ViewDefinition`, `ViewNode`, `ReadInfo` | 6 |
| `web/dashboard/src/lib/view/registry.ts`, `adapters.ts`, `reads.ts`, `ViewTree.svelte`, `ViewStack.svelte`, `ViewGrid.svelte`, `ViewTreeFixture.svelte`, `galleryReads.ts`, `index.ts` (create) | The renderer, its registry, adapters and providers | 6 |
| `web/dashboard/src/lib/view/ViewTree.test.ts` (create) | Task 6 tests | 6 |
| `web/dashboard/src/lib/components/catalog.ts` (modify) | `definition?: string`; `props?` | 7 |
| The eight composable `*.catalog.ts` (modify); `src/lib/view/ViewStack.catalog.ts`, `ViewGrid.catalog.ts` (create) | `definition: '<type>'`; prose `props` removed; two new entries | 7 |
| `web/dashboard/src/lib/components/catalog.test.ts` (modify) | Both-ways and fixture-equality tests | 7 |
| `web/dashboard/src/lib/components/patterns/types.ts`, `EntityForm.svelte`, `fixtures.ts`, `patterns.test.ts` (modify) | Y10 | 8 |
| `web/dashboard/src/lib/types.ts` (modify) | `RecordDefinition` (and `EntityInfo` as its alias) | 8 |
| `web/dashboard/src/routes/daftar/describe.ts`, `daftar/t/[table]/+page.svelte`, `routes/e/[type]/[id]/+page.svelte`, `daftar/daftar.test.ts` (modify) | `describeRecord` and its callers | 8 |
| `web/dashboard/src/routes/dev-kit/catalog/[id]/+page.svelte` (modify); `messages/kit.ts`, `messages/en/kit.ts` (modify) | Tree and compare modes; the two links; the Definition's fields in the facts | 9 |
| `web/dashboard/e2e/fixtures.ts`, `e2e/catalog.spec.ts` (modify) | The `/v1/views` mock; `ENTRIES` + 2; the tree tests | 9 |
| `crates/core/tests/architecture.rs`, `KERNEL.md`, `docs/adr/0044-views.md` (create), `docs/adr/README.md` | Records | 10 |

## Interfaces (fixed against `feat/ui-motion`)

```rust
// crates/core/src/definition.rs
pub enum Kind { Block, Record, Composition, View }      // serializes "view"
// VOCABULARY, after "x-translatable":
"x-fact", Field, Bool, "a value shown as a fact: a path into a read, never a literal the assistant wrote";
```

```rust
// crates/core/src/site/node.rs
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Limits { pub depth: usize, pub nodes: usize, pub children: usize }
pub const PAGE_LIMITS: Limits = Limits { depth: MAX_DEPTH, nodes: MAX_NODES, children: MAX_CHILDREN };
/// `check_limits` with given bounds; same pointer ("/doc") and codes.
pub fn check_limits_with(root: &Node, l: &Limits) -> Vec<(String, String)>;
pub fn check_limits(root: &Node) -> Vec<(String, String)> { check_limits_with(root, &PAGE_LIMITS) }
```

```rust
// crates/core/src/site/change.rs
/// Every answer `apply_tree` asks of the tree's kind (UI primitives stage 6b-1).
pub struct TreeRules<'a> {
    pub accepts: &'a dyn Fn(&str, &str) -> bool,       // (parent type, child type)
    pub style_allowed: &'a dyn Fn(&str, &str) -> bool, // (type, key)
    pub may_bind: &'a dyn Fn(&str) -> bool,
    pub acts: &'a dyn Fn(&str) -> bool,                // page: acts_of(t).is_some()
    pub is_container: &'a dyn Fn(&str) -> bool,        // unwrap and wrap
    pub has_variant: &'a dyn Fn(&str) -> bool,         // page: t != PAGE && t != SECTION
    /// Pieces exist: `version`, `pin`, `detach` (page: true; view: false).
    pub pieces: bool,
    pub limits: node::Limits,
}
impl<'a> TreeRules<'a> {
    /// Today's page answers, with the given nesting and style functions.
    pub fn page(accepts: &'a dyn Fn(&str, &str) -> bool,
                style_allowed: &'a dyn Fn(&str, &str) -> bool) -> TreeRules<'a>;
}
pub fn apply_tree_with(root: &Node, ops: &[ChangeOp], rules: &TreeRules) -> Result<Node, FieldErrors>;
// unchanged signature; body: apply_tree_with(root, ops, &TreeRules::page(accepts, style_allowed))
pub fn apply_tree(root: &Node, ops: &[ChangeOp],
                  accepts: &dyn Fn(&str, &str) -> bool,
                  style_allowed: &dyn Fn(&str, &str) -> bool) -> Result<Node, FieldErrors>;
```

With `pieces: false`: a new node with `version` is `composition.version` at `/version`; `pin` is `pin.instance` and `detach` is `detach.instance` at `/ops/n/id`, as for a non-piece on a page. The `gate` of `apply_with` (the page builder's switch) stays page-only and outside `TreeRules`.

```rust
// crates/core/src/view.rs
pub const VIEW_ROOT: &str = "view";
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ViewAccepts { Nothing, Views }
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ViewFixture { pub id: String, pub label: String, pub node: Node }
/// One view Definition as data (`crates/server/src/views/<type>.json`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ViewDecl {
    #[serde(rename = "type")] pub type_: String,   // Y2
    pub label: String, #[serde(default)] pub hint: String, pub description: String,
    pub group: String,                              // "data" | "patterns" | "layout"
    pub schema: Value,                              // object schema of the props
    pub variants: Vec<ViewVariant>,                 // {id, label, hint, description}; at least one
    pub accepts: ViewAccepts,
    #[serde(default)] pub reads: Option<String>,    // a declared read; None: literal props only
    pub fixtures: Vec<ViewFixture>,                 // at least one, each passes check_view (Person)
}
impl ViewDecl { pub fn definition(&self) -> Definition; } // kind View, version 1, region "dashboard",
    // group Some, icon None, reads Some({"source": <name>}) when set, accepts Some("views") for a
    // container, fixtures [{id, label, node}], slots [], acts None, style None
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Shape { Scalar, Records }
/// A dashboard read: a name for a route that exists, read by the dashboard as the person.
pub struct ReadDecl {
    pub name: &'static str,             // `<owner>.<name>`, [a-z0-9_.]
    pub label: &'static str,            // Persian
    pub shape: Shape,
    pub filters: &'static [&'static str],
    pub fields: &'static [&'static str],// the item's fields `{{item.x}}` may name; empty: consumed whole
    pub route: &'static str,            // e.g. "GET /v1/bazdid/overview"
    pub permission: &'static str,       // in words, e.g. "signed in" or "signed in, and <type>:read on an entity table"
}
pub fn register(owner: &str, v: ViewDecl) -> anyhow::Result<()>;   // checked; same again: no-op
pub fn remove(owner: &str) -> usize;
pub fn register_read(owner: &str, r: ReadDecl) -> anyhow::Result<()>;
pub fn remove_reads(owner: &str) -> usize;
pub fn view(type_: &str) -> Option<Arc<ViewDecl>>;
pub fn read(name: &str) -> Option<&'static ReadDecl>;
pub fn views_json() -> Vec<Value>;   // Definition::to_json of each, by type
pub fn reads_json() -> Vec<Value>;   // {name, label, shape, filters, fields, route, permission}, by name
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Writer { Person, Assistant }
/// Person: the page limits; Assistant: depth 8, 60 nodes, 24 children (X18).
pub fn limits(by: Writer) -> Limits;
/// Every problem of a view tree, whole-tree pointers ("/view/children/0/props/value").
pub fn check_view(root: &Node, by: Writer) -> Vec<(String, String)>;
/// The view's `TreeRules`: accepts by `ViewAccepts` (the root accepts any view), no style,
/// `may_bind` for a view with `reads` or a layout view, no acts, containers by `ViewAccepts`,
/// a variant on every node but the root, no pieces, `limits(by)`.
pub fn rules(by: Writer) -> TreeRules<'static>;
/// `apply_tree_with` under `rules(by)`, then `check_view`; errors as `FieldErrors`.
pub fn apply(root: &Node, ops: &[ChangeOp], by: Writer) -> Result<Node, FieldErrors>;
```

`check_view(root, by)`, in this order per node, one error per node at most (as `check_new`):

1. The root: type `view`, id `""`, no props but `{}`, no bind, style, on, variant or version (`view.root` at `/view`).
2. Limits (`node.depth`, `node.count`, `node.children` at `/view`) by `limits(by)`.
3. Ids: `[a-z0-9-]`, 1 to 40 (`node.id`), unique (`node.taken`).
4. Type: a registered view (`block.unknown`), accepted by its parent (`node.parent`; a `view` below the root is `node.parent`).
5. `style` (`style.not_allowed`), `version` (`composition.version`), `on` (`view.on` for the assistant, else `node.on`).
6. `variant`: one of the Definition's variant ids (`view.variant`).
7. `bind`: a view with `reads` may bind only that read (`bind.source`), with filter names it declares and literal values (`bind.where`), `limit` 1..=48 (`bind.limit`), shape `bind.shape`; a layout view may bind a public source as a repeat (`repeat.child` unless exactly one child; `repeat.nested` for a bind below it; `repeat.field` for an item path not in the source's `fields`); any other view's bind is `node.bind`.
8. Props: an object; a whole-string path (`ExprPath::parse`) is allowed on an `x-fact` prop of a node that binds a scalar read with item fields, and on a string prop inside a repeat; its root must be `item` (`expr.root`), one segment, a declared field (`repeat.field`); a path anywhere else is `view.path`. The rest is validated against the Definition's schema with the path props and their `required` entries left out (the schema keyword codes).
9. The assistant only: an `x-fact` prop holding a literal is `view.fact`; inside a repeat, a string prop that is not a path and holds a digit (`0-9`, `۰-۹`, `٠-٩`) is `view.fact`.

```ts
// web/dashboard/src/lib/api/views.ts
export interface ViewNode { id: string; type: string; variant?: string; props?: Record<string, unknown>;
  bind?: { from: string; where?: Record<string, unknown>; limit?: number }; children?: ViewNode[] }
export interface ViewDefinition { kind: 'view'; type: string; version: number; label: string; hint: string;
  description: string; group: string; region: 'dashboard'; schema: ObjectSchema;
  variants: { id: string; label: string; hint: string; description: string }[];
  fixtures: { id: string; label: string; node: ViewNode }[]; reads?: { source: string }; accepts?: 'views' }
export interface ReadInfo { name: string; label: string; shape: 'scalar' | 'records'; filters: string[];
  fields: string[]; route: string; permission: string }
export function views(): Promise<{ views: ViewDefinition[]; reads: ReadInfo[] }>;
export function sourceItems(name: string, where?: Record<string, unknown>, limit?: number): Promise<Record<string, unknown>[]>;

// web/dashboard/src/lib/view/reads.ts
export interface RecordsSource {           // what list-detail, data-table and entity-form take from a read
  entity: EntityDescription; load: ListLoader; pageSize?: number; loadRow?: RowLoader;
  loadHistory?: HistoryLoader; reveal?: Revealer; loadValue?: ValueLoader; run?: CommandRunner;
  link?: Linker; revealSlot?: Snippet<[...]>; row?: { id: string; version: number; value: Record<string, unknown>; title?: string } }
export interface ReadProvider {
  /** One item for a scalar read (Y7); undefined while loading. */
  item(bind: Bind): Record<string, unknown> | undefined | Promise<Record<string, unknown>>;
  /** The loaders of a records read (Y13). */
  records(bind: Bind): RecordsSource | Promise<RecordsSource>;
  /** The items of a public source, for a repeat. */
  items(bind: Bind): Record<string, unknown>[] | Promise<Record<string, unknown>[]>;
}
export function apiReads(context?: { range?: { from: string; to: string } }): ReadProvider;

// web/dashboard/src/lib/view/registry.ts
export interface ViewRenderer { component: Component<any>; adapt(node: ViewNode, read: ReadAnswer): Record<string, unknown> }
export const VIEWS: Record<string, ViewRenderer>;   // the ten types

// web/dashboard/src/lib/view/ViewTree.svelte: props { root: ViewNode; reads: ReadProvider }
// web/dashboard/src/lib/components/catalog.ts
export interface CatalogEntry { /* as today, and */ definition?: string; props?: PropDoc[] }
// web/dashboard/src/routes/daftar/describe.ts
export function describeRecord(def?: RecordDefinition, table?: Table): EntityDescription;
```

---

## Part 6b-1 (branch `feat/ui-views`)

### Task 0: Build the base, confirm it is green, record the numbers

No code changes.

- [x] **Step 1: The worktree.** `git fetch origin`. Create `/Users/bm/svelte-rust-stack/.worktrees/ui-stage6b1-views` on a new branch `feat/ui-views` from `origin/feat/ui-motion` (no tracking); copy `.sid-identity` and `.envrc`, `direnv allow .`, append `ui-stage6b1-views<TAB>feat/ui-views` to `~/.local/share/karbaft-ops/lanes.tsv`. Commit this plan as `docs/superpowers/plans/<the day it is committed>-ui-primitives-stage6b1-views.md` as the first commit (`docs(plan): UI primitives part 6b-1, one catalogue for the public site and the dashboard (#670)`).
- [x] **Step 2: Confirm the base.** `df -h /` first. `pnpm -C web/dashboard install --frozen-lockfile && pnpm -C web/dashboard build`, then `cargo test -p karb-core --test architecture --test definition --test node --test page_change --test layout --test composition --test theme_scale && cargo test -p karb-server --test vocabulary --test bot_api --test daftar --test bazdid --test page_snapshots --test catalogue_snapshots --test field_messages --test docker_embeds`, and `pnpm -C web/dashboard test`. Expected: all pass. A failure is the base's: stop and report.
- [x] **Step 3: Read and note differences** from this plan's names, for the pull request: `definition.rs` (`Kind`, `VOCABULARY` 23 entries, `Definition`), `change.rs` (`apply_tree`, `check_new`, `apply_one`, every call of `is_instance`, `piece`, `may_bind`, `acts_of`, `is_container`, `is_piece`, `has_template`, `expand::detached`), `node.rs` (`MAX_*`, `check_limits`), `source.rs` (`register`, `source`, `Bind`, `REPEATS`), `action.rs` (`ExprPath`, `Root`), `module.rs: list`, `api/mod.rs: GROUPS`, `app.rs: build_parts` (where sources are registered and modules built), the eight catalog files, `EntityForm.svelte` (the four `entity.schema` branches), `daftar/describe.ts`, `e2e/catalog.spec.ts: ENTRIES` (41).
- [x] **Step 4: Record B (kernel lines) and L (the limit).** This plan read B = 32,164 and L = 32,169 on `fcde9bdc`.

### Task 1: The vocabulary: `Kind::View` and `x-fact`

**Files:** Modify `crates/core/src/definition.rs`, `crates/core/tests/definition.rs`.

- [x] **Step 1: Write the failing tests:**

```rust
// crates/core/tests/definition.rs
#[test]
fn x_fact_is_a_field_flag() {
    let s = json!({"type": "object", "properties": {"value": {"type": "number", "x-fact": true}}});
    assert!(check_schema(&s).is_empty());
    let bad = json!({"type": "object", "properties": {"value": {"x-fact": "yes"}}});
    assert_eq!(check_schema(&bad)[0].code, "keyword.value");
    let k = VOCABULARY.iter().find(|k| k.name == "x-fact").unwrap();
    assert_eq!((k.on, k.value), (On::Field, ValueKind::Bool));
}
#[test]
fn a_view_kind_serializes_as_view() {
    assert_eq!(serde_json::to_value(karb_core::definition::Kind::View).unwrap(), json!("view"));
}
```

and change `every_keyword_is_listed_once_and_starts_with_x` from 23 to 24.

- [x] **Step 2: Run and see them fail.** `cargo test -p karb-core --test definition`.
- [x] **Step 3: Implement** the variant and the keyword line as in Interfaces.
- [x] **Step 4: Run** `cargo test -p karb-core --test definition --test theme_scale --test node && cargo test -p karb-server --test vocabulary --test catalogue_snapshots`. Expected: pass; `schemas.json` and `catalogue.json` untouched (no schema carries `x-fact` yet).
- [x] **Step 5: Limit and commit.** Count, move `CORE_LINE_BUDGET` by exactly the lines added. `feat(core): a view kind and the x-fact keyword (#670)`.

Kernel lines (estimate): +2.

### Task 2: One `TreeRules` value for `apply_tree` (no page answer changes)

**Files:** Modify `crates/core/src/site/node.rs`, `crates/core/src/site/change.rs`; tests in `crates/core/tests/node.rs`, `page_change.rs`.

- [x] **Step 1: Write the failing tests:**

```rust
// crates/core/tests/node.rs
#[test]
fn check_limits_with_takes_its_bounds() {
    // the `wide` tree of the existing limits test (MAX_CHILDREN + 1 children):
    // check_limits_with(&wide, &PAGE_LIMITS) == check_limits(&wide);
    // a root with 3 children under Limits { depth: 8, nodes: 3, children: 24 }:
    // [("/doc", "node.count")]; under Limits { depth: 1, .. }: [("/doc", "node.depth")].
}
// crates/core/tests/page_change.rs
#[test]
fn the_page_rules_answer_as_apply_tree_did() {
    // stand_in_posts(); fixture(); for every shared case and for every op list of
    // `the_errors_name_the_op`, `unwrap_refuses_*`, `wrap_needs_*`, `pin_*`, `detach_*`
    // (copy their inputs into one table here): apply_tree(root, ops, &page_accepts,
    // &style_allowed) and apply_tree_with(root, ops, &TreeRules::page(&page_accepts,
    // &style_allowed)) give equal results (Ok trees equal, or the same FieldErrors codes).
}
```

- [x] **Step 2: Run and see them fail.** `cargo test -p karb-core --test node --test page_change`.
- [x] **Step 3: Implement.** In `node.rs`, `Limits`, `PAGE_LIMITS`, `check_limits_with`; `check_limits` becomes the one-line call. In `change.rs`, `TreeRules` and `TreeRules::page` (whose fields are `may_bind`, `|t| acts_of(t).is_some()`, `is_container`, `|t| t != PAGE && t != SECTION`, `pieces: true`, `PAGE_LIMITS`); `check_new(tree, parent, new, at, rules)` and `apply_one(tree, op, at, rules)` read every answer from `rules` (the version check: `if !rules.pieces { n.version.is_some() } else { today's expression }`; `Pin` and `Detach` start with `if !rules.pieces { return Err(.. "pin.instance" / "detach.instance" ..) }`); `apply_tree_with` ends with `check_limits_with(&tree, &rules.limits)`; `apply_tree` keeps its signature and calls `apply_tree_with` with `TreeRules::page(accepts, style_allowed)`; `edit` is unchanged. Update the doc comment of `apply_tree` to say the rules are the page's.
- [x] **Step 4: Run the page's whole suite, untouched.** `cargo test -p karb-core --test page_change --test layout --test node --test composition --test site_edit --test agent_turn --test architecture && cargo test -p karb-server --test changesets_api --test compositions --test twins --test page_snapshots`. Expected: pass; `git status` shows only `node.rs`, `change.rs`, the two test files and `architecture.rs`.
- [x] **Step 5: Limit and commit.** `refactor(site): apply_tree reads one TreeRules value, the page's answers unchanged (#670)`.

Kernel lines (estimate): +45 (`TreeRules` and `page` about +30, `Limits` +12, the call sites net +3).

### Task 3: The view and read registry

**Files:** Create `crates/core/src/view.rs`, `crates/core/tests/view.rs`; modify `crates/core/src/lib.rs`.

The test file builds its declarations in code: a helper `card()` returns a `ViewDecl` `test-card` (group `data`, schema `{type: object, x-order: [label, value], required: [label], properties: {label: {type: string, x-label: «عنوان»}, value: {type: number, x-fact: true, x-label: «مقدار»}}}`, one variant `plain`, `accepts: nothing`, `reads: Some("test.totals")`, one fixture); `pile()` a `test-pile` layout view (`accepts: views`, props `gap` enum `s`, `m`, `l`); `totals()` a `ReadDecl` `test.totals` (scalar, filters `days`, fields `count`, `count_previous`); `rows()` a records read `test.rows` (filters `table`, no fields). Owner `t`.

- [x] **Step 1: Write the failing tests:**

```rust
#[test] fn install_and_remove_at_run_time() {
    // register_read("t", totals()); register("t", card()); view("test-card") is Some;
    // views_json() holds it with kind "view", region "dashboard", reads {"source": "test.totals"};
    // remove("t") == 1 and view("test-card") is None; remove_reads("t") == 1, read(..) None.
}
#[test] fn the_same_declaration_again_is_a_no_op() {
    // register twice: Ok; the same type with another label: Err naming the type.
}
#[test] fn a_view_type_needs_a_hyphen() {
    // "card", "motion", "section", "block", "view", "button", "Card-x", "-card", "card-",
    // "a--b" with a 41st character, "card_x": each Err; "stat-card", "view-grid2": Ok.
}
#[test] fn a_view_definition_serializes_like_a_block() {
    // card().definition().to_json() has the same keys as a block Definition's
    // (karb_module_blocks::install(); block_def("hero")); kind "view"; version 1.
}
#[test] fn every_view_definition_passes_the_vocabulary() {
    // a card() whose schema carries "x-fact": "yes" is refused with the keyword error;
    // a schema that does not compile is refused; a fixture invalid against the schema is
    // refused, naming the fixture id.
}
#[test] fn a_view_names_a_declared_read() {
    // card() with reads "test.nope": Err "view test-card: read test.nope is not declared".
}
#[test] fn a_read_name_is_not_a_source_name() {
    // source::register("site", <a stand-in site.posts>); register_read("t", ReadDecl {
    // name: "site.posts", .. }): Err; a read named "t.Bad" or "other.x" for owner "t": Err.
}
```

- [x] **Step 2: Run and see them fail.** `cargo test -p karb-core --test view`.
- [x] **Step 3: Implement** the registry part of `view.rs` as in Interfaces: two `RwLock<Vec<..>>` tables like `source.rs` (`Arc<ViewDecl>` and leaked `&'static ReadDecl`), each entry with its owner, a compiled `jsonschema::Validator` per view, and a signature (the `to_json` string) for the no-op rule. `register` checks: the name (Y2), at least one variant with unique ids, `definition::ensure_schema("view", type, schema)`, the schema compiles and is an object schema, `reads` names a registered read, every fixture's node passes `check_view` as `Person` under a root (Task 4; until then the fixture check is the schema check of its props) and fixture ids are unique. `register_read` checks the name (`<owner>.<name>` in `[a-z0-9_.]`, as `source.rs: ident`), that no source holds it (`source::source(name).is_none()`), and that `fields` are `[a-z][a-z0-9_]*`. `pub mod view;` in `lib.rs`. No word of an industry in the file.
- [x] **Step 4: Run** `cargo test -p karb-core --test view --test definition --test architecture`. Expected: pass.
- [x] **Step 5: Limit and commit.** `feat(core): a registry of dashboard views and reads, as Definitions with install and remove (#670)`.

Kernel lines (estimate): about +150.

### Task 4: `check_view`, the view's rules and the operations on a view tree

**Files:** Modify `crates/core/src/view.rs`, `crates/core/tests/view.rs`, `crates/core/tests/page_change.rs`.

- [x] **Step 1: Write the failing tests** (in `view.rs`, a helper `tree(children)` makes the root `{id: "", type: "view", props: {}}`; `codes(v)` collects the codes):

```rust
#[test] fn a_view_tree_is_checked_like_a_page() {
    // ids: "A" -> node.id; two nodes "a" -> node.taken; 401 nodes (Person) -> node.count at
    // "/view"; 49 children -> node.children; depth 9 -> node.depth.
    // root of type "page" or id "x" or with props {"a": 1} -> view.root at "/view".
}
#[test] fn a_block_type_is_not_a_view() {
    // karb_module_blocks::install(); a child of type "text" -> block.unknown at
    // "/view/children/0/type"; a "view" child -> node.parent; a test-card holding a child ->
    // node.parent (a leaf accepts nothing); a test-pile holding a test-card -> no error.
    // And the other way: page_accepts("section", "test-card") is false.
}
#[test] fn style_is_refused_on_a_view() { /* {"style": {"gap": "m"}} -> style.not_allowed */ }
#[test] fn a_version_is_refused_on_a_view() { /* "version": 2 -> composition.version */ }
#[test] fn props_are_checked_against_the_schema() {
    // no label -> "required" at ".../props/label"; value "x" -> "type"; label 3 -> "type";
    // an unknown prop when the schema has additionalProperties false -> its keyword code.
}
#[test] fn a_variant_is_one_the_definition_offers() { /* "variant": "nope" -> view.variant */ }
#[test] fn a_bind_names_the_definition_s_read() {
    // test-card bind {"from": "test.rows"} -> bind.source; {"from": "test.totals",
    // "where": {"days": "{{item.x}}"}} -> bind.where; where {"colour": 1} -> bind.where;
    // limit 0 -> bind.limit; {"from": 3} -> bind.shape; a test-card with "bind" but no reads
    // in its Definition -> node.bind.
}
#[test] fn a_path_names_a_declared_field() {
    // test-card bind test.totals, value "{{item.count}}" -> no error (the schema check leaves
    // the path prop out); "{{item.nope}}" -> repeat.field; "{{props.count}}" -> expr.root;
    // "{{item.count}} نفر" -> "type" (not one path, so the schema sees a string);
    // label "{{item.count}}" (not x-fact, not in a repeat) -> view.path;
    // value "{{item.count}}" with no bind -> view.path.
}
#[test] fn a_repeat_binds_a_public_source_with_literal_where() {
    // a stand-in source "site.posts" (fields slug, title); test-pile bind {"from": "site.posts",
    // "limit": 3} with one test-card child whose label is "{{item.title}}" -> no error; two
    // children -> repeat.child; label "{{item.body}}" -> repeat.field; a test-pile binding
    // test.rows -> bind.source (a records read with no fields cannot repeat).
}
#[test] fn a_repeat_inside_a_repeat_is_refused() { /* -> repeat.nested */ }
#[test] fn an_assistant_view_has_no_on() {
    // "on": {"submit": ..} -> view.on (Assistant), node.on (Person).
}
#[test] fn an_assistant_fact_is_a_path() {
    // test-card bind test.totals, value 12: Person -> no error; Assistant -> view.fact at
    // ".../props/value"; value "{{item.count}}": both no error.
}
#[test] fn digits_in_a_repeat_are_refused_for_the_assistant() {
    // inside the test-pile repeat: label "۱۲ نوشته", "12 posts", "٣ مقاله" -> view.fact for
    // Assistant, none for Person; label "نوشته‌ها" -> none; outside a repeat, label "۱۲" ->
    // none (only x-fact props are facts there).
}
#[test] fn the_assistant_s_limits_are_smaller() {
    // 61 nodes: Assistant node.count, Person none; 25 children: Assistant node.children.
}
// crates/core/tests/page_change.rs
#[test]
fn the_operations_apply_to_a_view_tree_too() {
    // register the test views (helpers copied into this file, owner "pc"); a tree with a
    // test-pile "p" holding test-card "a"; view::apply with Writer::Person:
    // add test-card "b" under "p" after "a"; move "b" first; set {"label": "تازه"} on "a";
    // variant "plain" on "a"; bind on "a"; remove "b"; wrap ["a"] into an empty test-pile
    // "w"; unwrap "w": each gives the expected tree. Refused: style -> style.not_allowed;
    // on -> node.on; pin -> pin.instance; detach -> detach.instance; add a "text" block ->
    // block.unknown (check_view's code at the end); add with "version": 2 ->
    // composition.version; remove "" -> node.root. The shared cases of page_ops.json still
    // pass (every_shared_case_applies, untouched).
}
```

- [x] **Step 2: Run and see them fail.** `cargo test -p karb-core --test view --test page_change`.
- [x] **Step 3: Implement** `Writer`, `limits`, `check_view` (in the order of Interfaces, reusing `ExprPath::parse`, `source::source`, `validate::schema_errors` on a copy of props without the path props, and `site::source` stand-ins only in tests), `rules(by)` with `fn` items (`view_accepts`, `view_may_bind`, `view_is_container`, `|t| t != VIEW_ROOT`), and `apply`: `apply_tree_with(root, ops, &rules(by))?`, then `check_view` into `FieldErrors` (pointer and code as message, as `apply_tree` does for limits). Turn on the fixture check of Task 3 (every fixture node under a root passes `check_view(_, Person)`).
- [x] **Step 4: Run** `cargo test -p karb-core --test view --test page_change --test layout --test node --test architecture --test sdk_boundary`. Expected: pass.
- [x] **Step 5: Limit and commit.** `feat(core): check_view, one check of a dashboard view tree by writer, and the operations on it (#670)`.

Kernel lines (estimate): about +190.

### Task 5: The server: ten Definitions as data, three reads, two routes

**Files:** Create `crates/server/src/views/{stat-card,report-panel,list-detail,entity-form,data-table,line-chart,bar-chart,donut-chart,view-stack,view-grid}.json`, `crates/server/src/views.rs`, `crates/server/src/api/views.rs`, `crates/server/tests/views.rs`, `web/dashboard/e2e/fixtures/views.json` (generated); modify `crates/server/src/lib.rs` (`pub mod views;`), `crates/server/src/api/mod.rs` (`pub mod views;` and `views::routes,` in `GROUPS`), `crates/server/src/app.rs` (`crate::views::install()?;` right after `ModuleRegistry::build`, so every source is in).

**The ten Definitions** (each: `type`, `label` (the catalog entry's Persian `title`), `hint`, `description` (the catalog `summary`), `group`, `schema`, `variants`, `accepts`, `reads`, `fixtures`). Props are the component's data props with their component names; function props (`load`, `loadRow`, `run`, `onretry`, `onrowopen`, …) are never props: the adapter builds them from the read (index "How the renderer reads the tree").

| Type | Group | Reads | Props (`x-fact` marked *) | Variants | Fixtures (ids as the gallery's) |
|---|---|---|---|---|---|
| `stat-card` | data | `bazdid.overview` | `label`; `value`*; `previous`*; `format` (`number`, `percent`, `duration`, `rial`, `compact`); `better` (`up`, `down`); `series`*; `ends`; `hint`; `compare` | `plain`, `trend` | `up`, `down-good`, `duration` (literal props) |
| `report-panel` | patterns | `bazdid.overview` | `title`; `caption`; `data`* (the `ReportData` union as a schema); `status`; `error`; `emptyTitle`; `emptyText`; `note`; `level` (2, 3) | `scalar`, `series`, `ranking` | `scalar`, `series`, `ranking`, `shares`, `empty`, `error` |
| `list-detail` | patterns | `daftar.browse` | `pageSize`; `idPrefix`; `openKey` | `read-only`, `editable`, `with-reveal` | `sales`, `case` (bind `daftar.browse` where `{table: "sales"}`, `{table: "case"}`) |
| `entity-form` | patterns | `daftar.row` | `idPrefix` | `create`, `edit` | `sales-new` (where `{table: "sales-form"}`), `case-edit` (where `{table: "case-form", key: "1"}`) |
| `data-table` | data | `daftar.browse` | `label`; `pageSize`; `selectable`; `tools` | `plain`, `selectable`, `with-reveal` | `leads`, `loading`, `empty`, `error` (where `{table: "leads"}`, `"leads-loading"`, `"leads-empty"`, `"leads-error"`) |
| `line-chart` | data | `bazdid.overview` | `title`; `description`; `series`*; `format`; `height`; `area` | `line`, `area` | `two-series`, `area` |
| `bar-chart` | data | `bazdid.overview` | `title`; `description`; `data`*; `orientation`; `format` (as the catalog's props) | `horizontal`, `vertical` | `ranking`, `vertical` |
| `donut-chart` | data | `bazdid.overview` | `title`; `description`; `data`*; `format` | `donut` | `devices`, `folded` |
| `view-stack` | layout | none | `gap` (`s`, `m`, `l`, default `m`); `direction` (`column`, `row-from-tablet`) | `stack` | `two-cards` (a stack holding two `stat-card`s) |
| `view-grid` | layout | none | `gap`; `min` (`card`: four across a wide screen, two on a phone, as Bazdid's totals; `wide`) | `grid` | `four-cards` (a grid holding four `stat-card`s) |

The literal props of the data fixtures are the gallery's, printed once by the vitest helper of Task 7 Step 1 and pasted; the `daftar.*` tables named in fixtures exist only in the gallery's read provider (Task 6). Each file ends with a newline; keys in the order above. The builder confirms each catalog file's props against its component before writing the schema (`grep -n 'let {' -A20 <Component>.svelte`) and notes any difference in the pull request.

**The three reads** (`views.rs: reads()`; owner `server`, Y8):

```rust
ReadDecl { name: "bazdid.overview", label: "نمای کلی بازدید", shape: Shape::Scalar,
    filters: &["days", "compare"],
    fields: &["visitors", "views", "avg_seconds", "bounce_rate", "previous_visitors",
              "previous_views", "previous_avg_seconds", "previous_bounce_rate",
              "visitors_by_day", "views_by_day", "days"],
    route: "GET /v1/bazdid/overview", permission: "signed in" },
ReadDecl { name: "daftar.browse", label: "ردیف‌های یک جدول", shape: Shape::Records,
    filters: &["table", "q"], fields: &[],
    route: "GET /v1/daftar/tables/{table}/rows",
    permission: "signed in, and <type>:read on an entity table" },
ReadDecl { name: "daftar.row", label: "یک ردیف", shape: Shape::Records,
    filters: &["table", "key"], fields: &[],
    route: "GET /v1/daftar/tables/{table}/rows/{key}",
    permission: "signed in, and <type>:read on an entity table" },
```

**The routes** (`api/views.rs`, both behind `CurrentUser`):
- `GET /views` → `{"views": view::views_json(), "reads": view::reads_json()}`.
- `GET /sources/{name}?where=<JSON object, URL-escaped>&limit=<n>` → `{"items": [...]}`: 404 `source.not_found` when the source is not registered or its owner module is disabled (`state.modules.is_enabled`, as `public.rs` does); 422 `bind.where` / `bind.limit` with the field errors of `source::bind_errors`-equivalent checks; else `Read::begin(&state.read_pool)` and `source::read(r, &bind, None)` under the same two-second limit as `public.rs` (`SOURCE_READ_LIMIT`; make it `pub(crate)`), returning the items under `"items"`.

- [x] **Step 1: Write the failing tests** (`crates/server/tests/views.rs`, with the `setup` and signed-in helpers the other API tests use, e.g. `bazdid.rs`):

```rust
#[tokio::test] async fn the_views_route_lists_every_view_as_a_definition() {
    // GET /v1/views signed in: 10 views, types sorted, each kind "view", region "dashboard",
    // check_schema(schema) empty, at least one variant and one fixture; 3 reads with the names
    // above; anonymous: 401. Every file of crates/server/src/views/ is in views::DEFINITIONS
    // (read the directory) and named <type>.json.
}
#[tokio::test] async fn the_views_route_carries_no_row_value() {
    // seed a lead with a unique name through its command; GET /v1/views: the body does not
    // contain that name; it holds no key "rows" or "items".
}
#[tokio::test] async fn a_public_source_reads_for_a_signed_in_person() {
    // publish two posts; GET /v1/sources/site.posts?limit=1: one item with only slug, title,
    // body, published_at; where {"nope": 1} -> 422 with /bind/where/nope; limit 0 -> 422;
    // /v1/sources/nope.x -> 404; anonymous -> 401; shop.products while shop is disabled -> 404.
}
#[tokio::test] async fn a_dashboard_read_names_a_route_that_exists() {
    // for every read in reads_json(): its route (method and path with {x}) is one of the
    // routes of api/mod.rs GROUPS (copy v1_routes from bot_api.rs into tests/common, or read
    // the same files the same way), and a signed-in GET of an example answers 200
    // (bazdid overview with from/to; daftar rows of a seeded table) as before this part.
}
#[test] fn the_dashboard_copy_of_the_views_is_current() {
    // pretty JSON of {"views": .., "reads": ..} after views::install() plus "\n";
    // UPDATE_FIXTURES=1 writes web/dashboard/e2e/fixtures/views.json; else byte-equal.
}
```

- [x] **Step 2: Run and see them fail.** `cargo test -p karb-server --test views`.
- [x] **Step 3: Implement** the ten JSON files, `views.rs` (`pub const DEFINITIONS: [(&str, &str); 10]` of `(type, include_str!("views/<type>.json"))`; `install()`: `register_read` each read, then parse and `register("server", ..)` each Definition, the error naming the file), `api/views.rs`, the three wiring lines.
- [x] **Step 4: Generate the copy, read it, and run.** `UPDATE_FIXTURES=1 cargo test -p karb-server --test views the_dashboard_copy`; open `web/dashboard/e2e/fixtures/views.json` and read it whole (ten views, three reads, no row value). Then without the variable: `cargo test -p karb-server --test views --test bot_api --test vocabulary --test docker_embeds --test daftar --test bazdid --test field_messages --test page_snapshots --test catalogue_snapshots`. Expected: pass; `bot_token_works_only_on_chat` sweeps the two new routes and finds them closed to anonymous callers and bot tokens.
- [x] **Step 5: Commit.** `feat(server): the dashboard's views as Definitions, three dashboard reads, GET /v1/views and GET /v1/sources/{name} (#670)`. Kernel lines: 0.

### Task 6: The dashboard's renderer

**Files:** Create `web/dashboard/src/lib/api/views.ts`; `web/dashboard/src/lib/view/{registry.ts,adapters.ts,reads.ts,galleryReads.ts,ViewTree.svelte,ViewStack.svelte,ViewGrid.svelte,ViewTreeFixture.svelte,index.ts,ViewTree.test.ts}`; add `bazdidItem(o: Overview)` in `reads.ts` (the projection that gives `bazdid.overview` its declared fields).

How `ViewTree` draws (the index's "How the renderer reads the tree", fixed): it walks from the root; the root draws no element; each node's type finds its `ViewRenderer` in `VIEWS` (an unknown type draws nothing and logs once with `console.warn('view: unknown type', type)`); a node with `bind` asks the provider by the read's shape (`item` for scalar, `records` for records, `items` for a repeat over a public source); `adapt(node, answer)` returns the component's props: the node's props with every `{{item.x}}` replaced by the item's `x`, plus the loaders of a records answer; a container draws its children in order; a repeat draws its one child once per item with that item; while a promise is pending the component gets its own loading state (`status: 'loading'` for `report-panel`, a never-resolving loader for `data-table`, nothing for a chart), and an error its own error state, as today's screens do.

The adapters per type: `stat-card`, the charts and `report-panel`: props as they are after path replacement. `data-table`: `{label, columns: src.entity.columns, load: src.load, pageSize, selectable, tools, reveal: src.revealSlot}`. `list-detail`: `{entity: src.entity, load, loadRow, loadHistory, reveal, loadValue, run, link, pageSize: props.pageSize ?? src.pageSize, idPrefix, openKey}`. `entity-form`: `{entity: src.entity, run: src.run, idPrefix, ...(src.row ? {id, version, value, title} : {})}`. `view-stack`, `view-grid`: `{gap, direction | min, children}`.

`galleryReads` is the gallery's provider: `records({from: 'daftar.browse', where: {table: 'sales'}})` returns `SALES` (`patterns/fixtures.ts`), `case` returns `CASES`; `daftar.row` `sales-form` returns `{entity: SALES_ENTITY, run: FORM_SALES_NEW.run}`, `case-form` key `1` returns `FORM_CASE_EDIT` as `{entity, run, row: {id, version, value, title}}`; `leads*` return `{entity: {columns: LEAD_COLUMNS, ..}, load: memoryLoader() | loading | emptyLoader | failing, revealSlot}` (`data/fixtures.ts`); `item` for `bazdid.overview` returns `bazdidItem` of the overview fixture used by the stat cards; all synchronous (Y13).

- [x] **Step 1: Write the failing tests** (`ViewTree.test.ts`, `@testing-library/svelte`, as `Conversation.test.ts` does):
  - `renders each fixture through its registered component`: for every Definition in `e2e/fixtures/views.json`, every fixture under a root renders without throwing, and the rendered HTML equals the HTML of the catalog entry's component rendered with the gallery fixture's props of the same id (`render(E, {props})` against `render(ViewTree, {root, reads: galleryReads})`, `container.innerHTML` compared after both settle).
  - `an unknown type renders nothing and logs`.
  - `a path takes the item's field`: a `stat-card` bound to `bazdid.overview` with `value: '{{item.visitors}}'` and a provider whose item has `visitors: 7` shows «۷».
  - `a repeat draws its child once per item`: a `view-stack` bound to `site.posts` with a `stat-card` child labelled `{{item.title}}` and three items draws three cards, in order.
  - `a pending read shows the component's own loading state` (`report-panel` with `status` `loading`).
  - `apiReads calls the existing routes`: with `fetch` mocked, `item(bazdid.overview, {days: 14})` calls `/v1/bazdid/overview?from=..&to=..`; `records(daftar.browse {table: 't'}).load(q, '')` calls `/v1/daftar/tables/t/rows?...`; `items(site.posts)` calls `/v1/sources/site.posts?...`; no other URL.
- [x] **Step 2: Run and see them fail.** `pnpm -C web/dashboard test -- view`.
- [x] **Step 3: Implement.** `ViewStack` and `ViewGrid` use only kit tokens (`--space-gap-stack`, `--space-gap-inline`; the grid's `card` minimum is Bazdid's `minmax(min(100%, 9.5rem), 1fr)`), logical properties, container-friendly; `lint:styles` and `tokens:check` must pass.
- [x] **Step 4: Run** `pnpm -C web/dashboard check && pnpm -C web/dashboard test && pnpm -C web/dashboard lint:styles && pnpm -C web/dashboard tokens:check`. Expected: pass.
- [x] **Step 5: Commit.** `feat(dashboard): ViewTree, one renderer for a view tree, with its registry, adapters and reads (#670)`.

### Task 7: One catalogue: `CatalogEntry.definition`

**Files:** Modify `web/dashboard/src/lib/components/catalog.ts`, `catalog.test.ts`, `data/{StatCard,DataTable,LineChart,BarChart,DonutChart}.catalog.ts`, `patterns/{ReportPanel,ListDetail,EntityForm}.catalog.ts`; create `web/dashboard/src/lib/view/ViewStack.catalog.ts`, `ViewGrid.catalog.ts` (component `ViewTreeFixture`, fixtures `{ id, label, props: { node } }` with the Definition fixture's node, so gallery and tree are one drawing, Y4). The glob in `catalog.ts` (`./**/*.catalog.ts`) does not reach `src/lib/view/`: widen it to also import `../view/*.catalog.ts` (a second `import.meta.glob` merged into `CATALOG`).

- [x] **Step 1: The fixture printer, then the failing tests.** First a throwaway vitest (not committed) that prints, for each of the eight entries, `JSON.stringify` of every fixture's props without function values and without the props the read supplies; paste those into the Definition files of Task 5 if they differ (they were written from it). Then in `catalog.test.ts`:
  - `every view definition has one catalog entry and a renderer`: for every view in `e2e/fixtures/views.json` exactly one entry has `definition === view.type`, `VIEWS[view.type]` exists, and the entry's id equals the type; every entry with `definition` names a view; an entry has `props` or `definition`, never both and never neither.
  - `each view fixture equals its gallery fixture`: for every entry with `definition`, the Definition's fixture ids equal the entry's fixture ids in order, and each fixture node's props deep-equal the gallery fixture's props without functions, snippets and read-supplied props (the list per type is the adapter's).
  - The existing two kit tests stay as they are (`ViewTreeFixture` is not a kit export).
- [x] **Step 2: Run and see them fail.** `pnpm -C web/dashboard test -- catalog`.
- [x] **Step 3: Implement.** `definition?: string` and `props?: PropDoc[]` in `CatalogEntry` (doc comment: a composable entry points at its Definition, whose schema replaces the prose; U10); each of the eight files gains `definition: '<id>'` and loses `props` (nothing else; `version` is not bumped: nothing visible or behavioural changes); the two new entries (`kind: 'pattern'`, `surface: 'dashboard'`, version `1.0.0`, Persian titles «پشتهٔ نما» and «شبکهٔ نما», `phone`, `motion`, `reads` of their tokens, `permissions: []`).
- [x] **Step 4: Run** `pnpm -C web/dashboard check && pnpm -C web/dashboard test`. Expected: pass.
- [x] **Step 5: Commit.** `feat(dashboard): composable catalog entries point at their view Definition (#670)`.

### Task 8: U9: `describeRecord` and the schema in every `EntityDescription`

**Files:** Modify `web/dashboard/src/lib/components/patterns/types.ts` (`schema: ObjectSchema` required; `fields?` documented as the kit-control override, Y10), `EntityForm.svelte` (the four branches at lines 69, 136, 146 and 227 test `entity.fields` first, then `entity.schema`), `patterns/fixtures.ts` (`schemaOf(fields)`: text and textarea as `string`, number and rial as `integer` with `minimum: 1`, date as `string` with `x-widget: date`, select as `string` with `enum` and `x-labels`, boolean as `boolean`; every field's `x-label`; `required`; `x-order`; `SALES_ENTITY` and `CASE_ENTITY` gain `schema: schemaOf(fields)`), `patterns/patterns.test.ts`, `web/dashboard/src/lib/types.ts` (`RecordDefinition { kind: 'record'; type; version; label; hint; description; icon?; group?; schema: ObjectSchema; label_plural; title_field }` and `export type EntityInfo = RecordDefinition`; the mock in `e2e/fixtures.ts` stays valid because tests use only the fields it holds), `routes/daftar/describe.ts` (`describeRecord(def?, table?)`; `describeTable` removed, its one caller moved), `routes/daftar/t/[table]/+page.svelte` (`describeRecord(info, table)`), `routes/e/[type]/[id]/+page.svelte` (`{ ...describeRecord(info), commands: { create: 'create', update: 'update', delete: 'delete' } }`: its `run` still maps those three names), `routes/daftar/daftar.test.ts`.

- [x] **Step 1: Write the failing tests:**
  - `daftar.test.ts: describeRecord takes the schema of the Definition`: a record Definition (the shape `/v1/modules` serves) and its editable table give `schema === def.schema`, `labelPlural === def.label_plural`, `titleColumn` `data.<title_field>`, commands `<type>.create|update|delete`, `fields` undefined; the four existing "Daftar table screen" tests pass unchanged.
  - `daftar.test.ts: describeRecord of a table without a record offers no command`: an engine table gives a schema with one `string`, `number` or `boolean` property per column (`x-label` the column's label), `commands` `{}`.
  - `patterns.test.ts: a description with fields draws kit controls even with a schema`: `EntityForm` with `SALES_ENTITY` (now with both) renders the rial control (`NumberField` with the rial unit) and no `SchemaForm`; with `{...SALES_ENTITY, fields: undefined}` it renders `SchemaForm`.
  - `patterns.test.ts: the fixtures' schema names their fields in order`: `Object.keys(schema.properties)` equals `fields.map(f => f.name)`; `x-order` the same; `check`-style: every `x-` key in the schema is one the kernel knows (the list in `types.ts`).
- [x] **Step 2: Run and see them fail.** `pnpm -C web/dashboard test -- daftar patterns`.
- [x] **Step 3: Implement.**
- [x] **Step 4: Run** `pnpm -C web/dashboard check && pnpm -C web/dashboard test && pnpm -C web/dashboard lint:styles`, then `cargo test -p karb-core --test definition the_dashboard_names_no_keyword` (it reads `types.ts`). Then the dashboard e2e under the lock **without** `--update-snapshots`: `patterns.spec.ts` (16), `catalog.spec.ts` for `entity-form` and `list-detail`, `content.spec.ts` (the Daftar baselines) and the `/e/` editor screens pass untouched. `git status` shows no PNG changed.
- [x] **Step 5: Commit.** `feat(dashboard): every entity description carries its record's schema; describeRecord (#670)`.

### Task 9: The gallery's tree mode and the comparison

**Files:** Modify `web/dashboard/src/routes/dev-kit/catalog/[id]/+page.svelte`, `web/dashboard/src/lib/messages/kit.ts`, `messages/en/kit.ts`, `web/dashboard/e2e/fixtures.ts`, `web/dashboard/e2e/catalog.spec.ts`; new baselines `web/dashboard/e2e/__screenshots__/catalog.spec.ts/view-{stack,grid}-{360,1280}-{light,dark}.png`.

The page: `const mode = $derived(page.url.searchParams.get('view'))` (`tree`, `compare` or none). When the entry has `definition`, the page loads `views()` once; the facts `<details>` gains, after `permissions`, a `definition` row with the Definition's fields (name, type, required, `x-fact`) in place of the prose `props` row, and two links «درخت» (`?view=tree`) and «کنار هم» (`?view=compare`) (wording in `KIT`). In `tree` mode each fixture section draws `<ViewTree root={{ id: '', type: 'view', children: [fixture.node] }} reads={galleryReads} />` in place of `<E {...f.props} />`, with the same `<section>`, heading and `data-fixture`; the sections render only once the Definitions are loaded. In `compare` mode each section holds a two-column grid, the gallery drawing then the tree drawing (founder only; no test screenshots it). Without `view`, the page is today's, byte for byte in what it draws (the `<details>` is closed).

- [x] **Step 1: Write the tests** (`catalog.spec.ts`):
  - `ENTRIES` gains `view-grid` and `view-stack` (sorted), so `the catalog index lists every entry` and the per-entry screenshot and axe tests cover them.
  - `const TREE = ['bar-chart', 'data-table', 'donut-chart', 'entity-form', 'line-chart', 'list-detail', 'report-panel', 'stat-card']`; for each, each size and mode: `tree: ${id} ${size.width} ${mode}`: open `/dev-kit/catalog/${id}?view=tree`, wait for the first `[data-fixture]`, `settle`, `toHaveScreenshot(\`${id}-${size.width}-${mode}.png\`, { fullPage: true })` (today's baseline, Y16); and `axe: tree ${id} ${mode}` clean.
  - In `e2e/fixtures.ts`, the mocked `API` answers `GET /v1/views` with `e2e/fixtures/views.json`.
- [x] **Step 2: Run under the lock, see the tree tests fail** (the mode does not exist yet): `... bash web/dashboard/scripts/e2e-docker.sh catalog.spec.ts ...` (`pnpm e2e:docker`; `pnpm e2e:update` adds `--update-snapshots`).
- [x] **Step 3: Implement** the page, the messages, the mock.
- [x] **Step 4: Run under the lock.** First the whole dashboard e2e **without** `--update-snapshots`: everything passes except the eight missing `view-stack` and `view-grid` baselines. Then make exactly those eight with `--update-snapshots` limited to `-g 'view-(stack|grid) '` in the CI image (`pnpm e2e:update` with the grep), open all eight PNGs and look (two cards in a stack, four in a grid, both modes, both widths, RTL, no clipping), and run the whole suite once more without the flag: all pass. `git status`: eight new PNGs, no changed PNG.
- [x] **Step 5: The founder's look** (local, not committed, not a gate): a throwaway Playwright script under the scratch directory that opens `/dev-kit/catalog/<id>?view=compare` at 1280 light for the eight composable entries and screenshots each whole page into `/Users/bm/svelte-rust-stack/.claude-drafts/ui-program/views/<id>-compare.png`; open each and confirm both columns match; name the paths in the pull request and the report.
- [x] **Step 6: Commit.** `feat(dashboard): the gallery draws each composable entry from its Definition through ViewTree, equal to today's baselines (#670)`.

### Task 10: Records and the draft pull request

- [x] **Step 1: ADR.** `docs/adr/0044-views.md` (0043 is motion; confirm 0044 is free on `origin/dev` and on every open stack branch with `git ls-tree --name-only origin/<branch> docs/adr/`) and its line in `docs/adr/README.md`: context (U9, U10, RFC §5.10, FD-27, the generative-UI lessons), the decision (`Kind::View`, `x-fact`, the registry with install and remove, `check_view` by writer, `TreeRules`, the reads as names for existing routes, Y1 to Y16 in short), what is checked, the back-out, what waits (6b-2 screens, 6b-3 the assistant, `ModuleBuilder::view`, `bazdid.report`, the rial keyword).
- [x] **Step 2: `KERNEL.md`.** A new Proposed row: `| View | A dashboard view is a Definition of kind view; a view tree is a Node tree under a root of type view, checked by check_view by writer (person, assistant) and edited by the page's operations through TreeRules; its facts come only from declared reads at render time ([ADR 0044](docs/adr/0044-views.md), #670) | the gallery's tree mode (stage 6b-1); next: the Bazdid overview and Daftar table screens (6b-2), the assistant's answers (6b-3) | <the day it merges + 60 days> |`; the Definition row's consumers gain "dashboard views (stage 6b-1)"; the Node row gains "a view tree (stage 6b-1)".
- [x] **Step 3: The limit.** A = `find crates/core/src -name '*.rs' | xargs cat | wc -l`; `CORE_LINE_BUDGET` equals A + 5 (L + (A − B), the slack of 5 that 6a left); `cargo test -p karb-core --test architecture`.
- [x] **Step 4: The Dockerfile rule.** `git diff origin/feat/ui-motion -- crates themes packs | grep -E 'include_str!|include_bytes!|#\[folder'`: expected only the ten `include_str!("views/<type>.json")` lines, all under `crates/` (copied by `COPY crates ./crates`); `git diff --name-only origin/feat/ui-motion -- '*build.rs'`: nothing; `grep -rn "crates/" web/dashboard/src`: no import of a file outside `web/dashboard/` (the dashboard stage copies only `web/dashboard/`); `cargo test -p karb-server --test docker_embeds`. Say so in the pull request.
- [ ] **Step 5: The whole set once.** `cargo fmt --all --check`; `cargo clippy --all-targets --locked -- -D warnings`; `cargo clippy -p karb-server --all-targets --locked --no-default-features -- -D warnings`; `cargo test -p karb-core --locked && cargo test -p karb-module-blocks --locked && cargo test -p karb-server --locked --no-fail-fast`; `pnpm -C web/dashboard check && pnpm -C web/dashboard test && pnpm -C web/dashboard lint:styles && pnpm -C web/dashboard tokens:check`; both Docker e2e suites under the lock, no `--update-snapshots`. If the disk is under 60 GB, run the named binaries of Tasks 1 to 9 only and say which were left to CI.
- [ ] **Step 6: Push and open the draft.** `git push -u origin feat/ui-views`; `gh pr create --draft --base dev --head feat/ui-views --title "feat(core): one catalogue for the public site and the dashboard, views as Definitions (UI primitives stage 6b-1) (#670)" --body-file <file under .claude-drafts/>`. The body follows `.github/pull_request_template.md`: what and why (U9, U10; Y1 to Y16), `Part of #670`, the box (engine: `Kind::View`, `x-fact`, the registry, `check_view`, `TreeRules`; customer space: none; dashboard: `ViewTree`, the catalog, `describeRecord`, the gallery's tree mode), how it was checked (each run and its result; B, A, L; that no golden, schema fixture or screenshot moved; the eight new baselines and what was seen; the compare screenshots' paths; the Dockerfile grep; Task 0's differences), that it stacks on #727 (motion as data) whose commits show until it merges, and that it needs the `core-change` label. Report the number with a description in parentheses.

---

## Proof that nothing visible changes

**Must stay byte for byte (no refresh at any commit):**

- Public pages and their CSS: every file under `crates/server/tests/fixtures/golden/` (the list in Global Constraints) and `crates/core/tests/fixtures/derived_css.txt`. 6b-1 touches no template, no `public.rs` path and no style code; `GET /v1/sources/{name}` reuses `source::read` without changing it.
- Schemas: `crates/core/tests/fixtures/schemas.json` (the page and theme schemas carry no `x-fact` and no view), `catalogue.json` and `layout_catalogue.json` (the block Definitions: `Definition` gains no field, `Kind` only a variant), `web/dashboard/e2e/fixtures/settings.json`, `preview.json`, `web/dashboard/src/lib/messages/field-codes.json` (no visitor code is added).
- The operations: `crates/core/tests/fixtures/page_ops.json` and its three tests; every page error answer (Task 2).
- Screens: all 164 PNGs of `catalog.spec.ts`, the 16 of `patterns.spec.ts`, the 14 of `bazdid.spec.ts`, and every other PNG under `web/dashboard/e2e/__screenshots__/` and `web/dashboard/e2e-site/__screenshots__/`. The catalog entry pages draw the same: the new links and the Definition's fields sit inside the closed facts, and no entry's `version` (shown in the facts summary) is bumped.

**Expected to move, each named, with why:**

| File | Change | Why |
|---|---|---|
| `crates/core/tests/definition.rs` | `VOCABULARY.len()` 23 to 24 | The new keyword `x-fact` |
| `crates/core/tests/architecture.rs` | `CORE_LINE_BUDGET` | Each kernel commit, by its measured lines |
| `web/dashboard/e2e/catalog.spec.ts` | `ENTRIES` + `view-grid`, `view-stack` | Two new catalog entries (Y4) |
| `web/dashboard/e2e/__screenshots__/catalog.spec.ts/view-*.png` | 8 created | Their baselines, made in the CI image and opened |
| `web/dashboard/e2e/fixtures/views.json` | created | The generated copy of `GET /v1/views` (Y5) |

No existing fixture is refreshed.

## Back-out

Revert the pull request. Nothing is stored: no migration, no row, no setting; the view registry lives in memory and is filled at boot. After the revert the gallery has no tree mode and the two layout entries disappear with their baselines; `describeTable` returns with the revert. 6b-2 and 6b-3 depend on this part and are reverted first if they have merged.

## The kernel line estimate

| Task | Kernel lines (estimate) | Where |
|---|---|---|
| 1 Vocabulary | +2 | `definition.rs` |
| 2 `TreeRules` | about +45 | `change.rs` +33, `node.rs` +12 |
| 3 Registry | about +150 | `view.rs`, `lib.rs` +1 |
| 4 `check_view`, rules, apply | about +190 | `view.rs` |
| 5 to 9 | 0 | server about +250 (`views.rs` 60, `api/views.rs` 110, wiring 5, tests separate), ten JSON files about 900 lines of data, dashboard about +700 |
| **6b-1** | **about +390** (expect +280 to +520) | The index said about +300 |

The end state of the limit: `CORE_LINE_BUDGET` = A + 5, where A is the count measured in Task 10 (expected about 32,555; limit about 32,560).

**Why the kernel part is in the kernel.** The assistant that will write view trees lives in the kernel (`crates/core/src/agent/turn.rs`) until AI stage 6, and the check of what it writes must be where it runs; `check_view` shares `Node`, `ExprPath`, the public sources and the operations with the page, which are kernel. The Definitions themselves, the routes and the renderer live outside it.

## What is not hidden

- No screen anyone uses draws from a tree yet: the founder sees the format in the gallery's tree mode and the compare screenshots; screens follow in 6b-2.
- U9 is met for the description (every `EntityDescription` carries its record's schema), not for the drawing: the gallery's businesses still draw kit controls through `fields`, because the rial field has no schema keyword (Y10).
- The view Definitions are hand-written beside the Svelte components; two vitests keep them in step with the catalog and the gallery fixtures, but a component's new prop still needs its Definition edited.
- A path in a fact prop is checked for its read's declared field name, not for its type: a field that holds the wrong kind of value shows the component's own fallback at render time.
- `bazdid.report` and a repeat over Daftar rows wait (Y8); the assistant cannot yet use any of this (6b-3).
- `GET /v1/sources/{name}` lets a signed-in person read a public source from the dashboard; it is data any visitor already sees on the site.

## Where the index and the code disagreed (the code wins)

1. **"The eleven Definitions of X6"** (index, files of 6b-1). X6 names ten types; this plan writes ten (Y3).
2. **`ViewAccepts::Views` "(view-stack, view-grid, report-panel's slot)"** (index sketch). `ReportPanel.catalog.ts` has `slots: []` and the component takes data only; `report-panel` is a leaf.
3. **"`apply_tree` already takes `accepts` and `style_allowed`; its third gate (`check_new` asks `may_bind`, `acts_of` and `is_instance`)".** The page answers are wider: `check_new` also asks `piece` (the version), `apply_one` asks `is_container` (unwrap, wrap), `may_bind` and `acts_of` again (bind, on), `is_piece`, `has_template`, `piece` and `expand::detached` (pin, detach), the `PAGE`/`SECTION` variant rule, and `apply_tree` ends with `check_limits` on fixed constants. `TreeRules` carries all of them (Task 2). The brief calls this X13; in the index X13 is the assistant's op-by-id message shape, which this serves.
4. **`module.rs` (`ModuleBuilder::view`, "the boot install and the check that a view's `reads` exists")** and **"exported through `crates/core/src/sdk.rs`".** No module has a view; the server installs them and `view::register` checks the read (Y1, Y15).
5. **"`describeRecord` if it exists".** It does not: `routes/daftar/describe.ts` has `describeTable(t, info?)`, and `info` (`EntityInfo`) is already a record Definition from `/v1/modules` (`module.rs: list` serves `definition().to_json()` plus `label_plural`, `title_field`).
6. **X7 ("`schema` required; `fieldsOf(schema)`; `FieldKind` leaves the public type").** `fieldsOf` cannot produce the rial kind; Daftar's engine tables have no record Definition; `EntityForm` prefers `schema` today, so adding a schema to the fixtures would redraw them (Y10).
7. **"A «درخت» tab".** The entry page is screenshotted whole; a visible tab would move all 164 baselines of `catalog.spec.ts` (Y6).
8. **"The tree tab of each composable entry equals its gallery fixture (same screenshot name, no new baseline)".** True for the eight; the two layout entries need eight new baselines, and `the catalog index lists every entry` reads a hard-coded `ENTRIES` list (41) that grows by two.
9. **X11's four dashboard reads, with `bazdid.report`.** There is no such route; the reports are six routes with six row shapes (Y8).
10. **`ViewDecl.type_` "`[a-z][a-z0-9-]{1,39}`, never a block type".** That shape allows `button`, a block type (`crates/modules/blocks/src/layout.rs:136`) and a catalog id (Y2).
11. **The Dockerfile note covers the server only.** The dashboard stage copies only `web/dashboard/` (`deploy/Dockerfile` lines 9 to 19), so the dashboard cannot import `crates/server/src/views/*.json` (Y5).
12. **The index's `ReadDecl.route` and `permission` as bare names.** Daftar's entity tables also need `<type>:read`, enforced by the route (`api/daftar.rs` header); the permission is recorded in words and the route keeps enforcing it.

## How this plan was checked

Read on `feat/ui-motion` (`fcde9bdc`), reading and `grep` only, nothing compiled: `crates/core/src/definition.rs` (all: `On`, `ValueKind`, `VOCABULARY` 23, `WIDGETS`, `check_schema`, `ensure_schema`, `Kind`, `SlotDecl`, `VariantInfo`, `Definition`), `site/change.rs` (all: `ChangeOp`, `KINDS` 12, `ApplyRules`, `gate`, `check_new`, `apply_one`, `apply_tree`, `edit`, `apply_with`, `ops_schema`), `site/node.rs` (`Node`, `Style` with 18 keys, `SECTION_STYLE`, `BLOCK_STYLE`, `MOTION_STYLE`, `STYLE_KEYS`, `page_accepts`, `style_allowed`, `style_schema`, `STYLE_LABELS`, `check_limits`, `check_nesting`, `MAX_*`), `site/blocks.rs` (`Owner`, `Catalogue`, `KERNEL_TYPES`, `check_base_block`, `install`, `uninstall`, `remove_module_blocks`, `check_module_block`), `site/composition.rs` (`PieceDef::definition`, `LIB_PREFIX`, `install`), `site/source.rs` (all of `register`, `remove`, `source`, `sources_json`, `Bind`, `bind_errors`, `REPEATS`, `repeat_errors`, `binding_of`, `read`, `check_binds`), `site/action.rs` (`Root`, `ROOTS`, `ExprPath::parse`), `site/mod.rs`, `entity/mod.rs: EntityDef::definition, is_identifier`, `module.rs` (`ModuleBuilder`, `build`, `list`), `sdk.rs`, `lib.rs`; `crates/core/tests/page_change.rs` (helpers, the shared case tests, the `apply_tree` calls at 181 and 800), `layout.rs` (574), `node.rs` (limits), `definition.rs` (the 23 count, the dashboard keyword test), `architecture.rs` (`CORE_LINE_BUDGET` 32,169; f21's terms); the kernel count 32,164; `crates/modules/blocks/src` (block type names); `crates/server/src/app.rs: build_parts` (source registration, module build), `api/mod.rs` (`GROUPS`), `api/bazdid.rs` (routes, `RangeQuery`, signed-in only), `api/daftar.rs` (routes and permissions), `public.rs` (the bound read, `SOURCE_READ_LIMIT`); `crates/server/tests/bot_api.rs` (`v1_routes`, `bot_token_works_only_on_chat`), `field_messages.rs`, `vocabulary.rs`, `docker_embeds.rs`; `deploy/Dockerfile`; `docs/adr/` (0043 the last on this branch); `KERNEL.md` (Proposed table, Definition, Node, Binding, Scale rows). The dashboard: `components/catalog.ts`, `catalog.test.ts`, `catalogSnippets.svelte.ts`, all 41 `*.catalog.ts` ids, `data/{StatCard,LineChart,BarChart,DonutChart,DataTable}.catalog.ts`, `patterns/{ListDetail,EntityForm,ReportPanel}.catalog.ts`, `patterns/types.ts`, `patterns/fixtures.ts`, `EntityForm.svelte` (the `schema` branches), `ListDetail.svelte` (no use of `schema` or `fields`), `routes/daftar/describe.ts`, `daftar/t/[table]/+page.svelte`, `daftar/daftar.test.ts` (test names), `routes/e/[type]/[id]/+page.svelte` (its description and command names), `routes/bazdid/+page.svelte` (one `overview` read, the totals grid), `lib/api/bazdid.ts` (`Overview`, `Report`), `lib/types.ts` (`EntityInfo`), `routes/dev-kit/catalog/[id]/+page.svelte` (the closed facts, the fixture sections), `e2e/catalog.spec.ts` (`ENTRIES`, names), `e2e/fixtures.ts` (the mocked API), `e2e/gallery.spec.ts`, `playwright.config.ts` (`snapshotPathTemplate`), `vite.config.ts` (vitest in jsdom), the baseline counts (`catalog.spec.ts` 164, `patterns.spec.ts` 16, `bazdid.spec.ts` 14), `messages/` file list. `gh pr view 727`: open draft into `dev`.
