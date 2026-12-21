# UI Primitives Stage 5c: Compositions (Reusable Pieces), Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** A part of a page, or a whole page, is built once and used many times. A **piece** (a composition) is a Definition version whose variants carry a body: a node tree with paths into the piece's own props (`{{props.title}}`), named slots where each use puts its own blocks, and repeats over a list prop or a stage 4 public source (`{{item.name}}`). A piece version is stored once and never edited. A page places a piece as a **linked** instance, fixed to a version, or **detaches** it into plain nodes it owns. A new version reaches pages only through one changeset that pins every linked use to it, previewed page by page and approved by the owner; packs and modules never move a pin. A whole page can be saved as a template and copied into a new page. The editor and the assistant use the same operations (`pin`, `detach`, and `add` with a version). Every page stored today renders byte for byte as before, proved by the existing goldens without a refresh.

**Architecture:** A piece is never a way around a rule of the earlier stages. One function, `composition::check_body`, checks a piece by expanding every variant with every fixture and running the page's own `Page::check` on the result; `composition::check_instance` does the same for each placed instance with its real props; limits are counted on the expanded page with every repeat at its worst case. The same functions run when a piece is saved (`composition.save`, the generic `composition.create`), installed by a pack, proposed by the assistant (the changeset replays `composition.save` and `page.change` through the same pure functions, with draft pieces visible through a scoped overlay) and placed. Pieces live in a kernel entity `composition` of the site module (table `site_composition`, one row per type and version) and in a process-wide registry loaded from it, beside the block table and not inside it (the block table holds `&'static` definitions with templates; a piece has owned strings and bodies). The server expands instances before it renders, before a form post finds its block and before a booking finds its block; a source repeat is read with the page's other bound data and unrolled at render, so facts (a price, a stock count) reach a repeated piece only through Binding.

**Tech Stack:** Rust 2024, schemars 1, serde_json (no `preserve_order`), jsonschema, minijinja; SvelteKit 2 with Svelte 5 runes, vitest, Playwright. No new dependency.

**Spec:** the stage 5 index `docs/superpowers/plans/2026-12-21-ui-primitives-stage5.md` (Part 5c, decisions L6 to L9, L11, L12, L14, the seven safety points, "Contracts and their tests"); the 5b plan beside it (its task shape and what 5b built: `BlockDef.layout`, `Accepts`, `render_node`, `ApplyRules`, `apply_with`, the gate, the outline and the page journal); the page-model RFC `docs/superpowers/specs/2026-12-20-page-model-layout-as-data-rfc.md` (§5.7 compositions, §5.10 one change model); ADR 0033 (Node), 0034 (Change), 0036 (Binding), 0037 (catalogue out), 0038 (layout); the generative-UI lessons in `.claude-drafts/ui-program/STATE.md` ("Decisions as they stand", agent Q).
**Status:** part of the program the founder approved on 2026-12-20 ("go till the end"); the decisions below are this plan's defaults and wait for his eye. **Issue:** #670 (UI primitives program).
**Code read:** `/Users/bm/svelte-rust-stack/.worktrees/ui-stage5b-edit` at `a00f8e13` (branch `feat/ui-layout-edit`: everything up to part 5b-2; kernel 30,063 lines against a limit of 30,068). Reading and `grep` only; nothing compiled.

## The pull requests

| Part | Branch | Base | What it does | Behaviour |
|---|---|---|---|---|
| 5c-1 Pieces on the page | `feat/ui-compositions` | the branch of part 5b-2 (`feat/ui-layout-edit`) | The piece format; the `composition` entity and its commands; the registry; paths, slots and repeats; the checks after expansion; `pin` and `detach`; expansion in the renderer, the form path and the booking path; repeats over a public source; packs that carry pieces; `karb pages detach-all`; the site e2e in right-to-left at 360 px | New only for a page that places a piece (through the API, a pack's page or `page.change`); nothing changes for any other page |
| 5c-2 Using pieces | `feat/ui-compositions-edit` | `feat/ui-compositions` | `composition.save` in changesets; adopt as one previewed changeset; the assistant; the editor's piece picker, instance card, slot filling, "save as piece", pin and detach, "update available", page templates; the changeset card; the dashboard e2e | New only on a site whose page builder switch is on; with it off the editor is what it is today |

Decision P1 says why two. Each is a kernel pull request with the founder's `core-change` label, opened as a draft, marked ready in the order of kernel pull requests (U12) or when the founder says so.

## Global Constraints

- Kernel changes need the founder's `core-change` label; never add it. **Never merge, never update a branch from `dev`, never run `gh pr update-branch`;** only the session `release-agent` merges. If `feat/ui-layout-edit` moves, report it; do not rebase a pushed branch.
- Issue and pull request comments and edits only through `~/.local/share/karbaft-ops/gh-karbaft` (`pr-comment`, `pr-edit`, `pr-ready`; body files under the scratch directory or `.claude-drafts/`).
- The kernel line limit (`CORE_LINE_BUDGET` in `crates/core/tests/architecture.rs`, 30,068 on the base) moves in each commit by exactly what that commit adds to `crates/core/src` (count before and after with `find crates/core/src -name '*.rs' | xargs cat | wc -l`), with both counts in the commit message and the pull request.
- **Behaviour does not change for any page stored today.** At every commit, without `UPDATE_GOLDEN` or `UPDATE_FIXTURES`, these pass with their files untouched: `crates/server/tests/fixtures/golden/home.html`, `page.html`, `not_found.html` (`language_public.rs: persian_site_renders_unchanged`); `every_block.html`, `packs.txt`, `pack_fields.txt` (`page_snapshots.rs`); `looks.txt`, `type_pairs.txt`, `choices.txt` (`scale_snapshots.rs`); `bound_blocks.txt`, `form_outcomes.txt` (`binding_snapshots.rs`); `catalogue.json`, `block_errors.txt`, `layout_catalogue.json`, `layout_block_errors.txt` (`catalogue_snapshots.rs`); `crates/core/tests/fixtures/derived_css.txt`; `web/dashboard/src/lib/messages/field-codes.json`; `web/dashboard/e2e/fixtures/preview.json`, `settings.json`. A diff in any file above is a bug to fix. `Definition.slots` changes type (P5) but an empty list still serializes as `[]`, and `VariantInfo.body` is skipped when absent, so `catalogue.json` and `layout_catalogue.json` keep their bytes: that is checked in Task 1, not assumed.
- **Named refreshes, each with its diff read and pasted into the pull request:** `crates/core/tests/fixtures/schemas.json` (the page half gains `Block.version`; Task 11; the theme half must not change); `crates/core/tests/fixtures/page_ops.json` (gains `pin`, `detach`, a `pieces` list and the new cases; Tasks 6); `crates/core/tests/definition.rs: every_keyword_is_listed_once_and_starts_with_x` (22 to 23 keywords, Task 14, the assertion named in the commit).
- **Stored data stays valid.** No row is rewritten in place. `version` on a block, `slot` nodes, a container's source `bind`, the `composition` rows and a pack's `compositions` appear only when an owner, a pack, the API or the assistant writes them.
- **Rungs 1 and 2 only.** A piece body holds the same node envelope a page holds: steps, never raw values, raw CSS or raw HTML. A path replaces a whole value and is never spliced into text (no expression language: the generative-UI research's "refuse" list). No piece adds a `<script>`.
- **The Dockerfile rule** (`deploy/Dockerfile`, CI does not build the image): any file read outside `crates/`, `themes/` or `packs/` (`include_str!`, `include_bytes!`, `build.rs`) needs its `COPY`. This plan reads none: piece fixtures for tests sit under `crates/*/tests/fixtures/`. Task 11 and Task 18 grep for new `include_str!`/`include_bytes!` and say so in the pull request. (On this base the Dockerfile has no `COPY design ./design`; `dev` has it since #708, the Dockerfile fix; the branch gets it when its stack meets `dev`.)
- Local runs: named test binaries only; `export CARGO_BUILD_JOBS=3`; the shared `export CARGO_TARGET_DIR=/Users/bm/.cache/karbaft-ui-stages-target` (the agent's alone while it builds); `df -h /` before a cold build (not under 60 GB free; then take the dashboard-only steps and say so); `pnpm -C web/dashboard install --frozen-lockfile && pnpm -C web/dashboard build` before any `karb-server` test in a new worktree. Docker e2e only under the standing lock, as one shell command: `until mkdir ~/.local/share/karbaft-ops/e2e.lock 2>/dev/null; do sleep 20; done; trap 'rmdir ~/.local/share/karbaft-ops/e2e.lock' EXIT; <command>; rmdir ~/.local/share/karbaft-ops/e2e.lock`.
- zsh is the shell: quote globs (`'docs/adr/003*'`), use absolute paths. Plain English in code comments and documents, no em dashes. Dashboard wording in `web/dashboard/src/lib/messages/*.ts` with its English counterpart under `messages/en/`. `pnpm`, never `npm`. Test passwords are made at run time (CodeQL).
- Every e2e test of the page editor presses «فرم» first (the editor opens on the conversation since #654, conversation-first page editing).

## Review Focus

1. **A piece is no way around a rule** (safety points 1 to 3): every node of every expansion passes `Page::check` exactly as a node placed on the page would; one check function is called on every path that writes a piece or an instance (save, generic create, pack install, assistant proposal, placement, pin); `composition_paths_are_the_only_writers_of_pieces` lists them.
2. **The limits hold after expansion**, with each repeat counted at its worst case; a piece that contains itself, directly or through another, is refused.
3. **A linked piece never changes a live page silently** (safety point 4): saving a version moves no pin; adopt is one changeset with a preview of every affected page; a pack upgrade never moves a pin; a used version cannot be removed.
4. **Facts come through Binding:** in a source repeat, what an item shows comes only from the source's declared fields at render time; nothing the assistant writes becomes an item.
5. **Today's pages are untouched** (Global Constraints) and with the page builder switch off the editor's DOM is today's.

## Decisions this part takes (defaults, for the founder's eye)

The first option is the default. Each was taken on the code as it stands on `feat/ui-layout-edit`.

| # | Question | Default | Other option(s) | Why the default |
|---|---|---|---|---|
| P1 | One pull request or two | **(a)** Two: 5c-1 puts pieces on the page (format, library, checks, expansion, render, `pin`, `detach`, repeats, packs, back-out); 5c-2 makes them usable (changeset simulation, adopt, assistant, editor) | (b) One | The pattern of 2a/2b, 3a/3b, 4a/4b, 5b-1/5b-2: each reviewable in one sitting, the kernel limit moves in two measured steps, and 5c-1 alone already lets a pack, the API or `page.change` place pieces. The cost: until 5c-2 lands there is no adopt flow (a person can still `pin` one use at a time) and the assistant does not know pieces |
| P2 | Where a site's pieces are stored | **(a)** A kernel entity `composition` in the site module (`m.entity::<Composition>()`, table `site_composition`), one row per (type, version). `composition.save` and `composition.remove` (both `page:write`, `Autonomy::Ask`) are the commands the editor and the assistant use. The generic commands that `ModuleBuilder::entity` always generates (`crates/core/src/module.rs`, `crud_commands` at boot) stay, made safe by the entity's hooks: `Entity::check` runs the same piece checks, `on_created` refuses a taken (type, version) and a version that is not the next one, `on_updated` always refuses (`a piece version is never edited`), `on_deleted` refuses while any page or piece pins the version | (b) A plain kernel table with its own migration and no generic commands. (c) The commands as the only writers, with every hook refusing always | (a) keeps L8 (rows give the event log, the list API `GET /v1/entities/composition` the editor reads, and the vocabulary check for free) and needs no migration. The hooks are the precedent of the redirects module (`crates/modules/redirects/src/lib.rs`: `on_created`/`on_updated` refuse a loop). Its cost, said plainly: a refusal from a hook reaches the caller as a plain error, not a field error; the editor and the assistant never take that path |
| P3 | Where the kernel looks a piece up | **(a)** Its own process-wide registry in `crates/core/src/site/composition.rs`, keyed by (type, version), filled from the table at boot (`library::load`) and after every committed write of the composition commands, the changeset approval and `karb pack apply` (each calls `library::sync`, which re-reads the table: a site has few pieces) | (b) Leak pieces into the block table (`blocks.rs: TABLE`) | `BlockDef` is `&'static` with `&'static str` fields and a template per variant; a piece has owned strings and a body per variant and needs a version in every lookup. A row made through the generic `composition.create` enters the registry at the next sync (any composition command, or boot); until then a page that places it is refused with `composition.unknown`, a safe failure |
| P4 | How a draft piece is visible to the checks before it is saved (the assistant proposes a piece and its placement in one changeset) | **(a)** A scoped overlay: `composition::with_drafts(&[PieceDef], || ...)` sets a thread-local list that every registry lookup reads first; the changeset's replay and approval wrap their synchronous calls (`apply_with`, `canonical`) in it | (b) Pass the pieces through `apply_with` and `Page::check` | `Page::check` is `Entity::check`, a static `fn(&Value)` called from the entity store's `validate`; it cannot take a parameter. The wrapped calls are synchronous (no `await` inside), so a thread-local is sound; `the_overlay_never_outlives_its_call` proves it is cleared, also on panic |
| P5 | The stored shape | **(a)** As the index: `Block.version` and `Node.version: Option<u32>` (absent on every block stored today, meaning version 1, the template); a piece instance must carry `version` (`composition.version` otherwise) and no other block may (`composition.version`); slot fills are children of type `slot` with props `{"name": ..}`; `slot` joins `KERNEL_TYPES`; `Definition.slots` becomes `Vec<SlotDecl>` and `VariantInfo` gains `body: Option<Value>` (skipped when absent) | (b) Slot fills keyed by name in the instance's props | Children are already walked, checked, translated and moved by every walker at any depth (5b); a fill inside props would be a second tree no walker sees |
| P6 | Ids after expansion | **(a)** A body node's id becomes `<instance id>-<body id>`, and `-<n>` (1-based) per repeated item; slot fills keep their own page ids. Expanded ids are never stored, so they may exceed 40 characters (at most 84, still `[a-z0-9-]`); they must be unique page-wide (`block.duplicate_id` at the instance). `detach` gives each node a free stored id: its body id if free, else `<body id>-<k>`, cut to 40 | (b) Expanded ids limited to 40 | Form posts (`/f/{slug}/{block_id}`) and the per-block style rules key on ids; a predictable prefix keeps two instances of one piece apart without a counter |
| P7 | What a piece's props may be | **(a)** An object schema whose properties are each one of: text (string, `maxLength` at most 2,000, may be `x-translatable`), markdown (`x-widget: markdown`), link (the `HREF` pattern), image (`*_src` with the image pattern and a matching `*_alt`), number, boolean, choice (`enum` with `x-labels`), and list (`type: array`, `maxItems` at most 48, items an object of the kinds above). `check_props_schema` refuses anything else (`composition.prop`) | (b) Any JSON Schema | The editor builds the instance's form from the schema with `SchemaForm` as it does for blocks; a bounded list is what makes "worst case after expansion" a number |
| P8 | The path grammar | **(a)** Stage 4's `ExprPath::parse` with the root `props` added to `ROOTS`; in 5c a path has exactly one segment (`{{props.title}}`, `{{item.price}}`). A string that holds `{{` is exactly one path or is refused (`expr.path`); the path replaces the whole value; a node any of whose paths resolves to absent, null or "" is left out of the expansion (it renders nothing) | (b) Up to four segments | One segment names one prop or one declared field; nested values need a list item's own fields, which the list kind gives. Widening later is one number |
| P9 | How a body is checked | **(a)** By expansion: `check_body` expands every variant with every fixture (at least one, each valid against the props schema) and runs `Page::check` on a one-section page holding the expansion; item paths are checked for grammar and for naming a declared field (of the source, or of the list's item schema), and their values are checked at render, where an item whose block fails its schema is skipped with a warning (never a 500) | (b) Type-check each path against the field it fills, statically | (a) reuses the page's own checks unchanged, so nothing can be forgotten; (b) needs a type system over JSON Schema patterns for a gain only on item values, which the source's declared fields already bound |
| P10 | Repeats (L9) | **(a)** A `stack` or `grid` in a body or on a page may carry `bind` in one of two forms: `{"each": "{{props.<list>}}"}` (only in a body) or `{"from", "where", "limit"}` naming a registered public source (stage 4 rules: declared filters, literal values, limit at most the source's maximum). It holds exactly one child, the item's template (`repeat.child`). No repeat inside a repeat (`repeat.nested`); no `form`, `booking`, block that reads or piece instance inside the template (`repeat.inside`). Worst case: the list's `maxItems` (at definition) or its length (at placement); a source at the binding's limit, else the source's `max_limit`. A source repeat counts as one reading block toward `MAX_BOUND` (8) | (b) A `repeat` node type. (c) Allow nesting | One field, one check, the projection and limits of stage 4 (index L9). Nesting makes `item` ambiguous and multiplies reads; a form per item would post to an id that exists only at render |
| P11 | "Facts in a repeat come from Binding" | **(a)** Enforced by structure for sources: items exist only in the server's read at render, reduced to the source's declared fields, and are never stored, proposed or shown to the assistant; a list prop's items are the owner's own content (props, approved like any edit). The assistant's instruction says: prices, counts and stock are never written as text; bind to a source | (b) Also forbid list props that look like prices | (b) cannot be decided by code (text is text). The test `a_source_repeat_shows_only_what_the_source_returns` proves the structural half; the instruction half is said, not proved |
| P12 | The operations | **(a)** Twelve kinds: `pin {id, version}` and `detach {id}` join the ten; placing a piece is an `add` whose node carries `type`, `version`, `props` and `slot` children | (b) A `place` kind | `add` already checks a new subtree (ids, acceptance, style, bind, on); a piece is one more type it accepts. The index's count ("twelve by the end of 5c") holds |
| P13 | The page builder switch | **(a)** Placing a piece (an `add` whose node or descendants hold an instance) and saving a piece are refused with `layout.off` while the switch is off; `pin`, `detach`, `set`, `style`, `remove` and `move` of a stored instance stay allowed | (b) Pieces work with the switch off | Pieces are part of the page builder an owner opts into (L3); a stored instance must stay editable, pinnable and detachable whatever the switch says (as B13 did for containers) |
| P14 | Adopt (L7) | **(a)** Not a queued command. `library::adopt_ops(conn, type, to)` builds one `page.change` op per page holding a linked use of `type` at another version, each op a `pin` per use; the server route `POST /v1/compositions/{type}/adopt {"to": N}` proposes them as one changeset (summary «به‌روزرسانی "<label>" به نسخهٔ N در M صفحه»), which the card shows page by page with the existing preview route; undo is the same route with the old version. The assistant does the same with its own `page__change` calls. `SIMULATED_COMMANDS` gains `composition.save` only | (b) `composition.adopt` as a simulated command (the index) | The preview of one page per changed page already exists (`/v1/changesets/{id}/preview/{page_id}`, `crates/server/src/api/changesets.rs: preview`), and the card already lists every changed page with its preview link (`ChangesetCard.svelte`); pins are plain `page.change` ops, so the replay, the staleness check and the approval need no new branch |
| P15 | Packs and modules | **(a)** `pack.json` gains `compositions` (pieces) and `layout` (seeds the switch when the group was never saved). `karb pack apply` checks every piece first (`check_body` and `check_cycles` over the pack's batch and the library) and writes nothing if one fails; it installs a (type, version) only when missing; the same (type, version) with a different body is refused ("declared differently"); it writes no page op on an existing page. Module pieces through `sdk::catalogue` wait for 5d, their first consumer | (b) Module pieces in 5c | Kernel surface enters with a consumer (`KERNEL.md`: two consumers to enter); 5d's base crate is the first module to ship pieces and adds the install path with the same `check_body` |
| P16 | A page as a template (L14) | **(a)** A piece of region `page_template` whose body root is a `page` node holding sections; "save page as template" in the editor; "new page from template" builds the new page's doc from the body in the dashboard (`nodeToDoc`) and creates it with `page.create`, so the page is a copy; instances inside it stay linked | (b) A kernel command `page.from_template` | `page.create` already runs `Page::check`; (a) costs no kernel line. A template is never placeable in a section (`composition.region`) |
| P17 | "Save as piece" in the first editor | **(a)** From one selected block or container (not a section): a dialog lists the selection's text, link, image and list fields, each with «قابل تغییر در هر استفاده»; ticked fields become props (the body gets the path, the fixture the current value); the rest stay literal. The piece gets a name, a hint and the selection's ids as body ids | (b) Save with no props, mark them later in a piece editor (the index's default) | (b) gives a piece whose every use is identical until a piece editor exists, which is not useful; (a) is one dialog over fields the schema already lists |
| P18 | Literal text in a piece body | **(a)** Not translatable; the save dialog says a text that changes per language should be a prop; instance props translate through the piece version's schema (`x-translatable`), keyed `block:<instance id>/<prop>` | (b) A translation table per piece version | The index's default; props already carry the translation path |
| P19 | A pinned version the registry does not have (a deleted row, a newer binary's data) | **(a)** For a type that is also a template block (5d's twins): the template with the same props; for a site or pack piece: nothing, with a warning | (b) The index's "falls back to the type's version 1" for every type | A site piece has no version 1 template; rendering nothing is the safe failure |
| P20 | Back-out | **(a)** `karb pages detach-all [--dry-run]`: every instance on every page becomes the plain nodes of its expansion through `page.change` `detach` ops (one revision per page), so a 5b binary renders each page the same | (b) A direct rewrite | Revisions and the same checks, as `karb pages flatten` (B19) |
| P21 | The module id `lib` | **(a)** Reserved: site and pack pieces are `lib_<name>`; the module registry refuses a module whose id is `lib` | (b) A separate namespace character | Module block types are `<module>_<name>` (`check_module_block`); without this a module `lib` could declare a block that shadows a site piece |

## Contracts and their tests

| Contract | Proved by (file: test) | Task |
|---|---|---|
| Golden files | `crates/server/tests/language_public.rs: persian_site_renders_unchanged` | every task |
| Stage 2 to 5b snapshots | `page_snapshots.rs` (all three), `scale_snapshots.rs` (all), `binding_snapshots.rs` (both), `catalogue_snapshots.rs` (all four), `layout_render.rs` (all), `node_style.rs` (all) | every task |
| Shared operations | `crates/core/tests/page_change.rs: every_shared_case_applies`, `the_kinds_are_the_shared_kinds`, `every_kind_has_a_case`; `web/dashboard/src/lib/pageOps.test.ts` | 6, 15 |
| Safety 1: no way around a rule | `crates/core/tests/composition.rs`: `a_composition_body_is_checked_like_a_page`, `a_raw_style_inside_a_composition_is_refused`, `a_bind_inside_a_composition_names_a_public_source`, `an_on_inside_a_composition_names_an_intake_command`, `composition_paths_are_the_only_writers_of_pieces`; `crates/server/tests/compositions.rs`: `a_pack_with_a_bad_piece_is_refused_before_anything_is_written`, `the_generic_create_is_checked_like_save`; `crates/core/tests/agent_turn.rs: the_assistant_is_refused_what_a_person_is_refused` | 4, 5, 8, 14 |
| Safety 2: limits after expansion, cycles | `composition.rs`: `limits_hold_after_expansion`, `the_bound_count_is_counted_after_expansion`, `a_repeat_over_a_list_prop_is_bounded_by_its_schema`, `a_repeat_over_a_source_is_bounded_by_its_limit`, `a_composition_that_contains_itself_is_refused`, `a_cycle_through_another_composition_is_refused`, `a_repeat_holds_one_child_and_no_repeat` | 4 |
| Safety 3: props by path only | `composition.rs`: `props_flow_by_path_only`, `a_slot_accepts_only_its_declared_types`, `a_node_whose_path_is_empty_renders_nothing`, `an_item_path_names_a_declared_field`; `crates/core/tests/action.rs`: `an_expression_that_is_not_a_path_is_refused` (unchanged), new `a_props_path_is_never_a_form_field` | 1, 3, 4 |
| Safety 4: no silent change | `compositions.rs`: `a_linked_piece_changes_pages_only_through_adopt`, `adopt_previews_every_affected_page`, `adopt_can_be_undone_by_pinning_back`, `a_used_version_cannot_be_removed`, `a_pack_upgrade_never_moves_a_pin`, `a_version_is_immutable` | 5, 8, 13 |
| Safety 5: the assistant | `agent_turn.rs`: `the_assistant_proposes_a_piece_through_a_changeset`, `the_assistant_is_refused_what_a_person_is_refused`, `the_assistant_and_the_editor_offer_the_same_ops` (twelve kinds) | 14 |
| Facts through Binding | `compositions.rs`: `a_grid_bound_to_products_repeats_its_card`, `a_source_repeat_shows_only_what_the_source_returns`, `unpublished_records_never_appear_in_a_bound_repeat` | 7 |
| Rendering and paths for visitors | `compositions.rs`: `an_instance_renders_its_body_with_its_props`, `a_form_inside_a_piece_posts_and_shows_its_errors`, `a_missing_version_renders_nothing_or_its_template`, `instance_props_translate_by_id`, `compositions_add_no_public_route`; `crates/server/tests/h0_safety.rs` (all, unchanged) | 7 |
| The switch | `crates/core/tests/layout.rs: the_layout_switch_gates_new_pieces_only` | 6 |
| Changesets | `crates/core/tests/changeset.rs`: `a_changeset_saves_a_piece_and_places_it`, `the_overlay_never_outlives_its_call`; `crates/server/tests/changesets_api.rs: preview_renders_after_with_banner_and_noindex` (unchanged) | 12 |
| Back-out | `crates/server/tests/cli.rs`: `detach_all_leaves_plain_nodes_that_render_the_same`, `detach_all_dry_run_writes_nothing` | 9 |
| Right-to-left at 360 px | `web/dashboard/e2e-site/pieces.spec.ts: pieces and repeats in RTL at 360 and 1280` | 10 |
| The editor | `web/dashboard/src/lib/widgets/PiecePicker.test.ts`, `Outline.test.ts` (new cases; existing ones unchanged), `Blocks.test.ts` (unchanged), `ChangesetCard.test.ts` (new cases); `web/dashboard/e2e/content.spec.ts`: `page editor: placing a piece sends one add with a version`, `page editor: with the page builder off no piece is offered`, `page editor: update available opens one changeset for every page` | 15 to 17 |
| Kernel size and SDK | `crates/core/tests/architecture.rs: f20_core_stays_within_its_line_budget`; `crates/core/tests/sdk_boundary.rs: modules_use_only_the_sdk` | every task |

## File Structure

| File | Responsibility | Task |
|---|---|---|
| `crates/core/src/definition.rs` (modify) | `Kind::Composition`; `SlotDecl`; `Definition.slots: Vec<SlotDecl>`; `VariantInfo.body: Option<Value>`; keyword `x-compositions` (Task 14) | 1, 14 |
| `crates/core/src/site/page.rs` (modify) | `Block.version`; `Page::check`'s block loop sends a piece to `composition::check_instance` and skips `slot` nodes' own type check; after the tree checks, `composition::check_page` (limits and reading count after expansion, ids after expansion) | 1, 4 |
| `crates/core/src/site/node.rs` (modify) | `Node.version`; `block_node`/`node_block` carry it; `page_accepts`: a piece of region `page` is a page block, a piece accepts `slot`, a `slot` accepts any page block (refined by `check_instance`); `style_allowed`: a piece takes `BLOCK_STYLE`, a `slot` none; `check_nesting` leaves a piece's and a slot's children to `check_instance` | 1, 2 |
| `crates/core/src/site/blocks.rs` (modify) | `KERNEL_TYPES` gains `slot` (five) | 1 |
| `crates/core/src/site/action.rs` (modify) | `ROOTS` gains `("props", Root::Props)`; `on_errors` refuses every root but `form` | 1 |
| `crates/core/src/site/composition.rs` (create) | `PieceDef`, `PieceVariant`, the registry (`install`, `remove`, `piece`, `latest`, `versions`, `is_piece`), `with_drafts`, `check_props_schema`, `check_body`, `check_cycles`, `check_instance`, `check_page`, `worst_case`, `translatable_of` | 2, 4 |
| `crates/core/src/site/expand.rs` (create) | Paths (`paths_in`, `fill`), `expand` (one instance), `expanded` (a page), `unroll` (a list repeat), `fill_item` (one source item, used by the renderer), `detached` (an instance as stored nodes with free ids) | 3 |
| `crates/core/src/site/source.rs` (modify) | `BindSpec` (the two forms, untagged); `repeat_errors` (a container's `bind`); `check_binds` counts a source repeat as a reading block and refuses `each` outside a body | 4 |
| `crates/core/src/site/library.rs` (create) | The entity `Composition` and its hooks; commands `composition.save`, `composition.remove`; `load`, `sync`, `uses`, `adopt_ops` (Task 13) | 5, 13 |
| `crates/core/src/site/change.rs` (modify) | `ChangeOp::Pin`, `ChangeOp::Detach`; `KINDS` twelve; `check_new` knows `version`, pieces and `slot`; the gate covers pieces; `Bind` op allowed on a repeat container; `DESCRIPTION` | 6 |
| `crates/core/src/site/translatable.rs` (modify) | Instance props through `composition::translatable_of`; `slot` and pieces without marked props are not "untranslatable" | 7 |
| `crates/core/src/site/mod.rs`, `crates/core/src/module.rs` (modify) | Modules `composition`, `expand`, `library`; `SiteModule` registers the entity and the commands; module id `lib` refused (P21) | 2, 5 |
| `crates/core/src/changeset.rs` (modify) | `SIMULATED_COMMANDS` gains `composition.save`; replay and approval keep draft pieces and wrap the pure calls in `with_drafts`; approval writes the row and syncs after commit | 12 |
| `crates/core/src/agent/turn.rs` (modify) | The kinds list (twelve); one sentence on pieces, pins, detach, adopt and facts | 6, 14 |
| `crates/core/src/site/change.rs` `ops_schema` (modify) | `x-compositions`: the library's latest version of each placeable piece (type, version, label, description, props schema, slots, variant ids), built when the schema is asked for | 14 |
| `crates/server/src/public.rs`, `action.rs`, `booking.rs` (modify) | `expand::expanded` before rendering, before `of_block` finds a form, before `booking_block` finds a booking; `bound_data` reads a container's source repeat; `render_container` unrolls it with `expand::fill_item` | 7 |
| `crates/server/src/app.rs` (modify) | `library::load(&pool)` after the module registry is built | 5 |
| `crates/server/src/pack.rs` (modify) | `Pack.compositions`, `Pack.layout`; `check_compositions` before any write; install missing; dry run lists them; `library::sync` after | 8 |
| `crates/server/src/pages_cli.rs`, `main.rs` (modify) | `karb pages detach-all [--dry-run]` | 9 |
| `crates/server/src/api/compositions.rs` (create), `api/mod.rs` (modify) | `GET /v1/compositions/{type}/uses`, `POST /v1/compositions/{type}/adopt` | 13 |
| Tests: `crates/core/tests/composition.rs`, `crates/server/tests/compositions.rs` (create); `crates/core/tests/action.rs`, `page_change.rs`, `layout.rs`, `changeset.rs`, `agent_turn.rs`, `definition.rs`, `crates/server/tests/cli.rs`, `demo_packs.rs` (modify); `crates/core/tests/fixtures/pieces/*.json` (create, test pieces) | | each task |
| `crates/core/tests/fixtures/page_ops.json` (modify) | `kinds` twelve; `pieces`; the new cases | 6 |
| `web/dashboard/src/lib/pageOps.ts`, `pageOps.test.ts`, `types.ts`, `api/compositions.ts` (create), `widgets/pieces.ts` (create) | Kinds; `version`; `pinDoc`; `nodeToDoc`; piece definitions from rows | 6, 15 |
| `web/dashboard/src/lib/widgets/PiecePicker.svelte`, `PiecePicker.test.ts`, `SavePiece.svelte` (create); `BlockCard.svelte`, `Outline.svelte`, `Outline.test.ts`, `Blocks.svelte`, `BlockPicker.svelte`, `ChangesetCard.svelte`, `ChangesetCard.test.ts`, `routes/e/[type]/[id]/+page.svelte`, `routes/e/[type]/+page.svelte`, `messages/ui.ts`, `messages/index.ts`, `messages/en/*` (modify) | The editor | 16 |
| `web/dashboard/e2e-site/pieces.spec.ts` (create), `web/dashboard/e2e/content.spec.ts` (modify) | e2e | 10, 17 |
| `crates/core/tests/architecture.rs`, `KERNEL.md`, `docs/adr/0039-compositions.md` (the next free number: check), `docs/adr/README.md` | Records | 11, 18 |

## Interfaces (fixed against `feat/ui-layout-edit`)

```rust
// crates/core/src/definition.rs
pub enum Kind { Block, Record, Composition }                 // serialized "composition"
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SlotDecl {
    /// `[a-z][a-z0-9_]{0,39}`, unique in the piece.
    pub name: String,
    /// Persian label for the editor.
    pub label: String,
    /// Block types a fill may hold; `["page"]` means any page block.
    pub accepts: Vec<String>,
    /// 1..=48.
    pub max: u8,
}
// Definition.slots: Vec<SlotDecl> (was Vec<String>, always empty: serializes `[]` as before).
// VariantInfo gains, #[serde(skip_serializing_if = "Option::is_none")]:
pub body: Option<Value>,

// crates/core/src/site/page.rs and node.rs: Block and Node gain, both
// #[serde(default, skip_serializing_if = "Option::is_none")]:
/// The piece version an instance is linked to (UI primitives stage 5c);
/// absent on every other block (a template block is version 1).
pub version: Option<u32>,
// blocks.rs: const KERNEL_TYPES: [&str; 5] = ["header", "footer", "page", "section", "slot"];
// node.rs: pub const SLOT: &str = "slot";

// crates/core/src/site/action.rs
pub enum Root { Form, Item, Props }
pub const ROOTS: [(&str, Root); 3] = [("form", Root::Form), ("item", Root::Item), ("props", Root::Props)];
// on_errors: `Ok(p) if p.root != Root::Form => "expr.root"` replaces the `Item` arm.

// crates/core/src/site/composition.rs
pub const MAX_LIST: u64 = 48;
pub const LIB_PREFIX: &str = "lib_";
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PieceVariant {
    pub id: String, pub label: String,
    #[serde(default)] pub hint: String,
    #[serde(default)] pub description: String,
    /// One node: a page block for region `page`, the `page` root for `page_template`.
    pub body: Node,
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PieceDef {
    #[serde(rename = "type")] #[schemars(rename = "type")]
    pub type_: String,          // site and pack: lib_<name>; module (5d): <module>_<name>; base twin (5d): unprefixed
    pub version: u32,           // 1.., immutable once saved
    pub label: String,
    #[serde(default)] pub hint: String,
    #[serde(default)] pub description: String,   // read by the assistant
    pub region: Region,         // "page" | "page_template"
    pub schema: Value,          // the props (P7)
    pub variants: Vec<PieceVariant>,             // at least one; the first is the default
    #[serde(default)] pub slots: Vec<SlotDecl>,
    pub fixtures: Vec<Value>,   // at least one, each valid against `schema`
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Region { Page, PageTemplate }
impl PieceDef { pub fn definition(&self) -> Definition; }  // Kind::Composition, variants with bodies

/// Who installed a piece: the site's library (rows), or (5d) a module or the base crate.
pub enum PieceOwner { Library, Module(String), Base }
pub fn install(owner: PieceOwner, p: PieceDef) -> anyhow::Result<()>;   // the same (type, version) again: no-op if equal, refused if different
pub fn remove(type_: &str, version: u32) -> bool;
pub fn replace_library(all: Vec<PieceDef>);    // library::sync: the Library entries become exactly `all`
pub fn piece(type_: &str, version: u32) -> Option<Arc<PieceDef>>;      // the overlay first, then the registry
pub fn latest(type_: &str) -> Option<Arc<PieceDef>>;
pub fn versions(type_: &str) -> Vec<u32>;
pub fn is_piece(type_: &str) -> bool;          // any version known
/// Runs `f` with `drafts` visible to every lookup above; cleared after, also on panic.
pub fn with_drafts<R>(drafts: &[PieceDef], f: impl FnOnce() -> R) -> R;

/// `(pointer under the piece, code)`: the props schema (P7, `composition.prop`), the
/// slots (`composition.slot`: names, `accepts` known, `max` 1..=48, each declared slot
/// appears once in each body as a `slot` node), the type name (`composition.type`), the
/// region (`composition.region`), paths (`expr.path`, `expr.root`, `composition.prop`
/// for an undeclared prop, `repeat.field` for an undeclared item field), repeats
/// (`repeat.child`, `repeat.nested`, `repeat.inside`, `bind.*`), then, for every variant
/// and fixture, `Page::check` of a one-section page holding the expansion (its pointers
/// rewritten to `/variants/<i>/body...`), and the worst-case limits (`node.depth`,
/// `node.count`, `node.children`, `bind.count`).
pub fn check_body(p: &PieceDef) -> Vec<(String, String)>;
/// Every piece `p`'s bodies place, at the versions they pin, followed through the
/// registry, the overlay and `batch`; `composition.cycle` at the first node that
/// leads back to `p`. `composition.unknown` / `composition.version` for a missing one.
pub fn check_cycles(p: &PieceDef, batch: &[PieceDef]) -> Vec<(String, String)>;
/// One stored instance (a Value under `doc`), pointers under the block: `version`
/// known, props against the version's schema (`block_errors`-shaped codes, plus
/// `missing_alt`), variant known (`block.variant`), slot children (`composition.slot`:
/// a `slot` node per declared name at most once, fills of accepted types, at most `max`).
pub fn check_instance(block: &Value) -> Vec<(String, String)>;
/// The whole page after expansion (`expand::expanded` of the lenient page, source
/// repeats at their worst case): `node.depth`, `node.count`, `node.children` and
/// `bind.count` at "/doc"; a duplicate expanded id as `block.duplicate_id` at the
/// instance's `/id`; every expanded node's props and style through the same checks
/// a stored node gets (pointers at the instance).
pub fn check_page(page: &Page) -> Vec<(String, String)>;
/// The translatable props of an instance's piece version; `None` when none is marked.
pub fn translatable_of(block: &Value) -> Option<Translatable>;

// codes: composition.unknown, composition.version, composition.cycle, composition.prop,
// composition.slot, composition.type, composition.region, composition.used,
// composition.taken (the type and version exist), composition.immutable,
// repeat.child, repeat.nested, repeat.inside, repeat.field, repeat.each,
// node.depth / node.count / node.children / bind.count (after expansion).

// crates/core/src/site/expand.rs
/// The instance's subtree as plain nodes: the body at the pinned version and variant,
/// paths replaced by props, slot fills put where the body's `slot` node is, list
/// repeats unrolled, source repeats left as their container with `bind` and one
/// template child; ids per P6; a node with an empty path left out. `None` when the
/// piece or version is unknown (P19 is the caller's).
pub fn expand(instance: &Node) -> Option<Node>;
/// A page with every instance expanded, at any depth (an instance inside a body too).
pub fn expanded(page: &Page) -> Page;
/// One source item into a repeat's template: `{{item.<field>}}` replaced, ids `-<n>`;
/// `None` when a path is empty (that node is left out).
pub fn fill_item(template: &Block, item: &Value, n: usize) -> Option<Block>;
/// The instance as stored nodes the page owns (P6 ids), for `detach`.
pub fn detached(tree: &Node, instance: &Node) -> Option<Node>;

// crates/core/src/site/source.rs
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(untagged)]
pub enum BindSpec { Each { each: String }, Source(Bind) }   // Each refuses unknown fields through a private helper
/// Errors of a container's `bind` (pointers under the block): `bind.shape`,
/// `repeat.each` (an `each` outside a body, or not one `{{props.<list prop>}}`),
/// the stage 4 codes of a source binding, `repeat.child`, `repeat.nested`, `repeat.inside`.
pub fn repeat_errors(block: &Node, in_body: bool) -> Vec<(String, String)>;

// crates/core/src/site/change.rs
pub enum ChangeOp {
    /* Add, Remove, Move, Set, Style, Variant, Bind, On, Unwrap, Wrap as today */
    /// Links an instance to another existing version of its piece.
    Pin { id: String, version: u32 },
    /// Replaces an instance by its expansion, as nodes the page owns.
    Detach { id: String },
}
pub const KINDS: [&str; 12] = ["add", "remove", "move", "set", "style", "variant", "bind", "on", "unwrap", "wrap", "pin", "detach"];
// New codes at the op: `pin.instance` / `detach.instance` (not a piece instance),
// `composition.version` (no such version), `layout.off` (an add holding an instance
// while the switch is off).

// crates/core/src/site/library.rs
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[schemars(extend("x-order" = ["label", "type", "version", "region"], "x-icon" = "squares",
    "x-description" = "قطعه‌هایی که یک بار ساخته و در چند صفحه به کار می‌روند."))]
pub struct Composition(PieceDef);            // transparent; TYPE "composition", LABEL «قطعه», LABEL_PLURAL «قطعه‌ها», TITLE_FIELD "label"
// AUDIT_VALUES: every field (not personal). Hooks per P2.
#[derive(Deserialize, JsonSchema)]
pub struct SaveInput {
    /// The new piece; `version` is set by the command (latest + 1, or 1).
    pub piece: Value,
    /// The latest version the caller saw; 0 for a new type (`entity.conflict` otherwise).
    pub base_version: u32,
}
// composition.save -> {"type", "version"}; composition.remove {type, version} -> {} or composition.used.
pub async fn load(pool: &SqlitePool) -> anyhow::Result<()>;   // boot
pub async fn sync(conn: &mut SqliteConnection) -> anyhow::Result<()>;
/// Every page id, slug and instance id that pins `type_`, with the version pinned.
pub async fn uses(conn: &mut SqliteConnection, type_: &str) -> anyhow::Result<Vec<Use>>;
/// One `page.change` op per page with a linked use at a version other than `to`.
pub async fn adopt_ops(conn: &mut SqliteConnection, type_: &str, to: u32) -> anyhow::Result<Vec<crate::changeset::Op>>;
```

Stored instance (the index's example, unchanged): `{"id": "pr1", "type": "lib_price_row", "version": 3, "variant": "card", "props": {..}, "children": [{"id": "pr1-media", "type": "slot", "props": {"name": "media"}, "children": [ .. ]}]}`.

A source repeat on a page (the 5e proof's blog list): `{"id": "posts-grid", "type": "grid", "style": {"columns": {"base": "1", "tablet": "3"}}, "bind": {"from": "site.posts", "limit": 6}, "children": [{"id": "post", "type": "heading", "props": {"text": "{{item.title}}", "level": 3}}]}` renders `post-1` to `post-6`.

---

## Part 5c-1: pieces on the page (branch `feat/ui-compositions`)

### Task 0: Build the base, confirm it is green, record the numbers

No code changes.

- [x] **Step 1: The worktree.** `git fetch origin`; create `/Users/bm/svelte-rust-stack/.worktrees/ui-stage5c-pieces` on a new branch `feat/ui-compositions` from `origin/feat/ui-layout-edit`; copy `.sid-identity` and `.envrc`, `direnv allow .`, append `ui-stage5c-pieces<TAB>feat/ui-compositions` to `~/.local/share/karbaft-ops/lanes.tsv`. Commit this plan as `docs/superpowers/plans/<the day it is committed>-ui-primitives-stage5c-compositions.md` as the first commit.
- [x] **Step 2: Confirm the base.** `cargo test -p karb-core --test architecture --test node --test layout --test page_change --test catalogue --test translatable --test theme_scale --test action --test source --test changeset --test agent_turn --test definition && cargo test -p karb-server --test page_snapshots --test scale_snapshots --test binding_snapshots --test catalogue_snapshots --test language_public --test layout_render --test node_style --test h0_safety --test cli --test changesets_api --test demo_packs`. Expected: all pass without `UPDATE_GOLDEN`. A failure is the base's: stop and report.
- [x] **Step 3: Read what 5b merged** and write down every difference from this plan's names for the pull request: `ChangeOp` (ten kinds), `gate`, `apply_with`, `ApplyRules`, `check_new`'s signature, `node::page_accepts`, `style_allowed`, `check_nesting`, `doc_blocks`, `render_node`, `render_container`, `RenderCx`, `bound_data`, `action::of_block`, `booking::booking_block`, `pages_cli::flatten`, `Pack` (deny_unknown_fields), `changeset::replay` and `apply_op`, `pageOps.ts` `PageJournal`, `journalled`, `replay`, `Outline.svelte`, `BlockCard.svelte`, `widgets/outline.ts` (`OutlineCx`).
- [x] **Step 4: Record B (kernel lines) and L (the limit).** This plan read B = 30,063, L = 30,068.

### Task 1: The vocabulary (no behaviour change)

**Files:** Modify `crates/core/src/definition.rs`, `crates/core/src/site/page.rs`, `node.rs`, `blocks.rs`, `action.rs`, `crates/core/src/entity/mod.rs` (`EntityDef::definition` builds `slots: Vec::new()` of the new type, no edit needed beyond the type), every `Node { .. }` and `Block { .. }` literal in `crates/core/src` and the tests (`version: None`; `grep -rn "Block {" crates --include='*.rs'` and `"Node {"`), `crates/core/tests/action.rs`.

- [x] **Step 1: Write the failing tests.** In `crates/core/tests/action.rs`: `a_props_path_is_never_a_form_field` (a form whose `on.submit.input` maps `name` to `{{props.name}}`: `expr.root` at `/on/submit/input/name`; `{{item.name}}` still `expr.root`, as `an_item_path_waits_for_repeated_children` holds); `a_path_is_parsed` gains `{{props.title}}` → `Root::Props`. In `crates/core/tests/definition.rs`: `a_slot_declares_name_label_accepts_and_max` (serde round trip of a `SlotDecl`; `{"name": "media", "label": "تصویر", "accepts": ["image"], "max": 1, "x": 1}` refused). In `crates/core/tests/layout.rs`: `a_version_round_trips_and_is_absent_by_default` (a block with `"version": 3` round-trips through `PageDoc` and `to_node`/`from_node`; every pack page has no `version` key after a round trip).
- [x] **Step 2: Run and see them fail.** `cargo test -p karb-core --test action --test definition --test layout`.
- [x] **Step 3: Implement** the interfaces of this task: `Kind::Composition`, `SlotDecl`, `Definition.slots`, `VariantInfo.body`, `Block.version`, `Node.version` (`Node::leaf` sets `None`; `block_node` and `node_block` copy it), `KERNEL_TYPES` five, `node::SLOT`, `Root::Props`, `ROOTS` three, the `on_errors` arm. Nothing reads `version` yet.
- [x] **Step 4: Run them and nothing else move.** The same binaries plus `--test node --test catalogue --test site --test page_change` and `cargo test -p karb-server --test catalogue_snapshots --test page_snapshots --test layout_render`. Expected: pass; `catalogue.json` and `layout_catalogue.json` untouched (empty `slots` is still `[]`, `body` skipped). `schemas.json` changes (the `Block` schema gains `version`): confirm with `UPDATE_GOLDEN=1` into a scratch copy that the diff is only `Block.version` and `Node.version` in the page half, restore, and name the Task 11 refresh in the commit message.
- [x] **Step 5: Limit and commit.** `feat(site): the piece vocabulary: slots as objects, a version on a block, the props root (#670)`.

Kernel lines (estimate): about +60 (definition.rs +25, page.rs +8, node.rs +12, action.rs +6, blocks.rs +2, literals +7).

### Task 2: The piece format, the registry and the overlay

**Files:** Create `crates/core/src/site/composition.rs` (first part); modify `crates/core/src/site/mod.rs`, `node.rs` (`page_accepts`, `style_allowed`, `check_nesting`); create `crates/core/tests/composition.rs`, `crates/core/tests/fixtures/pieces/price_row.json` (a `lib_t_price_row` piece: a box holding a heading from `{{props.title}}`, a text from `{{props.body}}`, a `slot` named `media` accepting `image` with `max` 1; one fixture) and `card_list.json` (a `lib_t_card_list`: a grid repeating a box over the list prop `cards`, `maxItems` 12).

Test helper (in `composition.rs`, a comment says why): every test installs its pieces under a type name unique to the test (`lib_t_<test>_<name>`), because the registry is process-wide (one process serves one database, ADR 0020) and tests in one binary share it.

- [x] **Step 1: Write the failing tests:**

```rust
#[test] fn a_piece_round_trips_and_describes_itself() {
    // PieceDef from price_row.json: serde round trip equal; definition() has kind
    // "composition", type, version 1, region "page", slots [{name: "media", ..}], and each
    // variant's body; definition().to_json() passes definition::check_schema.
}
#[test] fn the_registry_keys_by_type_and_version() {
    // install v1 and v2 of one type: piece(t, 1), piece(t, 2) found, latest(t).version == 2,
    // versions(t) == [1, 2]; the same v1 again: Ok; v1 with another label: Err "declared
    // differently"; piece(t, 3) None; is_piece("text") false.
}
#[test] fn the_overlay_is_seen_only_inside_its_call() {
    // with_drafts(&[v3], || piece(t, 3).is_some()) == true; after it: None;
    // a panic inside (catch_unwind) still clears it.
}
#[test] fn a_piece_is_accepted_where_a_page_block_is() {
    // page_accepts("section", t) and ("stack", t) true for region page; false for a
    // page_template piece; page_accepts(t, "slot") true; page_accepts(t, "text") false;
    // page_accepts("slot", "text") true; style_allowed(t, "space_after") true,
    // (t, "columns") false, ("slot", "space_after") false.
}
```

- [x] **Step 2: Run and see them fail.** `cargo test -p karb-core --test composition`.
- [x] **Step 3: Implement** `PieceDef`, `PieceVariant`, `Region`, `PieceOwner`, `PieceDef::definition`, the registry (`RwLock<Vec<Entry>>` of `Arc<PieceDef>` with owner and a signature, like `source.rs`'s `SOURCES`), `install`, `remove`, `replace_library`, `piece`, `latest`, `versions`, `is_piece`, `with_drafts` (a `thread_local!` `RefCell<Vec<Arc<PieceDef>>>` and a guard that restores the previous list on drop). In `node.rs`: `page_accepts` gains the three piece rules before its `match`; `style_allowed` takes a piece as a page block and `slot` as nothing; `check_nesting` skips a parent that `is_piece` or is `slot`. `refuse_common` needs no edit (it calls `page_accepts`).
- [x] **Step 4: Run them and the guards.** `cargo test -p karb-core --test composition --test node --test layout --test page_change --test catalogue`. Expected: pass; `page_accepts_only_todays_nesting` and `no_walker_knows_the_two_levels_by_hand` unchanged.
- [x] **Step 5: Limit and commit.** `feat(site): pieces: the format, a registry by type and version, a scoped overlay (#670)`.

Kernel lines (estimate): about +170 (composition.rs +150, node.rs +15, mod.rs +5).

### Task 3: Paths and expansion

**Files:** Create `crates/core/src/site/expand.rs`; modify `crates/core/src/site/mod.rs`; tests in `crates/core/tests/composition.rs`.

- [x] **Step 1: Write the failing tests:**

```rust
#[test] fn an_instance_expands_with_its_props() {
    // {"id": "pr1", "type": t, "version": 1, "props": {"title": "قیمت‌ها", "body": "متن"},
    //  "children": [{"id": "pr1-media", "type": "slot", "props": {"name": "media"},
    //  "children": [image i1]}]}: expand() is a box "pr1-box" holding heading "pr1-title"
    // with text "قیمت‌ها", text "pr1-body", and image "i1" where the slot was.
}
#[test] fn a_node_whose_path_is_empty_renders_nothing() {
    // props without "body", then with "body": "" and with null: the text node is absent
    // from the expansion each time; the heading stays.
}
#[test] fn a_list_repeat_unrolls_with_item_paths() {
    // lib card_list with cards [{title: "a"}, {title: "b"}]: the grid holds "c1-card-1" and
    // "c1-card-2" with their headings "a", "b"; an empty list: the grid holds nothing.
}
#[test] fn a_source_repeat_is_left_for_the_renderer() {
    // a body grid with bind {"from": "site.posts", "limit": 3}: after expand() the grid keeps
    // its bind and its one template child, with ids prefixed; fill_item(template,
    // {"title": "x"}, 2) gives id "<..>-2" and text "x"; with {} it gives None.
}
#[test] fn pieces_inside_pieces_expand_with_their_own_pins() {
    // a piece whose body holds an instance of price_row at version 1: expanded() of a page
    // holding it has the inner nodes with both prefixes.
}
#[test] fn detach_gives_plain_nodes_with_free_ids() {
    // detached(tree, pr1): no node of the result has "version" or type "slot"; ids are the
    // body ids where free on the page, "<id>-2" where taken; every id at most 40.
}
#[test] fn an_unknown_version_expands_to_none() { /* expand of version 9: None */ }
```

- [x] **Step 2: Run and see them fail.**
- [x] **Step 3: Implement** `expand.rs`: one recursive function over a body node carrying the instance id prefix, the props, the slot fills and the current list item; a string value is checked with `ExprPath::parse` only when it contains `{{`; `props` paths read `props[seg]`, `item` paths read the current item; a node with a path that is absent, null or "" is dropped; a `slot` node is replaced by the fill's children (the fill's own blocks keep their ids); a container whose `bind` is `{"each": ..}` has its one child unrolled per item (ids `-<n>`) and loses the `bind`; a source `bind` is kept. `expanded` walks a `Page` (through `PageDoc::to_node`, `walk`, then `from_node`) replacing each instance; an unknown piece or version stays as it is (the renderer applies P19). `detached` uses `expand` and renames ids against `tree`'s ids.
- [x] **Step 4: Run.** `cargo test -p karb-core --test composition`.
- [x] **Step 5: Limit and commit.** `feat(site): expansion of pieces: paths, slots, list repeats, detach (#670)`.

Kernel lines (estimate): about +200 (expand.rs).

### Task 4: The checks after expansion: `check_body`, `check_cycles`, `check_instance`, `check_page`, repeats

**Files:** Modify `crates/core/src/site/composition.rs`, `crates/core/src/site/source.rs` (`BindSpec`, `repeat_errors`, `check_binds`), `crates/core/src/site/page.rs` (`Page::check`); tests in `composition.rs`.

- [x] **Step 1: Write the failing tests** (the index's names, plus the repeat and field tests):

```rust
#[test] fn a_composition_body_is_checked_like_a_page() {
    // A body holding: an unknown type ("/variants/0/body/children/0/type", "block.unknown");
    // a text whose props miss "markdown" (a schema code under /props); a heading level 9;
    // two nodes with one id (block.duplicate_id); a leaf holding a child (node.parent);
    // a box with a backdrop and no scrim (style.value): each refused with the code the same
    // node gets on a page, pointer rewritten under /variants/<i>/body.
}
#[test] fn a_raw_style_inside_a_composition_is_refused() { /* {"pad": "13px"}: style.value / a schema code; {"shadow": "m"}: refused */ }
#[test] fn a_bind_inside_a_composition_names_a_public_source() {
    // a posts block bound {"from": "t.unknown"}: bind.source; a grid bound to a source that is
    // registered: passes; {"where": {"x": "{{props.c}}"}}: bind.where (not a literal).
}
#[test] fn an_on_inside_a_composition_names_an_intake_command() { /* a form with on.submit page.change: on.command */ }
#[test] fn props_flow_by_path_only() {
    // "سلام {{props.name}}" -> expr.path; "{{props.missing}}" -> composition.prop;
    // "{{ props.name }}" -> expr.path; "{{props.a.b}}" -> expr.path (P8); "{{site.name}}" ->
    // expr.root; "{{item.title}}" outside a repeat -> expr.root.
}
#[test] fn an_item_path_names_a_declared_field() {
    // under a site.posts repeat, {{item.title}} passes, {{item.author_phone}} -> repeat.field;
    // under a list repeat, a field the list's item schema does not declare -> repeat.field.
}
#[test] fn a_repeat_holds_one_child_and_no_repeat() {
    // two children: repeat.child; a repeat inside a repeat: repeat.nested; a form, a booking,
    // a posts block or an instance inside the template: repeat.inside; {"each": ..} on a page
    // (not a body): repeat.each; on a leaf: node.bind.
}
#[test] fn a_slot_accepts_only_its_declared_types() {
    // price_row's media slot (accepts image, max 1): a text fill -> composition.slot at the
    // fill; two images -> composition.slot; an undeclared slot name -> composition.slot.
}
#[test] fn limits_hold_after_expansion() {
    // A page of 3 instances of a piece whose body has 150 nodes: ("/doc", "node.count");
    // a piece body of depth 6 placed at depth 4: ("/doc", "node.depth"); the same page with
    // 2 instances passes.
}
#[test] fn the_bound_count_is_counted_after_expansion() {
    // a piece holding 3 posts blocks, placed 3 times: ("/doc", "bind.count"); twice: passes.
}
#[test] fn a_repeat_over_a_list_prop_is_bounded_by_its_schema() {
    // list prop maxItems 49: composition.prop; maxItems 48 with a template of 9 nodes:
    // check_body reports node.count (48 x 9 > 400 with the rest); maxItems 20: passes.
}
#[test] fn a_repeat_over_a_source_is_bounded_by_its_limit() {
    // a source with max_limit 48 and no limit in the bind: counted at 48; limit 6: at 6.
}
#[test] fn a_composition_that_contains_itself_is_refused() { /* a body placing its own type and version: composition.cycle */ }
#[test] fn a_cycle_through_another_composition_is_refused() {
    // a batch [A v1 placing B v1, B v1 placing A v1] (as a pack would install them):
    // check_cycles(A, batch) -> composition.cycle; with B placing nothing: passes.
}
#[test] fn ids_must_stay_unique_after_expansion() {
    // a page block "pr1-title" beside an instance "pr1" whose body has "title":
    // ("/doc/sections/0/blocks/1/id", "block.duplicate_id").
}
#[test] fn an_instance_must_name_an_existing_version() {
    // no version: composition.version at /version; version 9: composition.version;
    // a text block with "version": 2: composition.version.
}
```

- [x] **Step 2: Run and see them fail.**
- [x] **Step 3: Implement.**
  - `source.rs`: `BindSpec`; `repeat_errors`; `check_binds` walks every node: a reading block as today; a `stack` or `grid` with a `bind` goes to `repeat_errors` and counts as one reading block; any other node with a `bind` is `node.bind` as today. `binding_of` is unchanged (reading blocks only).
  - `composition.rs`: `check_props_schema` (P7); `check_body` (shape, slots, paths through one walk of the body, repeats, then for each variant and fixture `expand` of a synthetic instance and `Page::check` of `{"slug": "piece-check", "title": "-", "published": false, "doc": {"sections": [{"blocks": [<expansion as a stored block>]}]}}`, keeping the errors under `/doc/sections/0/blocks/0` rewritten to `/variants/<i>/body`, and `worst_case` for the limits); `check_cycles` (depth-first over (type, version) with a visited set); `check_instance`; `check_page` (on `expand::expanded(page)`: `node::check_limits` with each source repeat's template counted `n` times via `worst_case`, the reading count, `derive`-style duplicate ids).
  - `page.rs`: in `Page::check`'s block loop, a block whose type `is_piece` goes to `composition::check_instance` (no `block.unknown`), a `slot` node is skipped there (its fills are blocks the loop sees); after `check_ons`, `composition::check_page(&page)` when the page holds an instance or a repeat (a page without either does no extra work, so its errors and their order are today's).
- [x] **Step 4: Run them and the guards.** `cargo test -p karb-core --test composition --test source --test action --test layout --test node --test page_change --test site --test translatable && cargo test -p karb-server --test binding_snapshots --test page_snapshots --test layout_render --test binding_action`. Expected: pass; the stage 4 source tests unchanged.
- [x] **Step 5: Limit and commit.** `feat(site): a piece is checked like a page: by expansion, with limits at the worst case (#670)`.

Kernel lines (estimate): about +220 (composition.rs +170, source.rs +40, page.rs +10).

### Task 5: The library: the `composition` entity, `composition.save`, `composition.remove`, boot load

**Files:** Create `crates/core/src/site/library.rs`; modify `crates/core/src/site/mod.rs` (`SiteModule::register`: `m.entity::<Composition>()`, `m.store_commands(library::commands)`), `crates/core/src/module.rs` (P21: a module id `lib` is refused with the other manifest checks), `crates/server/src/app.rs` (`karb_core::site::library::load(&pool).await?` after `ModuleRegistry::build`); tests in `crates/core/tests/composition.rs` and `crates/server/tests/compositions.rs` (create, first part: boots like `crates/server/tests/layout_render.rs`, creates pages through `page.create`).

- [x] **Step 1: Write the failing tests:**

```rust
// crates/core/tests/composition.rs
#[tokio::test] async fn save_makes_the_next_version_and_moves_nothing() {
    // composition.save of a new type with base_version 0: version 1; again with base 1:
    // version 2; with base 1 again: entity.conflict; the registry has 1 and 2 after each
    // commit; a page placing v1 still pins v1.
}
#[tokio::test] async fn a_version_is_immutable() {
    // composition.update of the v1 row: refused ("a piece version is never edited"),
    // the row and the registry unchanged.
}
#[tokio::test] async fn a_used_version_cannot_be_removed() {
    // a page pins v1: composition.remove v1 -> composition.used; composition.delete of the
    // row -> refused; after the page is detached: remove passes and the registry drops it.
}
#[tokio::test] async fn composition_paths_are_the_only_writers_of_pieces() {
    // The same bad piece (an unknown type in its body) through composition.save,
    // composition.create and library::install_batch (the pack path): each refused with
    // block.unknown at /variants/0/body/type, nothing written.
}
#[tokio::test] async fn the_library_loads_at_boot() { /* rows written, registry cleared, load(): every version back */ }
// crates/server/tests/compositions.rs
#[tokio::test] async fn the_generic_create_is_checked_like_save() { /* POST /v1/entities/composition with a cycle: refused */ }
```

- [x] **Step 2: Run and see them fail.**
- [x] **Step 3: Implement** `library.rs`: `Composition` (transparent over `PieceDef`), `Entity` with `check` = `check_body` + `check_cycles` + the type rule (`lib_` and a free name: not a block type, not a module block); `on_created` (SQL over `site_composition`: no row with this type and version, and the version is the highest plus one or 1); `on_updated` bails; `on_deleted` bails while `uses` finds a pin or another piece's body pins it. `composition.save` (sets `version`, runs `entity::create_in` in one `BEGIN IMMEDIATE`, commits, `sync`); `composition.remove` (finds the row by type and version, `entity::delete_in`, commits, `sync`). `load` and `sync` read every row through `PieceDef` (a row that does not read is skipped with a warning) and call `composition::replace_library`. The switch (P13): `composition.save` reads `settings::layout_on_in` and refuses with `layout.off` while off.
- [x] **Step 4: Run.** `cargo test -p karb-core --test composition --test entity --test module --test definition && cargo test -p karb-server --test compositions --test vocabulary --test entities_api --test h0_safety`. Expected: pass; `every_schema_the_server_serves_passes_the_vocabulary` covers the new record; `f1_agent_default_deny_over_every_command` covers the new commands (both `Ask`).
- [x] **Step 5: Limit and commit.** `feat(site): the piece library: immutable versions, save and remove, loaded at boot (#670)`.

Kernel lines (estimate): about +190 (library.rs +180, mod.rs +4, module.rs +6).

### Task 6: `pin`, `detach`, the gate, twelve kinds

**Files:** Modify `crates/core/src/site/change.rs`, `crates/core/src/agent/turn.rs` (the kinds list in `INSTRUCTIONS`), `crates/core/tests/fixtures/page_ops.json`, `crates/core/tests/page_change.rs` (the fixture helper installs `pieces`; one line), `crates/core/tests/layout.rs`, `web/dashboard/src/lib/pageOps.ts` (`KINDS`, `PageOp`, `PageNode.version`, `PageBlock.version`, `pinDoc`), `pageOps.test.ts` (the diff test and the editor-case test skip `"from": "server"`; one line each).

Shared cases (`page_ops.json`; the file gains `"pieces": [ .. ]`, test pieces the kernel installs before the cases and the dashboard ignores):

| Case | Ops | From |
|---|---|---|
| place a piece with a slot fill | `[{"op": "add", "parent": "section-1", "after": "t1", "node": {"id": "pr1", "type": "lib_case_row", "version": 1, "props": {"title": "یک"}, "children": [{"id": "pr1-media", "type": "slot", "props": {"name": "media"}, "children": [{"id": "i1", "type": "image", "props": {..}}]}]}}]` | diff |
| a prop of an instance | `[{"op": "set", "id": "pr1", "props": {"title": "دو"}}]` | diff |
| fill a slot of a stored instance | `[{"op": "add", "parent": "pr1-media", "after": null, "node": {"id": "i2", "type": "image", ..}}]` | diff |
| pin an instance to version 2 | `[{"op": "pin", "id": "pr1", "version": 2}]` | editor |
| detach an instance | `[{"op": "detach", "id": "pr1"}]` | server |

The index's case "pin a stored hero to its version 2" needs 5d's twins; it moves to 5d.

- [x] **Step 1: Write the failing tests:**

```rust
// page_change.rs
#[test] fn pin_moves_to_an_existing_version_only() {
    // pin to 2: the doc's instance has version 2; pin to 9: ("/ops/0/version", "composition.version");
    // pin of a text: ("/ops/0/id", "pin.instance"); pin to 2 when v2's schema refuses the
    // instance's props: the end check's code at /doc/.../props.
}
#[test] fn detach_replaces_the_instance_by_its_expansion() {
    // the page renders the same nodes (types, props, order) and holds no instance, no slot;
    // detach of a text: ("/ops/0/id", "detach.instance").
}
#[test] fn a_piece_is_placed_with_add() { /* the shared case; without version: composition.version at /ops/0/node/version */ }
// layout.rs
#[test] fn the_layout_switch_gates_new_pieces_only() {
    // apply (switch off): an add holding an instance -> ("/ops/0/node/type", "layout.off");
    // pin, detach, set, style, move and remove of a stored instance: allowed.
}
```

- [x] **Step 2: Run and see them fail.**
- [x] **Step 3: Implement** `Pin` (found, `is_piece`, the version known through `composition::piece`, set), `Detach` (found, `is_piece`, `expand::detached`, replaced in place; with the registry missing the version: `composition.version`); `check_new` refuses `version` on a non-piece and requires it on a piece (`composition.version` at `/version`), and accepts `slot` children only under a piece; the gate refuses an `add` whose node or descendants `is_piece` (P13); `Bind` op allowed on a `stack` or `grid` (the content is checked by `repeat_errors` at the end); `KINDS` twelve in `change.rs`, `page_ops.json` and `pageOps.ts`; `PageChange::DESCRIPTION` and the `INSTRUCTIONS` kinds list name twelve; `pinDoc` in TypeScript (sets `version` on the instance).
- [x] **Step 4: Run.** `cargo test -p karb-core --test page_change --test layout --test agent_turn --test composition && pnpm -C web/dashboard exec vitest run src/lib/pageOps.test.ts`. Expected: pass; `the_kinds_are_the_shared_kinds`, `every_kind_has_a_case`, `the_assistant_and_the_editor_offer_the_same_ops` and the vitest kinds test agree on twelve; the three "diff" cases pass `diffDoc` (an instance is a block with children and a `version`: `diffDoc` must carry `version` on a new node; add that in the same step if the case fails).
- [x] **Step 5: Limit and commit.** `feat(site): pin and detach; placing a piece is an add with a version (#670)`.

Kernel lines (estimate): about +90 (change.rs +85, turn.rs +2).

### Task 7: Rendering: expansion, source repeats, forms, bookings, translation

**Files:** Modify `crates/server/src/public.rs` (`render_page_in`: `let page = &karb_core::site::expand::expanded(page);` first; `bound_data`: a `stack` or `grid` with a source `BindSpec` is read like a reading block, keyed by its id; `render_container`: a container with source data renders `fill_item` of its template for each item, each through `render_node`, counted; an instance left unexpanded (unknown version) applies P19), `crates/server/src/action.rs` (`of_block` on `expanded(page)`), `crates/server/src/booking.rs` (`booking_block` finds the block on `expanded(&page)`), `crates/core/src/site/translatable.rs` (`page_fields`, `apply_page`, `untranslatable_blocks` through `composition::translatable_of` for an instance; `slot` skipped); tests in `crates/server/tests/compositions.rs` (the file starts with `#![cfg(all(feature = "leads", feature = "appointments"))]` like `layout_render.rs`).

- [x] **Step 1: Write the failing tests:**

```rust
#[tokio::test] async fn an_instance_renders_its_body_with_its_props() {
    // price_row placed with a title and an image in its slot: the body holds the box, the
    // heading with the title and id "pr1-title", the image "i1" inside the box, in order.
}
#[tokio::test] async fn a_missing_version_renders_nothing_or_its_template() {
    // an instance pinned to a removed lib version (row deleted by SQL in the test): its id
    // is absent and the rest of the page renders; 200.
}
#[tokio::test] async fn a_form_inside_a_piece_posts_and_shows_its_errors() {
    // a piece holding a form (target t_lead); POST /f/<slug>/<instance>-<form body id> with an
    // empty phone: 303 back with the error inside the piece; a good post stores the lead.
}
#[tokio::test] async fn a_grid_bound_to_products_repeats_its_card() {
    // the shop module on, three published products; a grid bound {"from": "shop.products",
    // "limit": 2} holding a box with a heading "{{item.title}}": two boxes, ids "<..>-1",
    // "<..>-2", the two newest titles.
}
#[tokio::test] async fn a_source_repeat_shows_only_what_the_source_returns() {
    // the template asks {{item.title}} and holds a literal "۹۹۰٬۰۰۰ تومان" text: the rendered
    // titles are the source's; no item value is stored on the page (the stored doc has no
    // title of a product); a product renamed in the shop shows its new name with no page edit.
}
#[tokio::test] async fn unpublished_records_never_appear_in_a_bound_repeat() { /* an unpublished post and product: absent */ }
#[tokio::test] async fn instance_props_translate_by_id() {
    // the site has English; page_fields lists "block:pr1/title" (marked x-translatable in the
    // piece) and not the body's literal text; /en/<slug> shows the translated title.
}
#[tokio::test] async fn compositions_add_no_public_route() {
    // GET /v1/compositions/x and /lib_x: as any unknown path today (404 or the SPA rule),
    // and h0_safety's visitor list is unchanged.
}
```

- [x] **Step 2: Run and see them fail.** `cargo test -p karb-server --test compositions`.
- [x] **Step 3: Implement** as in Files. The expanded page lives for the whole render, so `StyleUse` borrows from it. A source repeat's read uses `source::read` with the repeat's `Bind` (stage 4's projection and limit) inside the same `SOURCE_READ_LIMIT` and dedup as `bound_data`. An item whose block fails its schema is skipped with a warning.
- [x] **Step 4: Run them and the goldens.** `cargo test -p karb-server --test compositions --test layout_render --test page_snapshots --test scale_snapshots --test binding_snapshots --test language_public --test forms --test booking_flow --test binding_action --test h0_safety && cargo test -p karb-core --test translatable --test translation`. Expected: pass; every golden untouched (a page with no instance and no repeat goes through `expanded` unchanged: `expanded_is_the_identity_without_pieces` in `composition.rs` proves it on every pack page).
- [x] **Step 5: Limit and commit.** `feat(public): pieces render expanded; a grid repeats over a public source (#670)`.

Kernel lines (estimate): about +25 (translatable.rs). Server: `public.rs` about +80, `action.rs` +3, `booking.rs` +3.

### Task 8: Packs that carry pieces

**Files:** Modify `crates/server/src/pack.rs` (`Pack.compositions: Vec<Value>` and `Pack.layout: Option<bool>`, both `#[serde(default, skip_serializing_if = ..)]`; `check_compositions(state, pack)` beside `check_seed`, before `apply_modules`; after languages and theme, the switch seeded when the `layout` group is at version 0; pieces installed through `composition.save`'s write path (a library function `library::install_batch(conn, ctx, &[PieceDef])` that checks the whole batch, then writes each missing (type, version) with the version given by the pack, refusing a present one that differs) before pages; `PackChange::Added { kind: "piece", slug: "<type>@<version>" }` or `Kept`), `crates/core/src/site/library.rs` (`install_batch`); tests in `crates/server/tests/compositions.rs`, `crates/server/tests/cli.rs`.

- [x] **Step 1: Write the failing tests:**

```rust
#[tokio::test] async fn a_pack_with_a_bad_piece_is_refused_before_anything_is_written() {
    // a pack with a good page, a good piece and a piece whose body uses an unknown type:
    // apply errs naming the piece and the pointer; no page, no piece, no settings row written.
}
#[tokio::test] async fn a_pack_upgrade_never_moves_a_pin() {
    // pack v1 installs lib_p v1 and a page placing it; the owner keeps it; pack v2 installs
    // lib_p v2 and the same page (now placing v2): after apply, the page still pins v1, v2 is
    // in the library, and uses(lib_p) shows the page at v1 ("update available").
}
#[tokio::test] async fn a_pack_piece_declared_differently_is_refused() { /* same type and version, another body: err */ }
// cli.rs
#[tokio::test] async fn pack_dry_run_lists_new_pieces() { /* "piece lib_p@1: added" in the dry run, nothing written */ }
```

- [x] **Step 2: Run and see them fail.** **Step 3: Implement.** **Step 4: Run** `cargo test -p karb-server --test compositions --test cli --test demo_packs --test pack_targets --test pack_vars && cargo test -p karb-core --test composition`. Expected: pass; `every_pack_applies_on_the_demo_build_and_twice_adds_nothing` unchanged (no shipped pack carries pieces until 5d).
- [x] **Step 5: Limit and commit.** `feat(pack): packs carry pieces, checked whole before anything is written; never a pin moved (#670)`.

Kernel lines (estimate): about +35 (library.rs `install_batch`). Server: `pack.rs` about +70.

### Task 9: `karb pages detach-all` (the back-out tool)

**Files:** Modify `crates/server/src/pages_cli.rs` (`DetachedAll::Page { slug, detached }`, `detach_all(state, dry_run)` in the shape of `flatten`: every page holding an instance, one `page.change` of `detach` ops, outermost first, as the system actor with `page:write`), `crates/server/src/main.rs` (`PagesCommand::DetachAll { config, dry_run }`); tests in `crates/server/tests/cli.rs`.

- [ ] **Step 1: Write the failing tests:** `detach_all_leaves_plain_nodes_that_render_the_same` (a page with two instances, one nested in a piece; the body HTML before and after differs only in ids of the detached nodes: compare with ids stripped; no stored block has `version` or a `slot` child; one revision per page); `detach_all_dry_run_writes_nothing` (same seed, `--dry-run`: the line per page and "dry run: nothing written"; the stored doc is byte for byte the same).
- [ ] **Step 2: Run and see them fail.** **Step 3: Implement.** **Step 4: Run** `cargo test -p karb-server --test cli`. **Step 5: Commit** `feat(cli): karb pages detach-all to back pieces out (#670)`.

Server lines (estimate): about +70.

### Task 10: Pieces in right-to-left at 360 px (site e2e)

**Files:** Create `web/dashboard/e2e-site/pieces.spec.ts` in the shape of `layout.spec.ts` (log in, create pieces through `POST /v1/commands/composition.save` with the switch on, create a page through `/v1/entities/page` once per brand).

- [ ] **Step 1: Write the test.** A page with: a `lib_` piece (a box with surface inverse holding a heading prop, a text prop and an image slot) placed twice with different props; a grid of columns `{"base": "1", "tablet": "3"}` bound to `site.posts` (three seeded posts) holding a box with `{{item.title}}`; a piece with a list prop of four cards. For each of the three brands × light and dark × 360 and 1280: no horizontal scroll, axe clean, no request to another host, `dir` is `rtl`, the same accessibility tree for every brand. No `toHaveScreenshot` (as 5b's B12).
- [ ] **Step 2: Build and run it under the lock.** `until mkdir ~/.local/share/karbaft-ops/e2e.lock 2>/dev/null; do sleep 20; done; trap 'rmdir ~/.local/share/karbaft-ops/e2e.lock' EXIT; bash /Users/bm/svelte-rust-stack/.worktrees/ui-stage5c-pieces/web/dashboard/scripts/e2e-site-docker.sh pieces.spec.ts layout.spec.ts catalogue.spec.ts; rmdir ~/.local/share/karbaft-ops/e2e.lock`. Expected: pass; no baseline changes.
- [ ] **Step 3: Commit.** `test(site): pieces and repeats in right-to-left at 360 and 1280 (#670)`.

### Task 11: The page schema, records, the limit; the draft pull request

**Files:** Modify `crates/core/tests/fixtures/schemas.json` (named refresh), `crates/core/tests/architecture.rs`, `KERNEL.md`, `docs/adr/README.md`; create `docs/adr/0039-compositions.md` (the next free number: `ls docs/adr` here, on `origin/dev`, and `git ls-tree -r --name-only origin/<branch> -- docs/adr` for each `origin/feat/ui-*`; 0038 is the last on this base).

- [ ] **Step 1: Refresh the page half of `schemas.json`, and only it.** `UPDATE_GOLDEN=1 cargo test -p karb-core --test theme_scale the_page_and_theme_schemas_are_unchanged`, then `git diff`: only `version` on `Block` (and `Node` where the page schema names it). A change under the theme half or in `x-blocks` is a bug. Paste the diff summary into the pull request.
- [ ] **Step 2: The ADR.** Decision: a piece is a Definition version whose variants carry a body (L6); stored once per (type, version) in the `composition` entity, never edited (L8, P2); placed linked by `version` or detached (L7, P12); checked by expansion with the page's own checks at every writer (P9); repeats over a list prop or a public source (L9, P10); facts through Binding (P11); a new version reaches pages only by an approved changeset of pins (L7, 5c-2); packs install, never pin (P15); back-out by `karb pages detach-all` (P20). Name the later move: the AI program's Document primitive (PR #686, AI program revisions and the proposals plan) is the candidate home of the library rows, and adopt becomes a proposal with a dry-run preview.
- [ ] **Step 3: Ledger.** `KERNEL.md` gains a row **Composition** ("A piece: a Definition version with a body, props, slots and repeats; stored immutable per version; linked by pin or detached (ADR 0039, #670)", consumers: the site library, packs; frozen: no); the `Change` row says twelve kinds; the `Node` row adds `version` and `slot`.
- [ ] **Step 4: The limit.** Count A; `CORE_LINE_BUDGET` = L + (A − B); the comment names both counts and this part. `cargo test -p karb-core --test architecture`.
- [ ] **Step 5: The Dockerfile rule.** `git diff origin/feat/ui-layout-edit -- crates | grep -n 'include_str!\|include_bytes!'`: expected none outside `crates/`; say so in the pull request.
- [ ] **Step 6: The whole set once.** `cargo fmt --check`; the two clippy invocations of the 5b-2 pull request; `cargo test -p karb-core && cargo test -p karb-module-blocks && cargo test -p karb-server --test compositions --test layout_render --test catalogue_snapshots --test page_snapshots --test scale_snapshots --test binding_snapshots --test language_public --test node_style --test h0_safety --test demo_packs --test cli --test forms --test booking_flow --test agent_api --test changesets_api --test vocabulary --test entities_api && pnpm -C web/dashboard exec vitest run`. Expected: all pass.
- [ ] **Step 7: Commit, push, open the draft.** `git push -u origin feat/ui-compositions`; `gh pr create --draft --base feat/ui-layout-edit --head feat/ui-compositions --title "feat(site): reusable pieces on the page (UI primitives stage 5c-1) (#670)" --body-file <file under .claude-drafts/>`. The body follows `.github/pull_request_template.md`: what and why (the founder's question "build once, use many times"; L6 to L9, L14; P1 to P13, P15, P19 to P21), `Part of #670`, the box (engine), how it was checked (each binary and its result; B, A, L; that no rendering golden was refreshed; the `schemas.json` and `page_ops.json` diffs; Task 0's differences; the Dockerfile grep), that it stacks on #710 (the page builder switch, wrap and the outline) and waits for the `core-change` label and U12. Report the number with a description in parentheses.

---

## Part 5c-2: using pieces (branch `feat/ui-compositions-edit`)

### Task 12: `composition.save` in changesets

**Files:** Modify `crates/core/src/changeset.rs` (`SIMULATED_COMMANDS` six; `replay` keeps `Vec<PieceDef>` drafts: a `composition.save` op is parsed, its version set to the next one counting drafts, `check_body` and `check_cycles` run inside `with_drafts(&drafts)`, then pushed; every `apply_with` and `canonical` call runs inside `with_drafts(&drafts)`; the `Simulation` gains `pieces: Vec<PieceDef>` (serialized, so the card can show them); `apply_op` writes a `composition.save` op through `entity::create_in` on the approval's transaction, inside `with_drafts` for the following ops; after `commit`, `library::sync`), `crates/core/src/site/library.rs` (the write path shared with the command); tests in `crates/core/tests/changeset.rs`.

- [ ] **Step 1: Worktree.** `/Users/bm/svelte-rust-stack/.worktrees/ui-stage5c-edit` on `feat/ui-compositions-edit` from `origin/feat/ui-compositions`; identity files; `lanes.tsv`. Record B2 and L2.
- [ ] **Step 2: Write the failing tests:** `a_changeset_saves_a_piece_and_places_it` (switch on; ops `[composition.save lib_x, page.change add of lib_x v1]`: proposed; its simulation has the piece and the page; approved: the row exists, the registry has it after commit, the page pins v1); `a_changeset_with_a_bad_piece_is_refused_at_its_op` (an unknown type in the body: refused at op 0 with the pointer under `/input/piece`); `the_overlay_never_outlives_its_call` (after a proposal and after a failed approval, `composition::piece(lib_x, 1)` is `None` until the approval commits); `approval_reads_the_library_again` (a piece removed between proposal and approval: the approval refuses the placement).
- [ ] **Step 3: Run and see them fail.** **Step 4: Implement.** **Step 5: Run** `cargo test -p karb-core --test changeset --test changeset_theme --test composition && cargo test -p karb-server --test changesets_api --test agent_api`. **Step 6: Limit and commit** `feat(changeset): a changeset can save a piece and place it, previewed before anything is written (#670)`.

Kernel lines (estimate): about +70.

### Task 13: Adopt: "update the pages that use this piece"

**Files:** Modify `crates/core/src/site/library.rs` (`uses`, `adopt_ops`); create `crates/server/src/api/compositions.rs` (`GET /v1/compositions/{type}/uses` with `page:read`: `[{page_id, slug, title, instance, version}]`; `POST /v1/compositions/{type}/adopt` with `page:write`, body `{"to": N}`: `adopt_ops` then `state.changesets.propose(ctx, summary, ops, None)`; 409 `composition.none` when no use moves), `crates/server/src/api/mod.rs` (the routes); tests in `crates/server/tests/compositions.rs`.

- [ ] **Step 1: Write the failing tests:**

```rust
#[tokio::test] async fn a_linked_piece_changes_pages_only_through_adopt() {
    // three pages pin lib_p v1; save v2: every page still renders v1 (bodies unchanged byte
    // for byte); adopt to 2: a proposed changeset, pages unchanged until it is approved.
}
#[tokio::test] async fn adopt_previews_every_affected_page() {
    // the changeset's changes list three pages; GET /v1/changesets/{id}/preview/{page_id} for
    // each is 200 with the banner and v2's markup; a fourth page that pins nothing is 404.
}
#[tokio::test] async fn adopt_can_be_undone_by_pinning_back() {
    // approve; adopt to 1: one changeset back; approve: every page renders as before adopt.
}
#[tokio::test] async fn declining_adopt_changes_nothing() { /* reject: pages and rows unchanged */ }
#[tokio::test] async fn a_detached_use_is_not_moved() { /* a page that detached lib_p is not in uses() or the changeset */ }
```

- [ ] **Step 2: Run and see them fail.** **Step 3: Implement.** `uses` scans `site_page` rows (`json_extract` cannot see nested children, so it reads each page through `Page::lenient` and `walk`, keeping instances whose type matches). **Step 4: Run** `cargo test -p karb-server --test compositions --test changesets_api`. **Step 5: Limit and commit** `feat(site): adopt: one changeset pins every linked use to a new version, previewed page by page (#670)`.

Kernel lines (estimate): about +60. Server: `api/compositions.rs` about +70.

### Task 14: The assistant

**Files:** Modify `crates/core/src/definition.rs` (`VOCABULARY` gains `"x-compositions", Field, Array, "the site's pieces a page may place (added by the kernel)"`), `crates/core/src/site/change.rs` (`ops_schema` adds `x-compositions` beside `x-blocks`: for each type in the registry with region `page`, its latest version as `{type, version, label, description, schema, slots, variants: [ids]}`; built when the schema is asked for, so new pieces appear on the next turn), `crates/core/src/agent/turn.rs` (one sentence), `crates/core/tests/definition.rs` (23 keywords; named), `crates/core/tests/agent_turn.rs`.

The sentence, appended after the containers sentence: "The site may have pieces, listed in x-compositions: place one with add {node: {id, type, version, props, children}}, where each children entry is a slot {type: slot, props: {name}, children: [blocks]}; pin {id, version} moves one use to another version, detach {id} turns a use into the page's own blocks, and composition.save proposes a new piece or a new version. A new version changes no page until the owner approves a pin for each use. Prices, counts and stock are never written as text: show them by binding a grid or stack to a source ({from, where, limit}) whose one child shows {{item.<field>}}."

- [ ] **Step 1: Write the failing tests:** `the_assistant_proposes_a_piece_through_a_changeset` (switch on; the fake model calls `composition__save` with a piece and `page__change` placing it: one changeset whose simulation holds the piece and the page; nothing is written before approval); `the_assistant_is_refused_what_a_person_is_refused` (the same piece with a raw style value and with a cycle: the tool result names `style.value` and `composition.cycle` at the op, as `composition.save` gives a person; with the switch off: `layout.off`); `the_assistant_sees_the_pieces` (the `page__change` tool's `ops` schema has `x-compositions` listing the latest version of a saved piece); `the_assistant_and_the_editor_offer_the_same_ops` passes with twelve kinds.
- [ ] **Step 2: Run and see them fail.** **Step 3: Implement.** **Step 4: Run** `cargo test -p karb-core --test agent_turn --test definition && cargo test -p karb-server --test agent_api --test vocabulary`. **Step 5: Limit and commit** `feat(agent): the assistant places and proposes pieces through changesets (#670)`.

Kernel lines (estimate): about +25.

### Task 15: The dashboard's piece model

**Files:** Create `web/dashboard/src/lib/api/compositions.ts` (`listPieces()` over `GET /v1/entities/composition`; `savePiece(piece, baseVersion)` over `composition.save`; `pieceUses(type)`, `adopt(type, to)`), `web/dashboard/src/lib/widgets/pieces.ts` (`pieceDefs(rows)`: the latest version of each type as a `BlockDef`-shaped entry with `version`, `slots`, `region`; `fieldsOf(block, defs)` for the save dialog; `toPiece(selection, ticked, meta)`; `nodeToDoc(root)`, the inverse of the kernel's `PageDoc::to_node` for a template); modify `web/dashboard/src/lib/types.ts` (`BlockDef.version?`, `slots?`, `region?`), `pageOps.ts` (`PageJournal.record` accepts `pin`; `replay` applies it with `pinDoc`; `detach` is never journalled: the editor saves it at once, P-note below); tests `pageOps.test.ts`, `widgets/pieces.test.ts` (create).

- [ ] **Step 1: Write the failing tests:** `pieceDefs keeps the latest version of each type and leaves templates out of the picker`; `toPiece makes ticked fields props and the rest literal` (a box holding a heading and an image: ticking the heading's text gives `schema.properties.title`, the body's `{{props.title}}`, `fixtures[0].title` the current text; the image stays literal); `nodeToDoc is the inverse of the tree for every shared case` (for each `page_ops.json` case's `before`, through the same `withSectionIds` rule); `the journal replays a pin`; the editor-case test applies `pin` with `pinDoc`.
- [ ] **Step 2: Run and see them fail.** `pnpm -C web/dashboard exec vitest run src/lib/pageOps.test.ts src/lib/widgets/pieces.test.ts`. **Step 3: Implement.** **Step 4: Run** `pnpm -C web/dashboard exec vitest run && pnpm -C web/dashboard check`. **Step 5: Commit** `feat(dashboard): pieces as editor data: the library, props from a selection, a page from a template (#670)`.

### Task 16: The editor: picker, instance card, slots, save as piece, pin, detach, adopt, templates, the changeset card

**Files:** Create `web/dashboard/src/lib/widgets/PiecePicker.svelte`, `PiecePicker.test.ts`, `SavePiece.svelte`; modify `BlockCard.svelte`, `Outline.svelte`, `Outline.test.ts`, `Blocks.svelte` (reads `listPieces()` once with the switch, as it reads `getSettings('layout')`; off or on error: no piece anywhere), `BlockPicker.svelte` (a group «قطعه‌های سایت» from `pieceDefs` when the switch is on), `ChangesetCard.svelte` (`shown()` counts a `composition.save` op as shown when `pieces` holds it; a line «قطعهٔ تازه: <label>، نسخهٔ N» per piece; a pin shows as «<label>: نسخهٔ M به N»), `ChangesetCard.test.ts`, `web/dashboard/src/routes/e/[type]/[id]/+page.svelte` (pin and detach save at once: they send the journal and the diff with the op last, then reload, as approval reloads today; «ذخیره به‌عنوان الگوی صفحه» on a page), `web/dashboard/src/routes/e/[type]/+page.svelte` (for `page`: «صفحهٔ تازه از الگو» lists the templates and creates the page from `nodeToDoc`), `messages/ui.ts`, `messages/en/ui.ts`, `messages/index.ts` and `messages/en/*` (`OWNER_FIELDS` for every new code).

What the owner gets (switch on; with it off and no instance on the page, the DOM is today's, as `with the builder off a page without containers shows today's editor` already proves):
- The picker «افزودن بلوک» has a group «قطعه‌های سایت»: each piece with its label and hint; choosing one adds an instance at its latest version with the first fixture's props.
- An instance's card: title «<label> · نسخهٔ N»; its props form (`SchemaForm` over the piece's schema); one nested `Outline` per slot, titled with the slot's label, with its own picker limited to the slot's `accepts` and `max`; «جدا کردن» (detach, with a confirm: «این قطعه از این پس فقط مال همین صفحه است و تغییرهای بعدی قطعه به آن نمی‌رسد.»).
- When a newer version exists: «نسخهٔ تازه‌تر هست (N)» with «فقط همین‌جا» (a pin, saved at once) and «همهٔ صفحه‌ها» (adopt: opens the changeset card with every affected page and its preview link).
- On any selected block or container card (the 5b-2 «انتخاب» checkbox, one selected): «ذخیره به‌عنوان قطعه» opens `SavePiece.svelte` (name, hint, and the field list of P17 with «قابل تغییر در هر استفاده»); saving calls `composition.save` and replaces the selection with an instance of the new piece (the owner sees the swap and saves the page as usual).

- [ ] **Step 1: Write the failing tests** in `PiecePicker.test.ts` (`lists the site's pieces only with the builder on`, `placing a piece adds an instance at its latest version`), `Outline.test.ts` (`save a selection as a piece`, `fill a slot`, `a slot refuses what it does not accept`, `update available offers here or everywhere`, `detach asks first`), `ChangesetCard.test.ts` (`a saved piece is shown, not flagged as unseen`, `pins show their versions`). `Blocks.test.ts` passes unchanged.
- [ ] **Step 2: Run and see them fail.** **Step 3: Implement.** **Step 4: Run** `pnpm -C web/dashboard exec vitest run && pnpm -C web/dashboard check && pnpm -C web/dashboard lint && pnpm -C web/dashboard lint:styles`. **Step 5: Commit** `feat(dashboard): place, fill, save, pin, detach and update pieces in the outline (#670)`.

### Task 17: The editor's e2e

**Files:** Modify `web/dashboard/e2e/content.spec.ts` (the mock answers `GET /v1/entities/composition` with one piece row and `GET /v1/settings/layout` as each test needs).

- [ ] **Step 1: Write three tests,** each pressing «فرم» first (`await page.getByRole('group', { name: 'شیوهٔ ویرایش' }).getByRole('button', { name: 'فرم' }).click();`):
  - `page editor: placing a piece sends one add with a version`: switch on; in «بخش ۱» open the picker, choose the piece; save; the body sent to `page.change` is `{page_id: 'about', version: 2, ops: [{op: 'add', parent: <section id>, after: <last id>, node: {id: expect.any(String), type: 'lib_..', version: 1, props: {..fixture}, children: [{type: 'slot', ..}]}}]}`.
  - `page editor: with the page builder off no piece is offered`: the layout group 404; no «قطعه‌های سایت» group, no «ذخیره به‌عنوان قطعه».
  - `page editor: update available opens one changeset for every page`: the mock lists versions 1 and 2 and a page pinning 1; pressing «همهٔ صفحه‌ها» posts `/v1/compositions/<type>/adopt` with `{to: 2}` and shows the returned changeset's card.
  Existing tests and screenshots are untouched.
- [ ] **Step 2: Run under the lock.** `until mkdir ~/.local/share/karbaft-ops/e2e.lock 2>/dev/null; do sleep 20; done; trap 'rmdir ~/.local/share/karbaft-ops/e2e.lock' EXIT; bash /Users/bm/svelte-rust-stack/.worktrees/ui-stage5c-edit/web/dashboard/scripts/e2e-docker.sh e2e/content.spec.ts e2e/settings.spec.ts e2e/catalog.spec.ts; rmdir ~/.local/share/karbaft-ops/e2e.lock`. Expected: pass; no baseline changes.
- [ ] **Step 3: Commit.** `test(dashboard): placing a piece and updating its pages from the editor (#670)`.

### Task 18: Records, the limit, the draft pull request

- [ ] **Step 1: The ADR 0039 gains a section** "Using pieces (part 5c-2)": P4, P14, P16, P17, the assistant's sentence.
- [ ] **Step 2: Ledger.** `KERNEL.md`: the Changeset row's consumers gain "pieces"; the Composition row gains "adopt".
- [ ] **Step 3: The limit.** Count A2; `CORE_LINE_BUDGET` = L2 + (A2 − B2), with both counts.
- [ ] **Step 4: The Dockerfile rule** grep, as Task 11 Step 5.
- [ ] **Step 5: The whole set once:** as Task 11 Step 6, plus the dashboard's `pnpm -C web/dashboard e2e:docker` and `bash web/dashboard/scripts/e2e-site-docker.sh` under the lock (no `--update-snapshots`).
- [ ] **Step 6: Push and open the draft** with `--base feat/ui-compositions --head feat/ui-compositions-edit`, title `feat(dashboard): use pieces: picker, save as piece, adopt with a preview, the assistant (UI primitives stage 5c-2) (#670)`; the body as Task 11's, with P4, P14, P16 to P18.

---

## Back-out

- **5c-2:** revert. Pieces already placed stay and render (5c-1 reads them); a proposed adopt changeset that is still open fails its replay with `command.forbidden` for `composition.save` ops only (pins replay as `page.change`); reject open ones first.
- **5c-1:** on each site whose pages hold instances, `karb pages detach-all --config <cfg> --dry-run`, then without `--dry-run` (every instance becomes the page's own nodes, one revision per page; the pages render the same on 5b); turn off nothing else; then revert. Without detach-all, a 5b binary reads such a page (`Block` has no `deny_unknown_fields`, so `version` is ignored), skips each instance at render with a warning (unknown type) and refuses to save the page through the editor (`block.unknown`). The `site_composition` table stays, unread (a 5b binary does not register the entity, so the table is never touched). A source repeat on a page (a grid with a source `bind`) is refused by a 5b binary's `check_binds` on save (`node.bind`) and rendered by it as a grid holding its one template child with the literal `{{item.title}}` text: before the revert, replace such grids (they are few and listed by `detach-all --dry-run`, which also reports repeats) or unbind them.

## The kernel line estimate

Measured so far against estimates: stage 1 +341 (190), stage 2 +830 (240), part 3a +276 (80), 3b +624, 4a +490, 4b +331, 5a −516, 5b-1 +391 (545), 5b-2 +167 (185). The last two came in under their estimates (0.7 and 0.9 times); the earlier ones were 1.2 to 3.5 times over. Lines in `crates/core/src` only.

| Task | Kernel lines (estimate) | Where |
|---|---|---|
| 1 Vocabulary | +60 | definition.rs, page.rs, node.rs, action.rs, blocks.rs |
| 2 Format, registry, overlay | +170 | composition.rs +150, node.rs +15 |
| 3 Expansion | +200 | expand.rs |
| 4 Checks after expansion, repeats | +220 | composition.rs +170, source.rs +40, page.rs +10 |
| 5 Library | +190 | library.rs +180, module.rs +6 |
| 6 Pin, detach, gate | +90 | change.rs +85, turn.rs +2 |
| 7 Rendering | +25 | translatable.rs (server about +90) |
| 8 Packs | +35 | library.rs `install_batch` (server about +70) |
| 9, 10 Back-out, site e2e | 0 | server about +70 |
| **5c-1** | **about +990** (expect +800 to +1,500) | |
| 12 Changesets | +70 | changeset.rs |
| 13 Adopt | +60 | library.rs (server about +70) |
| 14 Assistant | +25 | definition.rs, change.rs, turn.rs |
| **5c-2** | **about +155** (expect +120 to +250) | |
| **5c** | **about +1,145 (expect +920 to +1,750)** | The index estimated +600 to +1,100 |

The index's range is low for three reasons it did not count: the expansion is its own module (+200) because the server, the checks and `detach` all need it; checking by expansion needs the synthetic page and pointer rewriting (+40); and the library's safety for the generic commands (the hooks of P2, about +50) exists because `ModuleBuilder::entity` always generates them. If the founder takes P2 (c), about −20; if he takes P10 (c) nested repeats, about +60.

## What is not hidden

- A piece version saved through the generic `composition.create` is checked like `composition.save` but reaches the registry only at the next composition command or boot (P3); until then placing it is refused, never wrong.
- A refusal from the entity's hooks (update, a taken version, a used version) reaches the generic API as a plain error, not a field error (P2).
- Item values in a source repeat are checked against their block's schema only at render; a bad item is skipped with a warning (P9).
- "Facts come through Binding" is structural for sources and an instruction for list props (P11).
- Expanded ids may be up to 84 characters (P6); stored ids stay at most 40.
- No repeat inside a repeat, and no form, booking, reading block or piece inside a repeated child (P10).
- A page template is a copy; a change to the template reaches no page made from it (L14).
- The registry is process-wide; site pieces of two test sites in one test process share it, so tests use unique type names.
- Module pieces and the built-in blocks' version 2 wait for 5d (P15).
- The literal text of a piece body is not translatable (P18).
- 5c-1 alone has no adopt flow and an assistant that does not know pieces; a person can pin one use at a time with `page.change`.

## Where the index, the RFC and the code disagreed (the code wins)

1. **"Adopt needs one preview per affected page: a page parameter on the preview route, or one changeset per page"** (index, open point): the route already takes a page (`/v1/changesets/{id}/preview/{page_id}`, `crates/server/src/api/changesets.rs: preview`), and `ChangesetCard.svelte` already lists each changed page with its preview link. Adopt is one changeset of `page.change` pins (P14).
2. **`SIMULATED_COMMANDS` gains `composition.save` and `composition.adopt`** (index, safety point 5): pins are `page.change` ops the replay already handles, so only `composition.save` is added (P14).
3. **"`ExprPath` opens the roots `props` and `item`"** (index): `ROOTS` already lists `item` (`crates/core/src/site/action.rs`); `item` is refused in `on_errors`, not in `parse`. And `on_errors` accepts any one-segment path naming a posted field whatever its root (`Ok(p) if p.segments.len() == 1 && acts.posts.contains(..)`), so adding `props` to `ROOTS` alone would let `{{props.name}}` pass as a form field; `action_of` then takes `segments[0]` regardless of the root. Task 1 makes `on_errors` refuse every root but `form` and adds `a_props_path_is_never_a_form_field`.
4. **"An `Entity` with no update path"** (index, open point): `ModuleBuilder::entity` always generates `<type>.create`, `.update`, `.delete` (`crates/core/src/module.rs`, `crud_commands` at boot), and the owner's role holds every permission. Immutability is held by the hooks (P2), on the redirects module's precedent.
5. **`x-compositions` "the picker's list in the page schema"** (index file table): the page entity's schema is built once at boot (`page::refresh_catalogue` runs once), so a site's pieces would be stale there; `PageChangeInput`'s schema is generated on every call (`ErasedCommand::input_schema` runs `schema_for!` each time). `x-compositions` goes into `ops_schema` only (the assistant), and the editor reads the library through `GET /v1/entities/composition`.
6. **"`sdk::catalogue` gains pieces (a module ships `PieceDef`s)"** and safety point 1's "installed by a module or the base catalogue (`sdk::catalogue::install`, boot fails)" (index, 5c): no module ships a piece in 5c; the install path arrives with its first consumer in 5d, with the same `check_body` (P15).
7. **"An unknown version falls back to the type's version 1 with a warning"** (index): a site or pack piece has no version 1 template; it renders nothing (P19).
8. **The shared case "pin a stored hero to its version 2"** (index): needs 5d's twins; it moves to 5d. 5c's pin case uses a test piece.
9. **`PieceDef.region: &'static str`** (index sketch): a piece comes from a stored row, so its strings are owned and `region` is an enum (`Region`).
10. **"`page.change` gains four kinds" in 5c** (index, safety point 5): 5b added two (`unwrap`, `wrap`); 5c adds two (`pin`, `detach`), twelve in all, which the index's review focus states correctly.
11. **`check_cycles(p: &PieceDef) -> Result<(), FieldErrors>`** (index sketch): with immutable versions and placements only of existing versions, a cycle can only form inside one batch (a pack installing several pieces at once) or by a piece placing its own version; `check_cycles` takes the batch (Task 4's `a_cycle_through_another_composition_is_refused` is written as a batch).
12. **`bind` on a container** (index: "B4 widened to containers"): four places refuse `bind` on a node that does not read today: `node::refuse_common`, `change::check_new`, `ChangeOp::Bind`'s arm in `apply_one`, and `source::check_binds`; Tasks 4 and 6 change each for `stack` and `grid` only.
13. **The RFC §5.7 shape** `{id, version, label, hint, description, slots, tree}` and §5.10's op names `pin_composition`, `detach`: the program took L6 (a Definition version whose variants carry bodies) and the code's op names are one word (`pin`, `detach`), as every other kind is.
14. **The RFC §5.7's three homes** (the catalogue crate, a pack or theme package, the site's library): theme packages carry no pieces in this stage; the catalogue crate's pieces are 5d.
15. **The brief's standing rule** "No kernel change in this run" (`2026-12-20-opus-ui-brief.md`, rules for every agent) against the approved program: both parts are kernel pull requests behind the `core-change` label, as stages 1 to 5b were.
16. **The Dockerfile on this base** has no `COPY design ./design`, which `dev` gained in #708 (the Dockerfile fix); the stack gets it when it meets `dev`. This plan adds no file read outside `crates/`, `themes/`, `packs/`.
17. **`ChangesetCard.svelte: shown()`** flags any op whose effect is not in `changes` as unseen; a `composition.save` op would be flagged; Task 16 teaches the card about `pieces` (not mentioned in the index).

## How this plan was checked

Read on `feat/ui-layout-edit` (`/Users/bm/svelte-rust-stack/.worktrees/ui-stage5b-edit`, `a00f8e13`), reading and `grep` only, nothing compiled: `crates/core/src/definition.rs` (all: `VOCABULARY` 22 keywords, `WIDGETS`, `Kind { Block, Record }`, `VariantInfo`, `Definition.slots: Vec<String>` serialized always, `accepts`, `style`); `crates/core/src/site/blocks.rs` (all: `BlockDef` with `layout`, `Accepts`, `Layout::LEAF`, `Owner`, `Catalogue`, the `TABLE` of `&'static` entries, `KERNEL_TYPES` four, `check_base_block`, `install_into`, `check_module_block` "a module block is a leaf", `accepts_of`, `style_of`, `is_container`, `reads_of`, `acts_of`, `block_translatable`, `block_errors`, `missing_alt`, `props_valid`); `node.rs` (all: `Node` without `version`, `Style` sixteen keys, `STYLE_KEYS`, `page_accepts`, `style_allowed`, `style_schema`, `check_limits` 8/400/48, `check_nesting`, `refuse_common`, `block_node`, `node_block`, `to_node`, `from_node`, `doc_pointer`, `doc_blocks`, `for_each_block_mut`); `page.rs` (all: `Block` with `children`, `RESERVED`, `catalogue`, `with_catalogue`, `refresh_catalogue`, `Page::lenient`, `Page::check` and its call order); `change.rs` (all: ten kinds, `ApplyRules`, `gate`, `check_new`, `apply_one` including the private `detach` helper, `apply_tree`, `apply`, `apply_with`, `add_block` refusing containers, `ops_schema`, `PageChange::execute` reading `layout_on_in`, `commands`); `source.rs` (all: `Bind` with `deny_unknown_fields`, `BlockRead`, `MAX_ITEMS` 48, `MAX_BOUND` 8, `bind_errors`, `binding_of`, `read`, `check_binds`); `action.rs` (all: `ROOTS` with `item`, `ExprPath::parse`, `on_errors`, `action_of`, `check_ons`); `site/mod.rs` (`SiteModule::register`); `site/module.toml`; `entity/mod.rs` (`Entity` and its hooks, `EntityDef::of`, `definition`, `EntityStore::pool` crate-private, `changed` over the broadcast `Bus`, `create_in`, `update_in` with `on_updated` last); `entity/commands.rs: crud_commands`; `module.rs` (`ModuleBuilder::entity`, `store_commands`, the boot loop generating crud commands); `command.rs` (`CommandError`, `authorize`, `input_schema` per call); `changeset.rs` (`SIMULATED_COMMANDS` five, `SETTINGS_GROUPS`, `Simulation`, `simulate`, `propose`, `view`, `replay`, `rules`, `approve`, `apply_op`); `agent/turn.rs` (`INSTRUCTIONS`, `PAGE_OPS`, the toolbox built from `SIMULATED_COMMANDS`); `settings/mod.rs: layout_on_in`; `crates/modules/redirects/src/lib.rs` (hooks that refuse); `crates/server/src/public.rs` (`bound_data`, `RenderCx`, `render_node`, `render_container`, `render_block`, `render_page`, `render_page_in`); `action.rs: of_block`; `booking.rs: block_view`, `booking_block`; `api/changesets.rs` (routes, `preview` per page); `pack.rs` (`Pack` with `deny_unknown_fields`, `apply` and its order); `pages_cli.rs: flatten`; `main.rs` (`PagesCommand`); `app.rs: build_parts`; `deploy/Dockerfile` (COPY lines; `origin/dev`'s too); tests: `crates/core/tests/action.rs` (names, the grammar cases), `source.rs`, `page_change.rs` (names, the fixture helper), `agent_turn.rs: the_assistant_and_the_editor_offer_the_same_ops`, `definition.rs: every_keyword_is_listed_once_and_starts_with_x` (22), `architecture.rs` (`CORE_LINE_BUDGET` 30,068; measured 30,063), `crates/core/tests/fixtures/page_ops.json` (keys, ten kinds, 40 cases), `crates/server/tests/catalogue_snapshots.rs` (`KEYS`), `vocabulary.rs`, `h0_safety.rs`, `cli.rs`, `changesets_api.rs` (names); the goldens holding `"slots": []`; the dashboard: `pageOps.ts` (types, `KINDS`, `journalled`, `replay`, `PageJournal`, `pageChange`), `widgets/outline.ts` (`Block`, `OutlineCx`, `isContainer`), `Outline.svelte` (all), `BlockCard.svelte` (props and tools), `ChangesetCard.svelte` (`shown`, the per-page preview link), the `widgets/`, `api/`, `messages/`, `e2e/`, `e2e-site/` and `scripts/` listings; the stage 5 index, the 5b plan, RFC §5.3 to §5.10, `STATE.md` and the 5b-2 pull request body.

Not determined: whether `schemars` names `PieceDef`'s nested `Node` in the entity schema in a way `check_schema` and the dashboard's list view accept (Task 5 runs `vocabulary.rs`); the exact error shape a hook's `anyhow` refusal takes through `/v1/entities` and `/v1/commands` (P2 says plain error; Task 5 records it); whether `diffDoc` needs a change to carry `version` and `slot` children on an added instance (Task 6 Step 4 says to fix it there if a case fails); how many nodes the default theme's twins will need in 5d (which decides whether 400 nodes is enough for pages built of pieces: `limits_hold_after_expansion` measures today's limits, not that question); the next free ADR number when the part is committed; whether `json_extract` over nested children could replace `uses`' page-by-page scan (Task 13 reads every page, fine for a site's tens of pages).
