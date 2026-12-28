# UI Primitives Stage 5b: Layout Primitives, Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** A page can be arranged freely. Inside today's sections a block may now hold `children`: three containers (`stack`, `grid`, `box`) hold any page block, to the existing limits, and three small leaves (`heading`, `button`, `divider`) join `text` and `image` as the pieces they hold. Containers are styled by named steps of the site's own scales, some of which change by screen size. One recursive renderer draws them; `wrap` and `unwrap` join the shared operations; a per-site switch decides whether the editor and `page.change` offer new containers; the page editor gains an outline of the tree; `karb pages flatten` makes a page readable by the binary before this part. Every page stored today renders byte for byte as before, proved by the existing goldens without a refresh.

**Architecture:** No second stored shape (index decision L2): `Block` gains `children: Vec<Block>`, empty and absent on every page stored today. Which children a type takes and which style keys it takes become data on the block's entry (`BlockDef.layout`), declared by the catalogue crate (`crates/modules/blocks`, part 5a) and checked by the kernel. `page_accepts` and `style_allowed` read that data instead of hard-coding two levels. Every walker that reads a page (`PageDoc::blocks`, `node::doc_blocks`, `to_node`, `from_node`, translation, the renderer's per-block data) walks every depth. The renderer renders a leaf exactly as today (`render_block`, unchanged) and a container by rendering its children first and then its own small template with the children as safe strings; layout CSS is emitted into the page's existing `<style data-page-style>` only for the keys and values the page uses, after today's rules, so a page with no container gets the same bytes. The switch is a new settings group `layout`, read by the three places that apply `page.change` operations; it never changes what renders.

**Tech Stack:** Rust 2024, schemars 1, serde_json (no `preserve_order`), jsonschema, minijinja; SvelteKit 2 with Svelte 5 runes, vitest, Playwright. No new dependency.

**Spec:** the stage 5 index `docs/superpowers/plans/2026-12-21-ui-primitives-stage5.md` (in the 5a worktree; Part 5b, decisions L1 to L16, the seven safety points, "Contracts and their tests"); the 5a plan beside it (its task shape, and what 5a built: one table with owners, `sdk::catalogue::install`, `KERNEL_TYPES`, `check_base_block`); the page-model RFC `docs/superpowers/specs/2026-12-20-page-model-layout-as-data-rfc.md` (§5.4 node tree, §5.5 style, §5.9 editing, §5.10 one change model); the stage 3 plan (3b's `node_css`); ADR 0033 (Node), 0034 (Change), 0035 (Scale), 0036 (Binding), 0037 (catalogue out).
**Status:** part of the program the founder approved on 2026-12-20 ("go till the end"); the decisions below are this plan's defaults and wait for his eye. **Issue:** #670 (UI primitives program).
**Code read:** `/Users/bm/svelte-rust-stack/.worktrees/ui-stage5a-catalogue` at `d1402e7e` (branch `feat/ui-catalogue-out`: part 5a on top of stage 4; kernel 29,505 lines against a limit of 29,510).

## The pull requests

| Part | Branch | Base | What it does | Behaviour |
|---|---|---|---|---|
| 5b-1 Layout on the page | `feat/ui-layout` | the branch of part 5a (`feat/ui-catalogue-out`) | `BlockDef.layout`; per-screen values; the six primitives in the crate and their templates; nesting at any depth in today's stored shape; the checks; the recursive renderer; layout CSS; `unwrap`; `karb pages flatten`; the site e2e in right-to-left at 360 px | New only for a page that holds a container (made through the API, a pack's page or `page.change`'s existing `add`); nothing changes for any other page |
| 5b-2 Arranging a page | `feat/ui-layout-edit` | `feat/ui-layout` | The `layout` settings group (the switch) and its gate; `wrap`; the assistant's sentence; the page operations at any depth in the dashboard; the outline in the page editor; the dashboard e2e | New only on a site whose switch is on; with it off the editor is what it is today |

Decision B1 below says why two. Each is a kernel pull request with the founder's `core-change` label, opened as a draft, marked ready in the order of kernel pull requests (U12) or when the founder says so.

## Global Constraints

- Kernel changes need the founder's `core-change` label; never add it. **Never merge, never update a branch from `dev`, never run `gh pr update-branch`;** only the session `release-agent` merges. If `feat/ui-catalogue-out` moves, rebase `feat/ui-layout` onto it, and `feat/ui-layout-edit` onto `feat/ui-layout`.
- Issue and pull request comments and edits only through `~/.local/share/karbaft-ops/gh-karbaft` (`pr-comment`, `pr-edit`, `pr-ready`; body files under the scratch directory or `.claude-drafts/`).
- The kernel line limit (`CORE_LINE_BUDGET` in `crates/core/tests/architecture.rs`, today 29,510) moves in each commit by exactly what that commit adds to `crates/core/src` (the rule 5a's build used: count before and after with `find crates/core/src -name '*.rs' | xargs cat | wc -l`), with both counts in the commit message and the pull request.
- **Behaviour does not change for any page stored today.** At every commit, without `UPDATE_GOLDEN` or `UPDATE_FIXTURES`, these pass with their files untouched: `crates/server/tests/fixtures/golden/home.html`, `page.html`, `not_found.html` (`language_public.rs: persian_site_renders_unchanged`); `every_block.html`, `packs.txt`, `pack_fields.txt` (`page_snapshots.rs`); `looks.txt`, `type_pairs.txt`, `choices.txt` (`scale_snapshots.rs`); `bound_blocks.txt`, `form_outcomes.txt` (`binding_snapshots.rs`); `catalogue.json`, `block_errors.txt` (`catalogue_snapshots.rs`); `crates/core/tests/fixtures/derived_css.txt`; `web/dashboard/src/lib/messages/field-codes.json`; `web/dashboard/e2e/fixtures/preview.json`. Three test loops that build "every block" from the catalogue gain a one-line filter on the new group `layout` in Task 3 (decision B11): a filter in test code, never a refreshed golden. A diff in any file above is a bug to fix.
- **Named refreshes, each with its diff read and pasted into the pull request:** `crates/core/tests/fixtures/schemas.json` (the page half gains `children`, the new style keys, the six entries and the `layout` group; Task 9; the theme half must not change); `web/dashboard/e2e/fixtures/settings.json` (gains the `layout` group; Task 10).
- **Stored data stays valid.** No row is rewritten in place. `children`, the new style keys and the `layout` group appear only when an owner, a pack, the API or the assistant writes them.
- **Rungs 1 and 2 only.** Every new style value is a named step; raw values, raw CSS and raw HTML stay refused. No primitive adds a `<script>` (the public page keeps its 2 KiB decorative budget, FD-27).

> *lifted, 28 December 2026, FD-80: this default is no longer a refusal; the rule is now "allowed, with measuring" (FD-80, `docs/architecture/reviews/2026-12-07-fable/FOUNDER_DECISIONS.md`). The text above stays as written.*
- **Logical properties only** in every emitted rule (the list `node_css_uses_logical_properties_only` refuses: `left`, `right`, `-top`, `top:`, `bottom`, `margin:`, `{width:`, `;width:`, `height`).
- Local runs: named test binaries only; `export CARGO_BUILD_JOBS=3`; the shared `export CARGO_TARGET_DIR=/Users/bm/.cache/karbaft-ui-stages-target`; `df -h /` before a cold build (not under 60 GB free; then take the dashboard-only steps and say so); `pnpm -C web/dashboard install --frozen-lockfile && pnpm -C web/dashboard build` before any `karb-server` test in a new worktree (`crates/server/build.rs` embeds the dashboard). Docker e2e only under the standing lock, as one shell command: `until mkdir ~/.local/share/karbaft-ops/e2e.lock 2>/dev/null; do sleep 20; done; trap 'rmdir ~/.local/share/karbaft-ops/e2e.lock' EXIT; <command>; rmdir ~/.local/share/karbaft-ops/e2e.lock`.
- zsh is the shell: quote globs (`'docs/adr/003*'`), use absolute paths. Plain English in code comments and documents, no em dashes. Dashboard wording in `web/dashboard/src/lib/messages/*.ts` with its English counterpart under `messages/en/`.
- `pnpm`, never `npm`.

## Review Focus

1. **Today's pages are untouched** (Global Constraints): every golden above passes without a refresh at every commit; `a_page_without_children_is_stored_as_before` holds for every pack page; a page without a container emits no layout rule and no `l-` class.
2. **One rule per question, read from data.** Which child a parent takes (`accepts`) and which style key a type takes (`style`) are on the block's entry and read by `page_accepts`, `style_allowed`, `Page::check`, `from_node`, `apply_tree` and the editor; no walker knows "two levels" by hand (`no_walker_knows_the_two_levels_by_hand` still passes, unchanged).
3. **The limits and the guarantees hold at any depth:** depth 8, 400 nodes, 48 children, 8 reading blocks, ids unique page-wide; a form, a booking and a bound posts block work inside a container; a page at the limits renders under the fuel.
4. **Right-to-left first:** logical properties only; every primitive at 360 px with no horizontal scroll and axe clean, in three brands, light and dark.
5. **The switch is a product gate, not a security rule:** with it off nothing a visitor sees changes, a stored container still renders and can be edited, removed or unwrapped; only new containers (`add` holding one, `wrap`) are refused with `layout.off`.

## Decisions this part takes (defaults, for the founder's eye)

The first option is the default. Each was taken on the code as it stands on `feat/ui-catalogue-out`.

| # | Question | Default | Other option(s) | Why the default |
|---|---|---|---|---|
| B1 | One pull request or two | **(a)** Two: 5b-1 puts layout on the page (model, checks, primitives, renderer, CSS, `unwrap`, flatten); 5b-2 makes it editable (switch, gate, `wrap`, assistant, outline) | (b) One pull request | The same reasoning stages 2, 3 and 4 used (2a/2b, 3a/3b, 4a/4b): each part is useful alone and reviewable in one sitting, and the kernel limit moves in two measured steps. 5b-1 alone already lets a pack page, the API or the existing `add` operation arrange a page; 5b-2 alone would have nothing to edit. The cost: until 5b-2 lands there is no switch, so `page.change`'s existing `add` can place a container on any site (the assistant is not told how, and every assistant edit still needs the owner's approval); the editor offers nothing new. If the founder wants the switch from the first day, (b) |
| B2 | Where a type says what it holds and which style it takes | **(a)** One new field on `BlockDef`: `layout: Layout { accepts: Accepts, style: &'static [&'static str] }`, with `Layout::LEAF` for every block today | (b) Two fields `accepts` and `style_keys` (the index's sketch). (c) Inside `BlockData` (whose `NONE` most literals use) | One field, one constant for the 27 struct literals that must name it (17 in the crate, 2 chrome, the shop's, 7 in tests), and one place for the rule "a leaf takes `BLOCK_STYLE`". (c) would be fewer edits but `BlockData` is "what a block reads and runs", a different question |
| B3 | Where the primitives' templates live | **(a)** `themes/default/blocks/stack.html` and its five siblings | (b) `themes/default/layout/<type>.html` (the index), widening `check_base_block`'s "a base template is under `blocks/`" | No kernel rule widens; `every_catalogue_template_is_in_the_default_theme` covers them as it is; a theme package overrides them where it overrides every block |
| B4 | Which keys change by screen size | **(a)** Five: `direction`, `columns`, `align`, `justify`, `pad`. `gap` stays one step | (b) The index's six, with `gap` responsive | `Style.gap` is the section's `gap` (`Option<SpaceStep>`, stored flat on `Section`), and five stage 3b tests construct and compare it as a plain step (`crates/core/tests/node.rs`: `a_style_has_only_the_known_keys`, `from_node_refuses_what_todays_shape_cannot_hold`, `section_style_round_trips_through_the_tree`). Making it `Responsive` changes the section's schema and its editor form for no consumer: none of the 14 layout templates changes a gap by screen. One more responsive key later is one line plus one CSS arm |
| B5 | How `columns` is written | **(a)** A named step `"1"` to `"6"` (a `steps!` enum with Persian labels) | (b) An integer `1..=6` (the index's sketch) | Every style value is a named step with `x-labels` (ADR 0035; `steps!` in `crates/core/src/theme/scale.rs`); the editor's select and the "no English on screen" test work unchanged |
| B6 | Unequal columns (the RFC's `columns` primitive) | **(a)** `tracks` on a grid: `equal`, `start_wide` (2:1), `end_wide` (1:2); from the tablet screen up it gives two columns of that proportion; on phones one column; `tracks` with `columns` set is refused (`style.value`) | (b) Tracks only when `columns` is 2 at that screen | (b) needs one rule per combination of tracks and responsive columns; (a) is one rule per value and says plainly what an owner gets |
| B7 | Full-bleed width (the storefront's 92vh hero) | **(a)** Not in 5b: `width` stays a section key with its one step `narrow` | (b) `width: full` on a box (the index) | Inside `main` (`max-width` plus inline padding, `themes/default/base.html`) full bleed needs a viewport-width trick that adds a horizontal scrollbar on desktop browsers with classic scrollbars, which the 360 px test cannot see; a section band already paints full width (`border-image`). A box with `height: screen` and a backdrop covers the hero within the page's measure. Full bleed returns with its own test (a scrollbar-width check at 1280) |
| B8 | A box's background image | **(a)** Prop `backdrop`, a site path only (`^/[A-Za-z0-9/._-]{1,200}$`, so `/media/<id>` or `/static/...`), decorative, drawn as an inline `background-image`; a box with a backdrop must set `surface: inverse` and a `scrim` (`style.value` otherwise) | (b) `backdrop_src` with no alt (the index) | `block_errors`' `missing_alt` demands `<stem>_alt` for every non-empty `*_src` (`crates/core/src/site/blocks.rs`), so `backdrop_src` would demand an alt text a decorative image must not have. A site path keeps the "no foreign runtime dependency" rule without a check of hosts; the pattern leaves no quote or bracket that could break out of `url('...')`. Contrast holds against the scrim's colour, not proven on the photo (no publish-time check exists; the dashboard says so) |
| B9 | What `align` means | **(a)** The cross axis of a container (`align-items`), and for `center` and `end` also `text-align` | (b) `align-items` only | A centred hero (the RFC's own example) needs centred text too; one key keeps the form short. `text-align:end` is logical |
| B10 | A container whose children render nothing | **(a)** Renders nothing (skipped like any block with nothing to show) | (b) Renders an empty element | No empty boxes with padding on the public page; a box whose bound posts block has no posts disappears with it |
| B11 | The snapshot loops that build "every block" from the catalogue | **(a)** `page_snapshots::every_block_layout_renders_unchanged`, `scale_snapshots::every_block_site` and `catalogue_snapshots` (all three tests) skip group `layout` (one filter each); new goldens `layout_blocks.html`, `layout_catalogue.json` and `layout_block_errors.txt` cover the six | (b) Append the six to `every_block.html`, `catalogue.json`, `block_errors.txt` and the scale hashes (the index's "append in a named step") | (a) leaves every existing golden byte for byte untouched, which is the strongest proof that the 17 entries and their rendering did not move; (b) refreshes four goldens and hides any movement in the same diff as the intended addition |
| B12 | The FD-27 conformance run for the primitives | **(a)** A new `web/dashboard/e2e-site/layout.spec.ts`: three brands, light and dark, 360 and 1280: no horizontal scroll, axe clean, no request to another host, the same accessibility tree for every brand; **no new screenshot baselines**; `catalogue.spec.ts` skips group `layout` | (b) Let the six join `catalogue.spec.ts` and refresh its baselines | The brief asks for no new baselines unless named; `catalogue.spec.ts` builds a page from `x-blocks` with one fixture per variant, which shows empty containers (props cannot hold children) and would change every existing catalogue screenshot |
| B13 | What the switch gates | **(a)** New containers only: an `add` whose node or descendants include a container, and `wrap`. Leaves (`heading`, `button`, `divider`) are always offered; `move` into an existing container, `unwrap`, `remove` and every edit of a stored container are always allowed | (b) Gate the three new leaves too | Leaves change nothing about structure; refusing them would make the switch hide useful blocks. A stored container must stay editable and removable with the switch off (L3) |
| B14 | How `page.change` reads the switch | **(a)** `change::apply` keeps its signature and means "switch off"; `change::apply_with(page, ops, fields, ApplyRules { layout })` is called by the three appliers (`PageChange::execute`, the changeset's replay and its approval, `crates/core/src/changeset.rs`), each reading `settings::layout_on_in(conn)` on the connection it already holds | (b) `Ctx` gains settings. (c) The server passes a reader at registration | (a) is the pattern `settings::base_lang_in` already follows (`crates/core/src/settings/mod.rs`), needs one accessor (`EntityStore::pool`, crate-private), and keeps every existing caller and test of `apply` meaning exactly what it meant |
| B15 | What the assistant is told | **(a)** One fixed sentence in `INSTRUCTIONS` ("when the site's page builder is on ..."); with the switch off its proposal is refused with `layout.off` in the changeset's simulation, which the loop already returns to the model | (b) Instructions built per turn from the switch | `INSTRUCTIONS` is a constant read by several tests; (b) adds a settings read per turn for a sentence the refusal already teaches |
| B16 | How the editor sends `wrap` and `unwrap` | **(a)** The outline records each wrap and unwrap in a small journal; on save the editor sends the journal's operations first, then `diffDoc` (now at any depth) from the saved page with the journal applied to the edited page. A wrap of blocks that are not yet saved is not journalled (the diff sends an `add` and moves instead) | (b) `diffDoc` infers a wrap from the two trees | The index's default; inference is ambiguous (a new container whose children moved in is also "add then move") and would make the shared cases depend on a heuristic |
| B17 | Where the outline lives | **(a)** Inside the existing form mode of the page editor (`Blocks.svelte`), as recursive cards: today's block card becomes `BlockCard.svelte`; `Outline.svelte` lists one parent's children with move, in, out, select, wrap and unwrap; with the switch off and no container on the page, the DOM is today's | (b) A separate outline panel beside the form | (a) changes nothing an owner sees until the switch is on, keeps every existing editor test and screenshot, and puts the style form of each node where today's block style form is |
| B18 | Containers from modules | **(a)** Refused in 5b (`check_module_block`: a module block is a leaf) | (b) Allowed | No module needs one; a module container would bring its own CSS outside `node_css`'s vocabulary |
| B19 | How `karb pages flatten` writes | **(a)** Through `page.change` with `unwrap` operations, deepest first, as the system actor: one new version, revision and event per page | (b) A direct rewrite of the rows | Revisions and the audit trail for free; the same checks as any edit |
| B20 | Heading levels | **(a)** `level` 1 to 4, fixture 2 | (b) 2 to 4 only | A page without a hero needs its h1. No check of heading order exists (the index's "publish-time check" is later); the outline shows the level in each heading card |
| B21 | Per-screen values written as an object | **(a)** `{"base": s}` plus at least one of `tablet`, `desktop`; `{"base": s}` alone is refused (`style.value`), so one meaning has one form | (b) Accept it | Two stored forms for one meaning make the shared cases and the editor's diff ambiguous |
| B22 | A malformed child in a stored page | **(a)** Skipped alone with a warning, as a malformed block is today | (b) The whole parent block is skipped | `Page::lenient`'s promise ("a malformed block is skipped instead of failing the page") at every depth |

## Contracts and their tests

| Contract | Proved by (file: test) | Task |
|---|---|---|
| Golden files | `crates/server/tests/language_public.rs: persian_site_renders_unchanged` | every task |
| Stage 2 snapshots | `crates/server/tests/page_snapshots.rs: every_block_layout_renders_unchanged` (with B11's filter from Task 3), `every_pack_page_renders_unchanged`, `every_pack_page_translates_to_the_same_paths` | every task |
| Stage 3 snapshots | `crates/server/tests/scale_snapshots.rs: every_look_renders_unchanged`, `every_type_pair_renders_unchanged`, `every_shape_choice_renders_unchanged`, `the_storefront_injection_marker_is_kept`, `no_screen_size_is_written_by_hand`; `crates/core/tests/theme_scale.rs: derived_css_is_unchanged_for_every_choice`, `the_page_and_theme_schemas_are_unchanged` (refreshed in Task 9 only, page half) | every task |
| Stage 4 snapshots | `crates/server/tests/binding_snapshots.rs: bound_blocks_render_unchanged`, `form_outcomes_are_unchanged`; `crates/server/tests/field_messages.rs: the_dashboard_copy_of_the_visitor_messages_is_current` | every task |
| The catalogue (5a) | `crates/server/tests/catalogue_snapshots.rs: the_catalogue_is_unchanged`, `block_validation_is_unchanged`, `every_catalogue_template_is_in_the_default_theme` (with B11's filter); new `the_layout_catalogue_is_stable` | 3 on |
| Stage 3b style | `crates/server/tests/node_style.rs` (all, unchanged), `crates/core/tests/node.rs` (all, unchanged) | every task |
| Nesting in today's shape | `crates/core/tests/layout.rs` (new): `a_block_may_hold_children_and_round_trips`, `a_page_without_children_is_stored_as_before`, `limits_count_nested_nodes`, `a_container_accepts_only_what_it_declares`, `a_leaf_holds_no_children`, `ids_are_unique_across_every_depth`, `a_malformed_child_is_skipped_alone`, `nested_nodes_translate_by_id`, `a_container_does_not_block_a_translation` | 3 |
| Steps and screens | `layout.rs`: `responsive_values_name_steps_only`, `a_base_alone_is_refused`, `style_keys_follow_the_type`, `a_backdrop_needs_inverse_and_a_scrim`, `tracks_and_columns_do_not_mix`, `the_section_and_block_style_forms_are_unchanged` | 1, 4 |
| Rendering | `crates/server/tests/layout_render.rs` (new): `containers_render_their_children_in_order`, `an_empty_container_renders_nothing`, `a_page_without_layout_has_no_layout_rule`, `layout_css_is_shared_not_per_node`, `layout_css_uses_logical_properties_only`, `responsive_rules_use_the_sites_screens`, `nested_block_style_reaches_the_nested_block`, `a_form_inside_a_grid_posts_and_shows_its_errors`, `a_booking_inside_a_stack_still_works`, `a_bound_posts_block_inside_a_box_reads_its_source`, `deep_pages_stay_under_fuel`, `no_layout_template_has_a_script`, `two_sites_with_the_same_content_and_different_layouts_differ` | 5, 6 |
| Shared operations | `crates/core/tests/page_change.rs: every_shared_case_applies`, `the_kinds_are_the_shared_kinds`, `every_kind_has_a_case`; new `unwrap_puts_the_children_in_place`, `unwrap_refuses_children_the_parent_does_not_accept`, `unwrap_refuses_a_leaf_and_a_section`, `wrap_and_unwrap_round_trip`, `wrap_needs_contiguous_siblings`, `wrap_needs_an_empty_container`, `a_move_into_and_out_of_a_container_works`; `web/dashboard/src/lib/pageOps.test.ts` | 7, 11, 13 |
| The switch | `layout.rs: the_layout_switch_gates_new_containers_only`; `crates/core/tests/changeset.rs: a_changeset_with_a_container_is_refused_while_the_switch_is_off`; `crates/core/tests/settings_form.rs: dashboard_fixture_is_current` (refreshed in Task 10) | 10, 11 |
| The assistant | `crates/core/tests/agent_turn.rs: the_assistant_and_the_editor_offer_the_same_ops` (ten kinds), new `the_assistant_can_wrap_blocks_in_a_grid`, `the_assistant_is_refused_containers_while_the_switch_is_off` | 12 |
| Back-out | `crates/server/tests/cli.rs: flatten_unwraps_every_container_and_keeps_leaf_order`, `flatten_dry_run_writes_nothing` | 7 |
| Right-to-left at 360 px | `web/dashboard/e2e-site/layout.spec.ts: every primitive in RTL at 360 and 1280` | 8 |
| The editor | `web/dashboard/src/lib/widgets/Outline.test.ts` (new), `Blocks.test.ts` (all, unchanged), `web/dashboard/e2e/content.spec.ts: page editor: wrapping two blocks sends one wrap operation`, `page editor: with the page builder off nothing new is offered` | 14, 15 |
| Visitor surface | `crates/server/tests/h0_safety.rs` (all, unchanged) | every task |
| Kernel size and SDK | `crates/core/tests/architecture.rs: f20_core_stays_within_its_line_budget`; `crates/core/tests/sdk_boundary.rs: modules_use_only_the_sdk` | every task |

## File Structure

| File | Responsibility | Task |
|---|---|---|
| `crates/core/src/site/blocks.rs` (modify) | `Accepts`, `Layout`, `Layout::LEAF`, `BlockDef.layout`; `check_base_block` checks a layout's style keys; `check_module_block` refuses a container; `accepts_of`, `style_of`, `is_container` views; the chrome literals | 1 |
| `crates/core/src/definition.rs` (modify) | `Definition.accepts` and `Definition.style` (`Option<Value>`, absent for a leaf, so every existing entry serializes as before) | 1 |
| `crates/core/src/theme/scale.rs` (modify) | `Responsive<T>`; step enums `Direction`, `Columns`, `Tracks`, `Align`, `Justify`, `RadiusStep`, `HeightStep`, `Scrim` (the `steps!` macro is local to this file) | 1 |
| `crates/core/src/site/node.rs` (modify) | `Style` gains `direction`, `columns`, `tracks`, `align`, `justify`, `pad`, `radius`, `height`, `scrim`; `STYLE_KEYS` (every key); `page_accepts` and `style_allowed` read the table; `to_node` and `from_node` recursive; `doc_blocks` recursive; `for_each_block_mut` replaces `doc_blocks_mut`; `style_schema` gives one entry per container type; `check_nesting` | 1, 3, 4 |
| `crates/core/src/site/layout.rs` (create) | `check_layout` (backdrop and scrim, tracks and columns, a base alone) | 4 |
| `crates/core/src/site/page.rs` (modify) | `Block.children` (lenient per child); `PageDoc::blocks` at any depth; `Page::check` calls `node::check_nesting` and `layout::check_layout` | 3, 4 |
| `crates/core/src/site/translatable.rs` (modify) | `for_each_block_mut`; `untranslatable_blocks` skips containers and types with no props | 3 |
| `crates/core/src/site/change.rs` (modify) | `ChangeOp::Unwrap` (5b-1), `ChangeOp::Wrap` (5b-2); `KINDS`; every style key known; `ApplyRules`, `apply_with`, the gate (5b-2) | 4, 7, 11 |
| `crates/core/src/site/mod.rs`, `crates/core/src/sdk.rs` (modify) | Exports: `Accepts`, `Layout` to modules; `layout` module | 1, 4 |
| `crates/core/src/settings/layout.rs` (create), `settings/mod.rs` (modify) | `LayoutSettings { enabled }`, group `layout`; `layout_on_in(conn)` | 10 |
| `crates/core/src/entity/mod.rs` (modify) | `EntityStore::pool` (crate-private accessor) | 11 |
| `crates/core/src/changeset.rs` (modify) | Replay and approval call `apply_with` with the switch | 11 |
| `crates/core/src/agent/turn.rs` (modify) | `INSTRUCTIONS`: the ten kinds and one sentence on containers | 7, 12 |
| `crates/modules/blocks/src/layout.rs`, `src/layout_props.rs` (create); `src/lib.rs`, `src/fixtures.json` (modify) | The six entries, their props, the group `layout`, their fixtures | 2 |
| `themes/default/blocks/stack.html`, `grid.html`, `box.html`, `heading.html`, `button.html`, `divider.html` (create) | One element each | 2 |
| `crates/server/src/public.rs` (modify) | `render_node`, `RenderCx`; bookings and style uses at any depth | 5, 6 |
| `crates/server/src/style.rs` (modify) | `StyleUse::Nested`, `StyleUse::Layout`, `StyleUse::Primitive`; their rules after today's | 6 |
| `crates/server/src/booking.rs`, `crates/server/src/language.rs` (modify) | `.blocks()` already recursive (no edit) / `for_each_block_mut` | 3 |
| `crates/server/src/pages_cli.rs` (create), `crates/server/src/lib.rs`, `crates/server/src/main.rs` (modify) | `karb pages flatten [--dry-run]` | 7 |
| `crates/server/src/app.rs` (modify) | Registers `LayoutSettings` | 10 |
| Tests: `crates/core/tests/layout.rs`, `crates/server/tests/layout_render.rs` (create); `crates/core/tests/catalogue.rs`, `page_change.rs`, `agent_turn.rs`, `changeset.rs`, `settings_form.rs`, `crates/server/tests/page_snapshots.rs`, `scale_snapshots.rs`, `catalogue_snapshots.rs`, `cli.rs` (modify) | | each task |
| `crates/core/tests/fixtures/page_ops.json` (modify) | `kinds` and the new cases | 7, 11 |
| `web/dashboard/src/lib/pageOps.ts`, `pageOps.test.ts`, `types.ts` (modify) | Kinds; trees at any depth; `wrapDoc`, `unwrapDoc`; the journal | 7, 13 |
| `web/dashboard/src/lib/widgets/BlockCard.svelte`, `Outline.svelte`, `Outline.test.ts`, `ResponsiveStep.svelte` (create); `Blocks.svelte`, `StyleFields.svelte`, `routes/e/[type]/[id]/+page.svelte`, `routes/settings/menu.ts`, `messages/ui.ts`, `messages/index.ts`, `messages/en/*` (modify) | The outline | 14 |
| `web/dashboard/e2e-site/layout.spec.ts` (create), `catalogue.spec.ts` (modify: skip group `layout`) | Site conformance | 8 |
| `web/dashboard/e2e/content.spec.ts` (modify) | Two editor tests | 15 |
| `crates/core/tests/architecture.rs`, `KERNEL.md`, `docs/adr/00NN-layout.md`, `docs/adr/README.md` | Records | 9, 16 |

## Interfaces (fixed against `feat/ui-catalogue-out`)

```rust
// crates/core/src/site/blocks.rs

/// Which children a block type holds (UI primitives stage 5b).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Accepts {
    /// A leaf: no children (every block before 5b).
    Nothing,
    /// Any page block: a base entry with `Slot::Page` or a module block.
    PageBlocks,
}

/// How a type takes part in the tree beside its props.
#[derive(Debug, Clone, Copy)]
pub struct Layout {
    pub accepts: Accepts,
    /// Style keys beyond `node::BLOCK_STYLE`, in form order (a container's own).
    pub style: &'static [&'static str],
}
impl Layout {
    pub const LEAF: Layout = Layout { accepts: Accepts::Nothing, style: &[] };
}
// BlockDef gains `pub layout: Layout` (after `data`).
pub fn accepts_of(type_: &str) -> Option<Accepts>;          // None: unknown type
pub fn style_of(type_: &str) -> Option<&'static [&'static str]>;
pub fn is_container(type_: &str) -> bool;                   // accepts != Nothing
// check_base_block: every key of `layout.style` is in node::STYLE_KEYS, none is a
// section-only key (`space_block`, `width`), none repeats; a leaf (`Accepts::Nothing`)
// declares no own keys in 5b. check_module_block: `layout.accepts == Nothing`
// and `layout.style` empty ("module {m}: block {t}: a module block is a leaf").

// crates/core/src/definition.rs: Definition gains, both
// #[serde(skip_serializing_if = "Option::is_none")]:
pub accepts: Option<Value>,   // "page" for Accepts::PageBlocks; None for a leaf
pub style: Option<Value>,     // the own keys as a JSON array; None when empty

// crates/core/src/theme/scale.rs
/// A style value that may change by screen: one step, or the step on phones
/// (`base`) and from the site's `tablet` and `desktop` screens up.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(untagged)]
pub enum Responsive<T> {
    One(T),
    By {
        base: T,
        #[serde(default, skip_serializing_if = "Option::is_none")] tablet: Option<T>,
        #[serde(default, skip_serializing_if = "Option::is_none")] desktop: Option<T>,
    },
}
impl<T: Copy> Responsive<T> {
    /// (screen, step): ("", base), then ("tablet", t), ("desktop", d) when set.
    pub fn per_screen(&self) -> Vec<(&'static str, T)>;
}
// `By` refuses unknown fields through a private helper struct with
// deny_unknown_fields (serde cannot put it on a variant).
steps!(Direction { Column = "column", Row = "row" });
steps!(Columns { One = "1", Two = "2", Three = "3", Four = "4", Five = "5", Six = "6" });
steps!(Tracks { Equal = "equal", StartWide = "start_wide", EndWide = "end_wide" });
steps!(Align { Start = "start", Center = "center", End = "end", Stretch = "stretch" });
steps!(Justify { Start = "start", Center = "center", End = "end", Between = "between" });
steps!(RadiusStep { None = "none", Control = "control", Card = "card", Pill = "pill" });
steps!(HeightStep { Auto = "auto", Half = "half", Tall = "tall", Screen = "screen" });
steps!(Scrim { Soft = "soft", Strong = "strong" });
// each with Persian x-labels, for example Direction ["زیر هم", "کنار هم"],
// Align ["از آغاز", "وسط", "در پایان", "کشیده"], Justify ["از آغاز", "وسط", "در پایان", "با فاصلهٔ برابر"],
// HeightStep ["به اندازهٔ محتوا", "نیم صفحه", "سه‌چهارم صفحه", "تمام صفحه"], Scrim ["ملایم", "پررنگ"].

// crates/core/src/site/node.rs: Style gains (each Option, skip_serializing_if none):
//   direction: Responsive<Direction>, columns: Responsive<Columns>, tracks: Tracks,
//   align: Responsive<Align>, justify: Responsive<Justify>, pad: Responsive<SpaceStep>,
//   radius: RadiusStep, height: HeightStep, scrim: Scrim
// `surface` and `gap` keep their types; a box takes `surface` (a Band, drawn as
// `data-band`, so the derivation's per-band text colours apply) and `gap`.
pub const STYLE_KEYS: [&str; 16];   // SECTION_STYLE, then space_after, then the nine above
/// Which style keys a node type takes: a section SECTION_STYLE; a page block
/// BLOCK_STYLE plus its layout's own keys; the root none.
pub fn style_allowed(type_: &str, key: &str) -> bool;
/// The root accepts a section; a section and a container accept any page block.
pub fn page_accepts(parent: &str, child: &str) -> bool;
/// `node.parent` for each child its parent does not accept, with whole-page pointers.
pub fn check_nesting(root: &Node) -> Vec<(String, String)>;
/// Visits every block of a stored doc, depth first, parents before children.
pub fn for_each_block_mut(doc: &mut Value, f: &mut dyn FnMut(&mut Value));
/// `{"section": .., "block": .., "<container type>": ..}`: "section" and "block"
/// exactly as today; one entry per type with own keys (BLOCK_STYLE then its own).
/// A responsive key's schema: `anyOf: [<the step enum>, {type: object, properties:
/// {base, tablet, desktop}, required: [base], additionalProperties: false}]`.
pub fn style_schema() -> Value;

// crates/core/src/site/layout.rs (create)
/// Rules a schema cannot state, with whole-page pointers, code `style.value`:
/// a box whose props set `backdrop` needs `surface: inverse` and a `scrim`
/// (pointer `/style/scrim` or `/style/surface`); `tracks` with `columns`
/// (`/style/tracks`); `{"base": s}` with neither `tablet` nor `desktop`
/// (`/style/<key>`).
pub fn check_layout(root: &Node) -> Vec<(String, String)>;

// crates/core/src/site/page.rs
pub struct Block {
    /* id, type_, variant, props, style, bind, on as today */
    /// Children of a container (UI primitives stage 5b); absent on every page
    /// saved before it. Read leniently: a malformed child is skipped alone.
    #[serde(default, skip_serializing_if = "Vec::is_empty", deserialize_with = "node::lenient_children")]
    pub children: Vec<Block>,
}
impl PageDoc {
    /// Every block at any depth, in document order (parents before children).
    pub fn blocks(&self) -> impl Iterator<Item = &Block>;
}

// crates/core/src/site/change.rs
pub enum ChangeOp {
    /* Add, Remove, Move, Set, Style, Variant, Bind, On as today */
    /// The container's children take its place, in order (5b-1).
    Unwrap { id: String },
    /// Puts the siblings `ids` (contiguous, in document order) into `node`, a new
    /// empty container, at the place of the first (5b-2).
    Wrap { ids: Vec<String>, node: Node },
}
pub const KINDS: [&str; 10] = ["add", "remove", "move", "set", "style", "variant", "bind", "on", "unwrap", "wrap"];
#[derive(Debug, Clone, Copy, Default)]
pub struct ApplyRules { pub layout: bool }
/// `apply` is `apply_with(.., ApplyRules { layout: false })`.
pub fn apply_with(page: &Page, ops: &[ChangeOp], fields: Option<&PageFields>, rules: ApplyRules) -> Result<Page, FieldErrors>;
// New codes: `unwrap.container` (not a container), `wrap.siblings` (not
// contiguous siblings of one parent, or empty), `wrap.container` (the node is
// not a container or has children), `layout.off` (the switch is off).

// crates/core/src/settings/layout.rs (create)
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(extend("x-order" = ["enabled"]))]
pub struct LayoutSettings {
    /// Offer containers in the page editor and to the assistant.
    #[serde(default)]
    #[schemars(extend("x-label" = "صفحه‌ساز (نسخهٔ آزمایشی)",
        "x-hint" = "چیدن آزاد صفحه با ستون، شبکه و کادر. خاموش کردن آن چیزی از صفحه‌ها پاک نمی‌کند."))]
    pub enabled: bool,
}
impl SettingsGroup for LayoutSettings { const GROUP: &str = "layout"; const LABEL: &str = "صفحه‌ساز";
    const AUDIT_VALUES: &[&str] = &["enabled"]; }
// crates/core/src/settings/mod.rs
pub async fn layout_on_in(conn: &mut SqliteConnection) -> anyhow::Result<bool>; // false without a row

// crates/server/src/public.rs
/// Per-block data, by block id, at any depth: form state, booking views, bound data.
struct RenderCx<'a> { form: &'a FormState, bookings: &'a BTreeMap<String, Value>,
    bound: &'a BTreeMap<String, serde_json::Value>, site: &'a Value }
/// A leaf: `render_block` exactly as today. A container: its children first; if
/// none renders, `None`; else its template with `children` (safe strings) and
/// `attrs` (the data attributes of its layout keys). Pushes the node's style uses.
/// Stops at `node::MAX_NODES` rendered nodes (logged; never a 500).
fn render_node<'a>(state: &AppState, page: &'a Page, b: &'a Block, cx: &RenderCx,
    uses: &mut Vec<StyleUse<'a>>, nested: bool, count: &mut usize) -> Option<String>;

// crates/server/src/style.rs
pub enum StyleUse<'a> {
    Section { key: &'static str, step: &'static str },          // as today
    Block { id: &'a str, key: &'static str, step: &'static str }, // as today: a section's own block
    /// A block inside a container: `.l>.block[id="<id>"]`, so it wins over `.l>.block`.
    Nested { id: &'a str, key: &'static str, step: &'static str },
    /// A container's layout key at a screen ("" for base): shared by every node using it.
    Layout { type_: &'static str, key: &'static str, screen: &'static str, step: &'static str },
    /// The base rule of a primitive the page uses (once).
    Primitive { type_: &'static str },
}
// node_css output: today's section rules, today's block rules (unchanged order and
// bytes), then primitive base rules, then layout rules at base, then
// `@media (min-width:<screen.tablet>){..}`, then `@media (min-width:<screen.desktop>){..}`,
// then nested block rules. Each group a BTreeSet as today.

// crates/server/src/pages_cli.rs (create)
pub enum Flattened { Page { slug: String, unwrapped: Vec<String> } }
/// Every page holding a container: `page.change` with `unwrap` for each container,
/// deepest first, as the system actor with `page:write`. `dry_run`: report only.
pub async fn flatten(state: &AppState, dry_run: bool) -> anyhow::Result<Vec<Flattened>>;
```

### The six primitives (crate `crates/modules/blocks`, group `layout`, label «چیدمان», one variant each)

| Type | Label | Icon | Layout | Props (all optional unless said) | Template output (one element, `id`, class `block` + `l` for containers + `l-<type>`) |
|---|---|---|---|---|---|
| `stack` | «پشته» (hint: «بلوک‌ها زیر هم یا کنار هم.») | `list-checks` | `PageBlocks`; own keys `direction`, `gap`, `align`, `justify` | none (`{}`) | `<div id class="block l l-stack" data-…>{children}</div>` |
| `grid` | «شبکه» («بلوک‌ها در چند ستون.») | `columns` | `PageBlocks`; `columns`, `tracks`, `gap`, `align` | none | `<div id class="block l l-grid" data-…>…</div>` |
| `box` | «کادر» («یک کادر با زمینه، فاصله و گوشهٔ گرد.») | `squares` | `PageBlocks`; `surface`, `pad`, `radius`, `height`, `scrim`, `gap`, `align` | `backdrop` (string, `^/[A-Za-z0-9/._-]{1,200}$`, `x-widget: image`, `x-label` «تصویر زمینه (تزئینی)») | `<div id class="block l l-box"{% if surface %} data-band=".."{% endif %} data-…{% if backdrop %} data-backdrop style="background-image:url('{{ backdrop }}')"{% endif %}>…</div>` |
| `heading` | «تیتر» | `article` | leaf | `text` (required, 1..=160, `x-translatable`), `level` (integer 1..=4, default 2, `x-labels` per level) | `<h{{level}} id class="block l-heading">{{ text }}</h{{level}}>` |
| `button` | «دکمه» | `arrow-forward` | leaf | `label` (required, 1..=60, `x-translatable`), `href` (required, the crate's `HREF`), `kind` (`primary` or `quiet`, default `primary`) | `<a id class="block btn l-button{% if quiet %} btn-quiet{% endif %}" href="{{ href|safe_url }}">{{ label }}</a>` |
| `divider` | «خط جداکننده» | `menu` | leaf | none | `<hr id class="block l-divider">` |

Fixtures (`crates/modules/blocks/src/fixtures.json`): `stack`, `grid`, `box`: `{}` (props only; a box fixture with a backdrop would fail the scrim rule on any page built from fixtures, B8); `heading`: `{"text": "چرا ما را انتخاب کنید", "level": 2}` (level 2, so `blocks_catalogue.rs: every_block_and_variant_renders_its_fixture`'s count of three `<h1` holds); `button`: `{"label": "دیدن نمونه‌کارها", "href": "/work"}`; `divider`: `{}`. None reuses a needle string of `every_block_and_variant_renders_its_fixture`.

### The CSS (emitted only when used; values from the site's scales; every rule logical)

| Use | Rule |
|---|---|
| Any container (once) | `.l>.block{margin-block:0}` |
| `stack` (once) | `.l-stack{display:flex;flex-direction:column;gap:var(--space-gap-stack)}` |
| `grid` (once) | `.l-grid{display:grid;grid-template-columns:minmax(0,1fr);gap:var(--space-gap-stack)}` |
| `box` (once) | `.l-box{display:flex;flex-direction:column;gap:var(--space-gap-stack);padding-block:var(--space-inset-card);padding-inline:var(--space-inset-card)}` |
| `divider` (once) | `.l-divider{border:0;border-block-start:1px solid var(--color-border-default)}` |
| box with backdrop (once) | `.l-box[data-backdrop]{background-size:cover;background-position:center}` |
| `direction` | `.l-stack[data-direction="row"]{flex-direction:row;flex-wrap:wrap}`, `column`: `flex-direction:column` |
| `columns` | `.l-grid[data-columns="3"]{grid-template-columns:repeat(3,minmax(0,1fr))}` |
| `tracks` (always from tablet) | `@media (min-width:<tablet>){.l-grid[data-tracks="start_wide"]{grid-template-columns:minmax(0,2fr) minmax(0,1fr)}}`; `end_wide` 1fr 2fr; `equal` 1fr 1fr |
| `gap` on a container | `.l[data-gap="m"]{gap:<space.m>}` (the section's `section[data-gap="m"]>.block` rule is untouched: a section has no class `l`) |
| `align` | `.l[data-align="center"]{align-items:center;text-align:center}`; `start`: `align-items:start`; `end`: `align-items:end;text-align:end`; `stretch`: `align-items:stretch` |
| `justify` | `.l[data-justify="between"]{justify-content:space-between}` (and `start`, `center`, `end`) |
| `pad` | `.l-box[data-pad="l"]{padding-block:<space.l>;padding-inline:<space.l>}` |
| `radius` | `.l-box[data-radius="card"]{border-radius:var(--radius-card)}` (`none`: `0`; `control`, `pill` as the vars `base.html` already uses, so a look's radius applies) |
| `height` | `.l-box[data-height="screen"]{min-block-size:100svh}`; `half` 50svh; `tall` 75svh; `auto` writes nothing |
| `scrim` | `.l-box[data-scrim]{position:relative;isolation:isolate}` and `.l-box[data-scrim="strong"]::before{content:"";position:absolute;inset:0;z-index:-1;background:var(--color-surface-inverse);opacity:.75}` (`soft` .55) |
| A responsive key at a screen | the same rule on `data-<key>-tablet` inside `@media (min-width:<scales.screen.tablet>)`, `data-<key>-desktop` inside `@media (min-width:<scales.screen.desktop>)` |
| A nested block's `space_after`, `hide_below`, `hide_from` | today's rule bodies on `.l>.block[id="<id>"]` |

Attribute names: `data-<key>` with `_` turned to `-` (as `style.rs` does for sections), `-tablet` and `-desktop` for the screen arms. Every attribute value is a step name; every selector part is a step name, a fixed type name or a checked block id; so the result is safe inside `<style>` as today.

---

## Part 5b-1: layout on the page (branch `feat/ui-layout`)

### Task 0: Build the base, confirm it is green, record the numbers

No code changes.

- [x] **Step 1: The worktree.** `git fetch origin`; create `/Users/bm/svelte-rust-stack/.worktrees/ui-stage5b-layout` on a new branch `feat/ui-layout` from `origin/feat/ui-catalogue-out`; copy `.sid-identity` and `.envrc` from the repo root, `direnv allow .`, append `ui-stage5b-layout<TAB>feat/ui-layout` to `~/.local/share/karbaft-ops/lanes.tsv`.
- [x] **Step 2: Confirm the base.** `cargo test -p karb-core --test architecture --test node --test page_change --test catalogue --test translatable --test theme_scale --test settings_form --test agent_turn && cargo test -p karb-module-blocks && cargo test -p karb-server --test page_snapshots --test scale_snapshots --test binding_snapshots --test catalogue_snapshots --test language_public --test blocks_catalogue --test node_style --test h0_safety --test cli`. Expected: all pass without `UPDATE_GOLDEN`. A failure is the base's: stop and report it to the founder's session.
- [x] **Step 3: Read what 5a merged** and write down, for the pull request, every difference from this plan's names: `BlockDef`'s fields (this plan read `type_, label, hint, icon, group, description, schema, variants, slot, version, data`), `check_base_block`'s checks, `KERNEL_TYPES`, the crate's `GROUPS` and `catalogue()`, the three snapshot loops of B11 (`page_snapshots.rs` line 164, `scale_snapshots.rs` line 114, `catalogue_snapshots.rs` lines 70, 87, 194 on `d1402e7e`), `public.rs`'s section loop (line 770) and its one `.sections`.
- [x] **Step 4: Record B (kernel lines) and L (the limit).** This plan read B = 29,505, L = 29,510.

### Task 1: The vocabulary: `Layout`, per-screen values, the new style keys (no behaviour change)

Every existing block gets `Layout::LEAF`; no type has own style keys yet; nothing reads `layout` yet except the checks. No page and no render changes; the page half of `schemas.json` does (Step 4 says how it is handled).

**Files:** Modify `crates/core/src/site/blocks.rs`, `crates/core/src/definition.rs`, `crates/core/src/theme/scale.rs`, `crates/core/src/site/node.rs`, `crates/core/src/site/mod.rs`, `crates/core/src/sdk.rs`; every `BlockDef { .. }` literal (`crates/modules/blocks/src/lib.rs` ×17, `crates/modules/shop/src/block.rs`, `crates/core/tests/catalogue.rs` (`copy`, `note`), `definition.rs`, `module_blocks.rs`, `crates/server/tests/binding_action.rs`, `module_blocks.rs`) gains `layout: Layout::LEAF,`. Create `crates/core/tests/layout.rs`.

- [x] **Step 1: Write the failing tests** in `crates/core/tests/layout.rs` (first part):

```rust
#[test] fn responsive_values_name_steps_only() {
    // Style from {"columns": "3"}, {"columns": {"base": "1", "desktop": "3"}} parse;
    // {"columns": 3}, {"columns": "7"}, {"pad": "13px"}, {"pad": {"base": "13px"}},
    // {"direction": {"phone": "row"}}, {"direction": {"base": "row", "wide": "row"}} are Err.
    // Responsive::per_screen of By{base: One, tablet: None, desktop: Some(Three)} ==
    // [("", One), ("desktop", Three)].
}
#[test] fn every_block_is_a_leaf_until_the_primitives() {
    // karb_module_blocks::install(); every all_blocks() entry has layout.accepts ==
    // Accepts::Nothing and empty layout.style; describe() of each has no "accepts" and no "style" key.
}
#[test] fn a_module_container_is_refused() {
    // check through ModuleRegistry::build with a test module whose block has
    // Layout { accepts: PageBlocks, style: &[] }: Err containing "a module block is a leaf"
    // (the helper of crates/core/tests/module_blocks.rs).
}
#[test] fn a_layout_style_key_must_be_known() {
    // catalogue::install of a test catalogue (the `copy`/`hero_only` helpers of
    // crates/core/tests/catalogue.rs, under its lock pattern) whose block declares
    // style ["shadow"] is Err; ["width"] (section only) is Err; ["gap", "gap"] is Err.
}
```

- [x] **Step 2: Run and see them fail.** `cargo test -p karb-core --test layout`. Expected: does not compile.
- [x] **Step 3: Implement** the interfaces above (`Accepts`, `Layout`, `Layout::LEAF`, `accepts_of`, `style_of`, `is_container`, the two checks, `Definition.accepts`/`style` filled by `BlockDef::definition` only when not a leaf, `Responsive` with `per_screen` and the strict `By`, the eight `steps!` enums with Persian labels, the nine `Style` fields, `STYLE_KEYS`, nine `STYLE_LABELS` rows (for example `("direction", "جهت چیدن")`, `("columns", "شمار ستون‌ها")`, `("tracks", "پهنای ستون‌ها")`, `("align", "تراز")`, `("justify", "پخش در راستا")`, `("pad", "فاصلهٔ درون کادر")`, `("radius", "گردی گوشه")`, `("height", "کمترین بلندی")`, `("scrim", "پردهٔ روی تصویر")`). `Style` stays `Copy + Eq + Default` (`Responsive<T>` of `Copy` steps is `Copy`). `sdk.rs` exports `Accepts`, `Layout`.
- [x] **Step 4: Run them and nothing else move.** `cargo test -p karb-core --test layout --test catalogue --test node --test module_blocks --test definition --test theme_scale && cargo test -p karb-module-blocks && cargo test -p karb-server --test catalogue_snapshots --test page_snapshots --test scale_snapshots --test module_blocks --test binding_action`. Expected: all pass; `schemas.json` **does change** here (the `Block` schema's `style` lists the new keys): do not refresh it yet; instead confirm the diff is only under the page half's `Style` definition (`UPDATE_GOLDEN=1` into a scratch copy, `diff`), restore, and mark `the_page_and_theme_schemas_are_unchanged` with the Task 9 refresh in the commit message. Every other golden unchanged.
- [x] **Step 5: Limit and commit.** Count the kernel (A1), set `CORE_LINE_BUDGET` to L + (A1 − B). `git commit -am "feat(site): layout vocabulary: what a block holds, per-screen steps, nine style keys (#670)"`.

Kernel lines (estimate): about +190 (blocks.rs +45, definition.rs +10, scale.rs +80, node.rs +55).

### Task 2: The six primitives in the catalogue crate, their templates, the snapshot filters

**Files:** Create `crates/modules/blocks/src/layout.rs`, `crates/modules/blocks/src/layout_props.rs`, the six templates under `themes/default/blocks/`, `crates/server/tests/fixtures/golden/layout_catalogue.json`, `layout_block_errors.txt`. Modify `crates/modules/blocks/src/lib.rs` (`GROUPS` gains `("layout", "چیدمان")` last; `catalogue()` appends `layout::defs()` after the 17), `src/fixtures.json`, `crates/server/tests/page_snapshots.rs`, `scale_snapshots.rs`, `catalogue_snapshots.rs`, `crates/core/tests/catalogue.rs`.

The templates render a container only with children (`{% if children %}`), so Task 2 changes no page even before the renderer recurses.

- [x] **Step 1: The filters first (B11), on the unchanged catalogue.** In `page_snapshots.rs: every_block_layout_renders_unchanged` and `scale_snapshots.rs: every_block_site`, iterate `builtin_blocks().into_iter().filter(|b| b.group != "layout")`; in `catalogue_snapshots.rs`, the `every_type()` loop, the `blocks` list of `the_catalogue_is_unchanged`, its `page_schema_catalogue` and `change_ops_catalogue` (`x-blocks` entries whose `group` is `layout` and the `x-block-groups` entry `layout` removed before the golden), and `every_catalogue_template_is_in_the_default_theme` keeps all (the new templates exist). Run the three binaries: pass, goldens untouched. Commit: `test(site): the every-block snapshots name the blocks they freeze (#670)`.
- [x] **Step 2: Write the failing tests.** `catalogue_snapshots.rs`: `the_layout_catalogue_is_stable` (the six entries as `the_catalogue_is_unchanged` describes an entry, plus each one's `block_errors` lines as `block_validation_is_unchanged` writes them, into `layout_catalogue.json` and `layout_block_errors.txt`). `crates/core/tests/catalogue.rs`: `PAGE_TYPES` gains the six after `booking`; `the_crate_installs_what_the_kernel_had` expects 41 variants and the group `("layout", "چیدمان")` before `chrome`; `install_twice_is_a_no_op` expects 23 (these three are 5a's assertions; the edit is named in the commit). `layout.rs`: `the_primitives_declare_their_layout` (stack, grid, box accept `PageBlocks` with the keys of the table above; the three leaves `Nothing`; `describe()` of `stack` has `"accepts": "page"` and `"style": ["direction", "gap", "align", "justify"]`).
- [x] **Step 3: Run and see them fail.** `cargo test -p karb-core --test catalogue --test layout`.
- [x] **Step 4: Implement** the six entries (table above), their props structs (`#[serde(deny_unknown_fields)]`, Persian `x-label`s, `x-order`), their fixtures and templates. `button.html` uses the theme's `.btn` and `.btn-quiet`; `heading.html` writes the level as a number from 1 to 4 only (`{% set l = block.props.level or 2 %}`). Generate the two new goldens with `UPDATE_GOLDEN=1 cargo test -p karb-server --test catalogue_snapshots the_layout_catalogue_is_stable`, then run without it; open both files and read every entry.
- [x] **Step 5: Run everything that reads the catalogue.** `cargo test -p karb-module-blocks && cargo test -p karb-core --test catalogue --test layout --test site --test definition --test translatable && cargo test -p karb-server --test catalogue_snapshots --test page_snapshots --test scale_snapshots --test blocks_catalogue --test node_style --test language_public`. Expected: all pass; `every_block.html`, `catalogue.json`, `block_errors.txt`, `looks.txt`, `type_pairs.txt`, `choices.txt` untouched. `translatable.rs: every_built_in_page_block_is_translatable` fails here for `stack`, `grid`, `box`, `divider`: Task 3 Step 3 fixes it; if Tasks 2 and 3 cannot go in one sitting, commit with that test named red in the message.
- [x] **Step 6: Commit.** `git add crates themes && git commit -m "feat(blocks): six layout primitives: stack, grid, box, heading, button, divider (#670)"`.

Kernel lines: 0 (the crate and the theme). Crate about +260, templates about +12.

### Task 3: Nesting at any depth in today's stored shape

**Files:** Modify `crates/core/src/site/page.rs`, `node.rs`, `translatable.rs`, `crates/server/src/language.rs`; tests in `crates/core/tests/layout.rs`.

- [x] **Step 1: Write the failing tests** in `layout.rs`:

```rust
#[test] fn a_block_may_hold_children_and_round_trips() {
    // A section holding a stack holding [heading, grid[text, image]]: serde round trip
    // equal; to_node() has depth 5 (root, section, stack, grid, text); from_node(to_node()) ==
    // the doc; serialized, the stack has "children" and the leaves have none.
}
#[test] fn a_page_without_children_is_stored_as_before() {
    // For every pack page (the pack_pages() helper of crates/core/tests/node.rs, copied):
    // serde_json::to_value(PageDoc::from_node(&doc.to_node())) == page["doc"] and no
    // object anywhere has a "children" key.
}
#[test] fn limits_count_nested_nodes() {
    // A section holding a chain of 6 nested stacks ending in a text: depth 8 (root..text)
    // passes; one more stack: ("/doc", "node.depth"). A grid with 49 children:
    // ("/doc", "node.children"). 401 nodes over nested grids: ("/doc", "node.count").
    // Through Page::check, so stored pages are counted with their children.
}
#[test] fn a_container_accepts_only_what_it_declares() {
    // page_accepts("stack", "text"), ("grid", "form"), ("box", "stack"),
    // ("stack", "shop_products") (a module block, with the shop module booted as
    // crates/core/tests/module_blocks.rs does) are true; ("stack", "section"),
    // ("stack", "header"), ("stack", "page") false.
}
#[test] fn a_leaf_holds_no_children() {
    // Page::check of a text block with one child:
    // ("/doc/sections/0/blocks/0/children/0", "node.parent"); from_node of the same tree:
    // node.parent.
}
#[test] fn ids_are_unique_across_every_depth() {
    // A heading inside a box with the id of a section-level text:
    // ("/doc/sections/0/blocks/1/children/0/id", "block.duplicate_id").
}
#[test] fn a_malformed_child_is_skipped_alone() {
    // Page::lenient of a stack with children [{"id": "x"}, text]: the stack keeps the text.
}
#[test] fn nested_nodes_translate_by_id() {
    // page_fields of a page whose heading sits in a box inside a grid lists
    // "block:<heading id>/text"; apply_page writes the translation into the nested heading.
}
#[test] fn a_container_does_not_block_a_translation() {
    // untranslatable_blocks of a page with stack, grid, box and divider holding a heading: [].
}
```

- [x] **Step 2: Run and see them fail.** `cargo test -p karb-core --test layout`.
- [x] **Step 3: Implement.**
  - `page.rs`: `Block.children` with `node::lenient_children` (a `Vec<Value>` read, each child through `Block` or skipped with `tracing::warn!`); `PageDoc::blocks` walks a stack (parents before children); `Page::check`'s block loop stays on `node::doc_blocks` (now recursive, same order, pointers with `/children/k`) so its codes and pointers for depth 2 are today's; after `check_limits`, `node::check_nesting(&tree)`.
  - `node.rs`: `page_accepts` reads `accepts_of(parent)` for any type that is not `page` or `section`; `to_node` and `from_node` recurse through one helper each (`block_node`, `node_block`) calling `refuse_common(parent_type, n)`; the "a block holds no children" refusal goes (the parent's `accepts` decides, `node.parent` at the child); `doc_blocks` walks `children` arrays under each block (a `children` that is not an array is skipped, like a malformed `blocks`); `for_each_block_mut` (collect the pointers with `doc_blocks`, then `pointer_mut` one at a time, so no two borrows alias); `doc_blocks_mut` is removed; `check_nesting`.
  - `translatable.rs`: `apply_page` through `for_each_block_mut`; `untranslatable_blocks` skips a type that `is_container` or whose props schema has no `properties`.
  - `crates/server/src/language.rs: localize_page` through `for_each_block_mut`.
  - `booking.rs`, `api/onboarding.rs`, `public.rs`'s booking loop read `page.doc.blocks()`, now recursive: no edit; `action::of_block` and `bound_data` use `to_node()` and `walk()`: no edit.
- [x] **Step 4: Run them and the guards.** `cargo test -p karb-core --test layout --test node --test page_change --test translatable --test translation --test site --test site_edit --test source --test action && cargo test -p karb-server --test page_snapshots --test language_public --test binding_snapshots --test forms --test booking_flow --test public_site`. Expected: all pass; `no_walker_knows_the_two_levels_by_hand`, `lenient_is_what_the_server_read_before`, `page_accepts_only_todays_nesting` and `from_node_refuses_what_todays_shape_cannot_hold` pass unchanged (a leaf still refuses a child with `node.parent`).
- [x] **Step 5: Limit and commit.** `git commit -am "feat(site): blocks hold children inside today's sections, walked at every depth (#670)"`.

Kernel lines (estimate): about +150 (page.rs +45, node.rs +90, translatable.rs +15).

### Task 4: Style per type and the layout rules

**Files:** Modify `crates/core/src/site/node.rs` (`style_allowed`, `style_schema`), `crates/core/src/site/change.rs` (`Style` op knows every key; `ops_schema`'s union covers every kind), `crates/core/src/site/page.rs` (calls `check_layout`), `crates/core/src/site/mod.rs`; create `crates/core/src/site/layout.rs`.

- [x] **Step 1: Write the failing tests** in `layout.rs`:

```rust
#[test] fn style_keys_follow_the_type() {
    // style_allowed("stack", "direction"), ("grid", "columns"), ("box", "scrim"),
    // ("box", "surface"), ("stack", "space_after") true; ("text", "direction"),
    // ("stack", "columns"), ("section", "columns"), ("heading", "gap") false.
    // apply_tree with a Style op {"columns": "3"} on a grid passes; on a text:
    // style.not_allowed; {"shadow": "m"}: style.unknown (unchanged code).
}
#[test] fn the_section_and_block_style_forms_are_unchanged() {
    // style_schema()["section"] and ["block"] equal the JSON stage 3b produced
    // (stored as two literals in the test, copied from schemas.json's page half on the
    // base, Task 0); style_schema() has "stack", "grid", "box" entries whose x-order is
    // BLOCK_STYLE then the type's own keys; "columns" there is an anyOf of the step
    // enum and the {base, tablet, desktop} object.
}
#[test] fn a_backdrop_needs_inverse_and_a_scrim() {
    // A box with props {"backdrop": "/static/samples/room.svg"} and no style:
    // ("/doc/sections/0/blocks/0/style/surface", "style.value") and (".../style/scrim",
    // "style.value"); with surface inverse and scrim strong: passes; backdrop
    // "https://example.com/a.jpg": a schema `pattern` error under props.
}
#[test] fn tracks_and_columns_do_not_mix() { /* grid with both: (".../style/tracks", "style.value") */ }
#[test] fn a_base_alone_is_refused() { /* {"columns": {"base": "2"}}: (".../style/columns", "style.value") */ }
```

- [x] **Step 2: Run and see them fail.**
- [x] **Step 3: Implement.** `style_allowed`: `PAGE` none; `SECTION` `SECTION_STYLE`; any other type: `BLOCK_STYLE` or its `style_of(type)` keys, if `page_accepts(SECTION, type)` (as today) or the type is a container. `style_schema`: today's two entries built exactly as today (the section's `gap` and `surface` from the same properties), then one entry per base type with own keys (`builtin_blocks()` order). `change.rs`: `known` becomes `node::STYLE_KEYS.contains(k)`; `known_keys()` iterates `STYLE_KEYS`; `ops_schema`'s union adds every entry's properties. `layout.rs: check_layout`. `page.rs: Page::check` extends with `check_layout(&tree)`. `refresh_catalogue` also rewrites `x-style` (a site whose page schema was built before the catalogue was installed gets the container entries).
- [x] **Step 4: Run.** `cargo test -p karb-core --test layout --test node --test page_change --test theme_scale -- --skip the_page_and_theme_schemas_are_unchanged && cargo test -p karb-server --test node_style --test catalogue_snapshots`. Expected: pass; `node_style.rs` unchanged; `catalogue.json` unchanged (it holds `x-blocks` and groups, not `x-style`).
- [x] **Step 5: Limit and commit.** `git commit -am "feat(site): style keys by type, per-screen schemas, the backdrop and tracks rules (#670)"`.

Kernel lines (estimate): about +150 (node.rs +55, layout.rs +70, change.rs +15, page.rs +5, mod.rs +5).

### Task 5: One recursive renderer

**Files:** Modify `crates/server/src/public.rs`; create `crates/server/tests/layout_render.rs` (first part). The test file starts with `#![cfg(all(feature = "leads", feature = "appointments"))]` (the form and booking cases), boots like `crates/server/tests/node_style.rs: setup` and creates pages through `page.create`.

- [x] **Step 1: Write the failing tests:**

```rust
#[tokio::test] async fn containers_render_their_children_in_order() {
    // stack[heading, grid[text, button], divider]: the body holds, in this order,
    // <div id="s1" class="block l l-stack">, <h2 id="h1" class="block l-heading">,
    // <div id="g1" class="block l l-grid" data-columns="2">, the text's prose div,
    // <a id="b1" class="block btn l-button" href="/work">, </div></div> ... <hr id="d1" class="block l-divider">.
}
#[tokio::test] async fn an_empty_container_renders_nothing() {
    // A box with no children and a box whose only child is a posts block with no posts
    // (bound data absent): neither id appears in the body.
}
#[tokio::test] async fn a_form_inside_a_grid_posts_and_shows_its_errors() {
    // POST /f/<slug>/<form id> with an empty phone: 303 back to the page with the error
    // shown inside the grid (the form's id and the phone error in the body), and with a
    // good phone the lead is stored (as crates/server/tests/forms.rs checks).
}
#[tokio::test] async fn a_booking_inside_a_stack_still_works() {
    // The booking block's service buttons render inside the stack (as
    // crates/server/tests/booking_flow.rs reads them).
}
#[tokio::test] async fn a_bound_posts_block_inside_a_box_reads_its_source() {
    // Two published posts; a posts block bound {"from": "site.posts", "limit": 1} inside a
    // box: exactly one post title in the body.
}
#[tokio::test] async fn deep_pages_stay_under_fuel() {
    // A page of 400 nodes with depth 8 (one section, a chain of 6 stacks, the rest text
    // leaves spread over grids within 48 children each): GET is 200 and every text id is
    // in the body.
}
#[test] fn no_layout_template_has_a_script() {
    // themes/default/blocks/{stack,grid,box,heading,button,divider}.html: no "<script",
    // no " on" attribute (` on[a-z]+=`), no "style=" except box.html's background-image.
}
```

- [x] **Step 2: Run and see them fail.** `cargo test -p karb-server --test layout_render`.
- [x] **Step 3: Implement** `RenderCx` and `render_node`; the section loop calls `render_node(.., nested = false, ..)` for each `s.blocks` entry in place of `render_block`; a leaf goes to `render_block` unchanged (its context and bytes are today's); a container's context: `block => {id, type, variant, props, attrs}`, `children` (each child's HTML as `Value::from_safe_string`), `site`; `attrs` is a list of `[name, value]` pairs from its style, in `STYLE_KEYS` order, base then tablet then desktop. The count stops rendering at `MAX_NODES` with one warning. `.sections` is still read once in the file (the guard test).
- [x] **Step 4: Run them and the goldens.** `cargo test -p karb-server --test layout_render --test page_snapshots --test scale_snapshots --test binding_snapshots --test language_public --test blocks_catalogue --test forms --test booking_flow`. Expected: all pass; every golden untouched.
- [x] **Step 5: Commit.** `git commit -am "feat(public): one recursive renderer for nested blocks (#670)"`.

Server lines (estimate): about +110 in `public.rs`. Kernel: 0.

### Task 6: Layout CSS from the site's scales

**Files:** Modify `crates/server/src/style.rs`, `crates/server/src/public.rs` (pushes the new uses); tests in `layout_render.rs`.

- [x] **Step 1: Write the failing tests:**

```rust
#[tokio::test] async fn a_page_without_layout_has_no_layout_rule() {
    // A page of today's blocks with section gap and block hide_below: the page style has
    // no ".l", no "l-", no "data-columns"; the body has no " l-" class.
}
#[tokio::test] async fn layout_css_is_shared_not_per_node() {
    // Five grids with columns "3": ".l-grid[data-columns=\"3\"]" appears once; ".l-grid{"
    // once; ".l>.block{margin-block:0}" once.
}
#[test] fn layout_css_uses_logical_properties_only() {
    // node_css with every StyleUse::Layout (every key, every step, each screen) and every
    // Primitive and Nested use: the same refused list as node_style.rs's test, plus
    // "inset-inline:" is allowed and "inset:0" is allowed; no '<'.
}
#[tokio::test] async fn responsive_rules_use_the_sites_screens() {
    // A theme with screen.tablet 44rem (a scale value in range, as node_style.rs sets one):
    // a grid {"columns": {"base": "1", "tablet": "2", "desktop": "4"}}: the page style holds
    // "@media (min-width:44rem){.l-grid[data-columns-tablet=\"2\"]" and the desktop rule after it.
}
#[tokio::test] async fn nested_block_style_reaches_the_nested_block() {
    // A text with space_after "l" inside a stack: ".l>.block[id=\"t1\"]{margin-block-end:1.25rem}".
}
#[tokio::test] async fn two_sites_with_the_same_content_and_different_layouts_differ() {
    // Two sites, the `professional` pack applied to each; on the second, the home page is
    // rearranged through page.change ops (add a box with surface inverse, a backdrop of
    // /static/samples/room.svg, scrim strong, height screen, holding the hero moved in; a
    // grid of columns {"base": "1", "tablet": "3"} holding the cards). The bodies differ;
    // every text of the first site's home is in the second's; both theme verdicts pass
    // (`ThemeSettings::derive`, as node_style.rs's contrast test).
}
```

- [x] **Step 2: Run and see them fail.**
- [x] **Step 3: Implement** the CSS table above in `node_css`: today's two `BTreeSet`s first, unchanged; then `primitives`, `layout_base`, `layout_tablet`, `layout_desktop`, `nested` sets in that order; the two media groups each wrapped once (`@media (min-width:<screen>){` + rules + `}`). `render_node` pushes `Primitive` once per type used, `Layout` per key, value and screen, `Nested` for a nested block's `space_after`, `hide_below`, `hide_from`; a section's own blocks keep `StyleUse::Block`.
- [x] **Step 4: Run.** `cargo test -p karb-server --test layout_render --test node_style --test page_snapshots --test scale_snapshots --test binding_snapshots --test language_public`. Expected: pass; goldens untouched; `node_css_uses_logical_properties_only` unchanged.
- [x] **Step 5: Commit.** `git commit -am "feat(public): layout CSS from the site's scales, only what a page uses (#670)"`.

Server lines (estimate): about +170 in `style.rs`, +25 in `public.rs`. Kernel: 0.

### Task 7: `unwrap`, and `karb pages flatten` (the back-out tool)

**Files:** Modify `crates/core/src/site/change.rs` (`ChangeOp::Unwrap`, `KINDS` to nine, `PageChange::DESCRIPTION`), `crates/core/src/agent/turn.rs` (the kinds list in `INSTRUCTIONS` gains `unwrap`), `crates/core/tests/fixtures/page_ops.json` (`kinds`; case "unwrap a stack" with `"from": "editor"`), `crates/core/tests/page_change.rs`, `web/dashboard/src/lib/pageOps.ts` (`KINDS`, the `PageOp` union), `web/dashboard/src/lib/pageOps.test.ts` (the diff test skips `from: "editor"` cases; one line), `crates/server/src/main.rs` (`Command::Pages { command: PagesCommand }`, `PagesCommand::Flatten { config, dry_run }`), `crates/server/src/lib.rs`; create `crates/server/src/pages_cli.rs`; tests in `crates/server/tests/cli.rs`.

- [x] **Step 1: Write the failing tests:**

```rust
// crates/core/tests/page_change.rs
#[test] fn unwrap_puts_the_children_in_place() {
    // section [text a, stack s [heading h, button b], text c] + unwrap s:
    // section [a, h, b, c]; the stack's style is gone with it.
}
#[test] fn unwrap_refuses_children_the_parent_does_not_accept() {
    // Built by hand with apply_tree and an accepts closure in which the parent takes only
    // "text": unwrap of a box holding a button: ("/ops/0/id", "node.parent").
}
#[test] fn unwrap_refuses_a_leaf_and_a_section() {
    // unwrap of a text: ("/ops/0/id", "unwrap.container"); of a section: the same; of the
    // root: ("/ops/0/id", "node.root").
}
// crates/server/tests/cli.rs
#[tokio::test] async fn flatten_unwraps_every_container_and_keeps_leaf_order() {
    // A config dir; build_state; page "a" with box[stack[heading, text], grid[image]] and
    // page "b" with none; drop the state; `karb pages flatten --config <cfg>` prints
    // "page a: unwrapped 3" and nothing for b; page a's section holds heading, text, image
    // in that order and no block has children; a revision was added for a, none for b.
}
#[tokio::test] async fn flatten_dry_run_writes_nothing() {
    // the same seed; `--dry-run` prints the same line and "dry run: nothing written";
    // page a's stored doc is byte for byte what it was.
}
```

- [x] **Step 2: Run and see them fail.**
- [x] **Step 3: Implement** `Unwrap` in `apply_one` (found, not the root, `is_container` else `unwrap.container`, every child accepted by the container's parent else `node.parent` at `/ops/n/id`, children spliced at its index); `pages_cli::flatten` (every `site_page` row through `Page::lenient`; for each page whose tree has a container, the unwraps in reverse pre-order; one `page.change` per page through `state.commands.run` with a `Ctx` whose actor is `Actor::system()` with `page:write`, as `pack.rs: seeder` builds one); the CLI prints one line per page and, on a dry run, "dry run: nothing written" on stderr.
- [x] **Step 4: Run.** `cargo test -p karb-core --test page_change --test agent_turn && cargo test -p karb-server --test cli --test agent_api && pnpm -C web/dashboard exec vitest run src/lib/pageOps.test.ts`. Expected: pass; `every_shared_case_applies` runs the unwrap case; `the_kinds_are_the_shared_kinds`, `every_kind_has_a_case`, `the_assistant_and_the_editor_offer_the_same_ops` and the vitest kinds test agree on nine kinds.
- [x] **Step 5: Limit and commit.** `git commit -am "feat(site): unwrap, and karb pages flatten to back layout out (#670)"`.

Kernel lines (estimate): about +55 (change.rs +50, turn.rs +1 to +3). Server: `pages_cli.rs` about +90, `main.rs` about +25.

### Task 8: Every primitive in right-to-left at 360 px (site e2e)

**Files:** Create `web/dashboard/e2e-site/layout.spec.ts`; modify `web/dashboard/e2e-site/catalogue.spec.ts` (B12: `defs.filter((d) => d.group !== 'layout')`, one line, with a comment pointing at `layout.spec.ts`).

- [x] **Step 1: Write the test.** In the shape of `catalogue.spec.ts` (log in, create a page through `/v1/entities/page` once per brand), a page `layout` with: a box (surface inverse, scrim strong, backdrop `/static/samples/room.svg`, height half, radius card, pad l) holding a heading level 1, a text and a button; a stack with direction `{"base": "column", "tablet": "row"}`, gap m, justify between holding three buttons; a grid with columns `{"base": "1", "tablet": "2", "desktop": "3"}` holding six image blocks (fixture images); a grid with tracks `start_wide` holding a text and an image; a divider; a stack align center holding a heading level 2 and a text. For each of the three brands × light and dark × 360 and 1280: no horizontal scroll (`document.documentElement.scrollWidth <= innerWidth`), axe has no violations, no request to another host, the page's `dir` is `rtl`, and the accessibility tree (`page.accessibility.snapshot()` as `catalogue.spec.ts` compares it) is the same for every brand. No `toHaveScreenshot`.
- [x] **Step 2: Build and run it locally under the lock.** Build `karb` with the default features in the shared target, then: `until mkdir ~/.local/share/karbaft-ops/e2e.lock 2>/dev/null; do sleep 20; done; trap 'rmdir ~/.local/share/karbaft-ops/e2e.lock' EXIT; pnpm -C /Users/bm/svelte-rust-stack/.worktrees/ui-stage5b-layout/web/dashboard exec playwright test -c playwright.site.config.ts e2e-site/layout.spec.ts e2e-site/catalogue.spec.ts; rmdir ~/.local/share/karbaft-ops/e2e.lock` (use the site config file the repository names; read `web/dashboard/package.json` scripts first). Expected: pass; `catalogue.spec.ts` baselines unchanged.
- [x] **Step 3: Commit.** `git commit -am "test(site): every layout primitive in right-to-left at 360 and 1280 (#670)"`.

### Task 9: The page schema, records, the limit; the draft pull request

**Files:** Modify `crates/core/tests/fixtures/schemas.json` (named refresh), `crates/core/tests/architecture.rs`, `KERNEL.md`, `docs/adr/README.md`; create `docs/adr/00NN-layout.md` (the next free number: `ls docs/adr` here, on `origin/dev`, and `git ls-tree -r --name-only origin/<branch> -- docs/adr` for each `origin/feat/ui-*`; 0037 is the last on this base).

- [x] **Step 1: Refresh the page half of `schemas.json`, and only it.** `UPDATE_GOLDEN=1 cargo test -p karb-core --test theme_scale the_page_and_theme_schemas_are_unchanged`, then `git diff crates/core/tests/fixtures/schemas.json`: the only changes are `Block.children`, the `Style` keys and their step definitions, `x-style`'s three container entries, the six `x-blocks` entries and the `layout` group. A change under the theme half, or to an existing `x-blocks` entry, is a bug. Paste the summary of the diff into the pull request.
- [x] **Step 2: The ADR.** Decision: a block may hold `children` inside today's sections (no second shape, L2); what a type holds and which style it takes is data on its entry (`BlockDef.layout`), containers come only from the base catalogue (B18); six primitives (L4 as amended by B3 to B8); per-screen values on five keys (B4, B5); one recursive renderer; CSS only for what a page uses; `unwrap` and `karb pages flatten` as the back-out. Consequences: a binary from before skips containers and drops `children` on save (run flatten first); the switch arrives in 5b-2.
- [x] **Step 3: Ledger.** `KERNEL.md`, the `Node` row: "blocks hold children inside today's sections; containers declare what they accept (ADR 00NN, #670)"; the `Scale` row's consumers: "container style (5b)".
- [x] **Step 4: The limit.** Count A; `CORE_LINE_BUDGET` = L + (A − B); the comment names both counts and this part. `cargo test -p karb-core --test architecture`.
- [x] **Step 5: The whole set once.** `cargo test -p karb-core && cargo test -p karb-module-blocks && cargo test -p karb-module-shop && cargo test -p karb-server --test layout_render --test catalogue_snapshots --test page_snapshots --test scale_snapshots --test binding_snapshots --test language_public --test blocks_catalogue --test node_style --test module_blocks --test h0_safety --test demo_packs --test cli --test forms --test booking_flow --test agent_api --test changesets_api && pnpm -C web/dashboard exec vitest run`. Expected: all pass.
- [x] **Step 6: Commit, push, open the draft.**

```bash
git add docs KERNEL.md crates && git commit -m "docs: ADR for layout primitives; kernel limit set to the measured size (#670)"
git push -u origin feat/ui-layout
gh pr create --draft --base feat/ui-catalogue-out --head feat/ui-layout --title "feat(site): layout primitives on the page (UI primitives stage 5b-1) (#670)" --body-file <file under .claude-drafts/>
```

The body follows `.github/pull_request_template.md`: what and why (the founder's complaint; index L2, L4, L5; this plan's B1 to B12, B18, B19), `Part of #670`, the box (engine), how it was checked (each binary run and its result; B, A, L and the new limit; that no rendering golden was refreshed; the three filters of B11 and the `schemas.json` diff; Task 0's differences), that it stacks on 5a and waits for the `core-change` label and U12. Report the number with a description in parentheses.

---

## Part 5b-2: arranging a page (branch `feat/ui-layout-edit`)

### Task 10: The switch: the `layout` settings group

**Files:** Create `crates/core/src/settings/layout.rs`; modify `crates/core/src/settings/mod.rs` (`pub mod layout;`, `layout_on_in`), `crates/server/src/app.rs` (`registry.register::<LayoutSettings>()` after `ChromeSettings`), `crates/core/tests/settings_form.rs` (`registry()` registers it; `fixture()`'s `defaults` gains `"layout"`), `web/dashboard/e2e/fixtures/settings.json` (named refresh), `web/dashboard/src/routes/settings/menu.ts` (`GROUP_ICONS.layout = 'columns'`, `GROUP_PLACES.layout = { section: 'site', order: 10 }`).

- [x] **Step 1: Worktree.** `/Users/bm/svelte-rust-stack/.worktrees/ui-stage5b-layout-edit` on `feat/ui-layout-edit` from `origin/feat/ui-layout`; identity files; `lanes.tsv`. Record B2 and L2.
- [x] **Step 2: Write the failing tests.** `crates/core/tests/settings.rs`: `the_layout_switch_is_off_by_default_and_saves` (no row: `layout_on_in` is false; `settings.update` of `{"enabled": true}` at version 0, then true; `{"enabled": true, "x": 1}` refused). `settings_form.rs`'s `every_kernel_group_is_labelled_ordered_and_hides_internals` covers its labels once registered.
- [x] **Step 3: Implement**, then refresh the dashboard fixture: `UPDATE_FIXTURES=1 cargo test -p karb-core --test settings_form`, and read the diff: one new group in `schema.groups` (after `chrome`), one new key in `defaults`, nothing else.
- [x] **Step 4: Run.** `cargo test -p karb-core --test settings --test settings_form && cargo test -p karb-server --test api --test commands_api && pnpm -C web/dashboard exec vitest run src/routes/settings`. The settings e2e (`settings.spec.ts`) reads the fixture: its "every group" loops now visit `/settings/layout` (the `empty` case reads `FIXTURE.defaults.layout`, present); its screenshot loop is the fixed `GROUPS` list, so no baseline changes. It runs in CI.
- [x] **Step 5: Limit and commit.** `git commit -am "feat(settings): the layout group, the page builder's switch (#670)"`.

Kernel lines (estimate): about +50.

### Task 11: `wrap` and the gate

**Files:** Modify `crates/core/src/site/change.rs` (`ChangeOp::Wrap`, `KINDS` to ten, `ApplyRules`, `apply_with`, `PageChange::execute` reads the switch, `DESCRIPTION`), `crates/core/src/entity/mod.rs` (`pub(crate) fn pool(&self) -> &SqlitePool`), `crates/core/src/changeset.rs` (replay and approval call `apply_with` with `layout_on_in(conn)`), `crates/core/tests/fixtures/page_ops.json`, `crates/core/tests/page_change.rs` (`every_shared_case_applies` calls `apply_with(.., ApplyRules { layout: true })`, one line: the cases are about what operations do, the gate has its own test), `crates/core/tests/changeset.rs`, `crates/core/tests/layout.rs`, `web/dashboard/src/lib/pageOps.ts` (`KINDS`, `PageOp`).

Shared cases added to `page_ops.json` (each with `before`, `after`, `ops`; those the editor sends itself carry `"from": "editor"`):

| Case | Ops | From |
|---|---|---|
| wrap two blocks in a stack | `[{"op": "wrap", "ids": ["t1", "t2"], "node": {"id": "s1", "type": "stack", "props": {}}}]` | editor |
| unwrap a stack (from Task 7) | `[{"op": "unwrap", "id": "s1"}]` | editor |
| move a block into a grid | `[{"op": "move", "id": "t3", "parent": "g1", "after": "t2"}]` | diff |
| move a block out of a box | `[{"op": "move", "id": "h1", "parent": "section-1", "after": "b1"}]` | diff |
| nest a grid in a stack | `[{"op": "add", "parent": "s1", "after": "h1", "node": {"id": "g2", "type": "grid", "props": {}, "children": [{"id": "x1", "type": "heading", "props": {"text": "یک", "level": 3}}]}}]` | diff |
| set columns by screen | `[{"op": "style", "id": "g1", "style": {"columns": {"base": "1", "tablet": "2", "desktop": "3"}}}]` | diff |
| set a box's pad by screen and clear its radius | `[{"op": "style", "id": "b1", "style": {"pad": {"base": "s", "desktop": "xl"}, "radius": null}}]` | diff |
| a prop of a nested heading | `[{"op": "set", "id": "h2", "props": {"text": "تازه"}}]` | diff |

- [x] **Step 1: Write the failing tests:**

```rust
// page_change.rs
#[test] fn wrap_and_unwrap_round_trip() { /* wrap t1,t2 in a box then unwrap it: the doc equals the start */ }
#[test] fn wrap_needs_contiguous_siblings() {
    // ids [t1, t3] with t2 between: ("/ops/0/ids", "wrap.siblings"); [t2, t1]: the same;
    // ids from two sections: the same; []: the same; an unknown id: ("/ops/0/ids/1", "node.not_found").
}
#[test] fn wrap_needs_an_empty_container() {
    // node type text: ("/ops/0/node/type", "wrap.container"); a stack with a child:
    // ("/ops/0/node/children", "wrap.container"); a taken id: ("/ops/0/node/id", "node.taken").
}
#[test] fn a_move_into_and_out_of_a_container_works() { /* the two shared moves, and their pointers in Page::check */ }
// layout.rs
#[test] fn the_layout_switch_gates_new_containers_only() {
    // With ApplyRules { layout: false } (that is, `apply`): add of a stack:
    // ("/ops/0/node/type", "layout.off"); add of a section holding a grid: ("/ops/0/node/children/0/type",
    // "layout.off"); wrap: ("/ops/0", "layout.off"). Allowed: add of a heading, button, divider;
    // set, style and variant on a stored stack; move into a stored stack; unwrap; remove.
}
// changeset.rs
#[tokio::test] async fn a_changeset_with_a_container_is_refused_while_the_switch_is_off() {
    // propose a page.change with an add of a box: refused with layout.off at the op; switch on
    // (settings.update layout {"enabled": true}): proposed, previewed, approved, stored.
}
```

- [x] **Step 2: Run and see them fail.**
- [x] **Step 3: Implement** `Wrap` (checks in this order: `ids` non-empty and found, one parent, contiguous and in order, else `wrap.siblings`; the node a container with no children, else `wrap.container`; `check_new(tree, parent_type, node, ..)` for id, acceptance by the parent and style; each wrapped node accepted by the container, else `node.parent` at `/ops/n/ids/k`; then the node is inserted at the first id's index holding the nodes); the gate as a walk over each `Add`'s node and every `Wrap` before `apply_one` when `!rules.layout`; `apply_with`; `apply` delegates with `layout: false`. `PageChange::execute` reads `settings::layout_on_in(&mut *self.0.store.pool().acquire().await?)`. The changeset's replay and approval read it on the connection they hold (`conn`, `tx`).
- [x] **Step 4: Run.** `cargo test -p karb-core --test page_change --test layout --test changeset --test changeset_theme --test agent_turn && cargo test -p karb-server --test changesets_api --test agent_api && pnpm -C web/dashboard exec vitest run src/lib/pageOps.test.ts`. Expected: pass with ten kinds everywhere; the vitest diff test fails on the four new "diff" cases: Task 13 makes it pass. If Tasks 11 and 13 cannot go in one sitting, commit with the vitest named red in the message.
- [x] **Step 5: Limit and commit.** `git commit -am "feat(site): wrap, and the page builder switch gates new containers (#670)"`.

Kernel lines (estimate): about +130 (change.rs +110, changeset.rs +15, entity +4).

### Task 12: The assistant

**Files:** Modify `crates/core/src/agent/turn.rs`; tests in `crates/core/tests/agent_turn.rs`.

The sentence, appended after the bind and on sentences: "When the site's page builder is on, a section may also hold stack, grid and box containers, which hold blocks and other containers: wrap {ids, node} puts sibling blocks into a new empty container and unwrap {id} puts a container's blocks in its place; a container's direction, columns, align, justify and pad take a step or {base, tablet, desktop}; when the builder is off, adding a container is refused with layout.off: tell the owner it can be turned on in the settings."

- [x] **Step 1: Write the failing tests:** `the_assistant_can_wrap_blocks_in_a_grid` (switch on through `settings.update`; the fake model reads the page, then calls `page__change` with a `wrap` of two text blocks into a grid with `{"columns": {"base": "1", "tablet": "2"}}`; a changeset is proposed whose preview holds `class="block l l-grid"`); `the_assistant_is_refused_containers_while_the_switch_is_off` (the same call with the switch off: the tool result the model sees names `layout.off`; no changeset). `the_assistant_and_the_editor_offer_the_same_ops` passes unchanged with ten kinds.
- [x] **Step 2: Run and see them fail.** **Step 3: Implement.** **Step 4: Run** `cargo test -p karb-core --test agent_turn && cargo test -p karb-server --test agent_api`. **Step 5: Limit and commit** `feat(agent): the assistant can arrange a page when the builder is on (#670)`.

Kernel lines (estimate): about +4.

### Task 13: The page operations at any depth in the dashboard

**Files:** Modify `web/dashboard/src/lib/pageOps.ts`, `pageOps.test.ts`, `web/dashboard/src/lib/types.ts` (`BlockDef.accepts?: 'page'`, `BlockDef.style?: string[]`, `'x-style'` typed `{ section; block; [type: string]: ObjectSchema }`), `web/dashboard/src/routes/e/[type]/[id]/+page.svelte` (passes the journal to `pageChange`).

- [x] **Step 1: Write the failing tests** in `pageOps.test.ts`: the existing "emits exactly the operations of every shared case" now covers the four nested "diff" cases (and still skips `from: "editor"`); new `it('wrapDoc and unwrapDoc give the after of the editor cases')` (for each `from: "editor"` case: applying its ops with `wrapDoc`/`unwrapDoc` to `before` gives `after`); `it('pageChange sends the journal first, then the diff of the rest')` (saved page; journal `[wrap t1,t2 in s1]`; edited page = the wrap plus a prop change on t1: ops are the wrap, then `set` on t1); `it('a wrap of unsaved blocks is not journalled')` (`journalled(saved, op)` is false when an id is not in the saved page).
- [x] **Step 2: Run and see them fail.** `pnpm -C web/dashboard exec vitest run src/lib/pageOps.test.ts`.
- [x] **Step 3: Implement.** `PageBlock.children?: PageBlock[]`; `pageBlocks` at any depth; `diffDoc` over the tree: the working copy holds every parent's children (root, sections, containers); removes in pre-order skipping descendants of a removed node; adds and moves walking `after` in pre-order, a new node carrying its new descendants (as a new section carries its new blocks today, at any depth); then `variant`, `style`, `set`, `bind`, `on` per kept node in pre-order. Existing cases must still produce exactly their ops (the order rules are today's at depth 2). `wrapDoc(doc, ids, node)`, `unwrapDoc(doc, id)` mirror the kernel; `pageChange(saved, edited, journal = [])` replays the journal on the saved doc and diffs the rest.
- [x] **Step 4: Run.** `pnpm -C web/dashboard exec vitest run && pnpm -C web/dashboard check`. Then the kernel side again: `cargo test -p karb-core --test page_change` (the same file).
- [x] **Step 5: Commit.** `feat(dashboard): page operations at any depth, with wrap and unwrap from the editor (#670)`.

### Task 14: The outline in the page editor

**Files:** Create `web/dashboard/src/lib/widgets/BlockCard.svelte` (today's card from `Blocks.svelte` lines 213 to 293, moved with its markup unchanged), `Outline.svelte`, `Outline.test.ts`, `ResponsiveStep.svelte`; modify `Blocks.svelte` (each section's block list is `<Outline>`; reads the switch once with `getSettings('layout')`, off on any error), `StyleFields.svelte` (a property whose schema has `anyOf` with an object arm renders `ResponsiveStep`: one select for «همه‌جا», and under «اندازهٔ صفحه‌نمایش» two more for «از تبلت به بالا» and «از رایانه به بالا»; it writes the plain step when only the first is set), `BlockPicker.svelte` (an `offer` filter: containers only when the switch is on), `messages/ui.ts` and `messages/en/ui.ts` (the strings below), `messages/index.ts` and `messages/en/*` (`OWNER_FIELDS`: `layout.off`, `wrap.siblings`, `wrap.container`, `unwrap.container`, `node.parent`, `style.value` if absent).

What the owner gets (switch on, or a container on the page):
- Each card of a level has a checkbox «انتخاب»; with one or more contiguous siblings selected, a bar «گذاشتن در» with three buttons «پشته», «شبکه», «کادر» (wrap; the new container gets `newId()`).
- A container's card shows its own style form (from `x-style[type]`), its children as a nested `Outline`, a picker «افزودن در این کادر», and «برداشتن کادر» (unwrap).
- Each card has, beside today's up and down: «به درون کادر بالایی» (into the previous sibling when it is a container, as its last child) and «بیرون از کادر» (after its parent, in the parent's parent).
- A heading card shows its level in its title («تیتر ۲»). A box with a backdrop shows one line: «خوانایی متن روی تصویر با پرده تضمین می‌شود، نه روی خود عکس.»
- With the switch off and no container on the page: no checkbox, no bar, no container in the picker; the DOM is today's (decision B17). With the switch off and a stored container: the card, its style form, «برداشتن کادر» and its children show; no wrap bar.
- Error pointers at any depth: each card computes its pointer (`/sections/i/blocks/j/children/k...`) for `under(errorCodes, ..)`.

- [x] **Step 1: Write the failing tests** in `Outline.test.ts` (Testing Library, as `Blocks.test.ts`): `shows nested nodes` (a box holding a grid holding two texts renders three nested groups with their labels); `wrap selected blocks in a stack` (select two texts, press «پشته»: the doc's section holds one stack holding both, and the journal holds one wrap); `unwrap a stack`; `move into and out of a container`; `a style form per node writes steps only` (a grid's columns set to 3 for «همه‌جا» and 2 «از تبلت به بالا» writes `{"base": "3", "tablet": "2"}`; clearing the tablet arm writes `"3"`); `with the builder off a page without containers shows today's editor` (snapshot of the container's `innerHTML` equals the one `Blocks.svelte` renders on the base for the same doc, stored in the test as text); `a stored container stays editable with the builder off`. `Blocks.test.ts` passes unchanged.
- [x] **Step 2: Run and see them fail.** **Step 3: Implement.** **Step 4: Run** `pnpm -C web/dashboard exec vitest run && pnpm -C web/dashboard check && pnpm -C web/dashboard lint`. **Step 5: Commit** `feat(dashboard): an outline of the page tree with wrap, unwrap and style per node (#670)`.

### Task 15: The editor's e2e

**Files:** Modify `web/dashboard/e2e/content.spec.ts`.

- [x] **Step 1: Write two tests,** each pressing «فرم» first (the editor opens on the conversation, #653):
  - `page editor: wrapping two blocks sends one wrap operation`: the mock answers `GET /v1/settings/layout` with `{"enabled": true}`; open `/e/page/about`; press «فرم»; in «بخش ۲» tick «انتخاب» on its two blocks; press «پشته» under «گذاشتن در»; save; the body sent to `page.change` is `{page_id: 'about', version: 2, ops: [{op: 'wrap', ids: [..the two ids..], node: {id: expect.any(String), type: 'stack', props: {}}}]}`.
  - `page editor: with the page builder off nothing new is offered`: the mock answers 404 for the layout group; press «فرم»; no «انتخاب» checkbox, no «گذاشتن در», and the picker in «بخش ۱» lists no «پشته», «شبکه», «کادر» (it lists «تیتر», «دکمه», «خط جداکننده», B13).
  Existing tests and their screenshots are untouched (the mock's catalogue fixture gains the six entries only if it is generated from the server; check where `mock(page)` gets `x-blocks` and, if it is a hand-written list, add the six there for the first test only).
- [x] **Step 2: Run under the lock.** `until mkdir ~/.local/share/karbaft-ops/e2e.lock 2>/dev/null; do sleep 20; done; trap 'rmdir ~/.local/share/karbaft-ops/e2e.lock' EXIT; pnpm -C /Users/bm/svelte-rust-stack/.worktrees/ui-stage5b-layout-edit/web/dashboard exec playwright test e2e/content.spec.ts e2e/settings.spec.ts; rmdir ~/.local/share/karbaft-ops/e2e.lock`. Expected: pass; no baseline changes.
- [x] **Step 3: Commit.** `test(dashboard): the outline sends wrap; nothing new with the builder off (#670)`.

### Task 16: Records, the limit, the draft pull request

- [x] **Step 1: The ADR of 5b-1 gains a section** "The switch and the editor" (B13 to B17), or a new ADR if the founder's review asked for one per pull request.
- [x] **Step 2: Ledger.** `KERNEL.md`: the `Change` row's kinds (ten) and the `layout` settings group under the settings row.
- [x] **Step 3: The limit.** Count A2; `CORE_LINE_BUDGET` = L2 + (A2 − B2), with both counts.
- [x] **Step 4: The whole set once:** as Task 9 Step 5, plus `cargo test -p karb-core --test settings --test settings_form --test changeset` and the vitest suite.
- [x] **Step 5: Push and open the draft** with `--base feat/ui-layout --head feat/ui-layout-edit`, title `feat(dashboard): arrange a page: the page builder switch, wrap and the outline (UI primitives stage 5b-2) (#670)`; the body as Task 9's, with the `settings.json` diff summary and B13 to B17.

---

## Back-out

- **5b-2:** turn the switch off on every site (nothing visible changes); revert. Stored containers stay and render (5b-1 still reads them).
- **5b-1:** on each site whose pages hold containers, `karb pages flatten --config <cfg> --dry-run`, then without `--dry-run` (every container unwrapped, leaves in order, one revision per page; containers' style is lost with them); then revert. Without flatten, a 5a binary reads such a page (`Block` has no `deny_unknown_fields`, so `children` is ignored), skips the container types at render with a warning (their whole content is not shown), refuses to save the page through the editor (`block.unknown` for each container type) and drops `children` on any other write. The `layout` settings row (5b-2) is ignored by a 5a binary (an unknown group is never read).

## The kernel line estimate

Measured so far against estimates: stage 1 +341 (190), stage 2 +830 (240), part 3a +276 (80); the brief records 1.2 to 2 times for later parts. Lines in `crates/core/src` only; tests, the crate, the server and the dashboard are not counted.

| Task | Kernel lines (estimate) | Where |
|---|---|---|
| 1 Vocabulary | +190 | `blocks.rs` +45, `definition.rs` +10, `scale.rs` +80, `node.rs` +55 |
| 2 Primitives | +0 | the crate (about +260) and six templates |
| 3 Nesting | +150 | `page.rs` +45, `node.rs` +90, `translatable.rs` +15 |
| 4 Style per type, rules | +150 | `node.rs` +55, `layout.rs` +70, `change.rs` +15, others +10 |
| 5, 6 Renderer, CSS | +0 | `public.rs` about +135, `style.rs` about +170 |
| 7 Unwrap, flatten | +55 | `change.rs` +50, `turn.rs` +3 (flatten: server about +115) |
| **5b-1** | **about +545** (×1.2 to ×2: **+650 to +1,100**) | |
| 10 Switch | +50 | `settings/layout.rs` +30, `settings/mod.rs` +17, `mod` +1 |
| 11 Wrap, gate | +130 | `change.rs` +110, `changeset.rs` +15, `entity/mod.rs` +4 |
| 12 Assistant | +4 | `turn.rs` |
| **5b-2** | **about +185** (×1.2 to ×2: **+220 to +370**) | |
| **5b** | **about +730 (expect +870 to +1,470)** | The index estimated +350 to +700 |

The index's range is too low for the same reasons each earlier estimate was: it did not count the eight step enums with their labels and schemas (+80), the per-type style schema that keeps the section and block forms byte-identical (+40), the lenient child reader and the aliasing-free mutable walk (+35), or the switch's three readers (+20).

## What is not hidden

- Until 5b-2 lands, `page.change`'s existing `add` can place a container on any site (B1); the assistant is not told how and every assistant edit still needs the owner's approval.
- A backdrop's contrast is held by the scrim against the inverse surface's text colour, not proven on the photo; no publish-time check exists.
- No check of heading order: an owner can put two h1s on a page (B20).
- No full-bleed width (B7) and `gap` does not change by screen (B4).
- The three snapshot loops of B11 now name the blocks they freeze; the six primitives have their own goldens. `the_crate_installs_what_the_kernel_had` and `install_twice_is_a_no_op` (5a's) change their expected numbers in a named step.
- `layout.spec.ts` has no screenshots (B12): the founder sees the primitives in the preview of a real page, not in a baseline gallery. If he wants a gallery, a named set of baselines can be added to `layout.spec.ts` and opened one by one.
- The switch is a product gate, not a security boundary (L3, B13).
- Module blocks cannot be containers in 5b (B18).
- A 5a binary cannot save a page holding a container through the editor; run flatten before a back-out.

## Where the index, the RFC and the code disagreed (the code wins)

1. **Templates under `themes/default/layout/`** (index file table): `check_base_block` refuses a base template outside `blocks/` (`crates/core/src/site/blocks.rs`). This plan puts them in `blocks/` (B3).
2. **"Containers' fixtures hold sample children"** (index, `crates/modules/blocks/src/layout.rs` row): a fixture is the block's props, checked against its props schema at install (`check_base_block`: "the fixture is not valid against the schema"); `children` is not a prop. Containers' fixtures are `{}`; the tests and the e2e build children themselves.
3. **"Every golden and snapshot passes without a refresh"** (index, Global constraints): three test loops build "every block" from `builtin_blocks()` or `all_blocks()` (`page_snapshots.rs: every_block_layout_renders_unchanged`, `scale_snapshots.rs: every_block_site`, `catalogue_snapshots.rs`), and `e2e-site/catalogue.spec.ts` builds from `x-blocks`; six new base entries would change `every_block.html`, three scale goldens, `catalogue.json`, `block_errors.txt` and every catalogue screenshot. This plan filters group `layout` in those loops and adds new goldens (B11, B12); the index's "append to `catalogue.json` in a named step" is not taken.
4. **Six responsive keys including `gap`** (L5): `Style.gap` is the section's step, stored flat on `Section` and compared as a plain `SpaceStep` in five stage 3b assertions in `crates/core/tests/node.rs`. Five keys (B4).
5. **`columns: Responsive<u8>`** (index sketch): every style value is a named step with `x-labels` (`steps!` in `crates/core/src/theme/scale.rs`). Steps "1" to "6" (B5).
6. **`width` gains `Page` and `Full`** (index sketch): `WidthStep` has one step, `narrow`, and is a section key; full bleed inside `main` is deferred (B7).
7. **`backdrop_src` with no alt** (index sketch): `missing_alt` demands `<stem>_alt` for any `*_src` (`blocks.rs`). Prop `backdrop`, site paths only (B8). The fixture of a box cannot carry a backdrop (it would fail the scrim rule on any page built from fixtures).
8. **`doc_blocks_mut` recursive** (index: "`doc_blocks` and `doc_blocks_mut` recursive"): a `Vec<&mut Value>` holding a block and its child aliases; replaced by `for_each_block_mut` (two callers: `translatable.rs: apply_page`, `crates/server/src/language.rs: localize_page`).
9. **Translation** (not in the index): `untranslatable_blocks` would list `stack`, `grid`, `box` and `divider` (no `x-translatable` field), and `crates/core/tests/translatable.rs: every_built_in_page_block_is_translatable` would fail; they are skipped (Task 3).
10. **`KINDS` "+2"**: stage 4 already made it eight (`bind`, `on`); 5b makes it ten, not eight.
11. **How `page.change` reads the switch** (index open point): `change::commands` holds only the `EntityStore`, whose pool is private; the changeset's replay and approval also call `apply` (`crates/core/src/changeset.rs`), so the gate has three readers, each on its own connection (B14).
12. **The CSS examples** (index): `padding` shorthand, `margin` and `height` would fail `node_css_uses_logical_properties_only`'s refused list (`margin:`, `height`); this plan writes `padding-block`/`padding-inline`, `margin-block:0` and `min-block-size`. And `[data-gap="m"]` alone would collide with the section's `section[data-gap="m"]>.block` rule's attribute; container rules are scoped by the class `l`.
13. **`blocks_catalogue.rs: every_block_and_variant_renders_its_fixture`** builds its page from `all_blocks()` and counts exactly three `<h1`, and refuses an `<img alt="">`: the heading fixture is level 2 and the backdrop is a CSS background, not an `<img>`.
14. **`settings.spec.ts`** visits every group of the fixture in its `empty` case and requires each to have test data in `FIXTURE.defaults`: the fixture's `defaults` must gain `layout` (Task 10), which the index's "if the settings registry lists the new group" did not foresee.
15. **The RFC (§5.4, §5.5) against the code:** nine primitives (`section`, `stack`, `grid`, `columns`, `box`, `text`, `media`, `button`, `divider`) against six new types beside the existing `text` and `image` leaves (L4); per-breakpoint keys `{phone, tablet, desktop}` against the code's screens `small` (a max-width), `tablet`, `desktop` (L5); surfaces `page`, `muted`, `brand`, `inverse`, `raised`, `accent` against `Band` (`light`, `muted`, `brand`, `inverse`); widths `prose`, `content`, `wide`, `full` against `WidthStep::Narrow`; space steps `0` to `2xl` against `SPACE_STEPS` (`0`, `2xs` to `3xl`); keys `type_size`, `weight`, `shadow`, `aspect`, `space_inline` not in the code (not in 5b); "the reader accepts both shapes, written on next save" against L2's one shape; a heading as `text` with `role: h1` against a `heading` leaf; "`columns` takes `box`" against containers that take any page block; "a check at publish time" for phones and heading order, which does not exist.
16. **The brief's standing rule** "No kernel change in this run" (`2026-12-20-opus-ui-brief.md`) against the approved program: both parts are kernel pull requests behind the `core-change` label, as stages 1 to 5a were.

## How this plan was checked

Read on `feat/ui-catalogue-out` (`/Users/bm/svelte-rust-stack/.worktrees/ui-stage5a-catalogue`, `d1402e7e`), reading and `grep` only, nothing compiled: `crates/core/src/site/node.rs` (all: `Node`, `Style` with seven keys and `deny_unknown_fields`, `SECTION_STYLE`, `BLOCK_STYLE`, `walk`, `find`, `at`, `page_accepts`, `style_allowed`, `style_schema`, `STYLE_LABELS`, `check_style`, `check_limits` with 8, 400, 48, `section_ids`, `refuse_common`, `to_node`, `from_node` with "a block holds no children", `doc_pointer` already writing `/children/k`, `doc_blocks`, `doc_blocks_mut`, `fill_section_ids`); `page.rs` (all: `Block` without `deny_unknown_fields`, `lenient_style`, `Section`, `PageDoc::blocks` two levels, `catalogue`, `refresh_catalogue`, `Page::lenient`, `Page::check`); `change.rs` (all: eight kinds, `check_new`, `apply_one`, `apply_tree`, `apply`, `set_block`, `add_block`, `ops_schema`, `PageChange`, `commands`); `blocks.rs` (all: `BlockDef` with `data`, `BlockData::NONE`, `Owner`, `Catalogue`, the table, `KERNEL_TYPES`, `check_base_block` with the `blocks/` rule, `install`, `check_module_block`, `missing_alt`, `block_errors`); `source.rs: check_binds` and `MAX_BOUND` (walks every depth); `action.rs: check_ons` (every depth); `translatable.rs` (`untranslatable_blocks`, `page_fields`, `apply_page`); `definition.rs` (`VOCABULARY`, `WIDGETS`, `Definition` fields, `to_json`); `theme/scale.rs` (`steps!`, `SpaceStep`, `WidthStep`, `Screen`, `Scales`, `Screens`); `theme/derive.rs: Band`; `settings/mod.rs` (`SettingsGroup`, `Registry`, `base_lang_in`, `foreign_phones_in`), `settings/languages.rs`; `changeset.rs` (`SIMULATED_COMMANDS`, `SETTINGS_GROUPS`, replay and approval calling `apply`); `agent/turn.rs: INSTRUCTIONS`; `entity/mod.rs: EntityStore` (private `pool`); `sdk.rs` exports; `crates/modules/blocks` (`Cargo.toml`, `lib.rs` with `GROUPS` and 17 `BlockDef` literals, `props.rs` with `HREF` and `IMG`); `crates/server/src/public.rs` (`FormState`, `render_slot`, `load_page`, `bound_data` over `walk()`, `render_block`, `render_page_in` with its one `.sections` and the booking loop over `.blocks()`); `style.rs` (all); `render.rs` (`FUEL` 50,000, `RustEmbed` of `themes/default/`); `pack.rs` (`Pack`, `apply`, `seeder`, `run`, media refs walked generically); `main.rs` (subcommands, `pack_apply`); `action.rs: of_block` (`to_node`, `find`); `booking.rs: booking_block`; `language.rs: localize_page`; `app.rs: build_parts` (settings registry, `install_catalogue` first); `themes/default/page.html`, `base.html` (`.block` margin, `[data-band]`, `.btn`, `.btn-quiet`, `main` max-width), `blocks/text.html`, `actions.html`, `image.html`; `themes/default/static/samples/`; `design/tokens/site-scales.json` (screens 22rem, 40rem, 48rem); `design/icons/icons.json` (names); tests: `crates/core/tests/node.rs` (all names; the four that encode two levels pass unchanged under this plan), `page_change.rs` (shared-case tests, `a_move_four_levels_down_works`), `catalogue.rs` (17-type and 35-variant assertions), `settings_form.rs` (registry, fixture), `translatable.rs: every_built_in_page_block_is_translatable`, `agent_turn.rs: the_assistant_and_the_editor_offer_the_same_ops`, `definition.rs: the_dashboard_widgets_are_the_kernel_widgets`, `architecture.rs` (`CORE_LINE_BUDGET` 29,510); `crates/server/tests/page_snapshots.rs`, `scale_snapshots.rs`, `catalogue_snapshots.rs`, `binding_snapshots.rs`, `node_style.rs` (the logical-properties list), `blocks_catalogue.rs` (the h1 count and the alt rule), `field_messages.rs`, `cli.rs` (names); `crates/core/tests/fixtures/page_ops.json` (32 cases, eight kinds); the dashboard: `pageOps.ts` (all), `pageOps.test.ts`, `widgets/Blocks.svelte` (all), `StyleFields.svelte`, `types.ts: BlockDef`, `SchemaForm.svelte: WIDGETS`, `api/settings.ts`, `routes/settings/menu.ts`, `messages/index.ts: OWNER_FIELDS`, `e2e/content.spec.ts` (the «فرم» tests), `e2e/settings.spec.ts`, `e2e-site/catalogue.spec.ts`, `e2e-site/serve.mjs`; `docs/adr/` (last 0037); `KERNEL.md` rows; the index, the 5a plan and the RFC §5.4 to §5.10.

Not determined: the exact Playwright config file and script name for the site e2e (Task 8 Step 2 says to read `web/dashboard/package.json` first); whether `content.spec.ts`'s `mock(page)` serves a hand-written `x-blocks` list or one generated from the server (Task 15 says to check); whether schemars 1 names the generic `Responsive<T>` definitions in a way the dashboard's `$ref` resolution in `StyleFields` follows (`style_schema` inlines subschemas today, so Task 4 inlines them too); how many lines rustfmt gives the eight step enums (the +80 for `scale.rs` is the widest guess); whether a theme package under `themes/active` that overrides `blocks/` falls back to the embedded primitives' templates when it lacks them (read `render.rs`'s loader in Task 2 and say so in the pull request); the next free ADR number at the time.
