# UI Primitives Stage 5: Layout, Compositions, the Catalogue as Data, the Proof Site (index)

> **For agentic workers:** this is the index of stage 5 and the plan of its later parts. The first part is planned task by task in `2026-12-21-ui-primitives-stage5a-catalogue-out.md` beside this file. Each later part (5b to 5e) is written here as goal, files, interfaces, tests by name and open points, and gets its own task-by-task plan after the part before it is built, because the code will have moved. Use superpowers:subagent-driven-development or superpowers:executing-plans for a part's task plan.

**Date:** 2026-12-21. **Status:** part of the program the founder approved on 2026-12-20 ("go till the end"); the decisions below are this plan's defaults and wait for his eye. U15 (when the catalogue leaves the kernel) also waits for him. **Issue:** #670 (UI primitives program).
**Code read:** `/Users/bm/svelte-rust-stack/.worktrees/ui-stage3-scale` at `59f3c175` (branch `feat/ui-scale`: stage 1, Node, Change, Scale as data; kernel 28,576 lines against a limit of 28,581). Part 3b and stage 4 are read from their plans (`docs/superpowers/plans/2026-12-20-ui-primitives-stage3-scale.md` Part 3b in that worktree; `/Users/bm/svelte-rust-stack/.claude-drafts/ui-program/plans/2026-12-21-ui-primitives-stage4-binding-action.md`). houshkar.ir's home page read with one plain GET.
**Builds on:** the map `docs/superpowers/plans/2026-12-20-ui-primitives.md` (branch `docs/ui-primitives-plan`, PR #671, the UI primitives program); the page-model RFC `docs/superpowers/specs/2026-12-20-page-model-layout-as-data-rfc.md` (on `dev`); the inventory `docs/research/2026-12-20-ui-primitives-inventory.md` (draft PR #659, UI primitives inventory); the stage 2, 3 and 4 plans; the AI program `docs/superpowers/plans/2026-12-20-ai-native-primitives.md` (on `dev`) and its revision in PR #686 (proposals and the inbox, AI stage 2 plan); `KERNEL.md`; FD-18, FD-27.

## Goal

A page can be arranged freely and a piece built once is used many times, all as typed data that a person and the assistant edit with the same operations. A section may hold layout containers (stack, grid, box) at any depth, each styled by named steps of the site's own scales and changing with the screen size; a composition is a Definition whose body is a node tree with props and named slots, placed as a linked instance pinned to a version or detached as a copy; the block catalogue lives outside the kernel; the shipped packs are rebuilt on compositions; and the storefront's home, blog list and product list, and houshkar.ir, are built from data with no theme package. Every existing page renders byte for byte as today until its owner changes it.

## The founder's complaint, answered plainly

"Every site looks the same; I want any website, with the design as structured data for a person and the AI."

- **Part 5b (layout) is the first that delivers it.** From 5b an owner, or the assistant, can arrange a page in any nesting of stacks, grids and boxes, with columns that change by screen, backdrops, alignment, spacing and surfaces drawn from the site's own scales (part 3b). Two sites with the same content no longer share a skeleton. 5a (the catalogue leaving the kernel) comes first because nothing should be built twice (decision L1); it changes nothing a visitor sees.
- **Part 5c (compositions) makes it repeatable:** a design built once is a piece the owner, a pack or a module places many times, and updates in one reviewed step.
- **What it still cannot do after stage 5,** honestly: colour only by role (no gradients, no free colours: rung 3 and the fenced hatch are not in this stage); the vendored typefaces only (six pairs); no overlap or absolute positioning (FD-18's "no free canvas" stays); no motion per node (stage 6); no video (a new leaf, code); the header, footer and menu keep their two template variants each (they become nodes later); the blog post page, the shop's catalogue and product pages and other module pages keep their templates; four of today's blocks (gallery's scroll strip, FAQ, hours, contact) keep their templates because the primitives cannot express their semantics yet; record pages (one design for every product or post) wait for the part after this stage (question 2 below).

> *lifted, 28 December 2026, FD-80: this default is no longer a refusal; the rule is now "allowed, with measuring" (FD-80, `docs/architecture/reviews/2026-12-07-fable/FOUNDER_DECISIONS.md`). The text above stays as written.*

## Architecture

- **No second stored shape.** A page stays stored as sections holding blocks; a block may now hold `children` (5b). A section is the page's top-level band; containers nest inside it to the existing limits (depth 8, 400 nodes, 48 children, `crates/core/src/site/node.rs`). A binary from before 5b reads such a page, ignores the children (`Block` has no `deny_unknown_fields`) and skips the unknown container types at render; `karb pages flatten` makes a page readable for it before a back-out (decision L2).
- **The catalogue is data in a crate** (5a): the kernel keeps one table of block Definitions with owners (base, kernel, module) and the checks; `crates/modules/blocks` installs the base catalogue through `sdk::catalogue::install`. Layout primitives (5b) and the shipped compositions (5d) are born in that crate.
- **One recursive renderer** in `crates/server/src/public.rs`: a leaf renders its template exactly as today; a container renders its children first, then its own small template (`themes/default/layout/<type>.html`) with the children as safe strings. Each template render keeps the fuel limit (50,000, `crates/server/src/render.rs`), and a page renders at most 400 nodes after expansion.
- **Style stays steps** (part 3b's `node_css` in `crates/server/src/style.rs`): containers add keys whose values are steps or per-screen objects; the page carries one rule per used (key, value, screen), shared by every node that uses it, emitted only when the page uses it.
- **A composition is a Definition version whose variants carry a body** (5c): a node tree with paths into the instance's props (`{{props.title}}`), named slots, repeats over a list prop or a stage 4 public source (`{{item.name}}`). It is expanded on the server with every rule of the earlier stages applied to every expanded node, at save and at render.
- **Linked never means silent.** An instance pins a version; a new version reaches pages only through one previewable changeset that the owner approves; packs and modules never move a pin.

**Tech Stack:** Rust 2024, schemars 1, serde_json (no `preserve_order`), jsonschema, minijinja; SvelteKit 2 with Svelte 5 runes, vitest, Playwright. No new dependency.

## The parts

| Part | Branch | Base | What it does | Behaviour | Useful alone because |
|---|---|---|---|---|---|
| 5a Catalogue out | `feat/ui-catalogue-out` | the last branch of stage 4 (`feat/ui-binding-action`) | One table for every block; `sdk::catalogue::install`; the 17 page block definitions in `crates/modules/blocks` | None changes | The kernel shrinks by about 600 lines (estimate) and a new block or variant stops being a kernel change |
| 5b Layout | `feat/ui-layout` | `feat/ui-catalogue-out` | Containers stack, grid, box and leaves heading, button, divider; nesting in today's stored shape; the recursive renderer; layout style keys with per-screen values; `Wrap`, `Unwrap`; the `layout` switch; the outline editor; the assistant; `karb pages flatten` | New for a site whose switch is on; nothing changes for any other | **First visible answer**: a page is arranged freely |
| 5c Compositions | `feat/ui-compositions` | `feat/ui-layout` | Composition Definitions (body, props, slots, versions); the site's library; instances pinned to a version; repeats over a list prop or a public source; `Pin`, `Detach`; `composition.save`, `composition.adopt`; picker, "save as piece", a page as a template | New, opt-in per placement | A design is built once and placed many times, and updated in one reviewed step |
| 5d Blocks as compositions, packs | `feat/ui-pieces` | `feat/ui-compositions` | Eight layout blocks get a version 2 that is a composition with the same props; the eight industry packs are rebuilt on compositions (pack version + 1) | None for stored pages (they keep version 1); new pack applies get the new pieces | The shipped catalogue and packs show the range without a developer |
| 5e Proof | `feat/ui-proof` | `feat/ui-pieces` | The storefront's home, blog list and product list, and houshkar.ir, as packs of data with no theme package; the comparison; the e2e; the founder's review page | None for any live site (manifests seed) | The founder's acceptance test (U11) |

Each part is one pull request, a draft until its turn in the order of kernel pull requests (U12), each with the founder's `core-change` label except possibly 5e (data and tests only, if no gap is found). Each part lands with its consumers moved and its own tests, and the system works if the next part never comes.

## Global constraints (every part)

- Kernel parts need the founder's `core-change` label; never add it. Never merge, never update a branch from `dev`, never run `gh pr update-branch`; only `release-agent` merges. Comments and edits only through `~/.local/share/karbaft-ops/gh-karbaft`.
- The kernel line limit moves by exactly what each part adds or removes, measured against its base, set in the part's last task, with the before and after counts in the comment and the pull request.
- **Behaviour does not change for existing sites.** Every golden and snapshot of stages 2 to 4 and of each part passes without a refresh, except schema snapshots that a part names in its own step with its diff read (5b and 5c add optional fields to the page schema: `crates/core/tests/fixtures/schemas.json`, `web/dashboard/e2e/fixtures/settings.json` if the settings registry lists the new group). A rendering golden is never refreshed. 5d moves the pack snapshot to frozen copies of today's pack files before the packs change (decision L12).
- **Stored data stays valid.** No stored row is rewritten in place. New keys (`children`, `version`, container style keys, the `layout` group, the `composition` rows) appear only when an owner, a pack or the assistant writes them.
- **Rungs of value freedom:** rung 1 and 2 only (steps of the site's scales). Raw values, raw CSS and raw HTML stay refused; the fenced hatch is RFC stage 0, a module, outside this stage.

> *lifted, 28 December 2026, FD-80: this default is no longer a refusal; the rule is now "allowed, with measuring" (FD-80, `docs/architecture/reviews/2026-12-07-fable/FOUNDER_DECISIONS.md`). The text above stays as written.*
- **No script for layout.** No primitive or composition adds a `<script>`; the public page keeps the 2 KiB decorative script budget (FD-27).
- Local runs as the earlier stages: named test binaries, `CARGO_BUILD_JOBS=3`, the shared `CARGO_TARGET_DIR=/Users/bm/.cache/karbaft-ui-stages-target`, `df -h /` before a cold build (not under 60 GB free), the dashboard built before any `karb-server` test, Docker e2e only under the `e2e.lock` of the standing rules. zsh is the shell: quote globs, use absolute paths. Plain English, no em dashes; dashboard wording in `web/dashboard/src/lib/messages/*.ts` with its English counterpart.

## Review focus (the stage)

1. **Stored pages render byte for byte as today** at every commit: the goldens of stages 2 to 4, the catalogue snapshots of 5a, the frozen pack snapshot of 5d.
2. **A composition is no way around a rule** (safety points 1 to 3 below): every expanded node passes the same checks as a node placed on the page, at definition, install, proposal and placement.
3. **A linked piece never changes a live page silently** (safety point 4): adopt is one changeset with a preview of every affected page, and a pack or module upgrade never moves a pin.
4. **The guarantees hold for any arrangement:** logical properties only; every primitive in right-to-left at 360 px with no horizontal scroll and axe clean; contrast by role; no script.
5. **The person and the assistant have the same operations** (`the_assistant_and_the_editor_offer_the_same_ops`, grown to twelve kinds by the end of 5c).

## Decisions this plan takes (defaults, for the founder's eye)

The first option is the default. C1 to C5 are part 5a's and are written in its plan; they are repeated here in one line each.

| # | Question | Default | Other option(s) | Why the default |
|---|---|---|---|---|
| L1 | Order of the parts | **(a)** 5a catalogue out, 5b layout, 5c compositions, 5d blocks and packs, 5e proof | (b) Layout first, catalogue later | The primitives and shipped compositions are catalogue entries: written after 5a they are born in the crate, written before it they are moved twice. 5a also frees about 600 kernel lines before the stage adds about 1,000 to 1,800 (estimates). The cost: the founder's first visible result is the second pull request, not the first |
| L2 | How the tree is stored | **(a)** No second shape: a block may hold `children`; sections stay the top level | (b) The map's tree shape (`doc: {root}`), written on next save behind the switch | Stage 2's decision N1 already proved every tree in this program has one form in today's shape. (a) needs no second reader, no migration and no conversion on save; an older binary degrades (skips unknown containers) instead of reading an empty `sections`. The section keeps its band, spacing and anchor |
| L3 | The per-site switch | **(a)** A kernel settings group `layout` with one field `enabled` (default off), flipped by the owner on the dashboard, seeded on by a pack whose pages use containers; it decides what the editor and `page.change` offer; the renderer ignores it | (b) A field of the `site` group. (c) No switch | (b) breaks a back-out: `SiteSettings` has `deny_unknown_fields`, so an older binary would drop the whole site group (name included). A new group is ignored by an older binary. It is a product gate (what a site is offered), not a security rule: every security rule holds in `Page::check` whatever the switch says, and switching off never hides stored content. The assistant cannot flip it (`changeset::SETTINGS_GROUPS` stays `["theme"]`) |
| L4 | The layout primitives | **(a)** Containers `stack`, `grid`, `box`; new leaves `heading`, `button`, `divider`; today's `text` and `image` blocks serve as the text and media leaves; the RFC's `columns` is a `tracks` key of `grid`; `section` stays the top level | (b) The RFC's nine (section, stack, grid, columns, box, text, media, button, divider) as new types | The code already has a Markdown text leaf (`text`) and an image leaf with caption and alt (`image`); new `text` and `media` types would collide with those names or duplicate them. `columns` differs from `grid` only by unequal tracks, which one key says. Six new types are fewer for an owner and the assistant to learn |
| L5 | Values by screen size | **(a)** A responsive key takes a step or `{"base": step, "tablet": step, "desktop": step}`; responsive keys: `columns`, `direction`, `gap`, `align`, `justify`, `pad`; emitted as `@media (min-width: <theme.screen.tablet>)` and `desktop` from the site's scales | (b) Every key responsive. (c) The RFC's `{phone, tablet, desktop}` | Part 3a's screens are `small` (a max-width for narrow phones), `tablet` and `desktop` (min-widths), from today's CSS; "base" is mobile first. Six keys cover every layout of the 14 layout templates and the storefront. More keys multiply the rules and the editor's forms for no consumer |
| L6 | The composition format | **(a)** A Definition version whose variants carry a `body` (a node tree), with a props schema, `slots` as objects `{name, label, accepts, max}`, fixtures and an immutable version. A piece made by an owner, pack or module is kind `composition`; a built-in block's composition version keeps kind `block` (decision L10) | (b) A separate record format beside Definition | The map's rule: a composition is a Definition whose body is a tree (U1, "Folded in"). Variants already exist on Definitions, so a piece's variants are bodies; the picker, the assistant and the vocabulary check read one format |
| L7 | What "linked" means | **(a)** An instance pins a version (`version` on the node). Saving a piece makes a new version and moves nothing; `composition.adopt` makes one changeset that pins every linked instance to the new version, with a preview of each affected page; undo is the reverse changeset or a pin back (old versions are kept for good). A pack or module upgrade installs the new version beside the old and moves no pin; the dashboard shows "update available" | (b) Linked instances follow the latest version automatically | FD-18's rule ("a shipped variant never changes its look") and "manifests seed, the dashboard owns": nothing changes a live page without the owner's approval of a preview. (b) is Figma's model and the blast radius the founder must see first |
| L8 | Where a site's own pieces live | **(a)** A kernel entity `composition`: one row per (type, version), never updated, removed only when no page pins it; a process-wide registry of every piece (shipped and the site's), loaded at boot and updated by the composition commands | (b) A settings blob. (c) Files in the theme directory | Rows give revisions, audit and the changeset path for free; immutable rows make "pinned" mean something. Process-wide because `Page::check` is static, as for module blocks (one process serves one database, ADR 0020). The AI program's proposed Document primitive (PR #686, AI program revisions and the proposals plan, row 7) is the later home: this entity is built so it can move onto it |
| L9 | Repeats | **(a)** A container's `bind` gains a second form `{"each": "{{props.<list>}}"}`; a container bound to a list prop or to a stage 4 public source repeats its one child per item, and `{{item.<field>}}` reads the item | (b) A `repeat` node type | One field, one check, the same projection and limits as stage 4's sources; stage 4 refused `item` paths and bound children "until stage 5" with exactly this in mind |
| L10 | Which built-in blocks become compositions | **(a)** Eight get a version 2 that is a composition with the same props schema: `hero`, `cards`, `image_text`, `services`, `team`, `testimonials`, `actions`, `before_after`. `text` and `image` are the leaves the compositions use. `gallery` (its scroll strip), `faq` (a disclosure), `hours` (a table with row headers), `contact` (an address and normalised phone links) stay template leaves. `form`, `booking`, `posts`, `header`, `footer` stay leaves with server logic | (b) All fourteen, with four more primitives (disclosure, table, address, scroll strip) | Each of the four needs semantics the six primitives do not have; adding four primitives for four blocks widens the surface the brief asks to keep small. They move when a primitive has a second consumer |
| L11 | "The same bytes" | **(a)** A stored block without `version` renders its template for good (version 1), so every stored page keeps its bytes; a version 2 composition is judged by a content-equivalence test (the same text, links, images with alt and heading levels for every fixture and variant) and by side-by-side screenshots, not bytes; a page moves to version 2 only by an explicit, previewed `Pin` | (b) Make version 2 byte-identical | (b) would put class names, conditionals, filters and a macro language into composition data (examples in "Where the code disagreed"); that is the HTML-in-JSON grain the RFC rejected (§5.3) |
| L12 | The packs | **(a)** `pack.json` gains `compositions` (pieces installed into the site's library) and `layout` (seeds the switch); the eight industry packs become version + 1, built on compositions; today's pack files are frozen as test fixtures before the change, so `every_pack_page_renders_unchanged` keeps guarding the renderer; `karb pack apply` adds only what is missing, so a site that applied a pack before sees no page change | (b) Rewrite the packs in place and refresh `packs.txt` | A refreshed `packs.txt` would hide a renderer regression in the same diff as an intended pack change |
| L13 | Record pages (founder question 2) | **(a)** Not in stage 5: the part right after it, on a keyed public read | (b) A part 5f inside this stage | It opens the first path from a visitor's input (the address) into a source, which stage 4 closed on purpose ("no value from the visitor reaches a source"); it deserves its own review, and stage 5 is what the founder waits for. Its design is written below so nothing blocks it |
| L14 | A whole page as a template | **(a)** Yes, as a copy: "save page as template" makes a piece of region `page`; "new page from template" creates the page from the piece detached | (b) Linked page templates | A linked page template changes every page made from it at once; pieces inside the page can still be linked |
| L15 | How the proof is judged | **(a)** A content checklist test, the e2e on the data pages, and a side-by-side screenshot page (package build against data build) with a pixel-difference number per page, for the founder to look at; the number is reported, not a gate | (b) A pixel-difference gate | The RFC asks for "a measured visual distance"; a threshold would be arbitrary and the founder is the judge of "looks right" |
| L16 | The header, footer and menu | **(a)** Stay settings and templates in stage 5 | (b) Nodes now | Stage 2's N2: they become editable trees with the menu as nodes over a binding; that is a design of its own (the menu reads pages, languages, the dark-mode switch) |
| C1 to C5 | Part 5a's | One table with owners; `sdk::catalogue::install` (not a module); chrome stays in the kernel; the crate keeps the licence the moved code has today, AGPL-3.0-only through `license.workspace = true` (for the founder's eye: every other module crate is Apache-2.0, and making this one Apache-2.0 is a relicensing only he can decide); the kernel's tests dev-depend on the crate | See the 5a plan | See the 5a plan |

## The founder's two questions

### 1. "Can we build a page, or a part of one, once and use it many times, like a template or a plug-in?"

Yes, from part 5c, as a **piece** (a composition).

- **Make one.** Select a section or a container in the outline and "save as piece" (or ask the assistant). The piece has a name, a version, the props the owner marks as changeable (a title, an image, a list of items) and slots where each use may put its own blocks.
- **Copy or linked.** Placing a piece offers two ways. **Linked** (the default for pieces): the page shows the piece at the version it was placed with, with its own props. **Copy** (detached): the piece's nodes are pasted into the page and belong to it; later changes to the piece never reach it. A linked use can be detached at any time; a copy cannot be re-linked (it is the owner's own).
- **When a linked piece changes.** Saving the piece makes version N+1 and changes no page. The dashboard then says "this piece is used on 7 pages" and offers "update the pages": one changeset that moves every linked use to N+1, with a preview of every affected page, approved or declined as a whole. Going back is the reverse changeset or pinning one use back to N; version N is never deleted while a page uses it.
- **Packs and modules ship pieces.** A pack carries `compositions` in `pack.json`; `karb pack apply` installs those missing (the dry run lists them) and never moves a pin. A module ships pieces through the catalogue install path; a new module version adds a new piece version beside the old, shown as "update available".
- **A whole page as a template.** Yes, as a copy (L14): "save page as template", then "new page from template" makes an independent page.

### 2. One page per record, as data (product, post, team member)

**Default: not in stage 5; the part right after it** (L13). It is a page template (a piece of region `page`) bound to one record chosen by the address, which is a binding whose filter comes from the visitor. Stage 4 closed that door on purpose. What it waits for, and the rules it must follow when built:

- A **keyed read** on a public source: `SourceDecl` gains `key: Option<&'static str>` naming one field that is unique and slug-shaped; the address segment must match `^[a-z0-9-]{1,60}$` and is the only visitor value that reaches the read; the read returns at most one item and never an unpublished one (the source's own `read` filters on published, and a test proves an unpublished or archived record gives 404, not an empty page).
- A **route**: `RecordPage { prefix, source, piece }` declared by the owner as data, with the prefix checked against `RESERVED`, module public prefixes (`module::is_public_prefix`) and page slugs, exactly as a page slug is.
- **Sitemap and 404**: the sitemap lists published records through the same source (a sitemap read, bounded like the source's limit); an unknown or unpublished key is the site's 404 page.
- Stage 4's public-source rule decides what the page may show: only the source's declared fields.
- It needs 5c (pieces, `item` paths) to exist.

## The seven safety points

| # | Rule | Where it is enforced | Proved by (file: test, part) |
|---|---|---|---|
| 1 | **A composition is no way around a rule.** Every node inside a piece is checked as if it stood on the page: only types with a Definition; only style keys and steps the type accepts; `bind` only to a public source (stage 4) or a list prop; `on` only to a visitor's intake command (stage 4) | One function, `composition::check_body`, called: when a piece is **defined** (`composition.save`, site library); when it is **installed** by a pack (`karb pack apply` and its dry run call it before writing) or by a module or the base catalogue (`sdk::catalogue::install`, boot fails); when the **assistant proposes** one (the changeset simulation runs `composition.save` and `page.change`, so the same refusals return to the model); when an **instance is placed** (`Page::check` expands every instance and runs the page rules on the expansion) | `crates/core/tests/composition.rs`: `a_composition_body_is_checked_like_a_page`, `a_bind_inside_a_composition_names_a_public_source`, `an_on_inside_a_composition_names_an_intake_command`, `a_raw_style_inside_a_composition_is_refused` (5c); `crates/server/tests/compositions.rs`: `a_pack_with_a_bad_piece_is_refused_before_anything_is_written`, `the_assistant_is_refused_what_a_person_is_refused` (5c) |
| 2 | **The limits hold after expansion.** A page is counted with every instance expanded and every repeat at its worst case (a list prop at its length, capped by the schema's `maxItems` of at most 48; a source at the binding's limit): depth 8, 400 nodes, 48 children, at most 8 reading blocks (stage 4's `MAX_BOUND`). A piece that contains itself, directly or through another, is refused | `composition::check_cycles` when a piece is saved or installed (a walk over the pieces its body places, at the versions it pins); `composition::expand` in `Page::check` and again in the renderer (a page that exceeds a limit at render, for example after a source grew, renders up to the limit and logs; it never 500s) | `composition.rs`: `a_composition_that_contains_itself_is_refused`, `a_cycle_through_another_composition_is_refused`, `limits_hold_after_expansion`, `the_bound_count_is_counted_after_expansion`, `a_repeat_over_a_list_prop_is_bounded_by_its_schema` (5c) |
| 3 | **Props flow by path only.** A string in a body is either text or exactly one path, `{{props.<name>}}` or, under a repeat, `{{item.<field>}}`, with stage 4's grammar (one root, one to four segments, nothing before or after); the whole value is replaced, never part of a string. A path to a prop the piece does not declare is refused. A slot accepts only the child types it declares, and at most `max` | `composition::check_body` (paths and declared props, using stage 4's `ExprPath::parse` with the roots `props` and `item` opened); `composition::check_instance` in `Page::check` (props against the piece's schema, slot fills against `accepts` and `max`) | `composition.rs`: `props_flow_by_path_only`, `a_slot_accepts_only_its_declared_types` (5c); stage 4's `an_expression_that_is_not_a_path_is_refused` unchanged |
| 4 | **A linked piece has a blast radius, and the owner sees it first.** A new version moves no pin; `composition.adopt` produces one changeset listing every page whose linked use moves, each previewable; declining changes nothing; going back is a pin back. A pack or module upgrade never moves a pin. Rule written in the ADR: "No upgrade of a pack, a module or the platform changes a page a visitor sees, except a fix to a template version 1 under FD-18's fix rule" | `composition::adopt` (a changeset of `page.change` `Pin` ops, `Autonomy::Ask`); `pack::apply` installs versions and writes no page op; the registry keeps old versions | `compositions.rs`: `a_linked_piece_changes_pages_only_through_adopt`, `adopt_previews_every_affected_page`, `adopt_can_be_undone_by_pinning_back`, `a_pack_upgrade_never_moves_a_pin`, `a_used_version_cannot_be_removed` (5c) |
| 5 | **The assistant** proposes a piece, a wrap, a detach or an adopt only through `page.change` and the composition commands inside a changeset (`Autonomy::Ask`); the same checks refuse what a person could not save; no raw value, CSS or HTML exists to write | `changeset::SIMULATED_COMMANDS` gains `composition.save` and `composition.adopt`; `page.change` gains four kinds; `agent/turn.rs` instructions gain one sentence each | `crates/core/tests/agent_turn.rs`: `the_assistant_can_wrap_blocks_in_a_grid` (5b), `the_assistant_proposes_a_piece_through_a_changeset` (5c); `the_assistant_and_the_editor_offer_the_same_ops` (12 kinds by 5c) |
| 6 | **Render cost is bounded.** At most 400 nodes rendered per page after expansion, each template render under the 50,000 fuel; one style rule per used (key, value, screen), shared by every node, so the rule count is bounded by the vocabulary, not the page; no script | `public.rs::render_node` (counts nodes); `style.rs::node_css` (deduplicates); a guard test over `themes/default/layout/*.html` | `crates/server/tests/layout_render.rs`: `deep_pages_stay_under_fuel`, `layout_css_is_shared_not_per_node`, `no_layout_template_has_a_script` (5b); `crates/server/tests/public.rs` script-budget test and `blocks_catalogue.rs` "no block adds script" test, unchanged |
| 7 | **Right-to-left first.** Logical properties only in every emitted rule; every primitive tested in RTL at 360 px | `style.rs::node_css`; the primitives' templates use no physical property | `layout_render.rs: layout_css_uses_logical_properties_only` (5b, extending 3b's `node_css_uses_logical_properties_only`); `web/dashboard/e2e-site/layout.spec.ts: every primitive in RTL at 360 and 1280` (5b) |

What the code lacks for a safe stage, said plainly, and what this plan does about it: there is no publish-time check on rendered pages (heading order, contrast on a photo), so a box with a backdrop image must carry a scrim and the inverse surface, and contrast holds against the scrim colour, not proven on the photo (5b open point); there is no keyed public read, so record pages wait (L13); there is no disclosure, table or address primitive, so four blocks stay templates (L10).

## The thirteen points, settled

1. **The parts:** 5a catalogue out, 5b layout, 5c compositions, 5d blocks as compositions and packs, 5e proof (L1). 5b first delivers "pages no longer look the same".
2. **Storage and the switch:** blocks hold `children` inside today's sections (L2); the switch is the `layout` settings group, flipped by the owner, seeded by a pack, gating offers not rendering (L3). Back-out per part below.
3. **The layout primitives:** stack, grid, box; heading, button, divider; text and image as leaves (L4). Keys and CSS in 5b's interfaces; per-screen values L5.
4. **The recursive renderer:** `render_node` in Rust; leaves render their template with today's context (so stored pages keep their bytes), containers render `layout/<type>.html` with their children's HTML; proof by every snapshot unchanged plus `layout_render.rs`.
5. **The composition format:** L6 to L9, interfaces in 5c; four new operations (`wrap`, `unwrap` in 5b; `pin`, `detach` in 5c) with their cases in `crates/core/tests/fixtures/page_ops.json`.
6. **Which blocks become compositions:** eight (L10), proved by `every_twin_shows_the_same_content` and screenshots (L11), never by refreshing a golden.
7. **The catalogue's move:** `sdk::catalogue::install`, one table with owners, install and remove at run time, about 690 lines of catalogue measured on the 3a base (about 600 net after the table code), `sdk_boundary` holds (5a plan).
8. **The packs:** `compositions` and `layout` in `pack.json`; packs version + 1; frozen fixtures for the old snapshot; apply adds only what is missing. PR #662 (each industry pack gets its own look): if merged before 5d starts, the frozen copy includes it and 5d builds on its choices; if not, 5d builds on the base's packs and #662, when it merges later, conflicts in `packs/*/pack.json` and must carry its look, density, motion and variant choices into the version + 1 files (its theme choices map one to one; its variants become the piece's variants). The preferred order is #662 first.
9. **The proof site:** packs of data under `crates/server/tests/fixtures/proof/storefront/` (neutral content, no client text) and `sites/houshkar.ir/pack.json` version + 1; judged by L15; the list of what data still cannot do is in 5e.
10. **The dashboard:** the smallest usable editor is an outline (5b): the tree as an indented list with add, wrap, unwrap, move up, down, in and out, a style form per node (part 3b's `group` widget over the node type's `x-style`), and the server preview. 5c adds the piece picker, "save as piece", the props form of an instance, slot fills in the outline, "update available" with adopt, detach. FD-27: every primitive and shipped piece is a catalog entry with fixtures, rendered by the site catalogue e2e (`catalogue.spec.ts`) under brands, modes and widths. Waits: drag and drop between parents, inline text editing on the preview, a visual piece editor with props marked by clicking, a canvas (never).
11. **The seams with the AI program:** below.
12. **What waits:** below.
13. **The kernel line estimate:** below; about +350 to +1,250 net for the stage, with about 690 lines of catalogue leaving.

## Contracts and their tests (the stage)

| Contract | Proved by (file: test) | Part |
|---|---|---|
| Golden files | `crates/server/tests/language_public.rs: persian_site_renders_unchanged` | all |
| Stage 2 snapshots | `crates/server/tests/page_snapshots.rs: every_block_layout_renders_unchanged`, `every_pack_page_renders_unchanged` (frozen packs from 5d), `every_pack_page_translates_to_the_same_paths` | all |
| Stage 3 snapshots | `crates/server/tests/scale_snapshots.rs` (all), `crates/core/tests/theme_scale.rs` (all; `schemas.json` refreshed only in named steps of 5b and 5c, page half only) | all |
| Stage 4 snapshots | `crates/server/tests/binding_snapshots.rs: bound_blocks_render_unchanged`, `form_outcomes_are_unchanged` | all |
| The catalogue | `crates/server/tests/catalogue_snapshots.rs: the_catalogue_is_unchanged`, `block_validation_is_unchanged` (5a; 5b and 5d append new entries in a named step: the existing entries must not move) | 5a to 5d |
| Shared operations | `crates/core/tests/page_change.rs: every_shared_case_applies`, `the_kinds_are_the_shared_kinds`, `every_kind_has_a_case`; `web/dashboard/src/lib/pageOps.test.ts` | 5b, 5c |
| Visitor surface | `crates/server/tests/h0_safety.rs: f1_visitor_runs_only_the_reviewed_list`, `module_public_pages_are_reviewed`, `public_sources_are_reviewed` (stage 4), unchanged | all |
| Chat to changeset | `crates/server/tests/agent_api.rs: chat_roundtrip_returns_reply_and_changeset` | all |
| Kernel size and SDK | `crates/core/tests/architecture.rs: f20_core_stays_within_its_line_budget`; `crates/core/tests/sdk_boundary.rs: modules_use_only_the_sdk` | all |

---

## Part 5a: the catalogue leaves the kernel

Planned in full in `2026-12-21-ui-primitives-stage5a-catalogue-out.md`. In one paragraph: one table for every block with owners; `sdk::catalogue::{install, uninstall}`; the 17 page block definitions, props, groups and fixtures in `crates/modules/blocks` (AGPL-3.0-only as today, C4); header and footer stay in the kernel (C3); the kernel's tests dev-depend on the crate (C5); snapshots `catalogue.json` and `block_errors.txt` committed first; the kernel shrinks by about 600 lines (estimate).

---

## Part 5b: Layout (branch `feat/ui-layout`)

**Goal.** A section holds containers to any depth; containers and three small leaves are catalogue entries in `crates/modules/blocks`; style keys for layout name steps and may change by screen; one recursive renderer; `wrap` and `unwrap` join the operations; the owner turns the page builder on per site; the page editor gains an outline; the assistant can arrange. Nothing changes for a page that uses no container.

**File structure.**

| File | Responsibility |
|---|---|
| `crates/core/src/site/page.rs` (modify) | `Block.children: Vec<Block>` (`#[serde(default, skip_serializing_if = "Vec::is_empty")]`); `PageDoc::blocks()` and `block()` walk every depth; `Page::lenient` reads children; `Page::check` walks every node (ids unique page-wide, types, variants, props, accepts) |
| `crates/core/src/site/node.rs` (modify) | `to_node` and `from_node` recursive; `page_accepts` reads the parent's Definition (`accepts`); `style_allowed` reads the type's declared style keys; `doc_blocks` and `doc_blocks_mut` recursive (pointers `/sections/i/blocks/j/children/k`) |
| `crates/core/src/site/blocks.rs` (modify) | `BlockDef` gains `accepts: Accepts` and `style_keys: &'static [&'static str]` |
| `crates/core/src/site/change.rs` (modify) | `ChangeOp::Wrap`, `ChangeOp::Unwrap`; `KINDS` + 2; the layout gate |
| `crates/core/src/theme/scale.rs` (modify) | `Responsive<T>`, `Tracks`, `Align`, `Justify`, `Direction`, `RadiusStep`, `HeightStep`, `Scrim` (step names are vocabulary; their values come from the scales) |
| `crates/core/src/site/translatable.rs` (modify) | walks every depth (through `doc_blocks`) |
| `crates/core/src/settings/layout.rs` (create), `settings/mod.rs` (modify) | `LayoutSettings { enabled: bool }`, group `layout` |
| `crates/core/src/agent/turn.rs` (modify) | One sentence: containers, wrap and unwrap, steps by screen |
| `crates/modules/blocks/src/layout.rs` (create) | Definitions of `stack`, `grid`, `box`, `heading`, `button`, `divider` with fixtures (containers' fixtures hold sample children) |
| `crates/server/src/public.rs` (modify) | `render_node` recursive; the section loop calls it; per-block data (stage 4's bound data, booking views, form state) keyed by id at any depth |
| `crates/server/src/style.rs` (modify) | Layout keys in `node_css`; base rules of a primitive emitted only when a page uses it |
| `themes/default/layout/stack.html`, `grid.html`, `box.html`, `heading.html`, `button.html`, `divider.html` (create) | One element each, `id`, the class `block` plus `l-<type>`, `data-` attributes for the keys used |
| `crates/server/src/main.rs`, `crates/server/src/pages_cli.rs` (create) | `karb pages flatten [--dry-run]` (the back-out tool) |
| `web/dashboard/src/lib/widgets/Outline.svelte` (create), `Blocks.svelte`, `pageOps.ts`, `types.ts`, `messages/*` (modify) | The outline; tree diff at any depth; outline actions send `wrap` and `unwrap` directly |
| `crates/core/tests/layout.rs`, `crates/server/tests/layout_render.rs`, `web/dashboard/e2e-site/layout.spec.ts`, `web/dashboard/src/lib/widgets/Outline.test.ts` (create) | Tests |

**Interfaces (sketches; the 5b task plan fixes them against the merged 5a).**

```rust
// crates/core/src/site/blocks.rs
pub enum Accepts { Nothing, PageBlocks /* any Slot::Page entry, module blocks included */, Types(&'static [&'static str]) }
// BlockDef gains: pub accepts: Accepts, pub style_keys: &'static [&'static str]
// section: PageBlocks; stack, grid, box: PageBlocks; every leaf (today's 17 and heading, button, divider): Nothing.

// crates/core/src/theme/scale.rs
#[serde(untagged)] pub enum Responsive<T> { One(T), By { base: T, tablet: Option<T>, desktop: Option<T> } }
pub enum Direction { Column, Row }                 // stack
pub enum Align { Start, Center, End, Stretch }     // stack, grid, box: cross axis
pub enum Justify { Start, Center, End, Between }   // stack: main axis
pub enum Tracks { Equal, StartWide, EndWide }      // grid with 2 columns: 1:1, 2:1, 1:2
pub enum RadiusStep { None, Control, Card, Pill }  // box, image
pub enum HeightStep { Auto, Half, Tall, Screen }   // box: min-block-size 0, 50svh, 75svh, 100svh
pub enum Scrim { Soft, Strong }                    // box with a backdrop

// node::Style gains (each optional; which a type takes is its `style_keys`):
//   direction: Responsive<Direction>, columns: Responsive<u8 /* 1..=6 */>, tracks: Tracks,
//   gap (3b's SpaceStep, now Responsive), align: Responsive<Align>, justify: Responsive<Justify>,
//   pad: Responsive<SpaceStep>, surface (3b's Band, now on a box too), radius: RadiusStep,
//   height: HeightStep, scrim: Scrim, width (3b's WidthStep, gains Page and Full)
// box props: backdrop_src (the image pattern IMG), no alt (decorative, aria-hidden); a box with a
// backdrop must set surface inverse and a scrim (`style.value` otherwise).
// heading props: text (x-translatable), level 1..=4. button props: label (x-translatable), href (HREF),
// icon (a sprite name, optional), kind primary|quiet. divider: none.

// crates/core/src/site/change.rs
ChangeOp::Wrap { ids: Vec<String> /* contiguous siblings, in order */, node: Node /* a container, no children */ }
ChangeOp::Unwrap { id: String }   // the container's children take its place, if its parent accepts each
pub struct ApplyRules { pub layout: bool }   // false: adding or wrapping into a container is `layout.off`

// crates/core/src/settings/layout.rs
pub struct LayoutSettings { pub enabled: bool }   // group "layout"; x-label «صفحه‌ساز (نسخهٔ آزمایشی)»

// crates/server/src/public.rs
fn render_node(state: &AppState, page: &Page, node: &Block, cx: &RenderCx, count: &mut usize) -> Option<String>;
// cx carries form state, bound data and booking views by block id (built by one walk over every depth)
```

CSS emitted per used (key, value, screen), examples with the site's scales: `.l-stack{display:flex;flex-direction:column}` (once, if the page has a stack); `.l-stack[data-dir="row"]{flex-direction:row}`; `@media (min-width:<screen.tablet>){.l-stack[data-dir-tablet="row"]{flex-direction:row}}`; `.l-grid[data-cols="3"]{grid-template-columns:repeat(3,minmax(0,1fr))}`; `[data-gap="m"]{gap:<space.m>}`; `.l-box[data-pad="l"]{padding-block:<space.l>;padding-inline:<space.l>}`; `.l-box[data-height="screen"]{min-block-size:100svh}`; `.l-box[data-scrim="strong"]::before{inset:0;background:<inverse surface at 0.75>}` (inset is logical).

**Tests by name.**
- `crates/core/tests/layout.rs`: `a_block_may_hold_children_and_round_trips`, `a_page_without_children_is_stored_as_before` (every pack page: no `children` key after a round trip), `limits_count_nested_nodes`, `a_container_accepts_only_what_it_declares`, `a_leaf_holds_no_children`, `ids_are_unique_across_every_depth`, `responsive_values_name_steps_only` (`{"base": "13px"}` refused), `a_backdrop_needs_inverse_and_a_scrim`, `nested_nodes_translate_by_id`, `the_layout_switch_gates_new_containers_only` (with it off: adding a stack is `layout.off`; editing a stored stack's props is allowed; removing one is allowed).
- `crates/core/tests/page_change.rs`: `wrap_and_unwrap_round_trip`, `wrap_needs_contiguous_siblings`, `unwrap_refuses_children_the_parent_does_not_accept`, `a_move_into_and_out_of_a_container_works`; shared cases added to `page_ops.json`: "wrap two blocks in a stack", "unwrap a stack", "move a block into a grid", "nest a grid in a stack", "set a responsive gap", "set columns by screen".
- `crates/core/tests/agent_turn.rs`: `the_assistant_can_wrap_blocks_in_a_grid`.
- `crates/server/tests/layout_render.rs`: `containers_render_their_children_in_order`, `a_page_without_layout_has_no_layout_rule`, `layout_css_is_shared_not_per_node`, `layout_css_uses_logical_properties_only`, `responsive_rules_use_the_sites_screens`, `a_form_inside_a_grid_posts_and_shows_its_errors`, `a_booking_inside_a_stack_still_works`, `a_bound_posts_block_inside_a_box_reads_its_source`, `deep_pages_stay_under_fuel` (a page at 400 nodes and depth 8 renders 200), `no_layout_template_has_a_script`, `two_sites_with_the_same_content_and_different_layouts_differ` (the founder's complaint as a test: same pack content, one site arranged with grids and backdrops; the bodies differ and both pass the theme verdict).
- `crates/server/tests/cli.rs`: `flatten_unwraps_every_container_and_keeps_leaf_order`.
- Snapshots appended in a named step: `catalogue.json` gains the six new entries at the end; `schemas.json` (page half) gains `children` and the new style keys.
- Dashboard: `Outline.test.ts` (`shows nested nodes`, `wrap selected blocks in a stack`, `unwrap a stack`, `move into and out of a container`, `a style form per node writes steps only`); `pageOps.test.ts` (the shared cases); `e2e/content.spec.ts`: `page editor: wrapping two blocks sends one wrap operation`; `e2e-site/layout.spec.ts`: `every primitive in RTL at 360 and 1280: no horizontal scroll, axe clean, no foreign request` (light and dark; screenshot baselines are new, so open them and look).

**Open points for the 5b task plan.**
- How `page.change` reads the `layout` group: it holds only the `EntityStore` today (`change::commands(store, defs)`); either `Ctx` gains settings access or the server passes a reader when it registers the command. Decide on the merged code.
- Whether `diffDoc` can infer a wrap; default: no, outline actions send `wrap` and `unwrap` themselves, and the shared case file marks such cases `"from": "editor"` so vitest checks the action functions, not `diffDoc`.
- The exact `x-style` per type (3b's `style_schema` grows from two kinds to one schema per type).
- The scrim's opacities and whether the derivation's contrast check can be run against "inverse at 0.75 over black and over white" as a bound; until a publish-time check exists, say so on the dashboard.
- Whether `button` should replace the CTA fields of `hero` in its version 2 (5d), or keep them.

---

## Part 5c: Compositions (branch `feat/ui-compositions`)

**Goal.** Pieces: a Definition version whose variants carry a body; a site's own library; instances pinned to a version; props by path; slots; repeats over a list prop or a public source; `pin` and `detach`; adopt with a preview of every page; the picker and "save as piece" in the dashboard; a page as a template; the assistant proposes pieces.

**File structure.**

| File | Responsibility |
|---|---|
| `crates/core/src/site/composition.rs` (create) | `Body`, `SlotDecl`, `PieceDef` (a Definition version with bodies), `check_body`, `check_cycles`, `check_instance`, `expand`, the registry (`install`, `remove`, `piece(type, version)`, `latest(type)`, `uses(type)`) |
| `crates/core/src/site/library.rs` (create) | The entity `composition` (one row per type and version, immutable); commands `composition.save` (Ask), `composition.adopt` (Ask), `composition.remove` (refused while used); loading the registry at boot |
| `crates/core/src/definition.rs` (modify) | `Kind::Composition`; `slots: Vec<SlotDecl>` (today `Vec<String>`, always empty); a variant may carry `body`; keyword `x-compositions` (the picker's list in the page schema) |
| `crates/core/src/site/node.rs`, `page.rs`, `change.rs` (modify) | `Node.version` and `Block.version: Option<u32>`; the node type `slot` (only as an instance's child, props `{name}`); `bind` parses `{"each": path}`; `Page::check` expands; `ChangeOp::Pin { id, version }`, `ChangeOp::Detach { id }`; `KINDS` + 2 |
| `crates/core/src/site/source.rs`, `action.rs` (stage 4; modify) | `ExprPath` opens the roots `props` and `item`; a container may carry a source `bind` (B4 widened to containers) |
| `crates/core/src/changeset.rs` (modify) | `SIMULATED_COMMANDS` gains `composition.save`, `composition.adopt` |
| `crates/core/src/agent/turn.rs` (modify) | Instructions: pieces, pin, detach, adopt |
| `crates/core/src/sdk.rs` (modify) | `sdk::catalogue` gains pieces (a module ships `PieceDef`s) |
| `crates/server/src/public.rs` (modify) | `render_node` renders an instance by expanding it; an unknown version falls back to the type's version 1 with a warning |
| `crates/server/src/pack.rs` (modify) | `Pack.compositions`, `Pack.layout`; `check_compositions` before any write; the dry run lists pieces |
| `crates/server/src/pages_cli.rs` (modify) | `karb pages detach-all [--dry-run]` (the back-out tool) |
| `web/dashboard/src/lib/widgets/Outline.svelte`, `PiecePicker.svelte` (create), `ChangesetCard.svelte`, `pageOps.ts`, `types.ts`, `messages/*` (modify) | Picker, "save as piece", instance props, slots, "update available", adopt, detach; the card shows pins |
| `crates/core/tests/composition.rs`, `crates/server/tests/compositions.rs` (create) | Tests |

**Interfaces (sketches).**

```rust
// crates/core/src/site/composition.rs
pub struct SlotDecl { pub name: String, pub label: String, pub accepts: Vec<String> /* types */, pub max: u8 /* 1..=48 */ }
pub struct PieceVariant { pub info: VariantInfo, pub body: Node }   // body root: one node of a placeable type
pub struct PieceDef {
    pub kind: Kind,                 // Composition, or Block for a built-in's version 2 (L10)
    pub type_: String,              // base: unprefixed; module: "<module>_<name>"; site and pack: "lib_<name>"
    pub version: u32,               // immutable once installed or saved
    pub label: String, pub hint: String, pub description: String,
    pub region: &'static str,       // "page" for a piece placed in a section; "page_template" for L14
    pub schema: Value,              // the props; list props carry maxItems <= 48
    pub variants: Vec<PieceVariant>,
    pub slots: Vec<SlotDecl>,
    pub fixtures: Vec<Value>,
}
pub fn check_body(p: &PieceDef) -> Vec<(String, String)>;           // safety 1 and 3
pub fn check_cycles(p: &PieceDef) -> Result<(), FieldErrors>;      // safety 2, `composition.cycle`
/// The instance's subtree as plain nodes: the body at the pinned version and variant, paths
/// replaced by props (or items), slot fills put in place, repeats unrolled; ids "<instance>-<body id>"
/// (and "-<n>" per repeat). A node whose path is empty or absent renders nothing.
pub fn expand(instance: &Node, data: &dyn Fn(&Bind) -> Option<Vec<Value>>) -> Result<Node, FieldErrors>;
pub fn check_instance(instance: &Node) -> Vec<(String, String)>;   // props, slots, limits after expansion

// codes: composition.unknown, composition.version, composition.cycle, composition.prop,
// composition.slot, composition.used, node.depth / node.count / node.children (after expansion)
```

Stored instance: `{"id": "pr1", "type": "lib_price_row", "version": 3, "variant": "card", "props": {..}, "children": [{"id": "pr1-media", "type": "slot", "props": {"name": "media"}, "children": [ .. ]}]}`.

**Tests by name.**
- `crates/core/tests/composition.rs`: `a_composition_body_is_checked_like_a_page`, `a_raw_style_inside_a_composition_is_refused`, `a_bind_inside_a_composition_names_a_public_source`, `an_on_inside_a_composition_names_an_intake_command`, `a_composition_that_contains_itself_is_refused`, `a_cycle_through_another_composition_is_refused`, `limits_hold_after_expansion`, `the_bound_count_is_counted_after_expansion`, `a_repeat_over_a_list_prop_is_bounded_by_its_schema`, `props_flow_by_path_only`, `a_slot_accepts_only_its_declared_types`, `a_version_is_immutable`, `pin_moves_to_an_existing_version_only`, `detach_gives_plain_nodes_with_free_ids`, `a_node_whose_path_is_empty_renders_nothing`.
- `crates/core/tests/page_change.rs`: shared cases "pin an instance to version 2", "detach an instance", "add an instance with a slot fill", "pin a stored hero to its version 2".
- `crates/core/tests/agent_turn.rs`: `the_assistant_proposes_a_piece_through_a_changeset`.
- `crates/server/tests/compositions.rs`: `an_instance_renders_its_body_with_its_props`, `an_unknown_version_falls_back_to_version_1`, `a_linked_piece_changes_pages_only_through_adopt`, `adopt_previews_every_affected_page`, `adopt_can_be_undone_by_pinning_back`, `a_used_version_cannot_be_removed`, `a_pack_upgrade_never_moves_a_pin`, `a_pack_with_a_bad_piece_is_refused_before_anything_is_written`, `a_page_from_a_template_is_a_copy`, `the_assistant_is_refused_what_a_person_is_refused`, `a_grid_bound_to_products_repeats_its_card`, `unpublished_records_never_appear_in_a_bound_repeat`, `compositions_add_no_public_route`.
- `crates/server/tests/cli.rs`: `detach_all_leaves_plain_nodes_that_render_the_same`.
- Dashboard: `PiecePicker.test.ts`, `Outline.test.ts` (`save a selection as a piece`, `fill a slot`, `update available opens a preview`), `e2e/content.spec.ts: page editor: placing a piece sends one add with a version`.

**Open points for the 5c task plan.**
- The changeset preview renders one page today (`crates/server/tests/changesets_api.rs: preview_renders_after_with_banner_and_noindex`); adopt needs one preview per affected page: a page parameter on the preview route, or one changeset per page grouped in the card.
- Translation of literal text inside a site piece's body (not a prop): default, a piece's literal text is not translatable and the editor nudges the owner to make it a prop; a translation table per piece version is later.
- How "save as piece" chooses props in the first editor: default, the piece is saved with no props (all literal) and the owner, or the assistant, marks a field as a prop in the piece's outline.
- Whether the composition entity's immutability can be enforced by the generic entity commands (an `Entity` with no update path), or needs the composition commands as the only writers with `/v1/entities/composition` refused for writes.
- The registry is process-wide; site pieces of two test sites in one test process share it: tests use unique type names (say so in the test helper).
- When the AI program's Proposal and Document primitives land (PR #686, AI program revisions and the proposals plan), the adopt changeset becomes a proposal with a dry-run preview and the library rows a Document: name the switch in the ADR.

---

## Part 5d: Blocks as compositions, and the packs (branch `feat/ui-pieces`)

**Goal.** The eight layout blocks of L10 get a version 2 that is a piece over the primitives with version 1's props schema; stored pages keep version 1; the editor offers version 2 for new placements on a site whose switch is on and "convert" (a `pin` to 2, previewed) for stored ones; the eight industry packs are rebuilt on pieces.

**File structure.** `crates/modules/blocks/src/pieces/*.json` (create: one file per block, its version 2 bodies per variant, data only), `crates/modules/blocks/src/lib.rs` (installs them), `packs/*/pack.json` (version + 1, `compositions`, `layout: true`, pages placing pieces), `crates/server/tests/fixtures/packs-before-stage5/<pack>/pack.json` (create: frozen copies, taken first), `crates/server/tests/page_snapshots.rs` (reads the frozen copies; a new test on the live packs), `crates/server/tests/fixtures/golden/packs_v2.txt` (create), `crates/server/tests/twins.rs` (create), `web/dashboard/e2e-site/twins.spec.ts` (create), `web/dashboard/src/lib/widgets/Outline.svelte` ("convert" action).

**Interfaces.** No new kernel type. A built-in type's entry holds two versions: version 1 (template) and version 2 (pieces). `block_def(type)` stays version 1 for every caller that renders a stored block without `version`.

**Tests by name.** `crates/server/tests/twins.rs`: `every_twin_keeps_its_props_schema`, `every_twin_shows_the_same_content` (for every fixture and variant: the same visible text, the same link targets, the same image sources with their alt text, the same heading levels, in the same order; extracted from both renders), `a_stored_block_without_a_version_renders_its_template`, `pinning_a_block_to_its_twin_and_back_is_lossless`; `page_snapshots.rs`: `every_pack_page_renders_unchanged` (frozen copies, never refreshed), `every_pack_v2_page_renders_stable` (`packs_v2.txt`, new); `crates/server/tests/demo_packs.rs`: `pack_v2_applied_on_a_v1_site_changes_no_page`, `every_pack_applies_on_the_demo_build_and_twice_adds_nothing` (unchanged); `crates/server/tests/cli.rs`: `pack_dry_run_lists_new_pieces`; `web/dashboard/e2e-site/twins.spec.ts`: each twin beside its template at 360 and 1280, light and dark (new baselines; the founder looks at them).

**Open points.** The order with PR #662 (above). Whether the two looks' motifs in `looks.html` (stage 3a kept 30 rules that style block markup such as `.card` and `.hero`) still apply to version 2 markup: the twins reuse the classes `card` and `btn` where the motif needs them, or the motif loses its hold on twins (list per look). Whether `cards` version 2 keeps the linked-card behaviour of PR #664 (the whole card is the link) with a box whose `href` prop makes it a link: needs a `box` prop `href`, which is one more key (decide in the task plan).

---

## Part 5e: The proof site (branch `feat/ui-proof`)

**Goal.** The founder's acceptance test (U11): the storefront's home, blog list and product list, and houshkar.ir, built from data with no theme package, compared with what they replace, and looked at by the founder.

**What "from data, with no theme package" means in files.** `crates/server/tests/fixtures/proof/storefront/pack.json` (create: a neutral storefront pack: theme settings, the `layout` switch, pieces, pages `home`, `journal` (the blog list as a page whose grid is bound to `site.posts`), `catalogue-page` (the product list as a page whose grid is bound to `shop.products`), seed products and posts with neutral text and media under `media/`); `sites/houshkar.ir/pack.json` (version + 1 on pieces; the live site does not change: manifests seed). The server runs with `Config` theme override `None`: no `themes/active` directory is read. `/blog` and `/products` themselves stay code routes (`/blog` is in `page::RESERVED`; `/products` is the shop module's public page with its own template); making them read a page document is a small server change listed below, not done here.

**How it is judged (L15).** `crates/server/tests/proof_site.rs`: `the_storefront_proof_applies_with_no_theme_package`, `the_proof_pages_show_the_package_content` (a checklist per page: sections in order, every heading, every product and post shown, links, images with alt), `houshkar_v2_keeps_every_text_link_and_form_of_today` (against the pack version of today); `web/dashboard/e2e-site/proof.spec.ts`: each proof page at 360 and 1280, light and dark: no horizontal scroll, axe clean, no request to another host, script under budget, screenshots (new baselines, opened and looked at); `web/dashboard/e2e-site/proof-compare.mjs` (create): builds the storefront package with a neutral overlay (`crates/server/tests/fixtures/storefront-overlay/`, no client text) through `themes/storefront/tools/build.py`, screenshots both builds of each page and writes a side-by-side page with a pixel-difference number per page for the founder. Run locally under the Docker lock; it is not a CI gate.

**houshkar.ir today.** A plain GET of `https://houshkar.ir/` shows the engine's default theme (`/admin/favicon.svg`, `/static/vazirmatn.woff2`, a `nav`, five `section` elements and a `footer`), matching `sites/houshkar.ir/pack.json`'s home (hero, cards strip, services cards, compact form, FAQ). So houshkar.ir is already data with no theme package; the proof there is a design that no longer shares karbaft.ir's skeleton, with the same content.

**What the storefront package or houshkar.ir does today that data cannot after this stage, and what happens to each.**

| Today | After stage 5 | Goes to |
|---|---|---|
| Hero background video with a poster (`themes/storefront/blocks/hero.html`) | A box with a backdrop image and a scrim; no video | A `video` leaf (code, later); the fenced hatch meanwhile *(lifted, 28 December 2026, FD-80)* |
| A dark gradient over the hero image (`look.css`, `.block.hero-full::before`) | A flat scrim from the inverse surface | Rung 3 or the hatch (gradients are not a role) *(lifted, 28 December 2026, FD-80)* |
| 92vh full-bleed hero | `height: screen` on a box (100svh) and `width: full` | Done in 5b |
| Sticky header with a checkbox burger menu, a three-column footer reading the overlay's site data map (`d.footer_nav`, `d.contact`, `d.strings`) | The default header and footer variants | The chrome as nodes (L16, later) |
| Cards with option chips and one link, from the body convention `"a, b||label|href"` | A piece with a list prop of chips and a button | Done in 5c and 5d; the convention is not needed since PR #664 (cards have `href`, `image_src`, `marker`) |
| Shop catalogue tiers and the product page (`shop/catalogue.html`, `shop/product.html`) | The product list as a data page; the product page keeps the shop's template | Record pages (question 2) and module pages on Node (later) |
| Blog list and post templates (`blog.html`, `post.html`), the excerpt marker `<!--excerpt:` | The blog list as a data page bound to `site.posts`; the post page keeps its template | Record pages; an excerpt field on posts (data, later) |
| Six free colour tokens (ink, navy, orange, orange-strong, paper, water) in the overlay's `tokens.css` | The brand's two colours and the derived roles | The theme's own colours stay the contrast-checked way; more roles are a theme decision *(lifted, 28 December 2026, FD-80)* |
| Heading letter-spacing −0.025em, system font stack | The type pair `vazirmatn-system`; no letter-spacing key | A `tracking` step in the type scale (3b's ranges, small) if the founder wants it |
| houshkar's candy gradient (native coverage NC-1) | Not possible | Rung 3 or the hatch *(lifted, 28 December 2026, FD-80)* |

**Open points.** Whether a gap found while building the proof needs a kernel line (then 5e is a kernel pull request with the label); whether `/blog` and `/products` should read a page document (a small server change with its own snapshot); who builds the overlay fixture (it must contain no client text: run the package's `leakcheck` idea against it).

---

## Back-out, part by part

- **5a:** revert the pull request; nothing stored changed.
- **5b:** turn the switch off on every site (no new containers); run `karb pages flatten --dry-run`, then `karb pages flatten` on each site whose pages hold containers (every container is unwrapped, leaves keep their order); then revert. A 5a binary reads those pages as before. Without the flatten step a 5a binary skips the containers' content at render and drops `children` when a page is saved: run flatten first. The `layout` settings group is ignored by a 5a binary.
- **5c:** run `karb pages detach-all` on each site (every instance becomes plain nodes of its expansion, so pages render the same on 5b); then revert. The `composition` rows stay in their table, unread.
- **5d:** revert; stored blocks pinned to version 2 render version 1's template with the same props (L10 keeps the props schema), with a warning; pack version + 1 files go back to version N with the revert; sites that applied them keep their pages (manifests seed).
- **5e:** revert; it is data and tests.

## The seams with the AI program

| Seam | Built now, against what exists | The later switch |
|---|---|---|
| The assistant edits layout | `page.change` with `wrap` and `unwrap` (5b), `pin` and `detach` (5c), inside a changeset (map U4, AI decision P3) | AI stage 2 (Proposal, planned in PR #686, AI program revisions and the proposals plan): changesets listed in the one inbox; R1 moves page changesets onto proposals later, with `page.change`'s dry run as the preview. Nothing in stage 5 changes shape |
| The assistant proposes a piece and an update | `composition.save` and `composition.adopt` are `Autonomy::Ask` commands simulated in changesets (`SIMULATED_COMMANDS`) | The same commands become proposals; adopt's multi-page preview is the proposal's dry run |
| Versioned pieces | The `composition` entity, immutable rows per version, pin and revert by operations | PR #686 (AI program revisions and the proposals plan) proposes a Document primitive ("a versioned record with history, pin and revert, changed by ops"): the library is a candidate consumer; the ADR of 5c names it |
| The assistant as a run | Not used | AI stage 6: a run's page tools read and edit Nodes through `walk`, `find`, `expand` and the operations |
| Data a piece shows | Stage 4's public sources only | Read projection (AI stage 3) is for agents and refused for visitors; it is not used by pages |

## What waits

- **Stage 6:** motion as data (presets in Scale, entrance effects per node, reduced motion as a check); the dashboard's own screens on Node.
- **After stage 5, not yet in a stage:** record pages (L13, question 2); the header, footer and menu as nodes (L16); four more primitives so `gallery`, `faq`, `hours` and `contact` become pieces (L10); a `video` leaf; `/blog` and `/products` reading a page document; a publish-time check on rendered pages (heading order, contrast on photos); rung 3 (raw values on typed properties, owner only); the fenced hatch (RFC stage 0, a module, can run any time).
- **Out of the program:** loadable modules and the assistant changing code; a free canvas or absolute positioning (FD-18); a second renderer.

## The kernel line limit

Measured so far against the map's estimates: stage 1 +341 (estimate 190); stage 2 +830 in two parts (240); part 3a +276 (80). Every estimate so far was low by 1.8 to 3.5 times, so the ranges below are wide and the low end is not a promise.

| Part | Kernel lines (estimate) | Where |
|---|---|---|
| 5a | about −560 to −650 | Catalogue out about −690 (measured by line range on the 3a base: page props 365, page entries 256, the catalogue's in-file tests about 60, page groups and `IMG` 8; stage 4 adds about 25 more to `blocks.rs`); the table, install, uninstall and checks about +40 to +130 |
| 5b | about +350 to +700 | `page.rs` and `node.rs` recursion and accepts about +80; style keys, `Responsive`, step enums about +150; `Wrap`, `Unwrap`, the gate about +90; `LayoutSettings` about +30; checks and limits over depth about +30. The renderer, CSS and templates are in the server and theme |
| 5c | about +600 to +1,100 | `composition.rs` about +400 (format, checks, cycles, expansion, registry); `library.rs` about +200 (entity, commands, boot load); `Pin`, `Detach` about +80; `Page::check` expansion about +40; definition, changeset, agent about +40 |
| 5d | about 0 to +50 | Data in the crate; two versions per entry |
| 5e | about 0 to +30 | Data and tests; a gap only if one is found |
| Stage 5 | **about +350 to +1,250 net** (about +950 to +1,900 added, about 600 to 690 removed) | If a stage 1b already moved the catalogue, 5a is skipped and the stage adds about +950 to +1,900 |

The map estimated about +80 for this stage (or about −810 without 1b). It counted neither the recursion and per-screen style of a real layout model, nor the checks, cycles and expansion that make compositions safe, nor the library's versions and adopt. The measured catalogue is about 690 lines, not 890: `SPECS` left in stage 1 and `LookChoice` in 3a, and the header and footer stay (C3). Each part sets the measured number in its last task; the map's table is updated with the measured numbers after the stage (a documents change).

## What is not hidden

- The founder sees the first visible change in the second pull request (5b), because 5a is a move (L1).
- Every stored page keeps its template blocks for good (L11). The twins are new pieces that look like the old blocks, judged by content and screenshots. "The layout blocks render the same bytes as compositions" is not delivered and cannot be without putting HTML into data.
- Four layout blocks stay templates (L10); the chrome stays settings and templates (L16).
- The switch is a product gate, not a security boundary (L3).
- A backdrop's contrast is held by a scrim, not proven on the photo; there is no publish-time check yet.
- The registries (blocks, pieces, sources) are process-wide; one process serves one database (ADR 0020). Tests that make site pieces in one process must use unique names.
- 5b and 5c each refresh the page half of `schemas.json` and append to `catalogue.json` in named steps; no rendering golden is refreshed in this stage.
- Under U12 (a) these pull requests become ready only after AI stage 5; the order is about review load and the line limit, not a dependency (nothing here needs an AI stage).
- The kernel numbers are estimates, with a record of running low.

## Where the code, the map or the RFC disagreed with the brief (the code wins)

1. **"The layout blocks become compositions and render the same bytes as their templates."** The templates carry markup no typed tree reproduces without becoming HTML in JSON: `contact.html` builds `tel:` links with `replace(" ", "")|replace("-", "")`; `cards.html` uses a macro that picks the element (`div` or `li`) and wraps the title in a link only when `href` is set; `gallery.html` chooses between `aria-labelledby` and a fixed Persian `aria-label`; `hero.html` writes `class="block hero hero-split"` and newlines between elements by variant. So stored blocks keep their template (bytes identical forever) and the compositions are judged by content (L11).
2. **"14 of 19 are layout"**: counted again, true (hero, text, cards, image_text, image, gallery, services, team, testimonials, faq, hours, contact, actions, before_after; then posts, form, booking, header, footer). But "all 14 can become compositions" needs primitives the RFC does not list (disclosure for `faq`, a table for `hours`, an address and phone links for `contact`, a scroll strip for `gallery`), and `text` and `image` already are the leaves. Eight become pieces (L10).
3. **The map stores the tree as a second shape behind a switch.** The code makes that unnecessary: `Block` has no `deny_unknown_fields`, so blocks can hold children inside today's sections (L2), as stage 2's N1 foresaw.
4. **The RFC's per-breakpoint keys `{phone, tablet, desktop}`** do not match the code: part 3a's screens are `small` (a max-width), `tablet`, `desktop`. This plan uses `base`, `tablet`, `desktop` (L5).
5. **The map's catalogue move frees about 890 lines**; measured on the 3a base it is about 690, because `SPECS` and `LookChoice` already left and the chrome stays.
6. **houshkar.ir "built from data with no theme package"**: it already is (one GET shows the default theme's markup; the pack is `sites/houshkar.ir/pack.json`). The proof there is a design distinct from karbaft.ir.
7. **The storefront's "blog" and "product-list" pages** are code routes (`/blog` is in `RESERVED` in `crates/core/src/site/page.rs`; `/products` is the shop module's public page): "from data" puts them at free slugs until those routes read a page document.
8. **The map's "pinned (it follows the definition's version)"** reads two ways; this plan resolves it as "pinned to a version, moved only by an approved adopt" (L7).
9. **`Definition.slots`** is `Vec<String>` and always empty in the code (`crates/core/src/definition.rs`); it becomes a list of objects in 5c.
10. **The standing rules** of `/Users/bm/svelte-rust-stack/.claude-drafts/briefs/2026-12-20-opus-ui-brief.md` say "No kernel change in this run. Nothing under `crates/core`". The approved program (map, stages 1 to 4) is kernel work behind the `core-change` label; this plan follows the program, and every part except possibly 5e is a kernel pull request.
11. **The map estimate for stage 5** (+80) is far below this plan's (above).

## What the builder of stage 4 could do now to make stage 5 easier

- Walk with `Node::walk` (any depth) in every new check: `bind_errors`, `on_errors`, the `MAX_BOUND` count and `binding_of`, rather than `doc_blocks`'s two levels, so 5b's recursion changes one walker.
- Keep the path roots in one list in `ExprPath::parse` (`form`, `item`, and later `props`), with `item` refused in one place, so 5c opens it with one edit.
- Parse `bind` through a type that can gain a second form (`{"each": ..}`) without breaking stored `{"from": ..}` values (an untagged enum is enough).
- Key bound data, form state and booking views by block id with no assumption that a block sits directly in a section, so `render_node` can look them up at any depth.
- Declare `BlockData` (`reads`, `acts`) as plain data on `BlockDef` (no function pointers into kernel-private items), so the 17 page entries can move to the crate in 5a as they are; and check a base block's `reads` when a page is saved, not when the block is registered, so install order does not matter.

## How this plan was checked

Read in the code on `feat/ui-scale` (`/Users/bm/svelte-rust-stack/.worktrees/ui-stage3-scale`, `59f3c175`): `crates/core/src/site/node.rs` (`Node`, `Style` with two keys, `walk`, `find`, `at`, `page_accepts`, `styled`, `check_limits` with `MAX_DEPTH` 8, `MAX_NODES` 400, `MAX_CHILDREN` 48, `section_ids`, `refuse_common`, `PageDoc::to_node`, `from_node`, `doc_blocks`, `doc_blocks_mut`, `fill_section_ids`); `page.rs` (`Block` without `deny_unknown_fields`, `Section`, `PageDoc::blocks`, `catalogue`, `refresh_catalogue`, `Page::lenient`, `Page::check`, `RESERVED` with `blog`); `change.rs` (`ChangeOp` six kinds, `KINDS`, `STYLE_KEYS`, `check_new`, `apply_tree`, `apply`, the aliases, `PageChangeInput`, `commands`); `crates/core/tests/fixtures/page_ops.json` (keys `about`, `kinds`, `ids`, `cases`; 24 cases); `web/dashboard/src/lib/pageOps.ts` (`KINDS`, `withSectionIds`, `diffDoc` over two levels); `blocks.rs` (19 types, 39 variants, counted: 14 layout with 30 variants, 5 with server logic or chrome with 9); `definition.rs` (`VOCABULARY`, `Kind { Block, Record }`, `Definition.slots: Vec<String>`); `module.rs` (`ModuleBuilder::block`, the boot loop, `refresh_catalogue`, `is_enabled`, `set_enabled`); `sdk.rs` exports; `crates/server/src/public.rs` (`render_slot`, `module_block_data`, `render_block` with `posts` by type name, `render_page_in` with the section loop, `booking` by type name); `render.rs` (`FUEL` 50,000, override directory); `themes/default/page.html` and the fourteen layout templates (read in full); `themes/storefront/` (`README.md`, `theme.toml`, `blocks/hero.html`, `header.html`, `footer.html`, `cards.html`, `posts.html`, the head of `css/look.css`); `crates/server/src/pack.rs` (`Pack` with `deny_unknown_fields`, `apply`, `dry_run`); `packs/*/pack.json` (8) and `sites/houshkar.ir/pack.json`; `crates/server/tests/page_snapshots.rs`, `scale_snapshots.rs`, `crates/core/tests/theme_scale.rs` (test names); `web/dashboard/e2e-site/` (files); `crates/core/tests/architecture.rs` (`CORE_LINE_BUDGET` 28,581, `f20`, `f21`, `f22`); `settings/site.rs` (`deny_unknown_fields`); the open pull requests (`gh pr list`).

Not determined: what 3b and stage 4 merge exactly (taken from their plans; each part's Task 0 re-reads them); the kernel count on the last stage 4 branch; whether Cargo builds the dev-dependency cycle (5a Task 0); how `page.change` will read a settings group; the changeset preview for several pages; how the storefront overlay fixture renders through `build.py` (not run); whether the live houshkar.ir runs the repository's pack as it is or an edited copy (one GET compared by eye with the pack's sections).
