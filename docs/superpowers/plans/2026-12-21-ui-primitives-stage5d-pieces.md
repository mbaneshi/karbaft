# UI Primitives Stage 5d: Blocks as Pieces, Packs on Pieces, Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Eight of today's layout blocks (`hero`, `cards`, `image_text`, `services`, `team`, `testimonials`, `actions`, `before_after`) gain a **version 2** that is a piece built from the layout primitives, with exactly version 1's props. Its look becomes data an owner, a pack or the assistant can rearrange, and a block already on a page stays version 1 (its template, byte for byte) until its owner converts it with one previewed pin. The eight industry packs under `packs/` are rebuilt on these pieces and on containers (pack version 2), with today's pack files frozen as test fixtures so the renderer stays guarded. A twin shows the same content as its template (text, links, images with alt, heading levels, in order), proved by a test, and looks are judged by screenshots a person opens, not by bytes.

**Architecture:** A twin is a piece of the base catalogue whose type is also a template block. Today the kernel reads "this type is a piece" as "every node of this type is an instance"; 5d makes the kernel read "an instance is a node of a piece type that carries `version`", and "a type that has a template block may also carry no version, and then it is the template". The twins are data in `crates/modules/blocks/src/pieces/<type>.json`, installed at boot through `sdk::catalogue::install` after the block table, with the same piece checks every other piece gets (`check_body` by expansion, `check_cycles`), except P7's prop-kind check, because a twin's props schema is the template block's own (already checked by `ensure_schema`). Packs need no new kernel code: they place twins with `version: 2` and wrap blocks in containers. The kernel grows by about 120 lines; everything else is data, the blocks crate, the theme, the server, the dashboard and tests.

**Tech Stack:** Rust 2024, schemars 1, serde_json (no `preserve_order`), jsonschema, minijinja; SvelteKit 2 with Svelte 5 runes, vitest, Playwright. No new dependency.

**Spec:** the stage 5 index `docs/superpowers/plans/2026-12-21-ui-primitives-stage5.md` (Part 5d; decisions L6, L7, L8, L9, L10, L11, L12, L14; the seven safety points; "Contracts and their tests"); the 5c plan beside it (P1 to P21, above all P7 prop kinds, P8 paths, P13 the switch, P15 packs, P19 a missing version); ADR 0039 (compositions); the page-model RFC `docs/superpowers/specs/2026-12-20-page-model-layout-as-data-rfc.md` (§5.2, §5.7); the generative-UI lessons in `.claude-drafts/ui-program/STATE.md` ("Decisions as they stand", agent Q: in a repeated piece, facts come only through Binding).
**Status:** part of the program the founder approved on 2026-12-20 ("go till the end"); the decisions V1 to V21 below are this plan's defaults and wait for his eye. **Issue:** #670 (UI primitives program).
**Code read:** `/Users/bm/svelte-rust-stack/.worktrees/ui-stage5c-edit` at `b39e4a98` (branch `feat/ui-compositions-edit`: everything up to part 5c-2; kernel 31,995 lines against a limit of 32,000). Reading and `grep` only; nothing compiled.

## The pull requests

| Part | Branch | Base | What it does | Behaviour | Kernel |
|---|---|---|---|---|---|
| 5d-1 Twins | `feat/ui-pieces` | the branch of part 5c-2 (`feat/ui-compositions-edit`) | The kernel reads twins (an instance carries `version`; a templated type may carry none); the twin install path and its checks; optional keys in a path; list items behind `$ref`; one new leaf (`paragraph`), two box variants (`card`, `banner`), an optional `href` on `heading`; the eight twins as data; the content-equivalence test; the shipped-pieces route; `karb pages untwin`; the assistant's sentence; the editor's convert and back; the e2e | New only for a block that carries `version: 2` (placed by the editor with the page builder switch on, by a pack, by the assistant or the API); nothing changes for any stored page | Yes, about +120 lines: needs the founder's `core-change` label |
| 5d-2 Packs on pieces | `feat/ui-pieces-packs` | `feat/ui-pieces` | Today's eight pack files frozen as fixtures first, every test that meant "today's data" pointed at them; the eight packs at version 2 on twins and containers, same ids, text and props; `packs_v2.txt`; apply on a site that applied version 1 changes no page; the v2 pack homes in right-to-left at 360 px | None for any site that applied a pack (manifests seed); a new site from a pack gets the twins | No: data, tests and e2e only (`.github/workflows/core-change.yml` checks `crates/core/src`, `crates/core/migrations`, `crates/core/Cargo.toml`); no label needed |

Decision V1 says why two. Each is opened as a draft and marked ready in the order of kernel pull requests (U12) or when the founder says so.

## Global Constraints

- Kernel changes need the founder's `core-change` label; never add it. **Never merge, never update a branch from `dev`, never run `gh pr update-branch`;** only the session `release-agent` merges. If `feat/ui-compositions-edit` moves, report it; do not rebase a pushed branch.
- Issue and pull request comments and edits only through `~/.local/share/karbaft-ops/gh-karbaft` (`pr-comment`, `pr-edit`, `pr-ready`; body files under the scratch directory or `.claude-drafts/`).
- The kernel line limit (`CORE_LINE_BUDGET` in `crates/core/tests/architecture.rs`, 32,000 on the base) moves in each commit by exactly what that commit adds to `crates/core/src` (count before and after with `find crates/core/src -name '*.rs' | xargs cat | wc -l`), with both counts in the commit message and the pull request. **The aim is the smallest kernel growth that keeps every rule:** a task that finds a way to do its kernel step with fewer lines takes it and says so.
- **Behaviour does not change for any page stored today.** At every commit of 5d-1, without `UPDATE_GOLDEN` or `UPDATE_FIXTURES`, these pass with their files untouched: `crates/server/tests/fixtures/golden/home.html`, `page.html`, `not_found.html` (`language_public.rs: persian_site_renders_unchanged`); `every_block.html`, `packs.txt`, `pack_fields.txt` (`page_snapshots.rs`); `looks.txt`, `type_pairs.txt`, `choices.txt` (`scale_snapshots.rs`); `bound_blocks.txt`, `form_outcomes.txt` (`binding_snapshots.rs`); `catalogue.json`, `block_errors.txt` (`catalogue_snapshots.rs`); `crates/core/tests/fixtures/derived_css.txt`; `web/dashboard/src/lib/messages/field-codes.json`; `web/dashboard/e2e/fixtures/preview.json`, `settings.json`; every screenshot under `web/dashboard/e2e-site/__screenshots__/` and `web/dashboard/e2e/` (`catalogue.spec.ts` 12, `looks.spec.ts` 30, `two-brands.spec.ts` 24, `type-pairs.spec.ts` 4, and the dashboard's). In 5d-2 the same list holds, with `packs.txt` and `pack_fields.txt` now computed from the frozen copies (Task 12 proves the move changes neither file). A diff in any file above is a bug to fix.
- **Named refreshes, each with its diff read and pasted into the pull request:** `crates/server/tests/fixtures/golden/layout_catalogue.json` and `layout_block_errors.txt` (Task 1: the `paragraph` entry appended; `box` gains two variants; `heading` gains an optional `href`; nothing else moves); `crates/core/tests/fixtures/schemas.json` (Task 1: the page half's `x-blocks` gains the same three changes; the theme half must not change); the count in `crates/server/tests/catalogue_snapshots.rs: every_catalogue_template_is_in_the_default_theme` (45 to 53 variants of 25 to 26 types, Task 1) and `the_layout_catalogue_is_stable` (`layout.len()` 6 to 7, Task 1); `crates/core/tests/fixtures/page_ops.json` (Task 2: two new cases, no new kind); new golden `crates/server/tests/fixtures/golden/packs_v2.txt` (Task 13).
- **Stored data stays valid.** No row is rewritten in place. `version` on a template block appears only when an owner, a pack, the API or the assistant writes it, through `page.change` (a `pin` or an `add`) or a pack page added to a site that lacks it.
- **Rungs 1 and 2 only.** A twin's body holds the same node envelope a page holds: steps, never raw values, raw CSS or raw HTML; a path replaces a whole value and is never spliced into text. No twin and no new leaf adds a `<script>`.
- **Facts come through Binding** (generative-UI lesson 3): a twin repeats over its own list prop (the owner's content, edited and approved like any prop); no twin reads a source, and nothing the assistant writes becomes a price, a count or a stock figure inside a repeated piece. The twins are shipped data reviewed in this pull request, not model output.
- **The Dockerfile rule** (`deploy/Dockerfile`; CI does not build the image): any file read outside `crates/`, `themes/` or `packs/` (`include_str!`, `include_bytes!`, `build.rs`) needs its `COPY`. 5d reads twins from `crates/modules/blocks/src/pieces/*.json` (inside `crates/`) and adds `themes/default/blocks/paragraph.html` (inside `themes/`); the frozen fixtures sit under `crates/server/tests/fixtures/` and are read by tests at run time; `web/dashboard/e2e-site/serve.mjs` reads the frozen professional copy, which the e2e runs from the repository, not the image. Tasks 11 and 16 grep for new `include_str!`/`include_bytes!` and say so in the pull request. (This base lacks `COPY design ./design`; `dev` has it since #708 (the Dockerfile fix); the stack gets it when it meets `dev`.)
- Local runs: named test binaries only; `export CARGO_BUILD_JOBS=3`; the shared `export CARGO_TARGET_DIR=/Users/bm/.cache/karbaft-ui-stages-target` (the agent's alone while it builds); `df -h /` before a cold build (not under 60 GB free: then take the dashboard-only steps and say so; the session recorded 46 GB on 2026-12-21, so check first and reuse the warm target); `pnpm -C web/dashboard install --frozen-lockfile && pnpm -C web/dashboard build` before any `karb-server` test in a new worktree. Docker e2e only under the standing lock, as one shell command: `until mkdir ~/.local/share/karbaft-ops/e2e.lock 2>/dev/null; do sleep 20; done; trap 'rmdir ~/.local/share/karbaft-ops/e2e.lock' EXIT; <command>; rmdir ~/.local/share/karbaft-ops/e2e.lock`.
- zsh is the shell: quote globs (`'packs/*/pack.json'`), use absolute paths. Plain English in code comments and documents, no em dashes. Dashboard wording in `web/dashboard/src/lib/messages/*.ts` with its English counterpart under `messages/en/`. `pnpm`, never `npm`. Test passwords are made at run time (CodeQL).
- Every e2e test of the page editor presses «فرم» first (the editor opens on the conversation since #654, conversation-first page editing).

## Review Focus

1. **No stored page changes without its owner's step.** A block without `version` renders its template for good; the only ways to version 2 are a `pin` (the editor's convert, previewed by the page preview before save; or the assistant's changeset, previewed and approved) and a new placement; a pack never writes a page that exists; `pinning_a_block_to_its_twin_and_back_is_lossless` proves the way back stores the same bytes.
2. **The kernel's new reading of "instance"** (Task 2) is applied at every place that asked `is_piece` of a node: `Page::check`, `check_new`, the gate, `Pin`, `Detach`, `check_nesting`, `repeat_errors`, `translatable.rs`, `expand.rs`, `check_page`, `library::uses`, `pages_cli::detach_all`. `the_instance_test_is_the_same_everywhere` lists them.
3. **A twin is no way around a rule:** it is checked by expansion with the page's own checks at install (boot fails on a bad twin) and on every page that places it (`check_instance`, `check_page`); only P7's prop-kind check is skipped, and only because the schema is the template block's own, checked at catalogue install.
4. **Same content:** `every_twin_shows_the_same_content` over every variant and fixture, with the known differences written out one by one in the test, none of them a lost text, link or image.
5. **The packs keep their content:** version 2 keeps every page's block ids, text and props; `pack_v2_keeps_every_translatable_path_of_v1` and `every_pack_v2_page_shows_the_v1_content` prove it; the frozen copies keep `packs.txt` guarding the renderer.

## Decisions this part takes (defaults, for the founder's eye)

The first option is the default. Each was taken on the code as it stands on `feat/ui-compositions-edit`.

| # | Question | Default | Other option(s) | Why the default |
|---|---|---|---|---|
| V1 | One pull request or two | **(a)** Two: 5d-1 the twins (the only kernel part), 5d-2 the packs (data and tests, no label needed) | (b) One | The kernel part is small and reviewable alone; the packs are a large data diff that a reviewer reads for content, not code. 5d-2 needs no `core-change` label, so the founder labels one pull request. The cost: the packs wait one more pull request |
| V2 | What a twin is | **(a)** The same type at version 2: a stored `{"type": "hero"}` is the template, `{"type": "hero", "version": 2}` is the piece | (b) A second type per block (`hero_v2` and so on, a pure piece), converted by `remove` plus `add` with the same id and props | (a) is the index's L10 and L11; one name per thing for the owner, the picker and the assistant; and a graceful back-out (a 5c binary renders `hero` with `version: 2` as the template, because `render_block` ignores `version`). (b) needs about 45 fewer kernel lines (no change to the instance test, `check_new` or `Pin`), but every twinned block gets a second name forever and a 5c binary renders nothing for `hero_v2` |
| V3 | How version 1 is written | **(a)** Absent. `version: 1` on a templated type is refused (`composition.version`); `pin {id, version: 1}` on a twin instance removes the key, so the stored block is byte for byte what it was | (b) `version: 1` accepted as the template | One way to write a thing keeps stored bytes and goldens stable; `pinning_a_block_to_its_twin_and_back_is_lossless` needs it |
| V4 | Where twins live and how they install | **(a)** Data files `crates/modules/blocks/src/pieces/<type>.json` (variants with bodies, extra fixtures); `Catalogue` gains `twins: Vec<Value>`; `sdk::catalogue::install` installs the blocks, releases the table, then builds each twin's `PieceDef` from its block (label, hint, description, schema, variant labels and hints, the block's fixture first) and installs it as `PieceOwner::Base` after `check_body` and `check_cycles`; a bad twin fails boot, as a bad block does | (b) A separate `sdk::catalogue::install_pieces(Vec<PieceDef>)` called by the crate. (c) `sdk::catalogue` exports `PieceDef` and the crate builds it | (a) keeps the SDK surface as it is (only a field on a struct the SDK already exports) and puts what a twin may differ in (its bodies) in the data file, and what it may not (its props, its variant ids) in one place that cannot drift. Module pieces still wait for a module consumer (`KERNEL.md`: two consumers to enter) |
| V5 | A twin's props schema | **(a)** The template block's own schema object, taken at install; P7's prop-kind check (`check_props_schema`) is skipped for it; every other piece check runs | (b) Loosen P7 for every piece (accept `["string", "null"]`, strings without `maxLength`). (c) Tighten the version 1 schemas | P7 refuses every optional field of today's schemas (`"type": ["string", "null"]` is not a string kind) and the unbounded strings (`hero.subtitle`, `cards.items[].body`); "same props" (L10) is the point of a twin, so its schema cannot be bent to P7. (b) widens what an owner's own piece may declare; (c) changes version 1's validation (`block_errors.txt`) |
| V6 | An empty path on an optional prop | **(a)** A path that resolves absent, null or "" at a top-level prop key the node's type does not require removes that key; at a required key, or anywhere nested, the node is left out as in 5c | (b) Keep 5c's rule (any empty path drops the node) | A card's title is a link only when the item has `href` (`cards.html`); with (b) the title node with `href: {{item.href}}` disappears for every card without a link, which loses text. Every 5c test keeps passing (its paths sit on required keys: `text.markdown`, `heading.text`, `button.label`); a site piece with an optional key path now keeps its node. 5c is not merged, so no stored piece changes meaning |
| V7 | Plain text in twins | **(a)** A new leaf `paragraph` in the blocks crate: props `text` (1 to 2,000, translatable) and an optional `href`; variants `default`, `muted`, `lead`, `strong`, `price`, `marker`, each a meaning that maps to today's class (`muted`, `tagline`, `strong`, `price`, `card-marker`) | (b) Use `text` (Markdown) for subtitles, bodies, roles and prices | Markdown would reread an owner's plain text ("1. نوبت" becomes a list, a leading "#" a heading), which breaks "same content" and heading order. The cost: a seventh leaf (L4 said six); zero kernel lines |
| V8 | The looks' motifs on twins | **(a)** `box` gains variants `card` and `banner` whose template adds the class `card` or `hero`, so today's 10 `.card` and 14 `.hero` motif rules of `themes/default/looks.html` and the base `.card` and `.hero` rules hold on twins; a variant is a meaning («کارت», «بنر»), not a colour | (b) No class: twins lose the motifs, listed per look | The looks are what makes two sites differ today; losing them on every twin would make the packs look more alike, the opposite of the founder's complaint. No base CSS changes (the goldens inline `base.html`) |
| V9 | A card whose whole area is a link (PR #664, linked cards) | **(a)** `heading` and `paragraph` take an optional `href` and render it as a plain link around their text; only the title is clickable in a twin | (b) A `box` `href` that makes the whole card a link (needs the stretched-link rule and a positioned box, one more key) | Same link target and text (the content test passes); smaller; the twin of a linked card loses the whole-card click, which the screenshots and the convert preview show |
| V10 | The switch and twins | **(a)** Placing a twin (an `add` whose node or descendants carry `version` on a piece type) and converting (a `pin` from no version to a piece version) are refused with `layout.off` while the switch is off; a `pin` back to version 1, `set`, `style`, `move`, `remove` and `detach` stay allowed | (b) Twins outside the switch | P13's rule: new pieces belong to the page builder the owner opted into; a stored twin stays editable and can always go back to its template |
| V11 | What the editor places | **(a)** With the switch on, a twinned type in the picker places its twin (latest shipped version); with it off, the template. A template block's card offers «نسخهٔ چیدمانی» (convert, a journalled pin saved with the page, shown first in the page preview); a twin's card offers «بازگشت به قالب» (pin to 1) | (b) Both side by side in the picker | One entry per block keeps the picker as it is; the convert sits where the owner already edits the block |
| V12 | Adopt and twins | **(a)** `library::uses` counts only linked instances (a block with `version`); adopt moves twin instances between twin versions only; "convert every hero on the site" is not a 5d action (one block at a time, or one assistant changeset of pins) | (b) `uses` counts template blocks as version 0, so adopt converts them all | (b) would turn every stored hero into its twin in one approval; the founder's rule is one owner step per page, previewed, and a template is not a linked use |
| V13 | Twins in `x-compositions` (the assistant) | **(a)** Listed compactly: `{"type", "version", "twin": true, "variants"}`, no `schema` (it is the block's, already in `x-blocks`), plus one sentence in the instructions | (b) Full entries (about 8 KB more per turn). (c) Not listed | The assistant must know `add` with `version: 2` and `pin` to 2 exist; repeating eight schemas it already has costs tokens on every turn |
| V14 | Where the editor learns the twins | **(a)** A server route `GET /v1/compositions/shipped` (`page:read`): the latest version of each twin as `{type, version, label, variants}` | (b) Put them into the page schema's `x-blocks` | (b) changes `catalogue.json` and `schemas.json` for every block; (a) is one route in `crates/server/src/api/compositions.rs` and no kernel line |
| V15 | What a version 2 pack may change | **(a)** Only the arrangement: each of today's eight layout blocks becomes its twin (`version: 2`), blocks are wrapped in containers with steps, the `layout` switch is seeded on, `version` goes to 2; every block id, every text, every prop and every page stays; `faq`, `form`, `booking`, `text` stay templates; no library pieces (`compositions` stays empty) | (b) Each pack also ships one shared library piece (for example its call-to-action band on two pages) | A library row is written through the entity's `on_created`, which refuses with `layout.off` when the owner turned the switch off, so a version 2 pack with pieces would fail on such a site; twins are already pieces. Keeping ids and text gives "same content" for free and a strong test (`pack_v2_keeps_every_translatable_path_of_v1`). 5e's houshkar pack is the first to ship library pieces |
| V16 | The frozen copies | **(a)** `crates/server/tests/fixtures/packs-before-stage5/<pack>/pack.json` (the index's name), copied byte for byte before any pack changes; read by every test that means "today's stored data" (`page_snapshots.rs` all three snapshots, `crates/core/tests/composition.rs`, `layout.rs`, `node.rs`, `page_change.rs`, `crates/server/tests/layout_render.rs: two_sites_with_the_same_content_and_different_layouts_differ`) and by `web/dashboard/e2e-site/serve.mjs` | (b) Only `page_snapshots.rs` reads them (the index) | Six more tests read `packs/` as "today's data" (for example `expanded_is_the_identity_without_pieces`, which would fail on a pack that places twins); pointing them at the frozen copies keeps their meaning. Tests that mean "the packs we ship" (`demo_packs.rs`, `onboarding.rs`, the `by_name("professional")` tests) keep reading `packs/` |
| V17 | Screenshots | **(a)** No existing baseline changes: `serve.mjs` serves the frozen professional pack, so `two-brands.spec.ts` (24) and `type-pairs.spec.ts` (4) keep their homes; the catalogue pages (`catalogue.spec.ts` 12, `looks.spec.ts` 30) leave the `layout` group out, so the new leaf and variants do not reach them. New baselines only in `twins.spec.ts` (each twin beside its template) and `packs-v2.spec.ts` (each version 2 pack home), every one opened and looked at | (b) Let the 28 home baselines change with professional version 2 | A brand conformance baseline that also moves with a pack redesign hides a brand regression in the same diff, the same reason as L12 |
| V18 | The back-out tool | **(a)** `karb pages untwin [--dry-run]`: one `page.change` per page of `pin {id, version: 1}` for every twin instance, so the page renders its templates and a 5c binary reads it cleanly | (b) `karb pages detach-all` (turns twins into primitives) | A 5c binary renders a twin as its template anyway, but refuses to save the page (`composition.version` on a non-piece); untwin restores the exact stored shape of before. `detach-all` stays for library pieces |
| V19 | The switch on a site that applied version 1 | **(a)** A version 2 apply seeds `layout` on only where the group was never saved (5c's rule), and changes no page | (b) Seed it only when the pack adds a page | 5c's rule as merged; it changes what the editor offers, never what a visitor sees; said in the dry run (`+ layout`) |
| V20 | How "same content" is judged | **(a)** `every_twin_shows_the_same_content`: for every twin, variant and fixture, the template's and the twin's rendered HTML reduced to the same list (visible text runs, link targets, image sources with alt, heading levels, in document order), compared after one explicit `KNOWN_DIFFERENCES` table in the test, each row a (type, variant, what) with its reason; plus screenshots in `twins.spec.ts` | (b) A pixel threshold | L11 and L15: the content is checked by code, the look by a person |
| V21 | A twin's leaves are stricter in a few lengths | **(a)** A stored block whose text exceeds a leaf's limit (a card title over 160 characters, a body over 2,000) cannot be converted: the pin is refused with the leaf's code at the instance, and the template stays | (b) Raise the leaves' limits | The leaf limits are the primitives' contract (5b); the refusal is safe and shown in the editor |

## The eight twins

Each twin keeps its block's type, props schema, variant ids (same order) and labels; its version is 2; its first fixture is the block's fixture from `crates/modules/blocks/src/fixtures.json`, and its file adds a minimal fixture (required fields only) and, where the block has optional parts, a full one. Ids below are body ids (expanded as `<instance id>-<body id>`, P6). Leaves: `heading` (levels 1 to 4, optional `href`), `paragraph` (new, V7), `button` (label, href, kind), `image` (src, alt, caption), `text` (Markdown, only where the template renders Markdown). Repeats: `{"each": "{{props.<list>}}"}` on a `stack` or `grid` holding one child (P10). Style values are steps; the builder may adjust steps while looking at the screenshots, but not the structure.

| Type: variants | Body (outermost first) | Known differences from the template (written into `KNOWN_DIFFERENCES`) |
|---|---|---|
| `hero`: centered, split, plain | **centered:** `box` variant `banner`, `align: center`: `heading` 1 `{{props.title}}`, `paragraph` lead `{{props.subtitle}}`, `button` `{{props.cta_label}}` / `{{props.cta_href}}`. **split:** `box` variant `card`: `grid` `columns {base 1, tablet 2}`, `align: center`: `stack` (heading 1, paragraph lead, button), `image` `{{props.image_src}}` / `{{props.image_alt}}`. **plain:** `stack`: heading 1, paragraph lead, button | The arrow icon in the button is not drawn (decorative); the button and the image are left out exactly when the template leaves them out (both required keys of their leaf, V6) |
| `cards`: grid, list, strip | **grid:** `stack`: `heading` 2 `{{props.title}}`, `grid` `columns {base 1, tablet 3}` each `items`: `box` variant `card`: `image` `{{item.image_src}}` / `{{item.image_alt}}`, `paragraph` marker `{{item.marker}}`, `heading` 3 `{{item.title}}` `href {{item.href}}`, `paragraph` `{{item.body}}`. **list:** the same with `columns: 1`. **strip:** `stack`: heading 2, `stack` `direction: row`, `gap: s` each `items`: `stack`: paragraph marker, `paragraph` strong `{{item.title}}` `href {{item.href}}`, paragraph `{{item.body}}` | The list variant's automatic numbers (an `<ol>` with markers inside) are not drawn; only the whole title is a link, not the whole card (V9) |
| `image_text`: image-start, image-end | `grid` `columns {base 1, tablet 2}`, `align: center`: `image`, `stack` (`heading` 2 `{{props.title}}`, `text` `{{props.markdown}}`, `button` cta). In **image-end** the `stack` comes first and the image second | image-end: the image comes after the text in reading order (the template keeps the image first in the markup and swaps it by CSS) |
| `services`: list, cards | **list:** `stack`: heading 2 `{{props.title}}`, `paragraph` muted `{{props.intro}}`, `stack` each `items`: `stack` `direction: row`, `justify: between`, `align: start`: `stack` (`heading` 3 `{{item.name}}`, `paragraph` muted `{{item.description}}`), `paragraph` price `{{item.price}}`; then `paragraph` muted `{{props.note}}`. **cards:** heading 2, intro, `grid` `columns {base 1, tablet 3}` each: `box` variant `card` (heading 3, paragraph, paragraph price), note | The rule between price-list rows is not drawn (no border key, rung 1) |
| `team`: grid, list | heading 2 `{{props.title}}`, `grid` (`columns {base 1, tablet 3}`; list: `columns: 1`) each `items`: `box` variant `card`: `image` `{{item.photo_src}}` / `{{item.photo_alt}}`, `heading` 3 `{{item.name}}`, `paragraph` muted `{{item.role}}`, `paragraph` `{{item.bio}}` | A person without a photo shows no placeholder icon; the photo is a rectangle, not a round avatar |
| `testimonials`: cards, quote | **cards:** heading 2, `grid` `columns {base 1, tablet 3}` each `items`: `box` variant `card`: `paragraph` `{{item.quote}}`, `paragraph` strong `{{item.name}}`, `paragraph` muted `{{item.detail}}`. **quote:** heading 2, `stack` each: `stack`: `paragraph` lead quote, name, detail | No quote icon; no `blockquote`/`figure` markup; the separator «، » before the detail is not shown |
| `actions`: band, inline | **band:** `box` variant `card`, `align: center`: heading 2 `{{props.title}}`, `paragraph` `{{props.text}}`, `stack` `direction: row`, `justify: center`, `gap: s` each `buttons`: `button` `{{item.label}}` / `{{item.href}}`. **inline:** `stack` with the same children, `justify: start` | No per-kind icon; every button has one kind (the template makes the first primary and the rest quiet) |
| `before_after`: side-by-side, stacked | heading 2 `{{props.title}}`, `stack` each `items`: `stack`: `grid` (`columns {base 1, tablet 2}`; stacked: `columns: 1`): `stack` (`image` `{{item.before_src}}` / `{{item.before_alt}}`, `paragraph` marker «قبل»), `stack` (`image` after, `paragraph` marker «بعد»); `paragraph` muted `{{item.caption}}` | The «قبل» and «بعد» tags sit under the image instead of over it; they are literal body text, as in the template (neither is translated) |

The hero twin, written out (the shape of every file; `label`, `hint`, `description`, `schema` and the variant labels are not in the file, they come from the block):

```json
{
  "type": "hero",
  "version": 2,
  "variants": [
    {"id": "centered", "body": {"id": "panel", "type": "box", "variant": "banner", "style": {"align": "center"}, "children": [
      {"id": "title", "type": "heading", "props": {"text": "{{props.title}}", "level": 1}},
      {"id": "sub", "type": "paragraph", "variant": "lead", "props": {"text": "{{props.subtitle}}"}},
      {"id": "cta", "type": "button", "props": {"label": "{{props.cta_label}}", "href": "{{props.cta_href}}", "kind": "primary"}}]}},
    {"id": "split", "body": {"id": "panel", "type": "box", "variant": "card", "children": [
      {"id": "cols", "type": "grid", "style": {"columns": {"base": "1", "tablet": "2"}, "align": "center"}, "children": [
        {"id": "words", "type": "stack", "children": [
          {"id": "title", "type": "heading", "props": {"text": "{{props.title}}", "level": 1}},
          {"id": "sub", "type": "paragraph", "variant": "lead", "props": {"text": "{{props.subtitle}}"}},
          {"id": "cta", "type": "button", "props": {"label": "{{props.cta_label}}", "href": "{{props.cta_href}}", "kind": "primary"}}]},
        {"id": "img", "type": "image", "props": {"image_src": "{{props.image_src}}", "image_alt": "{{props.image_alt}}"}}]}]}},
    {"id": "plain", "body": {"id": "words", "type": "stack", "children": [
      {"id": "title", "type": "heading", "props": {"text": "{{props.title}}", "level": 1}},
      {"id": "sub", "type": "paragraph", "variant": "lead", "props": {"text": "{{props.subtitle}}"}},
      {"id": "cta", "type": "button", "props": {"label": "{{props.cta_label}}", "href": "{{props.cta_href}}", "kind": "primary"}}]}}
  ],
  "fixtures": [
    {"title": "کلینیک نمونه"},
    {"title": "کلینیک نمونه", "subtitle": "درمان در محیطی آرام", "cta_label": "نوبت بگیرید", "cta_href": "tel:02100000000"}
  ]
}
```

(The block's own fixture, with an image, is prepended at install, so every variant is checked with an image, without one, and with nothing optional.)

## Contracts and their tests

| Contract | Proved by (file: test) | Task |
|---|---|---|
| Golden files | `crates/server/tests/language_public.rs: persian_site_renders_unchanged` | every task |
| Stage 2 to 5c snapshots | `page_snapshots.rs` (all three; the frozen copies from Task 12), `scale_snapshots.rs` (all), `binding_snapshots.rs` (both), `catalogue_snapshots.rs: the_catalogue_is_unchanged`, `block_validation_is_unchanged` (unchanged); `layout_render.rs` (all), `node_style.rs` (all), `compositions.rs` (all) | every task |
| A stored block keeps its template | `crates/server/tests/twins.rs`: `a_stored_block_without_a_version_renders_its_template`, `a_twin_of_a_missing_version_renders_its_template` | 2, 6 |
| The instance test is one test | `crates/core/tests/composition.rs`: `the_instance_test_is_the_same_everywhere`, `a_templated_type_without_a_version_is_its_template` | 2 |
| Convert and back | `crates/core/tests/page_change.rs`: `pin_converts_a_template_to_its_twin_and_back`, shared cases "pin a stored hero to its version 2" and "pin a hero back to its template"; `twins.rs: pinning_a_block_to_its_twin_and_back_is_lossless` | 2, 6 |
| The switch | `crates/core/tests/layout.rs: the_layout_switch_gates_new_twins_only` | 2 |
| A twin is no way around a rule | `composition.rs`: `a_bad_twin_stops_the_install`, `a_twin_keeps_its_blocks_variants_and_schema`, `a_twin_is_checked_like_a_page`; `crates/server/tests/twins.rs: every_twin_keeps_its_props_schema` | 3, 5 |
| Paths: optional keys, list items behind `$ref` | `composition.rs`: `an_empty_optional_path_drops_the_key_not_the_node`, `an_empty_required_path_still_drops_the_node`, `an_item_path_follows_a_ref` | 3, 4 |
| Same content | `twins.rs: every_twin_shows_the_same_content`, `a_pinned_twin_keeps_its_translation_paths` | 6 |
| Facts through Binding | `twins.rs: no_twin_reads_a_source` (no `bind` with `from` in any twin body; `compositions.rs` stage 5c tests unchanged) | 6 |
| The leaf and variants | `crates/server/tests/layout_render.rs`: `a_paragraph_renders_plain_text_never_markdown`, `box_variants_carry_the_looks_classes`, `a_heading_with_href_links_its_text` | 1 |
| The assistant | `crates/core/tests/agent_turn.rs`: `the_assistant_sees_the_twins`, `the_assistant_converts_a_hero_through_a_changeset`, `the_assistant_and_the_editor_offer_the_same_ops` (twelve kinds, unchanged) | 8 |
| The routes and the back-out | `crates/server/tests/twins.rs: the_shipped_route_lists_the_twins`; `crates/server/tests/cli.rs`: `untwin_puts_every_twin_back_to_its_template`, `untwin_dry_run_writes_nothing`, `detach_all_leaves_template_blocks_alone` | 7 |
| The editor | `web/dashboard/src/lib/pageOps.test.ts` (the two shared cases), `widgets/pieces.test.ts` (`twinDefs takes the block's schema and variants`), `widgets/Outline.test.ts` (`convert a block to its twin and back`, `with the builder off no convert is offered`), `e2e/content.spec.ts: page editor: converting a hero sends one pin` | 9, 10 |
| Right-to-left at 360 px | `web/dashboard/e2e-site/twins.spec.ts: each twin beside its template in RTL at 360 and 1280`; `packs-v2.spec.ts: every v2 pack home in RTL at 360 and 1280` | 10, 15 |
| Packs | `page_snapshots.rs`: `every_pack_page_renders_unchanged` (frozen, never refreshed), `every_pack_v2_page_renders_stable` (`packs_v2.txt`, new), `pack_v2_keeps_every_translatable_path_of_v1`, `every_pack_v2_page_shows_the_v1_content`; `crates/server/tests/demo_packs.rs`: `pack_v2_applied_on_a_v1_site_changes_no_page`, `every_pack_applies_on_the_demo_build_and_twice_adds_nothing` (unchanged); `cli.rs: pack_v2_dry_run_on_a_v1_site_lists_only_the_switch` | 12 to 14 |
| Kernel size and SDK | `crates/core/tests/architecture.rs: f20_core_stays_within_its_line_budget`; `crates/core/tests/sdk_boundary.rs: modules_use_only_the_sdk` | every task |

## File Structure

| File | Responsibility | Task |
|---|---|---|
| `crates/modules/blocks/src/layout.rs`, `layout_props.rs` (modify) | `paragraph` (props `ParagraphProps { text, href }`, six variants); `box` variants `default`, `card`, `banner` (the existing one keeps id `default`); `HeadingProps.href: Option<String>` (the `HREF` pattern) | 1 |
| `crates/modules/blocks/src/fixtures.json` (modify) | A `paragraph` fixture | 1 |
| `themes/default/blocks/paragraph.html` (create); `box.html`, `heading.html` (modify) | The leaf; the variant class; the link (only when `href` is set: stored boxes and headings keep their bytes) | 1 |
| `crates/server/src/style.rs` (modify) | `primitive("paragraph")`: `.l-paragraph{margin:0}`, emitted only when a page uses one | 1 |
| `crates/core/src/site/composition.rs` (modify) | `is_instance`, `has_template`; `install_twins`; `check_body` skips P7 for a twin; `check_page`'s filter; item fields through `$ref` | 2, 3, 4 |
| `crates/core/src/site/page.rs`, `node.rs`, `source.rs`, `translatable.rs`, `expand.rs`, `change.rs`, `library.rs` (modify) | The instance test at every call site; `check_new`, the gate and `Pin` know templates; `uses` counts linked instances only; `fill` removes an optional key | 2, 4 |
| `crates/core/src/site/blocks.rs` (modify) | `Catalogue.twins: Vec<Value>`; `install` installs the twins after the table; `uninstall` removes them | 3 |
| `crates/core/src/site/change.rs` `ops_schema`, `crates/core/src/agent/turn.rs` (modify) | Twins in `x-compositions` (V13); one sentence | 8 |
| `crates/modules/blocks/src/pieces/{hero,cards,image_text,services,team,testimonials,actions,before_after}.json` (create), `lib.rs` (modify) | The twins as data; `catalogue()` sets `twins` | 5 |
| `crates/server/src/api/compositions.rs` (modify) | `GET /v1/compositions/shipped` | 7 |
| `crates/server/src/pages_cli.rs`, `main.rs` (modify) | `karb pages untwin [--dry-run]`; `detach_all` uses the instance test | 7 |
| `web/dashboard/src/lib/api/compositions.ts`, `widgets/pieces.ts`, `pageOps.ts`, `widgets/Blocks.svelte`, `widgets/BlockCard.svelte`, `widgets/outline.ts`, `messages/ui.ts`, `messages/en/ui.ts` (modify) | `listShipped`; `twinDefs`; `pinDoc` and `replay` know templates; the picker places twins with the switch on; convert and back | 9 |
| Tests: `crates/core/tests/composition.rs`, `layout.rs`, `page_change.rs`, `agent_turn.rs`, `fixtures/page_ops.json`; `crates/server/tests/twins.rs` (create), `layout_render.rs`, `catalogue_snapshots.rs`, `cli.rs`; `web/dashboard/e2e-site/twins.spec.ts` (create), `web/dashboard/e2e/content.spec.ts` | | each task |
| `crates/core/tests/architecture.rs`, `KERNEL.md`, `docs/adr/0040-twins-and-packs-on-pieces.md` (the next free number: check), `docs/adr/README.md` | Records | 11, 16 |
| **5d-2:** `crates/server/tests/fixtures/packs-before-stage5/<pack>/pack.json` (create, eight); `packs/*/pack.json` (modify, eight); `crates/server/tests/fixtures/golden/packs_v2.txt` (create); `page_snapshots.rs`, `demo_packs.rs`, `cli.rs`, `crates/core/tests/{composition,layout,node,page_change}.rs`, `crates/server/tests/layout_render.rs` (modify: the frozen copies); `web/dashboard/e2e-site/serve.mjs` (modify), `packs-v2.spec.ts` (create) | | 12 to 16 |

## Interfaces (fixed against `feat/ui-compositions-edit`)

```rust
// crates/core/src/site/composition.rs
/// Whether a node is a piece instance: a piece type that carries a version.
/// A templated type (a twin's block) without a version is its template.
pub fn is_instance(type_: &str, version: Option<u32>) -> bool;   // version.is_some() && is_piece(type_)
/// Whether `type_` has a template block (a base or kernel block), so a node
/// of it may carry no version (5d's twins).
pub fn has_template(type_: &str) -> bool;                       // super::blocks::block_def(type_).is_some()
/// Installs the base catalogue's twins (V4): each is built from its block
/// (label, hint, description, schema, variant labels, the block's fixture
/// first), checked (`check_cycles`, then `check_body` without P7) and
/// installed as `PieceOwner::Base`. Refused: an unknown or non-base block
/// type, version < 2, variant ids not exactly the block's non-deprecated ids
/// in order, a body error (named "twin <type>@<v>: <pointer> <code>").
pub fn install_twins(twins: Vec<Value>) -> anyhow::Result<()>;
/// Removes every `PieceOwner::Base` piece (`blocks::uninstall`).
pub(crate) fn remove_base() -> usize;

// crates/core/src/site/blocks.rs
pub struct Catalogue {
    pub groups: Vec<(&'static str, &'static str)>,
    pub blocks: Vec<ModuleBlock>,
    /// Version 2 of some blocks as pieces (UI primitives stage 5d): data,
    /// `{"type", "version", "variants": [{"id", "body"}], "fixtures": [..]}`.
    pub twins: Vec<Value>,
}
// install(c): take `twins` out, install_into(&mut table_mut(), c)?, drop the guard,
// then composition::install_twins(twins). The same twins again: no-op.

// crates/core/src/site/expand.rs (fill)
// A path at a top-level prop key that resolves absent, null or "" removes the key when
// the node's type does not list it in its schema's `required`; otherwise (a required
// key, or a path nested in an object or array) the node is left out, as in 5c.

// crates/core/src/site/change.rs
// check_new: `version` is required on a piece type without a template, allowed on any
// piece type, refused elsewhere (`composition.version`); `version: 1` on a templated
// type is refused (V3).
// Pin { id, version }: on an instance, or on a templated block without a version;
// to 1 on a templated type: the key is removed; to N: `piece(type, N)` must exist;
// from no version to a version is gated by the switch (V10).
// gate: an `add` holding a node with `is_instance` (not merely `is_piece`).
// ops_schema: a twin's x-compositions entry is {type, version, twin: true, variants}.

// crates/server/src/api/compositions.rs
// GET /v1/compositions/shipped -> [{"type", "version", "label", "variants": [ids]}],
// the latest version of each piece whose type has a template block (page:read).
```

```ts
// web/dashboard/src/lib/pageOps.ts
export function pinDoc(doc: Doc, id: string, version: number, templated: (type: string) => boolean = () => false): Doc;
// version 1 on a templated type deletes `version`; otherwise sets it.
export function replay(doc: Doc, journal: PageOp[], templated?: (type: string) => boolean): Doc;

// web/dashboard/src/lib/api/compositions.ts
export interface Shipped { type: string; version: number; label: string; variants: string[] }
export const listShipped: () => Promise<Shipped[]>;   // GET /v1/compositions/shipped

// web/dashboard/src/lib/widgets/pieces.ts
/** Each twin as a BlockDef at its version, with its block's schema, variants and group. */
export function twinDefs(shipped: Shipped[], defs: BlockDef[]): BlockDef[];
```

---

## Part 5d-1: twins (branch `feat/ui-pieces`)

### Task 0: Build the base, confirm it is green, record the numbers

No code changes.

- [x] **Step 1: The worktree.** `git fetch origin`; create `/Users/bm/svelte-rust-stack/.worktrees/ui-stage5d-pieces` on a new branch `feat/ui-pieces` from `origin/feat/ui-compositions-edit`; copy `.sid-identity` and `.envrc`, `direnv allow .`, append `ui-stage5d-pieces<TAB>feat/ui-pieces` to `~/.local/share/karbaft-ops/lanes.tsv`. Commit this plan as `docs/superpowers/plans/<the day it is committed>-ui-primitives-stage5d-pieces.md` as the first commit.
- [x] **Step 2: Confirm the base.** `df -h /` first. `cargo test -p karb-core --test architecture --test composition --test layout --test node --test page_change --test translatable --test source --test action --test changeset --test agent_turn --test definition --test theme_scale && cargo test -p karb-server --test page_snapshots --test scale_snapshots --test binding_snapshots --test catalogue_snapshots --test language_public --test layout_render --test node_style --test compositions --test h0_safety --test cli --test demo_packs --test changesets_api`. Expected: all pass without `UPDATE_GOLDEN`. A failure is the base's: stop and report.
- [x] **Step 3: Read what 5c merged** and write down every difference from this plan's names for the pull request: `composition::{is_piece, piece, latest_each, install, PieceOwner, check_body, check_props_schema, check_page}`, `expand::{fill, body_nodes, deep, expanded}`, `page::check_doc`, `change::{gate, check_new, apply_one}` (the `Pin` and `Detach` arms), `node::check_nesting`, `source::repeat_errors`, `translatable::{textless, spec_of}`, `library::{uses, adopt_ops}`, `blocks::{Catalogue, install, uninstall}`, `pages_cli::detach_all`, `api/compositions.rs: routes`, `pageOps.ts: pinDoc, replay`, `BlockCard.svelte` (`piece`, `pinHere`), `Blocks.svelte` (`listPieces`, `grouped`).
- [x] **Step 4: Record B (kernel lines) and L (the limit).** This plan read B = 31,995, L = 32,000.

### Task 1: The leaf and the variants twins need (no kernel line)

**Files:** Modify `crates/modules/blocks/src/layout.rs` (a seventh entry `paragraph`, group `layout`, `Layout::LEAF`, six variants all on `blocks/paragraph.html`; `box` gets variants `default`, `card` «کارت», `banner` «بنر», all on `blocks/box.html`), `layout_props.rs` (`ParagraphProps { text: String /* 1..=2000, x-translatable */, href: Option<String> /* HREF */ }`, `HeadingProps.href: Option<String>`), `fixtures.json` (`paragraph`); create `themes/default/blocks/paragraph.html`; modify `themes/default/blocks/box.html` (the class gains ` card` or ` hero` by variant), `heading.html` (an `<a href>` around the text only when `href` is set); `crates/server/src/style.rs` (`primitive("paragraph")`); tests in `crates/server/tests/layout_render.rs`; named refreshes in `catalogue_snapshots.rs`.

`paragraph.html`: `<p id="{{ block.id }}" class="block l-paragraph{% if block.variant == "muted" %} muted{% elif block.variant == "lead" %} tagline{% elif block.variant == "price" %} price{% elif block.variant == "marker" %} card-marker{% endif %}">{% if block.variant == "strong" %}<strong>{% endif %}{% if block.props.href %}<a href="{{ block.props.href|safe_url }}">{{ block.props.text }}</a>{% else %}{{ block.props.text }}{% endif %}{% if block.variant == "strong" %}</strong>{% endif %}</p>` (no `markdown` filter: plain text, escaped).

- [x] **Step 1: Write the failing tests** in `layout_render.rs`: `a_paragraph_renders_plain_text_never_markdown` (text `"1. نوبت *فوری* <b>x</b>"` renders as escaped text in one `<p>`, no `<ol>`, no `<em>`, no `<b>` element; each variant's class; `href` makes one link); `box_variants_carry_the_looks_classes` (a box of variant `card` has `class="block l l-box card"`, `banner` has `hero`, no variant has neither; with the look `soft` the page's CSS holds the look's `.card` rule); `a_heading_with_href_links_its_text` (and a heading without `href` renders exactly as before: compare with the 5b heading output in the same test).
- [x] **Step 2: Run and see them fail.** `cargo test -p karb-server --test layout_render`.
- [x] **Step 3: Implement** as in Files.
- [x] **Step 4: The named refreshes, and nothing else.** `UPDATE_GOLDEN=1 cargo test -p karb-server --test catalogue_snapshots the_layout_catalogue_is_stable` (change `assert_eq!(layout.len(), 6)` to 7 first) then `git diff`: `paragraph` appended at the end, `box` gains two variants, `heading`'s schema gains `href`; nothing else. `every_catalogue_template_is_in_the_default_theme`: 45 to 53 (25 to 26 types: 45 + 2 box variants + 6 paragraph variants); name it in the commit. `UPDATE_GOLDEN=1 cargo test -p karb-core --test theme_scale the_page_and_theme_schemas_are_unchanged`, then `git diff`: the same three changes in the page half's `x-blocks`; the theme half unchanged. Then without `UPDATE_GOLDEN`: `cargo test -p karb-server --test catalogue_snapshots --test layout_render --test page_snapshots --test scale_snapshots --test language_public --test node_style && cargo test -p karb-core --test theme_scale`. Expected: pass; `catalogue.json` and `block_errors.txt` untouched (the `layout` group is left out of them).
- [x] **Step 5: Commit.** `feat(blocks): a plain paragraph leaf, card and banner boxes, a heading that links (#670)`. Kernel lines: 0.

### Task 2: The kernel reads twins: an instance carries a version

**Files:** Modify `crates/core/src/site/composition.rs` (`is_instance`, `has_template`; `check_page`'s `stored` filter), `page.rs` (`check_doc`: a block goes to `check_instance` when `is_instance`, or when `is_piece` and not `has_template`; `version: 1` on a templated type is `composition.version`), `node.rs` (`check_nesting`'s `own`), `source.rs` (`repeat_errors`' `inside`), `translatable.rs` (`textless`, `spec_of`: by the instance test on the block value), `expand.rs` (`body_nodes` already tests `n.version.is_some()`; `deep` and `expanded` use `is_instance`), `change.rs` (`gate`, `check_new`, `Pin`, `Detach`), `library.rs` (`uses`: only blocks with `version`); `crates/server/src/pages_cli.rs` (`detach_all`'s `find` uses `is_instance`); tests in `crates/core/tests/composition.rs`, `layout.rs`, `page_change.rs`, `crates/core/tests/fixtures/page_ops.json`, `crates/server/tests/cli.rs`.

Tests install a test twin of `hero` with `composition::install(PieceOwner::Base, <a PieceDef built in the test from block_def("hero")'s schema and variants, bodies of one heading>)`. Every test binary that does so says why in a comment: from Task 5 on, the real twins are installed by `karb_module_blocks::install()` anyway, and the test twin is the same (type, version 2) only if equal, so the test helper uses version 2 only before Task 5 and is replaced by the real install in Task 5 Step 4.

- [x] **Step 1: Write the failing tests:**

```rust
// crates/core/tests/composition.rs
#[test] fn a_templated_type_without_a_version_is_its_template() {
    // With a hero twin installed: Page::check of every frozen-or-live pack page passes
    // unchanged (same errors as before: none); a hero with "version": 1 ->
    // ("/doc/sections/0/blocks/0/version", "composition.version"); with "version": 2 ->
    // check_instance (props against the block's schema); with "version": 9 ->
    // composition.version; expanded() of a page whose heroes have no version is the
    // identity; page_fields of such a page are the same as without the twin.
}
#[test] fn the_instance_test_is_the_same_everywhere() {
    // A page holding a template hero (no version) and a twin hero (version 2) inside a
    // stack, and the same pair inside a list repeat of a test piece: check_nesting,
    // repeat_errors (the template hero is allowed inside a repeat, the twin is
    // repeat.inside), untranslatable_blocks, translatable paths, gate (switch off: adding
    // the template is allowed, adding the twin is layout.off), detach (of the template:
    // detach.instance) all give the template one answer and the twin another.
}
// crates/core/tests/page_change.rs
#[test] fn pin_converts_a_template_to_its_twin_and_back() {
    // pin {id, version: 2} on a stored hero: the doc's hero has version 2, props and
    // variant unchanged; pin {id, version: 1}: no "version" key, the doc equals the
    // original value; pin to 3: composition.version; pin of a text: pin.instance; with
    // the switch off: pin 2 -> layout.off at /ops/0, pin back to 1 -> allowed.
}
// crates/core/tests/layout.rs
#[test] fn the_layout_switch_gates_new_twins_only() {
    // switch off: add {type: hero} allowed; add {type: hero, version: 2} -> layout.off;
    // set, style, move, remove, detach and pin-to-1 of a stored twin: allowed.
}
// crates/server/tests/cli.rs
#[tokio::test] async fn detach_all_leaves_template_blocks_alone() {
    // a page with a template hero and a lib piece: detach-all detaches the piece only;
    // the hero is stored as before.
}
```

Shared cases in `page_ops.json` (no new kind; both `"from": "editor"`, because a pin is journalled, not diffed): "pin a stored hero to its version 2" (`[{"op": "pin", "id": "h1", "version": 2}]`, before: a hero without version, after: the same hero with `"version": 2`) and "pin a hero back to its template" (the reverse; after has no `version` key). The kernel installs the twins before the cases (the file's `pieces` list stays for test pieces; twins come from the crate install the helper already calls).

- [x] **Step 2: Run and see them fail.** `cargo test -p karb-core --test composition --test page_change --test layout && cargo test -p karb-server --test cli detach_all`.
- [x] **Step 3: Implement** the interfaces of this task. In `check_new`: `let piece_type = is_piece(&n.type_); let needs = piece_type && !has_template(&n.type_);` then `version.is_some() && !piece_type`, `version.is_none() && needs`, `version == Some(1) && has_template(&n.type_)`, or an unknown version, is `composition.version`. In `Pin`: found; refuse `pin.instance` unless `is_instance(..)` or (`has_template` and `is_piece`); `version == 1 && has_template`: set `None`; else the version must exist; the switch: `Pin` from `None` is checked in `gate` (it is an op that makes a new piece). `library::uses`: `.filter(|b| b.type_ == type_ && b.version.is_some())`.
- [x] **Step 4: Run them and the guards.** `cargo test -p karb-core --test composition --test page_change --test layout --test node --test source --test translatable --test translation --test changeset --test agent_turn && cargo test -p karb-server --test compositions --test cli --test page_snapshots --test language_public --test layout_render`. Expected: pass; every 5c test unchanged (a lib piece has no template, so it is read as before).
- [x] **Step 5: Limit and commit.** `feat(site): an instance is a piece type with a version; a templated type without one is its template (#670)`.

Kernel lines (estimate): about +35 (composition.rs +8, change.rs +15, page.rs +4, library.rs +1, the other call sites about +7 net).

### Task 3: Twins install with the catalogue, checked like every piece

**Files:** Modify `crates/core/src/site/blocks.rs` (`Catalogue.twins`; `install`; `uninstall` calls `composition::remove_base`), `crates/core/src/site/composition.rs` (`install_twins`, `remove_base`; `check_body` skips `check_props_schema` when `p.type_` is a base block type and `p.schema` equals its schema), `crates/modules/blocks/src/lib.rs` (`twins: vec![]` for now), every other `Catalogue { .. }` literal in tests (`grep -rn "Catalogue {" crates --include='*.rs'`); tests in `crates/core/tests/composition.rs`.

- [x] **Step 1: Write the failing tests:**

```rust
#[test] fn a_twin_keeps_its_blocks_variants_and_schema() {
    // install_twins of a hero twin file with only bodies and one extra fixture: the piece
    // hero@2 exists; its schema == block_def("hero").schema; its variant ids are
    // ["centered", "split", "plain"] with the block's labels; its first fixture is the
    // block's; owner Base; installing the same again: Ok and nothing added.
}
#[test] fn a_bad_twin_stops_the_install() {
    // each refused with a message naming "twin <type>@<v>" and the pointer: a body with an
    // unknown type ("/variants/0/body/type", "block.unknown"); version 1; type "faq" with no
    // file? no: type "lib_x" (not a base block); type "header" (a kernel block); variant ids
    // in another order; a missing variant; a body path to an undeclared prop
    // (composition.prop); a body that places itself (composition.cycle).
}
#[test] fn a_twin_is_checked_like_a_page() {
    // a twin whose body holds a raw style ({"pad": "13px"}) and one whose heading level is 9:
    // refused with the codes a page gets, at the body pointer.
}
#[test] fn uninstall_removes_the_twins() { /* uninstall(): is_piece("hero") false; install again: true */ }
```

- [x] **Step 2: Run and see them fail.** `cargo test -p karb-core --test composition`.
- [x] **Step 3: Implement.** `install_twins` builds each `PieceDef` with `region: Page`, takes `schema`, `label`, `hint`, `description` (the block's, plus "Version 2 is built from layout primitives: same props, a look that can be rearranged.") and each variant's `label`, `hint`, `description` from the block, prepends the block's fixture to the file's fixtures, then for the batch: `check_cycles(p, &batch)`, then `check_body(p)`; any error fails with every error named; then `install(PieceOwner::Base, p)`. The install is inside `blocks::install` after the table guard is dropped (`check_body` reads the table through `Page::check`).
- [x] **Step 4: Run them and the guards.** `cargo test -p karb-core --test composition --test catalogue --test sdk_boundary --test node --test layout && cargo test -p karb-module-blocks && cargo test -p karb-server --test catalogue_snapshots`. Expected: pass; `modules_use_only_the_sdk` unchanged (the crate only fills a field of `sdk::catalogue::Catalogue`).
- [x] **Step 5: Limit and commit.** `feat(catalogue): the base catalogue installs twins, checked like every piece; a bad one stops boot (#670)`.

Kernel lines (estimate): about +55 (composition.rs `install_twins` +40 and the P7 skip +3, `remove_base` +5; blocks.rs +7).

### Task 4: Paths: optional keys, list items behind `$ref`

**Files:** Modify `crates/core/src/site/expand.rs` (`fill` gets the node's type; a top-level key not in its type's `required` is removed when its path is empty), `crates/core/src/site/composition.rs` (`body_errors`' item fields: follow a local `"$ref": "#/$defs/<Name>"` of the list's `items` once; the same helper for `worst` if it reads items); tests in `composition.rs`.

- [x] **Step 1: Write the failing tests:**

```rust
#[test] fn an_empty_optional_path_drops_the_key_not_the_node() {
    // a test piece with a list prop of {title, href?}; the item template is a heading
    // {text: {{item.title}}, href: {{item.href}}}: an item without href expands to a heading
    // with text and no "href" key; with href: the key is set.
}
#[test] fn an_empty_required_path_still_drops_the_node() {
    // heading text {{item.title}} empty -> the heading is left out (5c's
    // a_node_whose_path_is_empty_renders_nothing still passes).
}
#[test] fn an_item_path_follows_a_ref() {
    // a piece whose schema is block_def("cards").schema (items: {"$ref": "#/$defs/CardItem"})
    // with a body grid each {{props.items}} holding heading {{item.title}}: check_body has no
    // repeat.field; {{item.nope}} -> repeat.field.
}
```

- [x] **Step 2: Run and see them fail.** **Step 3: Implement.** The required list is read from `blocks::block_def(type)` or `module_block(type)` (`schema["required"]`); a piece type inside a body uses its piece schema. **Step 4: Run** `cargo test -p karb-core --test composition --test page_change && cargo test -p karb-server --test compositions`. Expected: pass; every 5c test unchanged.
- [x] **Step 5: Limit and commit.** `feat(site): an empty path on an optional prop drops the prop, not the node; list items behind a ref (#670)`.

Kernel lines (estimate): about +20 (expand.rs +14, composition.rs +6).

### Task 5: The eight twins, as data

**Files:** Create `crates/modules/blocks/src/pieces/{hero,cards,image_text,services,team,testimonials,actions,before_after}.json` (each as "The eight twins" table says, with a minimal and, where the block has optional parts, a full fixture); modify `crates/modules/blocks/src/lib.rs` (`twins: PIECES.iter().map(|s| serde_json::from_str(s).expect("twin parses")).collect()`, with `const PIECES: [&str; 8] = [include_str!("pieces/hero.json"), ..]`); replace Task 2's test twin helper by the real install.

- [x] **Step 1: Write the files**, one per block. Body ids short (`panel`, `title`, `sub`, `cta`, `img`, `list`, `card`), so expanded ids stay well under 84 characters.
- [x] **Step 2: Boot and the checks.** `cargo test -p karb-module-blocks && cargo test -p karb-core --test composition --test catalogue` (the install panics with the first bad twin's pointer and code; fix the data, never the checks). Count the nodes of each twin's worst case (the largest list at its `maxItems`: `services` 30 items) against 400 in the commit message.
- [x] **Step 3: Run the guards.** `cargo test -p karb-core && cargo test -p karb-server --test page_snapshots --test language_public --test catalogue_snapshots --test layout_render --test compositions --test node_style --test scale_snapshots --test binding_snapshots`. Expected: pass; no golden touched (no stored page carries a version).
- [x] **Step 4: Commit.** `feat(blocks): version 2 of hero, cards, image and text, services, team, testimonials, actions and before and after, built from layout primitives (#670)`. Kernel lines: 0.

### Task 6: Same content: the twins test

**Files:** Create `crates/server/tests/twins.rs` (`#![cfg(all(feature = "leads", feature = "appointments"))]`, boots like `layout_render.rs`; one page per check through `page.create` with the switch on).

The content reducer (in the test file; no new dependency): from an HTML fragment, in document order, the list of `Text(run)` (text between tags, whitespace collapsed, empty runs dropped, nothing inside `<svg>` or an element with `aria-hidden="true"`), `Link(href)`, `Image(src, alt)`, `Heading(level)`. A fragment is the element with the template block's id (`t-<n>`) or the twin's body root (`w-<n>-<root body id>`), up to its matching end tag (count nesting of that tag name).

`KNOWN_DIFFERENCES: &[(&str, &str, &str, fn(&mut Vec<Item>))]`: (type, variant, reason, the adjustment applied to the template's list): `testimonials` any: drop the «، » run's leading separator; `image_text` image-end: move the `Image` after the text runs; nothing else. A difference not in the table fails the test.

- [x] **Step 1: Write the tests:**

```rust
#[tokio::test] async fn every_twin_keeps_its_props_schema() {
    // for each of the eight: piece(t, 2).schema == block_def(t).schema; variant ids equal;
    // fixtures[0] == the block's fixture.
}
#[tokio::test] async fn every_twin_shows_the_same_content() {
    // for each twin, each variant, each fixture: a page with the template block t-<n> and
    // the twin w-<n> (version 2, same props, same variant); GET it; reduce both fragments;
    // equal after KNOWN_DIFFERENCES. Prints the pair on failure.
}
#[tokio::test] async fn a_stored_block_without_a_version_renders_its_template() {
    // every frozen-or-live pack page (Task 12 points it at the frozen copies) renders with
    // twins installed exactly as packs.txt says (same hashes); a hero without version has
    // class "block hero".
}
#[tokio::test] async fn pinning_a_block_to_its_twin_and_back_is_lossless() {
    // a page from the dental pack's home; page.change pin 2 on its hero and cards, then pin 1:
    // the stored doc is byte for byte the first one, the HTML identical, two revisions.
}
#[tokio::test] async fn a_twin_of_a_missing_version_renders_its_template() {
    // a hero stored with "version": 9 by SQL: renders the template (P19 for twins), 200.
}
#[tokio::test] async fn a_pinned_twin_keeps_its_translation_paths() {
    // page_fields of a page before and after pin 2: the same paths and values; /en/<slug>
    // shows the translated title in the twin.
}
#[tokio::test] async fn no_twin_reads_a_source() { /* no node of any twin body has bind.from; no form, booking or posts */ }
```

- [x] **Step 2: Run.** `cargo test -p karb-server --test twins`. A failure in `every_twin_shows_the_same_content` is a data bug in Task 5's files, or a new known difference: add a row only if no text, link or image is lost, and say so in the pull request.
- [x] **Step 3: Commit.** `test(site): every twin shows its template's content; a stored block keeps its template (#670)`.

### Task 7: The shipped-pieces route, `karb pages untwin`

**Files:** Modify `crates/server/src/api/compositions.rs` (`.route("/compositions/shipped", get(shipped))`; `page:read`; `composition::latest_each()` filtered by `has_template`), `crates/server/src/pages_cli.rs` (`untwin(state, dry_run)` in the shape of `detach_all`: per page, one `page.change` of `pin {id, version: 1}` for every block where `is_instance` and `has_template`; prints `page <slug>: untwinned <n>` and "dry run: nothing written"), `crates/server/src/main.rs` (`PagesCommand::Untwin { config, dry_run }`); tests in `twins.rs` and `cli.rs`.

- [x] **Step 1: Write the failing tests:** `the_shipped_route_lists_the_twins` (eight entries, each version 2, variants as the block's; 401 without a session; a lib piece is not listed); `untwin_puts_every_twin_back_to_its_template` (a page with two twins, one inside a stack: after untwin the stored doc has no `version` and the HTML equals a page that never had twins); `untwin_dry_run_writes_nothing`.
- [x] **Step 2: Run and see them fail.** **Step 3: Implement.** **Step 4: Run** `cargo test -p karb-server --test twins --test cli --test h0_safety`. Expected: pass; `compositions_add_no_public_route` unchanged (the route sits under `/v1/`, behind a session).
- [x] **Step 5: Commit.** `feat(server): the shipped twins for the editor; karb pages untwin to back twins out (#670)`. Server lines (estimate): about +70.

### Task 8: The assistant

**Files:** Modify `crates/core/src/site/change.rs` (`ops_schema`: a twin's entry is `{type, version, twin: true, variants}`), `crates/core/src/agent/turn.rs` (one sentence after the pieces sentence); tests in `crates/core/tests/agent_turn.rs`.

The sentence: "Some blocks also have a version 2 built from layout primitives with the same props (x-compositions entries with twin: true): add one with version 2, or convert a stored block with pin {id, version: 2}; pin {id, version: 1} puts it back to its template. Never convert a block the owner did not ask about."

- [x] **Step 1: Write the failing tests:** `the_assistant_sees_the_twins` (the `page__change` tool's `ops` schema has eight `twin: true` entries without `schema`); `the_assistant_converts_a_hero_through_a_changeset` (switch on; the fake model calls `page__change` with `pin {id: <hero>, version: 2}`: one changeset whose preview of that page shows the twin; nothing written before approval; with the switch off: `layout.off` at the op).
- [x] **Step 2: Run and see them fail.** **Step 3: Implement.** **Step 4: Run** `cargo test -p karb-core --test agent_turn --test definition && cargo test -p karb-server --test agent_api --test changesets_api`. Expected: pass; `the_assistant_and_the_editor_offer_the_same_ops` unchanged (twelve kinds).
- [x] **Step 5: Limit and commit.** `feat(agent): the assistant can place and convert twins through changesets (#670)`.

Kernel lines (estimate): about +10 (change.rs +6, turn.rs +4).

### Task 9: The editor: twins in the picker, convert and back

**Files:** Modify `web/dashboard/src/lib/api/compositions.ts` (`Shipped`, `listShipped`), `widgets/pieces.ts` (`twinDefs`), `pageOps.ts` (`pinDoc`, `replay` with `templated`), `widgets/outline.ts` (`OutlineCx.twins: BlockDef[]`), `widgets/Blocks.svelte` (reads `listShipped()` with the switch on or when the page holds a twin; with the switch on the picker's entry of a twinned type places `instanceOf(twin)`; `cx.pieces` gains the twin defs so a twin's card finds its def), `widgets/BlockCard.svelte` (on a block without version whose type has a twin, switch on: «نسخهٔ چیدمانی» journals `pin` to the twin's version; on a twin: «بازگشت به قالب» journals `pin` to 1; both shown in the page preview before save, saved with the page), the page route's `replay` call passes `templated` (from `cx.defs`), `messages/ui.ts`, `messages/en/ui.ts`; tests `pageOps.test.ts`, `widgets/pieces.test.ts`, `widgets/Outline.test.ts`.

Words: «نسخهٔ چیدمانی» / "Layout version"; hint «همان محتوا، با چیدمانی که می‌توانید تغییرش دهید. پیش از ذخیره در پیش‌نمایش ببینید.» / "The same content, in a layout you can change. Check the preview before saving."; «بازگشت به قالب» / "Back to the template".

- [x] **Step 1: Write the failing tests:** `twinDefs takes the block's schema and variants`; the two shared cases through `replay` with `templated = (t) => t === 'hero'` (the existing editor-case test, one line); `convert a block to its twin and back` (Outline: switch on, a hero card shows «نسخهٔ چیدمانی»; pressing it journals `{op: 'pin', id, version: 2}` and the card's title shows the version; «بازگشت به قالب» journals version 1 and the block has no `version`); `with the builder off no convert is offered`. `Blocks.test.ts` and every existing `Outline.test.ts` case pass unchanged.
- [x] **Step 2: Run and see them fail.** `pnpm -C web/dashboard exec vitest run src/lib/pageOps.test.ts src/lib/widgets/pieces.test.ts src/lib/widgets/Outline.test.ts`.
- [x] **Step 3: Implement.** **Step 4: Run** `pnpm -C web/dashboard exec vitest run && pnpm -C web/dashboard check && pnpm -C web/dashboard lint && pnpm -C web/dashboard lint:styles`.
- [x] **Step 5: Commit.** `feat(dashboard): place twins with the page builder on; convert a block and back, seen in the preview first (#670)`.

### Task 10: The e2e

**Files:** Create `web/dashboard/e2e-site/twins.spec.ts` (in the shape of `pieces.spec.ts`: log in, switch on, create a page `twins` through `/v1/entities/page` holding, per twin variant, a section with the template block and the twin side by side in a `grid` of two columns, fixtures from the shipped list); modify `web/dashboard/e2e/content.spec.ts` (`page editor: converting a hero sends one pin`: the mock answers `/v1/compositions/shipped` and `/v1/settings/layout`; press «فرم», then «نسخهٔ چیدمانی» on the hero, save; the body sent to `page.change` carries `{op: 'pin', id: <hero>, version: 2}` and nothing else for that block).

- [x] **Step 1: Write the tests.** `twins.spec.ts`: for the three brands × light and dark × 360 and 1280: no horizontal scroll, axe clean, no request to another host, `dir` is `rtl`; screenshots only for the brand `karbaft` (light and dark × 360 and 1280: four new baselines, `toHaveScreenshot('twins-<mode>-<width>.png', { fullPage: true })`).
- [x] **Step 2: Run under the lock, first to write the new baselines only.** `until mkdir ~/.local/share/karbaft-ops/e2e.lock 2>/dev/null; do sleep 20; done; trap 'rmdir ~/.local/share/karbaft-ops/e2e.lock' EXIT; bash /Users/bm/svelte-rust-stack/.worktrees/ui-stage5d-pieces/web/dashboard/scripts/e2e-site-docker.sh twins.spec.ts --update-snapshots; rmdir ~/.local/share/karbaft-ops/e2e.lock`. **Open all four PNGs and look**: each twin beside its template, same text, no overflow at 360, the motif of the brand's look on cards and the hero; write in the pull request what you saw and every visible difference beyond the known ones.
- [x] **Step 3: Run everything without `--update-snapshots`, under the lock:** `bash .../e2e-site-docker.sh` (all site specs: expected pass, only the four new baselines exist, `git status` shows no other PNG changed) and `bash .../e2e-docker.sh e2e/content.spec.ts e2e/catalog.spec.ts e2e/settings.spec.ts`.
- [x] **Step 4: Commit.** `test(site): each twin beside its template in right-to-left at 360 and 1280 (#670)`.

### Task 11: Records, the limit, the draft pull request

**Files:** Create `docs/adr/0040-twins-and-packs-on-pieces.md` (the next free number: `ls docs/adr` here, on `origin/dev`, and `git ls-tree -r --name-only origin/<branch> -- docs/adr` for each `origin/feat/ui-*`; 0039 is the last on this base); modify `docs/adr/README.md`, `KERNEL.md`, `crates/core/tests/architecture.rs`.

- [x] **Step 1: The ADR.** Decision: a twin is version 2 of a block, a piece of the base catalogue with the block's own props (L10, V2 to V5); an instance is a piece type with a version, a templated type without one is its template (V3); stored blocks keep their template for good and move only by a pin the owner sees first (L11, V10, V11); same content proved by a test, looks by screenshots (V20); the leaf, the box variants and the heading link (V7 to V9); the optional-key rule (V6); back-out by `karb pages untwin` (V18). Rule written: "No upgrade of a pack, a module or the platform changes a page a visitor sees, except a fix to a template version 1 under FD-18's fix rule" (index safety point 4) now covers twins.
- [x] **Step 2: Ledger.** `KERNEL.md`: the Composition row's consumers gain "the base catalogue's twins" (its second consumer after the site library); the Node row says "an instance is a piece type with `version`".
- [x] **Step 3: The limit.** Count A; `CORE_LINE_BUDGET` = L + (A − B), both counts in the comment. `cargo test -p karb-core --test architecture`.
- [x] **Step 4: The Dockerfile rule.** `git diff origin/feat/ui-compositions-edit -- crates | grep -n 'include_str!\|include_bytes!'`: the eight `pieces/*.json`, all inside `crates/`; say so.
- [x] **Step 5: The whole set once.** `cargo fmt --all --check`; `cargo clippy --all-targets --locked -- -D warnings`; `cargo clippy -p karb-server --all-targets --locked --no-default-features -- -D warnings`; `cargo clippy --workspace --all-targets --locked --features cad -- -D warnings`; `cargo test -p karb-core --locked && cargo test -p karb-module-blocks --locked && cargo test -p karb-server --locked --no-fail-fast`; `pnpm -C web/dashboard check && pnpm -C web/dashboard test && pnpm -C web/dashboard lint:styles`; both Docker e2e suites under the lock, no `--update-snapshots`.
- [x] **Step 6: Push and open the draft.** `git push -u origin feat/ui-pieces`; `gh pr create --draft --base feat/ui-compositions-edit --head feat/ui-pieces --title "feat(site): version 2 of eight blocks, built from layout primitives (UI primitives stage 5d-1) (#670)" --body-file <file under .claude-drafts/>`. The body follows `.github/pull_request_template.md`: what and why (the founder's "every site looks the same": the shipped blocks become data he can rearrange; L10, L11; V1 to V14, V18, V20, V21), `Part of #670`, the box (engine and dashboard), how it was checked (each run and its result; B, A, L; no rendering golden refreshed; the named refreshes with their diffs; the four new screenshots and what was seen; Task 0's differences; the Dockerfile grep), that it stacks on #712 (5c-2, using pieces) and below it, and waits for the `core-change` label and U12. Report the number with a description in parentheses.

---

## Part 5d-2: packs on pieces (branch `feat/ui-pieces-packs`)

### Task 12: Freeze today's packs first, and point "today's data" at them

**Files:** Create `crates/server/tests/fixtures/packs-before-stage5/<pack>/pack.json` for the eight (`cp`, byte for byte; a `README` line in `page_snapshots.rs`'s module comment says they are never edited); modify `crates/server/tests/page_snapshots.rs` (`pack_dirs()` reads the frozen directory; a second helper `live_pack_dirs()` for Task 13), `crates/core/tests/composition.rs` (`expanded_is_the_identity_without_pieces`), `layout.rs` (`pack_pages`), `node.rs` (`pack_pages`), `page_change.rs` (`a_props_change_stores_the_page_exactly_as_before`), `crates/server/tests/layout_render.rs` (`two_sites_with_the_same_content_and_different_layouts_differ`), `web/dashboard/e2e-site/serve.mjs` (reads `crates/server/tests/fixtures/packs-before-stage5/professional/pack.json`; its comment says why: the brand baselines compare brands, not a pack's design).

- [x] **Step 1: Worktree.** `/Users/bm/svelte-rust-stack/.worktrees/ui-stage5d-packs` on `feat/ui-pieces-packs` from `origin/feat/ui-pieces`; identity files; `lanes.tsv`. Record B2 (expected unchanged through 5d-2).
- [x] **Step 2: Copy and point.** `for p in dental engineering handicrafts law-office mobile-shop professional restaurant salon; do mkdir -p crates/server/tests/fixtures/packs-before-stage5/$p && cp packs/$p/pack.json crates/server/tests/fixtures/packs-before-stage5/$p/; done` (packs that carry a `media/` directory: copy it too; `ls packs/*` showed only `pack.json` on this base). Change the helpers.
- [x] **Step 3: Prove the move changes nothing.** `cmp` each copy with `packs/<p>/pack.json`; `cargo test -p karb-server --test page_snapshots --test layout_render && cargo test -p karb-core --test composition --test layout --test node --test page_change`. Expected: pass with `packs.txt` and `pack_fields.txt` untouched.
- [x] **Step 4: Commit.** `test(packs): freeze today's eight packs as fixtures before they change (#670)`. This commit comes before any pack edit; the pull request says so.

### Task 13: The eight packs at version 2, on twins and containers

**Files:** Modify `packs/{dental,engineering,handicrafts,law-office,mobile-shop,professional,restaurant,salon}/pack.json`: `"version": 2`; `"layout": true`; every `hero`, `cards`, `services` (and any of the other five twinned types a pack uses) gains `"version": 2`, same id, variant and props; blocks are wrapped in `stack`, `grid` and `box` containers with steps, at most one container level around a twin (depth stays within 8 after expansion); `text`, `faq`, `form`, `booking` stay templates; no page, block id, text, prop, post, seed row or module changes; the theme choices of PR #662 (each industry pack's own look, merged) stay. Modify `crates/server/tests/page_snapshots.rs` (three tests on the live packs); create `crates/server/tests/fixtures/golden/packs_v2.txt`.

What each pack's home arranges (the builder may change steps while looking at Task 15's screenshots, not the content): the hero twin's variant as version 1 had it; the services or cards beside a short text in a `grid` with `tracks: start_wide` from the tablet screen; the contact form and its text in a `box` (`surface: muted`); one pack per look family uses a `box` with `height: half` around its hero (dental, salon) so two packs never share a skeleton. The other pages keep their order, with the twins in place of the eight types.

- [x] **Step 1: Write the tests** in `page_snapshots.rs`:

```rust
#[tokio::test] async fn every_pack_v2_page_renders_stable() {
    // as every_pack_page_renders_unchanged, on packs/ (live): status and sha256 per page into
    // packs_v2.txt (new golden; the booking pages skipped as UNSTABLE says).
}
#[tokio::test] async fn pack_v2_keeps_every_translatable_path_of_v1() {
    // page_fields of every live pack page equals the frozen pack_fields.txt lines for the
    // same (pack, slug), path and value: same ids, same text.
}
#[tokio::test] async fn every_pack_v2_page_shows_the_v1_content() {
    // for each (pack, slug): the content reducer of twins.rs (moved to a shared test module,
    // crates/server/tests/common/content.rs) over <main> of the v1 and v2 renders: equal
    // after KNOWN_DIFFERENCES.
}
```

- [x] **Step 2: Run and see the first fail** (no golden yet) and the other two fail before the packs change only if a helper is wrong.
- [x] **Step 3: Edit the eight packs.** Then `UPDATE_GOLDEN=1 cargo test -p karb-server --test page_snapshots every_pack_v2_page_renders_stable` once; then without it: `cargo test -p karb-server --test page_snapshots` (all six). Expected: pass; `packs.txt` and `pack_fields.txt` untouched.
- [x] **Step 4: Commit.** `content(packs): the eight industry packs at version 2, on twins and containers, same content (#670)`.

### Task 14: Applying version 2, and every test that applies a pack

**Files:** Modify `crates/server/tests/demo_packs.rs` (`pack_v2_applied_on_a_v1_site_changes_no_page`), `crates/server/tests/cli.rs` (`pack_v2_dry_run_on_a_v1_site_lists_only_the_switch`).

- [x] **Step 1: Write the tests:**

```rust
#[tokio::test] async fn pack_v2_applied_on_a_v1_site_changes_no_page() {
    // for each pack: apply the frozen v1, record every site_page row (id, version, data) and
    // each page's HTML; apply the live v2: every row byte for byte the same, every page's HTML
    // the same; the changes are pages "kept" and, where never saved, layout "added"; no
    // composition row.
}
// cli.rs
#[tokio::test] async fn pack_v2_dry_run_on_a_v1_site_lists_only_the_switch() {
    // karb pack apply --dry-run of the live dental pack on a site that applied the frozen v1:
    // "+ layout" and no "+ page", "+ piece"; nothing written.
}
```

- [x] **Step 2: Run them and every test that applies a pack.** `cargo test -p karb-server --test demo_packs --test cli --test onboarding --test booking_flow --test fleet_jobs --test kernel_invariants --test pack_targets --test pack_vars --test s1_exit --test s2_exit --test compositions --test layout_render`. Expected: pass. A test that asserts the professional home's markup (not its content) and now fails is changed to read the frozen copy, named in the commit with the reason; a test that asserts content must pass as it is (content did not change).
- [x] **Step 3: Commit.** `test(packs): version 2 on a site that applied version 1 changes no page (#670)`.

### Task 15: The version 2 pack homes in right-to-left at 360 px

**Files:** Create `web/dashboard/e2e-site/packs-v2.spec.ts`: on the `karbaft` brand's site, with the switch on, create one page per pack (`v2-<pack>`, published false, previewed through the editor's preview route or published under a test slug) from `packs/<pack>/pack.json`'s `home` doc (a `media/` reference, if any, replaced by `/static/samples/room.svg` in the spec, said in a comment).

- [x] **Step 1: Write the test.** Each page at light and dark × 360 and 1280: no horizontal scroll, axe clean, no request to another host; screenshots at light 1280 and light 360 (16 new baselines).
- [x] **Step 2: Write the baselines under the lock** (`... e2e-site-docker.sh packs-v2.spec.ts --update-snapshots ...`), **open all 16 and look**: the content of each pack's home, no overflow, the arrangement differs from pack to pack. Write what you saw in the pull request. Note: these pages show every pack in the `karbaft` brand's theme, not the pack's own look; the pack's own look is the founder's review page in 5e.
- [x] **Step 3: Run every site spec without `--update-snapshots`**: only the 16 new baselines and Task 10's four exist; `git status` shows no other PNG changed (the brand baselines read the frozen professional pack since Task 12).
- [x] **Step 4: Commit.** `test(site): every version 2 pack home in right-to-left at 360 and 1280 (#670)`.

### Task 16: Records and the draft pull request

- [x] **Step 1: The ADR 0040 gains a section** "Packs on pieces (part 5d-2)": V15 to V17, V19, the frozen copies.
- [x] **Step 2: The limit.** `find crates/core/src -name '*.rs' | xargs cat | wc -l` equals A of Task 11 (no kernel line in 5d-2); `git diff --name-only origin/feat/ui-pieces -- crates/core/src crates/core/migrations crates/core/Cargo.toml` is empty: say so (no `core-change` label needed).
- [x] **Step 3: The Dockerfile rule** grep, as Task 11 Step 4: nothing new outside `crates/`, `themes/`, `packs/`.
- [x] **Step 4: The whole set once**, as Task 11 Step 5.
- [x] **Step 5: Push and open the draft** with `--base feat/ui-pieces --head feat/ui-pieces-packs`, title `content(packs): the eight industry packs on pieces, version 2 (UI primitives stage 5d-2) (#670)`; the body: what and why (L12, V15 to V17, V19), `Part of #670`, the box (customer space: what a new site gets), how it was checked (the frozen copies first and the proof that `packs.txt` and `pack_fields.txt` did not move; `packs_v2.txt` new; the 16 screenshots and what was seen), that it is not a kernel pull request.

---

## Back-out

- **5d-2:** revert. Sites that applied a version 2 pack keep their pages (manifests seed); their twins keep rendering under 5d-1.
- **5d-1:** on each site whose pages hold twins, `karb pages untwin --config <cfg> --dry-run`, then without `--dry-run` (every twin goes back to its template, one revision per page; the pages render their templates); then revert. Without untwin, a 5c binary renders each twin as its template (`render_block` ignores `version`), but refuses to save that page through the editor (`composition.version` on a block that is not a piece). The `paragraph` leaf and the box and heading changes leave with the revert: run untwin first so no stored page holds a `paragraph` from a twin (twins are expanded at render, so stored pages never hold one; a `paragraph` an owner placed directly is skipped by a 5c binary at render with a warning and refused on save: `karb pages flatten` does not remove leaves, so remove such paragraphs or keep 5d-1).

## The kernel line estimate

Measured so far against estimates: stage 1 +341 (190), stage 2 +830 (240), part 3a +276 (80), 3b +624, 4a +490, 4b +331, 5a −516, 5b-1 +391 (545), 5b-2 +167 (185), 5c-1 +1,767 (990), 5c-2 +165 (155). Lines in `crates/core/src` only.

| Task | Kernel lines (estimate) | Where |
|---|---|---|
| 1 Leaf and variants | 0 | crate, theme, server `style.rs` +3 |
| 2 Instances carry a version | +35 | composition.rs, change.rs, page.rs, library.rs, five call sites |
| 3 Twins install | +55 | composition.rs `install_twins`, `remove_base`, the P7 skip; blocks.rs |
| 4 Optional keys, `$ref` items | +20 | expand.rs, composition.rs |
| 5, 6, 7 Data, content test, route, untwin | 0 | crate data; server about +70 |
| 8 Assistant | +10 | change.rs, turn.rs |
| **5d-1** | **about +120** (expect +90 to +220) | The index estimated 0 to +50 |
| **5d-2** | **0** | data and tests |

**What 5d adds to the kernel, and why it cannot live elsewhere.** (1) The instance test (Task 2): `Page::check`, `check_new`, the gate, `Pin`, the translation walk, the expansion and the nesting check are the kernel's own rules, and each one asks "is this node a piece instance?"; until 5d no type was both a template and a piece, so the question was `is_piece(type)`; a twin makes the answer depend on `version`, and only the kernel can change its own checks. (2) The twin install (Task 3): pieces are checked by `check_body` and kept in the kernel's process-wide registry because `Page::check` is a static function that must see them (ADR 0020); the crate can only hand data to `sdk::catalogue::install`. (3) The optional-key rule and `$ref` items (Task 4): expansion and its checks are the kernel's, run at save and at render. (4) One `x-compositions` shape and one sentence (Task 8). The bodies, the new leaf, the variants, the route, the back-out tool, the editor and the packs live outside the kernel. If the founder takes V2 (b), about 45 lines fewer; V6 (b) about 15 fewer but cards lose their link text; V13 (b) about 4 fewer.

## What is not hidden

- The twins are not byte-identical to the templates and never will be without HTML in data (L11). They show the same content (tested) and the visible differences listed in the twins table; the founder judges the look from the screenshots of Tasks 10 and 15.
- The kernel grows by about 120 lines, not the index's 0 to +50: the 5c code reads every node of a piece type as an instance, P7 refuses today's block schemas, and today's schemas put list items behind `$ref` (each found in the code, below).
- A twin loses the whole-card link of PR #664 (linked cards): only the title links (V9); the list variant of `cards` loses its automatic numbers; buttons lose their icons; the hero loses the button's arrow; testimonials lose the quote icon and `blockquote` markup.
- A link to a block's id (`/page#<id>`) points at the template's root; a twin's root id is `<id>-<body root id>` (P6), so such an anchor stops matching after a convert. Section anchors (`anchor`) are unaffected.
- A stored block whose text is longer than a twin leaf allows cannot be converted (V21); the pin is refused, the template stays.
- Seeding the switch on a site that applied version 1 changes what the editor offers there, not any page (V19).
- `packs-v2.spec.ts` shows every pack in one brand's theme; each pack's own look is shown in 5e's review page.
- Version 2 packs ship no library pieces (V15); the first pack that does is 5e's houshkar pack.
- The registries are process-wide; the twins are installed in every test process that installs the catalogue (75 kernel test call sites), so `is_piece("hero")` is true in every such test from Task 5 on.

## Where the index, the RFC and the code disagreed (the code wins)

1. **"Interfaces. No new kernel type ... about 0 to +50" (index, 5d).** `crates/core/src/site/page.rs: check_doc` sends every block whose type `is_piece` to `check_instance`, which requires a `version`; `change.rs: check_new` refuses a piece type without one; `translatable.rs: spec_of` and `textless`, `node.rs: check_nesting`, `source.rs: repeat_errors`, `expand.rs: expanded`, `library.rs: uses` and `pages_cli.rs: detach_all` all ask `is_piece(type)`. Installing `hero@2` without Task 2 would fail every stored page with a hero and drop its translations. About +120 lines (Task 2 to 4, 8).
2. **"Version 2 that is a composition with the same props schema" (index L10)** against **P7** (`composition.rs: check_props_schema`): today's block schemas give optional fields `"type": ["string", "null"]` (read in `crates/core/tests/fixtures/schemas.json`, hero), which P7 refuses, and some strings have no `maxLength` (`hero.subtitle`, `cards` item `body`). V5 skips P7 for twins only.
3. **List items behind `$ref`:** `cards.items` is `{"$ref": "#/$defs/CardItem"}` (and `actions.buttons`, every list of today's blocks); `composition.rs: body_errors` reads `prop(list)["items"]["properties"]`, which is empty there, so every `{{item.<field>}}` would be `repeat.field`. Task 4.
4. **P8 (5c) drops a node when any of its paths is empty**, so a title that is a link only when `href` is set (`cards.html`) cannot be written. V6 changes the rule for optional keys; 5c is not merged.
5. **The index's layout template paths** `themes/default/layout/<type>.html`: the code has them in `themes/default/blocks/` (`stack.html`, `grid.html`, `box.html`, `heading.html`, `button.html`, `divider.html`), as `check_base_block` requires (`blocks/`).
6. **"5c lists library pieces only" in `x-compositions` (the brief):** `change.rs: ops_schema` lists `composition::latest_each()`, every registry entry; in 5c only library rows were in it. With twins as `PieceOwner::Base` they would appear with full schemas; V13 lists them compactly.
7. **The RFC §5.7 says "today's variants become compositions at version 1";** the index (L11) and the code make version 1 the template (a block without `version`) and the piece version 2 (V3).
8. **L6 "a built-in block's composition version keeps kind `block`":** `PieceDef::definition()` always says `Kind::Composition`; nothing in 5d reads a twin's Definition kind (the routes and `x-compositions` build their own JSON), so it is left as it is.
9. **The editor reads pieces only from the library** (`api/compositions.ts: listPieces` over `GET /v1/entities/composition`); twins are not rows, so the index's "the editor offers version 2" needs V14's route.
10. **"`page_snapshots.rs` reads the frozen copies" (index)** is one of seven readers of `packs/` as "today's data": `crates/core/tests/composition.rs: expanded_is_the_identity_without_pieces`, `layout.rs: pack_pages`, `node.rs: pack_pages`, `page_change.rs: a_props_change_stores_the_page_exactly_as_before`, `crates/server/tests/layout_render.rs: two_sites_with_the_same_content_and_different_layouts_differ`, and `web/dashboard/e2e-site/serve.mjs` (V16).
11. **Screenshots:** `serve.mjs` builds every brand's site from `packs/professional/pack.json`, so `two-brands.spec.ts` (24) and `type-pairs.spec.ts` (4) would change with professional version 2; the index's twins e2e did not say which baselines must not change (V17).
12. **The order with PR #662 (each industry pack's own look)** is settled: it is on `dev` (`d79e0e9e`), and the packs on this base already carry their looks, densities and variants; 5d keeps them.
13. **The index's `crates/server/tests/cli.rs: pack_dry_run_lists_new_pieces`** already exists from 5c (Task 8 there). 5d's version is `pack_v2_dry_run_on_a_v1_site_lists_only_the_switch`.
14. **A `box` `href` for linked cards (index open point):** taken as a `heading` and `paragraph` `href` instead (V9).
15. **Pack `compositions` in the version 2 packs (index L12):** library rows are written through `library.rs: Composition::on_created`, which refuses with `layout.off` when the switch is off, so a pack with pieces would fail on a site whose owner turned it off; the version 2 packs ship none (V15). `pack.json`'s `compositions` and `layout` already exist since 5c (`crates/server/src/pack.rs: Pack`).
16. **L4's six primitives:** twins need plain text, and the only text leaf is Markdown (`text`); V7 adds `paragraph`. The 5b sketch gave `button` an `icon`; `ButtonProps` has none (`layout_props.rs`), so twins' buttons have no icon.
17. **`pack.version`** is read only by the parser and an error message (`pack.rs`); the bump to 2 is a label for people, not a switch in code.
18. **Index safety point 1** ("installed by a module or the base catalogue, `sdk::catalogue::install`, boot fails"): the base catalogue path is built here (Task 3); module pieces still have no consumer and wait.
19. **The standing rule** "No kernel change in this run" (`.claude-drafts/briefs/2026-12-20-opus-ui-brief.md`, rules for every agent) against the approved program: 5d-1 is a kernel pull request behind the `core-change` label, as stages 1 to 5c were; 5d-2 is not.
20. **The 5c pull request bodies** (`pr-ui-stage5c1-body.md`, `pr-ui-stage5c2-body.md`) carry no separate notes for 5d; what matters for it is in their differences: `expand::expand` returns a list; tests isolate the registry with a module owner and a mutex; `x-compositions` appears only when the site has a piece (true for every site once twins install; Task 8); P19 "a missing version renders nothing or its template" holds for twins because `render_block` finds the template.
21. **The Dockerfile on this base** has no `COPY design ./design`, which `dev` gained in #708 (the Dockerfile fix); 5d adds nothing outside `crates/`, `themes/`, `packs/`.

## How this plan was checked

Read on `feat/ui-compositions-edit` (`/Users/bm/svelte-rust-stack/.worktrees/ui-stage5c-edit`, `b39e4a98`), reading and `grep` only, nothing compiled: `crates/modules/blocks/src/lib.rs` (all: `GROUPS`, `catalogue()`, `install()`), `layout.rs` (all: six entries, `container`, `one`), `layout_props.rs` (all: `HREF`, `SITE_PATH`, `NoProps`, `BoxProps`, `HeadingProps`, `ButtonProps` without `icon`), `props.rs` (every props struct of the eight blocks and `IMG`), `fixtures.json` (keys), `Cargo.toml`; `crates/core/src/site/blocks.rs` (all: `BlockDef`, `Accepts`, `Layout`, `Catalogue`, `TABLE`, `KERNEL_TYPES` five, `check_base_block`, `install`, `install_into`, `uninstall`, `block_def`, `block_errors`, `missing_alt`); `composition.rs` (all: `PieceDef`, `PieceOwner { Library, Module, Base }`, `install`, `piece`, `latest_each`, `is_piece`, `with_drafts`, `translatable_of`, `check_props_schema`, `body_errors`, `worst`, `check_body`, `check_cycles`, `check_instance`, `check_page`); `expand.rs` (all: `fill`, `body_nodes`, `deep`, `expand_at`, `expanded`, `for_check`, `fill_item`, `unroll`, `detached`); `page.rs: check_doc`; `node.rs: check_nesting`, `STYLE_KEYS`, `BLOCK_STYLE`; `source.rs: repeat_errors`; `translatable.rs: textless`, `spec_of`, the `block:` keys; `change.rs: gate`, `check_new`, the `Pin` and `Detach` arms, `ops_schema`; `library.rs: errors`, the entity hooks, `uses`, `adopt_ops`, `pinned`, `install_batch`; `theme/scale.rs` step enums; `theme/derive.rs: Band`; `agent/turn.rs` instructions; `sdk.rs` exports; `crates/server/src/public.rs: render_node`, `render_container`, `render_block`, `render_page_in`; `style.rs: primitive`; `pack.rs: Pack`, `PACKS` (professional only, `include_str!`), `apply` and its order; `pages_cli.rs: detach_all`; `api/compositions.rs: routes`; `themes/default/blocks/` (the eight templates, `text`, `image` and the six primitives in full); `base.html` and `looks.html` (the classes the motifs style, counted); `packs/*/pack.json` (keys, block types and variants per pack, versions, themes); tests: `catalogue_snapshots.rs` (`KEYS`, `pick`, `the_layout_catalogue_is_stable`, `every_catalogue_template_is_in_the_default_theme` 45), `page_snapshots.rs` (`UNSTABLE`, `pack_dirs`, the three tests, `packs.txt` head), `demo_packs.rs`, `cli.rs` (`pack_dry_run_lists_new_pieces`, `detach_all_leaves_plain_nodes_that_render_the_same`), `compositions.rs` (`a_missing_version_renders_nothing_or_its_template`, `a_pack_upgrade_never_moves_a_pin`), `agent_turn.rs` (`turn_includes_brain_and_tools`, `the_assistant_and_the_editor_offer_the_same_ops`, the `x-compositions` assertions), `theme_scale.rs: the_page_and_theme_schemas_are_unchanged`, `page_ops.json` (keys, 45 cases, twelve kinds), and every test that reads `packs/` or `by_name("professional")` (listed by `grep`); `architecture.rs` (`CORE_LINE_BUDGET` 32,000; measured 31,995); `.github/workflows/core-change.yml` (the paths it checks); `deploy/Dockerfile` here and on `origin/dev`; the dashboard: `pageOps.ts: pinDoc`, `replay`, `widgets/pieces.ts`, `widgets/outline.ts: OutlineCx`, `pieceOf`, `widgets/BlockCard.svelte` (`piece`, `newer`, `pinHere`, `adoptAll`, `detach`), `widgets/Blocks.svelte` (`listPieces`, the grouped picker), `routes/e/[type]/[id]/PagePreview.svelte` (the draft page preview), `e2e-site/` (specs, `serve.mjs`, the screenshot counts per spec), `scripts/`; the stage 5 index, the 5c plan, RFC §5.2 and §5.7, `STATE.md` (stages table, generative-UI lessons) and both 5c pull request bodies.

Not determined: how many nodes each pack page has after expansion (Task 13 counts; the limits are checked at apply); whether `check_body` at boot for eight twins with about 18 variants and two or three fixtures each is noticeable in start-up time (expected milliseconds; Task 5 can time `karb_module_blocks::install()` once); the exact look of `.hero` and `.card` rules on a flex `l-box` (Task 10's screenshots decide the steps); whether any test beyond those listed asserts the professional home's markup (Task 14 runs every pack-applying test and names any it moves to the frozen copy); whether a pack page references `media/` files (none of the eight on this base carries a `media/` directory; Task 15 handles one if it appears); the next free ADR number when the part is committed.
