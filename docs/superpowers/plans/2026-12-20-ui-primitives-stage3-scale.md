# UI Primitives Stage 3: Scale Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** The design values a site is drawn with (space, corner radius, type sizes and faces, screen sizes, page widths, motion) become named steps the site holds as data, with the platform's values as defaults; a look becomes a named set of those values plus a motif; screen sizes get a place to live; and a node's style names steps, so two sites with the same pages can look truly different while contrast, right-to-left layout and phone layout stay guaranteed. Every existing site renders byte for byte as it does today until its owner chooses otherwise.

**Architecture:** One data file, `design/tokens/site-scales.json`, holds derivation v1's steps and presets (space steps and the two density role maps, the three roundness pairs, the type sizes, the vendored faces and the six type pairs, the three motion presets, the page widths, the screen sizes); a second, `design/tokens/looks.json`, holds the eleven looks as data (id, Persian label, the values each sets). A new kernel file, `crates/core/src/theme/scale.rs`, reads both, resolves a site's `Scales` from its choices, and produces the derivation's `statics` and the value part of a look's rule. The hard-coded `match` arms in `derive.rs::statics`, the four `*Choice` enum copies and `LookChoice` in `site/theme.rs`, and the second `Band` go. Templates stop writing breakpoints, page widths and the heading size by hand: they render `theme.screen.*`, `theme.width.*` and `theme.type.display` (a `@media` query cannot read a CSS variable, so screen sizes are template values, not custom properties). Part 3a moves all of this with every byte of output unchanged. Part 3b then opens it: the theme group gains the site's own values (`scales`, the map's JSON shape) and a heading and body face; a node's `style` gains keys that name steps (`gap`, `width`, `space_after`, `hide_below`, `hide_from`), rendered by a per-page style rule that exists only when a page uses them; and the dashboard shows both through `SchemaForm`.

**Tech Stack:** Rust 2024, schemars 1, serde_json (no `preserve_order`), jsonschema, minijinja; SvelteKit 2 with Svelte 5 runes, vitest, Playwright. No new dependency.

**Spec:** `docs/superpowers/plans/2026-12-20-ui-primitives.md` (the map: primitive 4 Scale, "Folded in, not primitives" for motion and style, "Rules the program carries", the stage table, decisions U5 and U12), on the branch `docs/ui-primitives-plan`; the inventory `docs/research/2026-12-20-ui-primitives-inventory.md` §2, §3 and §11 (draft PR #659, UI primitives inventory); the stage 2 plan `docs/superpowers/plans/2026-12-20-ui-primitives-stage2-node-change.md` (Part 2b: `ChangeOp::Style`, the shared case file); `docs/superpowers/specs/2026-12-17-theme-engine-design.md`; `docs/superpowers/specs/2026-12-07-rangnameh-composer-design.md` Part 1; ADR 0021 (theme dimensions); `KERNEL.md`.
**Status:** approved to build as part of the program (the founder, 2026-12-20: "go till the end"). The choices this plan makes inside the stage are listed under "Decisions this plan takes" with their defaults; they wait for his eye on his return. **Issue:** #670 (UI primitives program).

## Two pull requests, stacked

| Part | Branch | Base | What it does | Behaviour |
|---|---|---|---|---|
| 3a Scale as data | `feat/ui-scale` | `feat/ui-change` (part 2b) with `feat/site-typefaces` (#669, three more Persian typefaces) merged in | The data files, `Scales`, statics from data, the enums as presets, looks as data, screens, widths and the heading size as template values, fonts from data, a forward-compatibility shim | None changes. Proved by new snapshots taken before any code moves |
| 3b Scale opened | `feat/ui-scale-style` | `feat/ui-scale` | The site's own values, a heading and body face, node style keys that name steps, their rendering, the assistant's schema, the dashboard | New: an owner (and the assistant) can set values and section and block style; nothing changes for a site that sets none |

Why two: 3a touches the derivation every page is drawn with, the theme schema, the looks and the font loading of #669, and must prove "nothing changed"; 3b adds powers to the theme, the page model, the assistant and the dashboard. Together they are about 2,000 changed lines (estimate) across the kernel, the server, two data files, templates and the dashboard; in one diff a reviewer cannot tell a value moved into data from a value changed. Apart, 3a is judged by byte-identical snapshots alone and 3b by its new tests, and 3a can merge while 3b is in review. The cost is a second `core-change` label. This is the reasoning of stage 2's decision N5, unchanged.

## Global Constraints

**The base as measured (added by the founder's session when part 2b was verified, 2026-12-21):** `feat/ui-change` ends at `f284dc53` with 28,266 kernel lines against a limit of 28,271. So after Task 0 merges `feat/site-typefaces` (#669, +34 lines) the limit is 28,305. What part 2b's build says this stage must know:

- `style` keys are allow-listed in two places: `STYLE_KEYS` in `crates/core/src/site/change.rs` and `node::Style` (`deny_unknown_fields`). Opening a key means changing both, plus `styled()`, `sectionStyle()` in `web/dashboard/src/lib/pageOps.ts`, and the band and spacing mapping in `diffDoc`.
- Style on a block is refused in three places: `styled`, `refuse_common` and `from_node`.
- A new operation kind must be added to `KINDS` in Rust, `KINDS` in TypeScript and the `kinds` list of `crates/core/tests/fixtures/page_ops.json`; two tests enforce it. That fixture is the place to add cases: the Rust test compares `to_node()` of the result with the expected page, and vitest compares the emitted operations exactly.
- `diffDoc` knows two levels only (sections and blocks); `apply_tree` works at any depth.
- `page::refresh_catalogue` now rebuilds the page schema's block list after every module has registered (the gap was real and is fixed).
- The `page.set_block` and `page.add_block` aliases stay for one release.
- Where this plan names part 2b's functions from the stage 2 plan, follow the merged code and list every difference.


- Both parts are kernel changes, each with the founder's `core-change` label. Never add the label yourself. Under decision U12's default both are opened as drafts and marked ready only when the order of kernel pull requests reaches UI stage 3 (after AI stage 3 under U12 (a)), or when the founder says so; 3b is marked ready only after 3a has merged.
- **Never merge into `dev`, never update a branch from `dev`, never run `gh pr update-branch`.** Only the session `release-agent` merges pull requests. The one merge this plan performs is Task 0's: `origin/feat/site-typefaces` into the new `feat/ui-scale`, which is building this stage's base, not catching up with `dev`. If `feat/ui-change` moves, rebase `feat/ui-scale` onto it and merge `feat/site-typefaces` again; rebase 3b onto 3a.
- Issue and pull request comments and edits go only through `~/.local/share/karbaft-ops/gh-karbaft` (`pr-comment`, `pr-edit`, `pr-ready`; body files under the scratch directory or `.claude-drafts/`). The raw `gh pr edit|comment` and `gh issue comment|edit|close` commands are denied on purpose.
- The kernel line limit (`CORE_LINE_BUDGET` in `crates/core/tests/architecture.rs`) rises by exactly what each part adds, measured against that part's base. On the base it is `feat/ui-change`'s limit plus the 34 lines #669 added (Task 0 sets it). Tasks 7 and 14 set the measured numbers. Estimates: 3a about +80, 3b about +340, together about +420 (all estimates; see "The kernel line limit").
- **Behaviour does not change for existing sites.** At every commit after Task 1, without `UPDATE_GOLDEN` or `UPDATE_FIXTURES`: the golden files (`crates/server/tests/fixtures/golden/home.html`, `page.html`, `not_found.html`), the stage 2 snapshots (`every_block.html`, `packs.txt`, `pack_fields.txt`), the new snapshots of Task 1 (`derived_css.txt`, `schemas.json`, `looks.txt`, `type_pairs.txt`, `choices.txt`), the derivation's own pin (`crates/core/src/theme/v1_snapshot.txt`) and the dashboard fixtures (`web/dashboard/e2e/fixtures/settings.json`, `preview.json`) all pass. The one exception is named where it happens: in 3b, Task 8 refreshes `settings.json` and the theme half of `schemas.json` (the theme schema gains `scales` and the faces), and Task 9 refreshes the page half of `schemas.json` (the page schema gains the style keys); each refresh is its own step, and its diff shows only the new keys. Never refresh any other golden file in this stage; a diff is a bug to fix.
- **Stored data stays valid.** No stored row is rewritten and no migration runs. New stored keys appear only when an owner or the assistant sets them: `scales`, `heading_face`, `body_face` in the theme group; `gap`, `width`, `hide_below`, `hide_from` on a section; `style` on a block. `derivation_version` stays 1: every default reproduces derivation v1's output, and a later change to any default is a new derivation version, never an edit of `v1` in the data file.
- **Rungs of value freedom (map, RFC §5.3):** this stage delivers rung 1 (a node names a step) and rung 2 (the site sets its own step values within platform ranges). A raw value in a node's style is refused (`style.value`). Rungs 3 to 5 are not built here.
- **Layout primitives are not added.** No stack, grid, columns or box; no recursive renderer; no per-screen style values. They are map stage 5.
- `bind` and `on` stay refused (`node.bind`, `node.on`) until map stage 4.
- Modules use `karb_core::sdk` only (`crates/core/tests/sdk_boundary.rs`). Nothing in this stage is exported through the SDK.
- Local runs: only the named test binaries, with `export CARGO_BUILD_JOBS=3` and `export CARGO_TARGET_DIR=/Users/bm/.cache/karbaft-ui-stages-target` (shared by the stage builds, one after another; leave it in place); check `df -h /` first and do not cold-build Rust under 60 GB free. Building any `karb-server` test in a new worktree needs `pnpm -C web/dashboard install --frozen-lockfile && pnpm -C web/dashboard build` first (`crates/server/build.rs` embeds the dashboard). CI is the gate for the workspace and for Playwright (`dashboard-e2e`, `site-e2e`); do not run Docker e2e locally unless asked, and then only under the lock in the brief's rules.
- Plain English in code comments and documents, no em dashes. Dashboard wording goes in `web/dashboard/src/lib/messages/*.ts` with its English counterpart in `web/dashboard/src/lib/messages/en/*.ts`.

## Review Focus

1. **Nothing renders differently** (3a). The snapshots of Task 1 are taken on the unchanged base and never refreshed: the derived CSS for every combination of brand preset, type pair, roundness, density and motion; the page and theme schemas; one page holding every block under every look; the same page under every type pair; under every roundness, density and motion. Tests in Tasks 1 to 6.
2. **A look is values plus a motif, and the split is honest.** `looks.html` holds 25 custom-property declarations (about 0.8 KB) and 30 rules with 33 raw sizes (about 4.8 KB). The declarations become data in `looks.json` and are generated; the rules stay in `looks.html` as each look's motif, because they style block markup (`.card`, `.hero`, `form.lead`), pseudo-elements and SVG masks, which only a template can hold until blocks are compositions (map stage 5). The one breakpoint inside a motif (bento) reads `theme.screen.tablet`. Test in Task 5.
3. **Screen sizes in one place.** Every `@media` width in `themes/default/base.html` and `looks.html` reads `theme.screen.*`; none is written by hand. Guard test in Task 5.
4. **The guarantees hold by construction or by a named test.** Contrast: scales never touch a colour (`scales_never_change_a_colour`). Right-to-left: node style CSS uses logical properties only (`node_css_uses_logical_properties_only`). Phone layout: site screens and widths have ranges and an order, and a site with the extreme allowed values has no horizontal scroll at 360 px (`scales.spec.ts`). Body text size stays 1rem (`the_body_size_is_not_a_site_value`). Reduced motion still zeroes the site's own motion (`reduced_motion_zeroes_own_motion`).
5. **Stored data and the back-out.** `ThemeSettings` has `deny_unknown_fields`: a binary from before this stage cannot read a theme that carries the new keys and falls back to the default theme (the brand colours would go). 3a therefore strips the keys 3b adds when it reads a theme (Task 7), so 3b can be reverted to 3a safely; reverting 3a too needs the keys removed first (see "Back-out").

## Decisions this plan takes (defaults, for the founder's eye)

| # | Question | Default taken | Other option | Why the default |
|---|---|---|---|---|
| S1 | Where a site's scales are stored | **(a)** In the `theme` settings group: a `scales` object in the map's shape (`{ "space": { "m": 1.125 }, "screen": { "tablet": 42 } }`), plus `heading_face` and `body_face`. Absent means derivation v1's values for the site's preset choices | (b) A new settings group. (c) Inside the look | The theme group is where the derivation already reads every choice, the live preview already sends it, the dashboard already shows it, changesets already propose it (`crates/core/tests/changeset_theme.rs`), and `derivation_version` already pins it. A new group would need a second preview path. A look is shared by every site that picks it, so it cannot hold one site's values |
| S2 | How free a value is | **(a)** Rungs 1 and 2: a node names a step; a site sets its own step values within ranges. Raw values in node style are refused | (b) Rung 3 now: a raw length on a node, owner only | Rung 3 is fenced (owner only, sanitised, counted on the dashboard, never written by the assistant) and needs the fenced-hatch module (RFC stage 0) and a publish-time check that does not exist; neither is in this stage *(lifted, 28 December 2026, FD-80)* |
| S3 | The enums that are scales in disguise | **(a)** Kept as named presets over the scales: `Roundness`, `Density`, `Motion` and `TypePair` keep their stored values and now select rows of `site-scales.json`; the four `*Choice` copies and the `choice!` macro go (the schema is unchanged); `LookChoice` becomes `LookId`, checked against `looks.json`; the second `Band` goes | (b) Replace the enums with free values | Every stored theme, every pack and the e2e brands (`web/dashboard/e2e-site/brands.json`) name these values; as presets they keep working with no migration, and the owner keeps a one-click choice before any fine values |
| S4 | Screen sizes | **(a)** Three named sizes in `site-scales.json` (`small` 22rem, `tablet` 40rem, `desktop` 48rem, today's breakpoints); templates render them into `@media` (a CSS variable cannot be used there); a site may set its own within ranges (3b); a node names them with `hide_below` and `hide_from` | (b) Per-screen values for every style key now | Per-screen values (columns per breakpoint) are layout and belong with the layout primitives (map stage 5). Hiding a section or block on a screen is the one screen-dependent style a flat page can use today |
| S5 | One pull request or two | **(a)** Two, stacked (above) | (b) One | Reviewability and a safe stopping point after 3a |
| S6 | The storefront theme package (`themes/storefront`) | **(a)** Untouched | (b) Move its six variables and its breakpoints onto the scales | It is a build-time package (`tools/build.py` composes it with a site overlay into `themes/active`); its six variables are a site overlay's colours outside the theme group and the contrast gate, and its `look.css` reads none of the scale tokens (0 references to `--radius`, `--space`, `--font` or `--motion`). Rebuilding it from data with no package is map stage 5's acceptance test (U11). This stage keeps the one thing its build needs: the marker `</style>\n{%- if theme.look %}` in `base.html`, exactly once (guard test in Task 1) |
| S7 | Style on a block | **(a)** Three keys on a page block: `space_after`, `hide_below`, `hide_from`, rendered by a per-page rule keyed on the block's id; no template changes | (b) Sections only | The stage 2 plan lists "style on a block" as waiting for this stage. A block's own look (radius, shadow, padding) is its variant and its template's markup until blocks are compositions (map stage 5); spacing after it and hiding it on a screen need no markup |
| S8 | Shadow | **(a)** Not a scale in this stage | (b) Add a "depth" choice (flat, soft, raised) that gives cards a shadow from a shadow scale | Every shadow today is either colour-derived per mode (`shadow.overlay`, part of the contrast-aware derivation) or a literal inside a look's motif rule; no rule reads a shadow step, so a shadow scale would have no consumer. ADR 0021 lists Depth as "added when the first block needs it". (b) is a new rule on cards, a look change for no stored site, but real design work |
| S9 | Where the data lives | **(a)** JSON in `design/tokens/` (the token source of ADR 0021), read by the kernel through `include_str!` | (b) Rust constant tables in `crates/core/src/theme/` | "Looks, themes and packs are data on top, never code" (the map). The token directory is the declared one source of design values; `tokens.mjs` reads only the files it names, so the new files change no generated output |
| S10 | Units | **(a)** rem for space, radius, type, widths and screens; ms and px for motion, as today | (b) px, as the map's sketch wrote (`m: 12`, `tablet: 640`) | Today's CSS is in rem, and the visitor's text-size preference (Rangnameh Part 4) relies on rem; px would change the defaults' meaning |

## The seven points of the brief, settled

1. **Where scales are stored:** the `theme` group (S1). A stored site has no `scales`, `heading_face` or `body_face` key; `Scales::of` then gives derivation v1's values for its preset choices, which are today's values, so its CSS is byte-identical (Task 1's `derived_css_is_unchanged_for_every_choice` and the page snapshots prove it). `scales` is serialized only when it holds a value, so `serde_json::to_value(ThemeSettings::default())` is unchanged (the dashboard fixture proves it).
2. **How free:** rungs 1 and 2 open; rung 3 (raw value on a typed property) waits for the fenced-hatch module and a publish-time check; rungs 4 and 5 (any CSS property, a raw HTML leaf) are that module, outside the kernel (S2). A raw value in `style` is refused with `style.value` (`a_raw_value_in_a_style_is_refused`).
3. **The enums:** kept as named presets over the scales; the copies go (S3). Stored sites keep working because the stored strings do not change and the theme schema is byte-identical (`settings.json` fixture, `schemas.json` snapshot).
4. **Screen sizes:** in `site-scales.json`; read by templates as `theme.screen.small|tablet|desktop` and by the node style rule generator from the site's `Scales`; a node names them with `hide_below` and `hide_from` (S4).
5. **One pull request or two:** two (S5).
6. **The storefront package:** untouched, with its build marker guarded (S6).
7. **What waits:** motion as a timeline, entrance effects per node and reduced motion as a publish-time check (map stage 6); this stage moves only today's three motion values (`fast`, `base`, `distance`) into data and lets a site set them. Layout primitives, per-screen values and compositions (map stage 5). Bindings and actions (map stage 4). Shadow (S8).

## Contracts and their tests

| Contract | Proved by (file: test) | Task |
|---|---|---|
| Golden files | `crates/server/tests/language_public.rs: persian_site_renders_unchanged` (never refreshed) | every task |
| Stage 2 snapshots | `crates/server/tests/page_snapshots.rs: every_block_layout_renders_unchanged`, `every_pack_page_renders_unchanged`, `every_pack_page_translates_to_the_same_paths` | every task |
| Derived CSS for every choice | `crates/core/tests/theme_scale.rs: derived_css_is_unchanged_for_every_choice` | 1 |
| Derivation v1 colours | `crates/core/src/theme/derive.rs` in-file `derivation_v1_is_stable` (unchanged) | every task |
| Theme and page schemas | `crates/core/tests/theme_scale.rs: the_page_and_theme_schemas_are_unchanged` (3a), `crates/core/tests/settings_form.rs` fixture check (3a unchanged; refreshed in Task 8) | 1, 4, 8, 9 |
| Every look renders the same | `crates/server/tests/scale_snapshots.rs: every_look_renders_unchanged` | 1, 5 |
| Every type pair loads the same faces | `crates/server/tests/scale_snapshots.rs: every_type_pair_renders_unchanged` | 1, 6 |
| Every roundness, density and motion | `crates/server/tests/scale_snapshots.rs: every_shape_choice_renders_unchanged` | 1, 3 |
| The storefront build marker | `crates/server/tests/scale_snapshots.rs: the_storefront_injection_marker_is_kept` | 1 |
| Looks on the public page | `crates/server/tests/looks.rs` (all, unchanged), `crates/core/tests/theme_look.rs` (all, unchanged) | 4, 5 |
| Looks and brands screenshots | `web/dashboard/e2e-site/looks.spec.ts`, `two-brands.spec.ts`, `catalogue.spec.ts`, `type-pairs.spec.ts` (CI `site-e2e`, unchanged baselines) | 3a and 3b |
| Theme preview and verdict | `crates/server/tests/theme_preview.rs` (all; `dashboard_preview_fixture_is_current` unchanged) | every task |
| A reverted 3a reads a 3b theme | `crates/core/tests/theme_scale.rs: a_theme_from_a_later_binary_reads_without_its_new_keys` | 7 |
| A reverted binary reads a styled page | `crates/core/tests/node.rs: section_and_block_schemas_allow_unknown_keys` | 9 |
| Page operations | `crates/core/tests/page_change.rs` (all, with the named edits of Task 9), `crates/core/tests/fixtures/page_ops.json` (new cases) | 9, 12 |
| Chat to changeset (PR #654, conversation-first page editing) | `crates/server/tests/agent_api.rs: chat_roundtrip_returns_reply_and_changeset` (unchanged) | 11 |

## File Structure

| File | Part | Responsibility |
|---|---|---|
| `crates/core/tests/theme_scale.rs` (create) | 3a, 3b | Derived CSS snapshot, schema snapshot, data-file checks, the site's own values |
| `crates/core/tests/fixtures/derived_css.txt`, `crates/core/tests/fixtures/schemas.json` (create) | 3a | Their goldens |
| `crates/server/tests/scale_snapshots.rs` (create) | 3a | Looks, type pairs, shape choices, storefront marker |
| `crates/server/tests/fixtures/golden/looks.txt`, `type_pairs.txt`, `choices.txt` (create) | 3a | Their goldens |
| `design/tokens/site-scales.json`, `design/tokens/looks.json` (create) | 3a, 3b | Derivation v1's steps, presets, faces, type pairs, screens, widths; the looks; the ranges (3b) |
| `crates/core/src/theme/scale.rs` (create) | 3a, 3b | `Css`, `Scales`, `Scales::of`, `statics`, faces, type pairs, `Fonts`, `Look`, `look_css`; `ScaleValues`, ranges, order check (3b); `SpaceStep`, `WidthStep`, `Screen` (3b) |
| `crates/core/src/theme/mod.rs` (modify) | 3a, 3b | `pub mod scale;`; labels on the enums; `Input.scales` (3b) |
| `crates/core/src/theme/derive.rs` (modify) | 3a | `statics` reads `Scales`; `Band` gains serde and schema derives |
| `crates/core/src/site/theme.rs` (modify) | 3a, 3b | `*Choice` and `choice!` removed; `LookId`; `look_css`; `scales()`; the shim; `scales`, `heading_face`, `body_face` (3b) |
| `crates/core/src/site/page.rs` (modify) | 3a, 3b | `Band` re-exported from the theme; `Section` and `Block` style fields (3b) |
| `crates/core/src/site/node.rs`, `crates/core/src/site/change.rs` (modify) | 3b | `Style` keys, `style_allowed`, the mapping, `style_schema` |
| `crates/core/src/definition.rs` (modify) | 3b | The `x-style` keyword |
| `crates/core/src/agent/turn.rs` (modify) | 3b | One sentence of instructions |
| `crates/server/src/public.rs` (modify) | 3a, 3b | `theme.screen`, `width`, `type`, `look_css`, `fonts` in the context; section style attributes and `page_css` (3b) |
| `crates/server/src/style.rs` (create) | 3b | `node_css`: the per-page rule for the style a page uses |
| `themes/default/base.html`, `looks.html`, `page.html` (modify) | 3a, 3b | Template values instead of literals; font loading from data; the `head_style` block (3b) |
| `crates/server/tests/node_style.rs` (create) | 3b | Rendering of node style; two sites differ |
| `web/dashboard/src/lib/SchemaForm.svelte`, `entityPayload.ts`, `types.ts`, `widgets/Blocks.svelte`, `pageOps.ts`, `messages/*` (modify) | 3b | The group widget, section and block style, the diff |
| `web/dashboard/e2e-site/scales.spec.ts`, `brands.json` (create, modify) | 3b | A site at the extreme values on a phone |
| `KERNEL.md`, `docs/adr/0035-scale.md`, `docs/adr/README.md`, `crates/core/tests/architecture.rs` (modify, create) | 3a, 3b | The records and the limits |

---

## Part 3a: Scale as data (branch `feat/ui-scale`)

### Task 0: Build the base and confirm it is green

No code changes. The base is `feat/ui-change` with `feat/site-typefaces` merged in.

- [x] **Step 1: The worktree.** `git fetch origin`; create `.worktrees/ui-stage3-scale` on a new branch `feat/ui-scale` from `origin/feat/ui-change`; copy `.sid-identity` and `.envrc` from the repo root, run `direnv allow .`, append `ui-stage3-scale<TAB>feat/ui-scale` to `~/.local/share/karbaft-ops/lanes.tsv`.
- [x] **Step 2: Merge #669.** `git merge --no-ff origin/feat/site-typefaces -m "Merge feat/site-typefaces (#669) into the stage 3 base (#670)"`. The typefaces branch starts from an older `dev` (`da684210`, before #664), so expect a conflict in `crates/core/tests/architecture.rs` (both raised `CORE_LINE_BUDGET`) and possibly in `themes/default/base.html` (#664's `.card-link` rules and #669's font lines are in different hunks). Resolve: keep both comment lines; set the limit to `feat/ui-change`'s limit + 34 (what #669 added: 27,100 to 27,134), and add a comment line "Raised by 34 for three more Persian typefaces (#669), merged into the UI stage 3 base." Keep both sides of any template hunk.
- [x] **Step 3: Confirm the base.** Run: `cargo test -p karb-core --test architecture --test settings_form --test theme_look --lib theme && cargo test -p karb-server --test page_snapshots --test language_public --test looks --test theme_preview`. Expected: all pass without `UPDATE_GOLDEN`. #669 touched no golden file, so the stage 2 snapshots (taken without it) must still pass; if any does not, stop and report it to the founder's session: it is a fault of the base, not this stage, and no stage 3 snapshot may be taken on a red base.
- [x] **Step 4: Record the numbers.** Write down `find crates/core/src -name '*.rs' | xargs cat | wc -l` and the limit; they go in the 3a pull request. If PR #662 (each industry pack gets its own look) has reached `feat/ui-change` by now, note it: its pack changes are then inside `packs.txt` on this base.
- [x] **Step 5: Push the base** (`git push -u origin feat/ui-scale`) so the merge is on record before any stage 3 commit.

### Task 1: Freeze what sites look like today

No code changes. Snapshots on the unchanged base, so every later task is judged against them. None of them reads `packs/`, so a pack change (PR #662) cannot disturb them.

**Files:**
- Create: `crates/core/tests/theme_scale.rs`, `crates/core/tests/fixtures/derived_css.txt`, `crates/core/tests/fixtures/schemas.json`, `crates/server/tests/scale_snapshots.rs`, `crates/server/tests/fixtures/golden/looks.txt`, `type_pairs.txt`, `choices.txt`
- Modify: `crates/core/tests/architecture.rs` (`CORE_LINE_BUDGET` + 300 working room; Task 7 sets the measured number)

**Interfaces:**
- Consumes: `karb_core::site::theme::{ThemeSettings, BrandPreset}`, `karb_core::theme::{TypePair, Roundness, Density, Motion}` (the enums as they are on the base; the struct literals below use whatever field types the base has, `TypePairChoice` and friends included), `karb_core::entity::EntityDef::of::<Page>("site")` (as stage 2's `a_stored_section_id_is_allowed_by_the_page_schema` reads the page schema), `karb_core::settings::Registry`, the `golden` and `sha256_hex` helpers of `crates/server/tests/page_snapshots.rs:86-104` and its `demo_site`, `get` and `admin_cookie` helpers (copy them; do not share them), the `set_look` pattern of `crates/server/tests/looks.rs:72-84` (a `settings.update` of the theme group).

- [x] **Step 1: Write the core snapshots** in `crates/core/tests/theme_scale.rs`

```rust
/// Golden helper: crates/core/tests/fixtures/<file>, written with UPDATE_GOLDEN=1,
/// message "<file> changed; this stage must not change it".
fn golden(file: &str, body: &str);

#[test]
fn derived_css_is_unchanged_for_every_choice() {
    // For preset in [orosi, firouzeh, anar, zafaran, sang, custom (primary "#17323A", accent "#006B70")]
    // x type_pair in the 6 pairs x roundness in 3 x density in 2 x motion in 3 (648 combinations):
    // ThemeSettings { preset, primary, accent, type_pair, roundness, density, motion, ..Default::default() }
    // .derive().unwrap().css(); one line "<preset> <pair> <roundness> <density> <motion> <sha256 hex of the css>".
    // golden("derived_css.txt", lines joined with "\n" + "\n").
}

#[test]
fn the_page_and_theme_schemas_are_unchanged() {
    // json!({"page": EntityDef::of::<Page>("site").schema, "theme": schemars::schema_for!(ThemeSettings)})
    // pretty-printed; golden("schemas.json", ..). (3b's Task 9 refreshes it on purpose.)
}
```

- [x] **Step 2: Write the server snapshots** in `crates/server/tests/scale_snapshots.rs`. The file starts with `#![cfg(all(feature = "leads", feature = "appointments", feature = "shop"))]` as `page_snapshots.rs` does.

```rust
/// A demo site with one published page `every-block` built exactly as
/// page_snapshots.rs::every_block_layout_renders_unchanged builds it (copy that setup).
async fn every_block_site() -> (Router, tempfile::TempDir, AppState, String /* admin cookie */);
/// settings.update of the theme group with the orosi preset and the given overrides
/// (look, type_pair, roundness, density, motion), version from the current row.
async fn set_theme(state: &AppState, overrides: Value);

#[tokio::test]
async fn every_look_renders_unchanged() {
    // For look in [classic, soft, minimal, civic, editorial, bento, neo, nature, haft-rang, girih, orosi]:
    // set_theme({"look": look}); GET /every-block; line "<look> <status> <sha256 of body>".
    // golden("looks.txt", ..)
}
#[tokio::test]
async fn every_type_pair_renders_unchanged() {
    // For each of the 6 type pairs, look classic: GET /every-block and GET / ; lines
    // "<pair> /every-block <sha>" and "<pair> / <sha>". golden("type_pairs.txt", ..)
}
#[tokio::test]
async fn every_shape_choice_renders_unchanged() {
    // roundness x density x motion (18), look soft (so the look rule and the presets meet):
    // GET /every-block; "<roundness> <density> <motion> <sha>". golden("choices.txt", ..)
}
#[test]
fn the_storefront_injection_marker_is_kept() {
    // themes/default/base.html (from CARGO_MANIFEST_DIR "../../themes/default/base.html")
    // contains "</style>\n{%- if theme.look %}" exactly once (themes/storefront/tools/build.py:45-46).
}
```

- [x] **Step 3: Generate on the unchanged base, twice.** Run `UPDATE_GOLDEN=1 cargo test -p karb-core --test theme_scale && UPDATE_GOLDEN=1 cargo test -p karb-server --test scale_snapshots`, then the same without `UPDATE_GOLDEN`. Expected: the second run passes. If a body differs between runs (a clock in a booking block), use the `UNSTABLE` rule of the stage 2 plan's Task 1 and name the line in the pull request. Open `looks.txt` and check it has 11 distinct hashes, and `type_pairs.txt` 6 distinct hashes per address; two equal hashes mean the setting did not reach the page.
- [x] **Step 4: Commit (the snapshots alone)**

```bash
git add crates/core/tests crates/server/tests crates/core/tests/architecture.rs
git commit -m "test(theme): snapshots of every theme choice, look and type pair, taken before Scale (#670)"
```

### Task 2: The scale data and `Scales`

**Files:**
- Create: `design/tokens/site-scales.json`, `design/tokens/looks.json`, `crates/core/src/theme/scale.rs`
- Modify: `crates/core/src/theme/mod.rs` (`pub mod scale;`), `crates/core/tests/theme_scale.rs`

**The data** (values copied from the code they replace; never retyped from memory):

`design/tokens/site-scales.json`: `{ "$description": "...", "v1": { ... } }`, with under `v1`:
- `space`: the nine steps `"0": "0"`, `"2xs": "0.25rem"`, `"xs": "0.5rem"`, `"s": "0.75rem"`, `"m": "1rem"`, `"l": "1.25rem"`, `"xl": "1.5rem"`, `"2xl": "2rem"`, `"3xl": "2.5rem"`.
- `density`: role maps onto those steps, from `derive.rs:573-576`: `comfortable` `{page: "2xl", card: "l", stack: "m", inline: "xs", section: "3xl"}`, `compact` `{page: "m", card: "s", stack: "xs", inline: "xs", section: "xl"}`.
- `roundness`: from `derive.rs:565-569`: `sharp` `{control: "0.125rem", card: "0.25rem"}`, `soft` `{"0.5rem", "0.75rem"}`, `round` `{"1.5rem", "1.25rem"}`; and `radius_pill`: `"999px"`.
- `type`: `sm` `0.875rem`, `md` `1rem`, `lg` `1.25rem`, `xl` `1.5rem` (from `crates/server/assets/tokens/site.css`), `display` `"clamp(2rem, 6vw, 3.5rem)"` (from `base.html`, the `h1` rule).
- `faces`: `vazirmatn`, `markazi`, `estedad`, `lalezar` each `{family, file, weight, size_adjust?, stack}` copied from the `@font-face` blocks of `base.html` and the stacks of `derive.rs:582-586`; and `system` `{stack: "system-ui, 'Vazirmatn', sans-serif"}` with no file.
- `type_pairs`: the six pairs `{heading, body, weight, preload}` from `derive.rs:587-594` and the preload branches of `base.html` (`lalezar-vazirmatn` preloads `["lalezar", "vazirmatn"]`; `vazirmatn-system` preloads `["vazirmatn"]`).
- `motion`: `none`, `subtle`, `expressive` each `{fast, base, distance}` from `derive.rs:598-602`.
- `width`: `narrow` `40rem` (`.prose.lead`), `page` `56rem` (`main`).
- `screen`: `small` `22rem`, `tablet` `40rem`, `desktop` `48rem` (the three `@media` of `base.html`).

`design/tokens/looks.json`: `{ "$description": "...", "v1": [ {"id": "classic", "label": "کلاسیک", "set": {}}, {"id": "soft", "label": "نرم و مدرن", "set": {"radius.card": "1.5rem", "radius.control": "999px"}}, ... ] }`: the eleven looks in today's order (`LookChoice` in `site/theme.rs:163-192`), labels from its `x-labels`, `set` copied character for character from the `html[data-look=...]{...}` part of each line of `looks.html` (`.25rem` stays `.25rem`, `0` stays `0`).

**Interfaces:**
- Produces:

```rust
// crates/core/src/theme/scale.rs
//! Scale: the design values a site is drawn with, as named steps (map primitive 4).
//! Derivation v1's values and presets are data (design/tokens/site-scales.json);
//! the looks are data (design/tokens/looks.json). A changed default is a new
//! derivation version, never an edit of "v1".

/// A CSS value as the data writes it, kept verbatim so output stays byte-identical.
/// Refused: empty, over 64 bytes, any of `; { } < > " \`, the text "/*", unbalanced parentheses.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct Css(String);
impl Css { pub fn as_str(&self) -> &str; }
impl TryFrom<String> for Css { type Error = String; }

pub const SPACE_STEPS: [&str; 9] = ["0", "2xs", "xs", "s", "m", "l", "xl", "2xl", "3xl"];
/// The tokens a look may set, in the order its rule writes them.
pub const LOOK_TOKENS: [&str; 3] = ["radius.card", "radius.control", "font.heading-weight"];

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Radius { pub control: Css, pub card: Css, pub pill: Css }
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct TypeScale { pub sm: Css, pub md: Css, pub lg: Css, pub xl: Css, pub display: Css,
                       pub body: Css /* stack */, pub heading: Css /* stack */, pub heading_weight: Css }
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Width { pub narrow: Css, pub page: Css }
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Screens { pub small: Css, pub tablet: Css, pub desktop: Css }
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct MotionValues { pub fast: Css, pub base: Css, pub distance: Css }

/// Everything a site is drawn with, resolved: steps and the roles that point at them.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Scales {
    pub space: BTreeMap<String, Css>,          // every SPACE_STEPS key
    pub space_roles: BTreeMap<String, String>, // page, card, stack, inline, section -> a space step
    pub radius: Radius,
    #[serde(rename = "type")]
    pub type_: TypeScale,
    pub width: Width,
    pub screen: Screens,
    pub motion: MotionValues,
}

impl Scales {
    /// Derivation v1's values for these choices: the defaults with the density,
    /// roundness, type pair and motion rows applied. Never the look's values:
    /// those are emitted in the look's own rule (`look_css`).
    pub fn of(input: &Input) -> Scales;
    /// The derivation's non-colour tokens: exactly the 14 keys `statics` has
    /// today (`radius.control|card|pill`, `space.inset.page|card`,
    /// `space.gap.stack|inline|section`, `font.body|heading|heading-weight`,
    /// `motion.fast|base|distance`), with today's values.
    pub fn statics(&self) -> BTreeMap<&'static str, String>;
}

pub struct Face { pub id: String, pub family: Option<String>, pub file: Option<String>,
                  pub weight: Option<String>, pub size_adjust: Option<String>, pub stack: Css }
pub fn face(id: &str) -> Option<&'static Face>;

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Look { pub id: String, pub label: String, pub set: BTreeMap<String, Css> }
pub fn looks() -> &'static [Look];
pub fn look(id: &str) -> Option<&'static Look>;
```

The two files are read once (`std::sync::LazyLock`, `include_str!("../../../../design/tokens/site-scales.json")` and `looks.json`) and parsed with `expect`: they are compiled into the binary and the tests below guard them.

- [x] **Step 1: Write the failing tests** in `crates/core/tests/theme_scale.rs`

```rust
#[test] fn the_data_files_parse_and_every_value_is_safe_css() { /* every Css in both files */ }
#[test] fn every_preset_has_a_row() {
    // site-scales.json v1 has a row for every Roundness, Density, Motion and TypePair value
    // (serialized id), and every pair's heading, body and preload name a face
}
#[test] fn every_look_sets_only_look_tokens_and_ids_are_unique() {
    // 11 looks, first "classic" with an empty set; keys of every set are in LOOK_TOKENS
}
#[test] fn statics_are_todays_for_every_choice() {
    // for the 6x3x2x3 choices: Scales::of(&input).statics() equals a copy of today's
    // derive.rs::statics, pasted into this test as `fn before(i: &Input) -> BTreeMap<..>`
    // from crates/core/src/theme/derive.rs:563-607 as it stands on the base
}
#[test] fn space_and_type_steps_agree_with_the_primitive_tokens() {
    // design/tokens/primitive.json: space.1..10 values equal the rem values of
    // 2xs..3xl; font.size.sm..xl equal type sm..xl; duration.fast|base and
    // distance.subtle equal the `subtle` motion row
}
#[test] fn css_refuses_what_could_break_out_of_a_rule() {
    // "1rem;color:red", "}", "</style>", "a/*b", "clamp(1rem", "" are Err; "0", ".25rem", "999px",
    // "clamp(2rem, 6vw, 3.5rem)" are Ok
}
```

- [x] **Step 2: Run them and see them fail.** `cargo test -p karb-core --test theme_scale`. Expected: does not compile, `karb_core::theme::scale` not found.
- [x] **Step 3: Implement** the files and `scale.rs`. `Scales::of` maps each enum to its row by its serde id (`serde_json::to_value(input.roundness)`), so no second id table is written.
- [x] **Step 4: Run them and see them pass.** `cargo test -p karb-core --test theme_scale --lib theme`. Expected: all pass; the snapshots unchanged.
- [x] **Step 5: Commit**

```bash
git add design/tokens crates/core && git commit -m "feat(theme): Scale, the design values of derivation v1 as data (#670)"
```

### Task 3: The derivation reads the scales

**Files:**
- Modify: `crates/core/src/theme/derive.rs` (`statics(input)` becomes `Scales::of(input).statics()`; the `match` arms on `Roundness`, `Density`, `TypePair` and `Motion` go; the `use super::{Density, Motion, Roundness, TypePair}` import shrinks to what the in-file tests use)
- Test: `crates/core/tests/theme_scale.rs` (the `before` copy of Task 2 stays as the guard), the in-file tests of `derive.rs`

- [x] **Step 1:** Delete the in-file `statics` body and call `Scales::of`. Keep `each_type_pair_names_its_faces` and `css_has_both_modes_bands_and_reduced_motion` unchanged.
- [x] **Step 2: Run** `cargo test -p karb-core --lib theme --test theme_scale --test theme_look --test site_theme_karbaft && cargo test -p karb-server --test scale_snapshots --test page_snapshots --test language_public`. Expected: all pass; every snapshot unchanged.
- [x] **Step 3: Commit**

```bash
git add crates && git commit -m "refactor(theme): the derivation reads its non-colour tokens from the scales (#670)"
```

### Task 4: The enums are presets; their copies go

**Files:**
- Modify: `crates/core/src/theme/mod.rs` (`TypePair`, `Roundness`, `Density`, `Motion` gain `#[schemars(inline, extend("x-labels" = [...]))]` with the Persian labels now in `site/theme.rs:194-223`; the `///` comments on `TypePair`'s variants become `//` comments, because with doc comments schemars writes a `oneOf` of `const` values instead of an `enum` and the form reads `enum`), `crates/core/src/theme/derive.rs` (`Band` gains `Serialize, Deserialize, JsonSchema`, `#[serde(rename_all = "snake_case")]`, `#[schemars(extend("x-labels" = ["روشن", "ملایم", "رنگ برند", "معکوس"]))]` and the doc comment of `site::page::Band`, so the page schema's `$defs/Band` stays identical), `crates/core/src/site/page.rs` (its `Band` and `impl Band` go; `pub use crate::theme::Band;`), `crates/core/src/site/theme.rs` (the `choice!` macro, `TypePairChoice`, `RoundnessChoice`, `DensityChoice`, `MotionChoice` and their four `Default` impls go; the fields take the theme enums; `input()` drops the `.into()` calls; `LookChoice` becomes `LookId`), `crates/core/tests/site.rs` (line 332: `karb_core::theme::Roundness::Sharp`), `crates/core/tests/theme_scale.rs` (Task 1's struct literals take the theme enums; its golden does not change)
- Test: `crates/core/tests/settings_form.rs` (fixture unchanged), `theme_scale.rs: the_page_and_theme_schemas_are_unchanged`, `crates/core/tests/theme_look.rs` (unchanged)

**Interfaces:**
- Produces:

```rust
// crates/core/src/site/theme.rs
/// The look's id: one of `theme::scale::looks()`. Stored as its id; an unknown id
/// is refused when read, as an unknown `LookChoice` value was.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(try_from = "String", into = "String")]
#[schemars(inline, transform = look_labels)]   // writes "type", "enum" (ids in looks.json order) and "x-labels"
pub struct LookId(String);
impl Default for LookId { /* "classic" */ }
impl LookId { pub fn as_str(&self) -> &str; }
```

`look_labels` follows `preset_labels` (`site/theme.rs:52-67`): the schema it writes must equal today's `look` property exactly (`{"type": "string", "enum": [...], "x-labels": [...]}` in today's key set; compare against `schemas.json`).

- [x] **Step 1: Run the guards first** and keep their output: `cargo test -p karb-core --test settings_form --test theme_scale --test theme_look`.
- [x] **Step 2: Implement.** `public.rs`'s `look => match Value::from(Serde(&theme.look)).as_str()` keeps working because `LookId` serializes to its id.
- [x] **Step 3: Run them and see them pass.** `cargo test -p karb-core --test settings_form --test theme_scale --test theme_look --test site --test node --test changeset_theme --lib && cargo test -p karb-server --test looks --test theme_preview --test scale_snapshots --test page_snapshots`. Expected: all pass, `web/dashboard/e2e/fixtures/settings.json` and `schemas.json` unchanged. If the fixture differs, the schema changed: fix the attributes; never refresh it in 3a.
- [x] **Step 4: Commit**

```bash
git add crates && git commit -m "refactor(theme): roundness, density, motion and type pair are presets over the scales; one Band, no enum copies (#670)"
```

### Task 5: Looks, screens, widths and the heading size come from data

**Files:**
- Modify: `crates/core/src/site/theme.rs` (`look_css`, `scales`), `crates/server/src/public.rs` (`base_ctx_in`, the `let theme = context! {..}` at the end: add `look_css`, `screen`, `width`, `type`), `themes/default/looks.html`, `themes/default/base.html`
- Test: `crates/core/tests/theme_scale.rs`, `crates/server/tests/scale_snapshots.rs`

**Interfaces:**
- Produces:

```rust
impl ThemeSettings {
    /// The resolved scales for this theme's choices (3b adds the site's own values).
    pub fn scales(&self) -> Scales;
    /// The value part of the look's rule, byte for byte what looks.html wrote by hand:
    /// `html[data-look="<id>"]{--radius-card:..;--radius-control:..;--font-heading-weight:..}`,
    /// the look's `set` in LOOK_TOKENS order (only the tokens it sets); "" for classic.
    pub fn look_css(&self) -> String;
}
```

In `base_ctx_in`: `look_css => Value::from_safe_string(theme.look_css())`, and `screen`, `width`, `type` as maps of safe strings from `theme.scales()` (`screen.small|tablet|desktop`, `width.narrow|page`, `type.display`). Every value is a checked `Css`, so it is safe in a `<style>`; mark it safe so autoescape cannot touch it.

Template edits (each a literal replaced by its value; nothing else moves):
- `looks.html`: in each of the ten branches, replace the `html[data-look="<id>"]{...}` text after `<style>` with `{{ theme.look_css }}`; in the bento branch, `@media(min-width:40rem)` becomes `@media(min-width:{{ theme.screen.tablet }})`. The motif rules stay exactly as written. Change the first comment line to say the values come from `design/tokens/looks.json` and the rules are each look's motif.
- `base.html`: `@media (min-width: 40rem)` becomes `{{ theme.screen.tablet }}`, `@media (min-width: 48rem)` becomes `{{ theme.screen.desktop }}`, `@media (max-width: 22rem)` becomes `{{ theme.screen.small }}`; `main { ... max-width: 56rem; ...}` reads `{{ theme.width.page }}`; `.prose.lead { ... max-inline-size: 40rem; }` reads `{{ theme.width.narrow }}`; `h1 { ... font-size: clamp(2rem, 6vw, 3.5rem); ...}` reads `{{ theme.type.display }}`. Leave the line `</style>` followed by `{%- if theme.look %}{% include "looks.html" %}{% endif %}` exactly as it is (the storefront marker).

- [x] **Step 1: Write the failing tests**

```rust
// crates/core/tests/theme_scale.rs
#[test] fn a_look_is_its_values_plus_a_motif() {
    // for each look of looks.html except classic: ThemeSettings { look: <id> }.look_css() equals the text
    // between "<style>" and the first rule after "}" on that look's line of themes/default/looks.html
    // as it stands at Task 1 (copy the ten strings into the test); classic gives ""
}
// crates/server/tests/scale_snapshots.rs
#[test] fn no_screen_size_is_written_by_hand() {
    // themes/default/base.html and looks.html: every "@media" with "width" reads "{{ theme.screen."
}
```

- [x] **Step 2: Run them and see them fail.** `cargo test -p karb-core --test theme_scale a_look && cargo test -p karb-server --test scale_snapshots no_screen`. Expected: `look_css` not found; the guard names `base.html`.
- [x] **Step 3: Implement.**
- [x] **Step 4: Run them and see them pass, and nothing else move.** `cargo test -p karb-core --test theme_scale --test theme_look && cargo test -p karb-server --test scale_snapshots --test page_snapshots --test language_public --test looks --test public_site --test theme_preview --test module_pages --test booking_flow`. Expected: all pass; every snapshot unchanged. A difference of whitespace is a bug in the template edit.
- [x] **Step 5: Commit**

```bash
git add crates themes && git commit -m "feat(theme): a look's values are data; screens, widths and the heading size come from the scales (#670)"
```

### Task 6: Fonts from data

**Files:**
- Modify: `crates/core/src/theme/scale.rs` (`Fonts`, `fonts_for`), `crates/core/src/site/theme.rs` (`fonts`), `crates/server/src/public.rs` (`fonts` in the theme context), `themes/default/base.html` (the preload links and the `@font-face` blocks become loops)
- Test: `crates/server/tests/scale_snapshots.rs: every_type_pair_renders_unchanged`, `crates/core/tests/theme_scale.rs`

**Interfaces:**
- Produces:

```rust
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct FaceDecl { pub family: String, pub file: String, pub weight: String, pub size_adjust: Option<String> }
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Fonts {
    /// Files to preload, in order (the pair's `preload`).
    pub preload: Vec<String>,
    /// `@font-face` blocks, in order: Vazirmatn always first (the fallback face), then
    /// every other face the pair uses, heading before body, no face twice, none for `system`.
    pub faces: Vec<FaceDecl>,
}
pub fn fonts_for(pair: TypePair) -> Fonts;      // 3b: fonts_for(pair, heading, body)
impl ThemeSettings { pub fn fonts(&self) -> Fonts; }
```

The template keeps every comment of #669 as a Jinja comment. Write the loops so the rendered bytes equal today's for all six pairs; the whitespace control (`{%-`, `-%}`) of the `if` chain it replaces decides where newlines fall, so iterate against `type_pairs.txt` until it passes. Markazi's `size-adjust: 125%;` line is emitted only when `size_adjust` is set.

- [x] **Step 1: Write the failing test**

```rust
// crates/core/tests/theme_scale.rs
#[test] fn each_pair_loads_only_its_faces() {
    // vazirmatn: preload ["vazirmatn.woff2"], faces ["Vazirmatn"]; markazi: ["markazi-text.woff2"],
    // ["Vazirmatn", "Markazi Text"] with size_adjust Some("125%"); lalezar-vazirmatn:
    // ["lalezar.woff2", "vazirmatn.woff2"], ["Vazirmatn", "Lalezar"]; vazirmatn-system: ["vazirmatn.woff2"], ["Vazirmatn"]
}
```

- [x] **Step 2: Run it and see it fail.** `cargo test -p karb-core --test theme_scale each_pair`. Expected: `fonts_for` not found.
- [x] **Step 3: Implement**, then the template.
- [x] **Step 4: Run them and see them pass.** `cargo test -p karb-core --test theme_scale --lib theme && cargo test -p karb-server --test scale_snapshots --test page_snapshots --test language_public --test theme_preview`. Expected: all pass; `type_pairs.txt` unchanged.
- [x] **Step 5: Commit**

```bash
git add crates themes && git commit -m "refactor(theme): the faces a page loads come from the type pair's data (#670)"
```

### Task 7: The forward-compatibility shim; records and the line limit of 3a; the draft pull request

**Files:**
- Modify: `crates/core/src/site/theme.rs` (`upgrade_value`), `crates/core/tests/theme_scale.rs`, `KERNEL.md`, `docs/adr/README.md`, `crates/core/tests/architecture.rs`
- Create: `docs/adr/0035-scale.md` (check the next free number first: `ls docs/adr` here and on `origin/dev`, and `git ls-tree -r --name-only` on every remote branch for `docs/adr/003*`; 0031 to 0034 were taken or planned on 2026-12-21)

**The shim:** `ThemeSettings` has `#[serde(deny_unknown_fields)]`. `upgrade_value` (run on every read, `crates/core/src/settings/mod.rs:197`) removes the keys of `LATER_KEYS: [&str; 3] = ["scales", "heading_face", "body_face"]` and logs one `tracing::warn!` naming them, so a 3a binary reads a theme a 3b binary wrote, without the site's own values. 3b's Task 8 empties the list.

- [x] **Step 1: Write the failing test**

```rust
#[test] fn a_theme_from_a_later_binary_reads_without_its_new_keys() {
    // the default theme as JSON plus "scales": {"space": {"m": 1.125}}, "heading_face": "lalezar":
    // serde_json::from_value::<ThemeSettings>(ThemeSettings::upgrade_value(v)) is Ok and equals the default
}
```

- [x] **Step 2: Implement it; run** `cargo test -p karb-core --test theme_scale --lib site::theme`.
- [x] **Step 3: Set the limit to what 3a added.** Count `find crates/core/src -name '*.rs' | xargs cat | wc -l` on this branch and on the base commit of Task 0 Step 5. Set `CORE_LINE_BUDGET` to the base's limit + (this branch's count − the base's count). Comment: "Raised to N by Scale as data, the design values of derivation v1 as named steps (UI primitives stage 3a, `core-change`, #670): about M lines (A before, B after)."
- [x] **Step 4: Write the ADR.** Decision: design values are named steps held as data (`design/tokens/site-scales.json`, `looks.json`); the kernel resolves them (`theme::scale::Scales`) and the derivation reads them; the theme enums are presets over the scales; a look is values (data) plus a motif (rules in `looks.html`); screen sizes, page widths and the heading size are template values because `@media` cannot read a variable; a changed default is a new derivation version. Consequences: no stored theme changes; the storefront package is untouched; shadow is not yet a scale (S8); 3b opens the site's own values and node style.
- [x] **Step 5: Ledger.** `KERNEL.md` under Proposed: "Scale: design values as named steps, per site" ([ADR 0035], #670), consumers "the derivation (every site); the ten looks; the breakpoints of `base.html`", review by 2027-02-18. If `docs/PRIMITIVES.md` has a row for the theme or design system (search for "theme"), add "values are named steps in data (#670)"; if none, leave it and say so in the pull request.
- [x] **Step 6: Run the kernel's own checks.** `cargo test -p karb-core --test architecture --test sdk_boundary --test theme_scale --test definition --test settings_form`. Expected: all pass.
- [x] **Step 7: Commit, push, open the draft**

```bash
git add docs KERNEL.md crates
git commit -m "docs: ADR for Scale, ledger row; kernel limit set to the measured size (#670)"
git push origin feat/ui-scale
gh pr create --draft --base feat/ui-change --head feat/ui-scale --title "feat(theme): Scale as data, the design values as named steps (UI primitives stage 3a) (#670)" --body-file <file under .claude-drafts/>
```

The body follows `.github/pull_request_template.md`: what and why, `Part of #670`, the box (engine), how it was checked (each test binary run and its result, both line counts, the looks.html split of Review Focus 2, any `UNSTABLE` line of Task 1), that it carries #669 by merge, that it stacks on part 2b, and that it waits for the `core-change` label and the order of U12. The base is `feat/ui-change`; the diff then shows #669's files too, so say so in the first line and list #669's files so the reviewer can skip them. Report the number with a description in parentheses.

---

## Part 3b: Scale opened (branch `feat/ui-scale-style`, from `feat/ui-scale`)

Create the worktree `.worktrees/ui-stage3b-style` on a new branch `feat/ui-scale-style` from `origin/feat/ui-scale` (copy `.sid-identity` and `.envrc`, `direnv allow .`, add the lane to `~/.local/share/karbaft-ops/lanes.tsv`). The first commit raises `CORE_LINE_BUDGET` by 500 working room; Task 14 sets the measured number.

**Before Task 9, read part 2b as merged** (`crates/core/src/site/change.rs`, `web/dashboard/src/lib/pageOps.ts`, `crates/core/tests/fixtures/page_ops.json`, `crates/core/tests/page_change.rs`). This plan names them as the stage 2 plan's Tasks 7 to 11 define them (`ChangeOp::Style`, `apply_tree(root, ops, accepts, styled)`, the codes `style.not_allowed`, `style.unknown`, `style.value`, `diffDoc`, the order rule). If the code differs, follow the code and list each difference in the pull request.

### Task 8: The site's own values

**Files:**
- Modify: `design/tokens/site-scales.json` (`v1.ranges`), `crates/core/src/theme/scale.rs` (`ScaleValues`, `values_schema`, `check_order`, `Scales::of` applies them, `fonts_for` takes faces), `crates/core/src/theme/mod.rs` (`Input` gains `scales: ScaleValues`, `heading_face`, `body_face`; it loses `Copy`, keeps `Clone`; fix the call sites the compiler names), `crates/core/src/site/theme.rs` (three fields, `x-order`, `AUDIT_VALUES`, `check`, `LATER_KEYS` emptied), `web/dashboard/e2e/fixtures/settings.json` (refreshed in Step 4)
- Test: `crates/core/tests/theme_scale.rs`, `crates/server/tests/node_style.rs` (create; the face test)

**The ranges** (`v1.ranges`, family to step to `[unit, min, max]`; a step not listed is not a site value):
- `space`: rem; `2xs` to `2xl` each `[0, 2.75]`, `3xl` `[0, 6]`. (Written as `[0, 6]` for every step at first; the phone check of Task 13 measured that every step up to `2xl` at 2.75rem together fits a 360 px phone in both densities and 2.875rem does not. `3xl` is vertical room only.)
- `radius`: `control` `[0, 2]`, `card` `[0, 3]`, rem (`pill` is not a site value).
- `type`: `sm` `[0.75, 1]`, `lg` `[1, 2]`, `xl` `[1.125, 3]`, rem; `display` `[2, 6]`, rem, the largest heading size (emitted as `clamp(2rem, 6vw, <v>rem)`); `heading_weight` `[300, 900]`, no unit, a multiple of 100. `md` is not a site value: body size 1rem is a platform guarantee (Rangnameh Part 1; the visitor sets text size).
- `width`: `narrow` `[24, 56]`, `page` `[40, 90]`, rem.
- `screen`: `small` `[18, 26]`, `tablet` `[30, 56]`, `desktop` `[40, 80]`, rem.
- `motion`: `fast` `[0, 400]` ms, `base` `[0, 600]` ms, `distance` `[0, 8]` px.

**Interfaces:**
- Produces:

```rust
// crates/core/src/theme/scale.rs
/// The site's own step values (rung 2), in the map's shape:
/// {"space": {"m": 1.125}, "screen": {"tablet": 42}}; numbers in the step's unit.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct ScaleValues(pub BTreeMap<String, BTreeMap<String, f64>>);
impl ScaleValues { pub fn is_empty(&self) -> bool; }
/// The JSON Schema of `ScaleValues`, from `v1.ranges`: an object of families, each an
/// object of optional numbers with minimum and maximum, `additionalProperties: false`
/// at both levels, Persian `x-label` and `x-hint` (the unit) on each; built inline (no $ref).
pub fn values_schema(g: &mut schemars::SchemaGenerator) -> schemars::Schema;
/// Steps out of order, as (pointer "/scales/<family>/<step>", "scale.order"):
/// space ascending; type sm <= 1rem <= lg <= xl; screen small < tablet <= desktop;
/// width narrow <= page; motion fast <= base. Compared on resolved values.
pub fn check_order(input: &Input) -> Vec<(String, String)>;
/// The faces a page loads: the pair's, or the site's heading and body face when set.
pub fn fonts_for(pair: TypePair, heading: Option<&str>, body: Option<&str>) -> Fonts;

// crates/core/src/site/theme.rs, ThemeSettings gains:
#[serde(default, skip_serializing_if = "ScaleValues::is_empty")]
#[schemars(schema_with = "crate::theme::scale::values_schema", extend("x-label" = "اندازه‌های خود سایت"))]
pub scales: ScaleValues,
#[serde(default, skip_serializing_if = "Option::is_none")]
#[schemars(extend("x-label" = "فونت عنوان‌ها"))]
pub heading_face: Option<FaceId>,
#[serde(default, skip_serializing_if = "Option::is_none")]
#[schemars(extend("x-label" = "فونت متن"))]
pub body_face: Option<FaceId>,
```

`FaceId` is to faces what `LookId` is to looks (Task 4): a checked id with an inline `enum` and Persian `x-labels` (add a `label` to each face in the data). With a face set, `font.heading` or `font.body` take that face's stack and `fonts` loads it; with neither set, `fonts_for` is Task 6's. A site's own value beats the look's: `look_css` writes the site's value for a token the look sets, and `Scales::of` applies site values last. Type sizes `sm`, `lg`, `xl` are emitted in the derived `:root` (`font.size.*`, after the static `site.css`) only when they differ from `site.css`, so a site with none emits nothing new. `ThemeSettings::check` adds `check_order`'s errors before the derivation runs; the derivation's contrast verdict is unchanged because no value here is a colour. `x-order` gains `heading_face`, `body_face`, `scales` after `motion`. `AUDIT_VALUES` gains the three. `LATER_KEYS` becomes empty (keep the function, so the next stage has the pattern).

- [x] **Step 1: Write the failing tests**

```rust
// crates/core/tests/theme_scale.rs
#[test] fn an_empty_scales_object_changes_nothing() {
    // {"scales": {}} and {"scales": {"space": {}}} read back equal to the default; the css is the default's;
    // serde_json::to_value(default) has no "scales", "heading_face" or "body_face" key
}
#[test] fn own_values_reach_the_css() {
    // scales {"space": {"2xl": 3}, "radius": {"card": 2}, "motion": {"base": 300}} with density comfortable:
    // css contains "--space-inset-page:3rem;", "--radius-card:2rem;", "--motion-base:300ms;"
}
#[test] fn a_site_value_beats_the_look() {
    // look soft + scales {"radius": {"card": 0.5}}: look_css() == r#"html[data-look="soft"]{--radius-card:0.5rem;--radius-control:999px}"#
}
#[test] fn out_of_order_steps_are_refused() {
    // space {"m": 2, "l": 1} -> ("/scales/space/l", "scale.order"); screen {"tablet": 50, "desktop": 45} -> desktop
}
#[test] fn out_of_range_and_unknown_steps_are_refused_by_the_schema() {
    // through the settings registry's validation (as crates/core/tests/settings.rs validates a group):
    // space m 9 -> maximum; screen {"phone": 30} -> additionalProperties; type {"md": 1.1} -> additionalProperties
}
#[test] fn the_body_size_is_not_a_site_value() { /* values_schema has no "md" under "type" */ }
#[test] fn scales_never_change_a_colour() {
    // for every preset: derive() with and without a full scales object: modes, bands and checks are equal
}
#[test] fn reduced_motion_zeroes_own_motion() {
    // scales motion {"base": 500}: the css still ends with the prefers-reduced-motion block setting 0ms and 0px
}
#[test] fn the_schema_passes_the_vocabulary() { /* definition::check_schema(theme schema) == [] */ }

// crates/server/tests/node_style.rs
#[tokio::test] async fn a_face_choice_loads_only_its_faces() {
    // theme heading_face "lalezar", body_face "estedad": GET / preloads lalezar.woff2 and estedad.woff2,
    // declares Vazirmatn, Lalezar and Estedad, and --font-heading starts with 'Lalezar'
}
```

- [x] **Step 2: Run them and see them fail.** `cargo test -p karb-core --test theme_scale && cargo test -p karb-server --test node_style`. Expected: `ScaleValues` not found.
- [x] **Step 3: Implement.**
- [x] **Step 4: Refresh the dashboard fixture on purpose.** `cargo test -p karb-core --test settings_form` fails naming `settings.json`; regenerate it with `UPDATE_FIXTURES=1 cargo test -p karb-core --test settings_form`, then read the diff: only the theme group's `scales`, `heading_face`, `body_face`, its `x-order` and nothing else. In the same step refresh the theme half of `schemas.json` (`UPDATE_GOLDEN=1 cargo test -p karb-core --test theme_scale the_page_and_theme_schemas_are_unchanged`) and read its diff the same way: the `page` half must not move. Commit both in this task.
- [x] **Step 5: Run them and see them pass.** `cargo test -p karb-core --test theme_scale --test theme_look --test settings_form --test settings --test changeset_theme --lib && cargo test -p karb-server --test node_style --test scale_snapshots --test page_snapshots --test language_public --test theme_preview --test looks`. Expected: all pass; every snapshot of Task 1 unchanged (no stored site sets the new keys).
- [x] **Step 6: Commit**

```bash
git add design crates web/dashboard/e2e/fixtures && git commit -m "feat(theme): a site may set its own step values and its heading and body face (#670)"
```

### Task 9: A node's style names steps

**Files:**
- Modify: `crates/core/src/theme/scale.rs` (`SpaceStep`, `WidthStep`, `Screen`), `crates/core/src/site/node.rs` (`Style` keys; `styled` becomes `style_allowed`; `to_node`, `from_node`; `style_schema`), `crates/core/src/site/page.rs` (`Section` gains `gap`, `width`, `hide_below`, `hide_from`; `Block` gains `style`; `Section::of` sets them `None`; `doc_schema` adds `x-style`; `Page::check` refuses a style hidden on every screen), `crates/core/src/site/change.rs` (`apply_tree`'s style parameter takes the key; `ChangeOp::Style`'s schema lists the keys), `crates/core/src/definition.rs` (`x-style`), the six `Block {` and six `Section {` literals the compiler names, `crates/core/tests/fixtures/schemas.json` (refreshed in Step 4)
- Test: `crates/core/tests/node.rs`, `crates/core/tests/page_change.rs`, `crates/core/tests/fixtures/page_ops.json`, `crates/core/tests/definition.rs`

**Interfaces:**
- Produces:

```rust
// crates/core/src/theme/scale.rs: the step names are vocabulary (code); their values are data.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[schemars(inline, extend("x-labels" = [/* Persian, one per step */]))]
pub enum SpaceStep { #[serde(rename = "0")] Zero, #[serde(rename = "2xs")] Xxs, #[serde(rename = "xs")] Xs,
    #[serde(rename = "s")] S, #[serde(rename = "m")] M, #[serde(rename = "l")] L, #[serde(rename = "xl")] Xl,
    #[serde(rename = "2xl")] Xxl, #[serde(rename = "3xl")] Xxxl }
pub enum WidthStep { #[serde(rename = "narrow")] Narrow }          // same derives; more steps when a site needs them
pub enum Screen { #[serde(rename = "small")] Small, #[serde(rename = "tablet")] Tablet, #[serde(rename = "desktop")] Desktop }
impl SpaceStep { pub fn name(self) -> &'static str; }   // and WidthStep, Screen

// crates/core/src/site/node.rs
pub struct Style {                                      // deny_unknown_fields, Copy, as in 2a
    pub surface: Option<Band>,                          // a section
    pub space_block: Option<Spacing>,                   // a section
    pub gap: Option<SpaceStep>,                         // a section: room between its blocks
    pub width: Option<WidthStep>,                       // a section: its content measure
    pub space_after: Option<SpaceStep>,                 // a page block: room after it
    pub hide_below: Option<Screen>,                     // a section or a page block
    pub hide_from: Option<Screen>,                      // a section or a page block
}
/// Which style keys a node type may carry: a section the first four and the two hide keys;
/// a page block (built in or module) `space_after` and the two hide keys; the root none.
pub fn style_allowed(type_: &str, key: &str) -> bool;
/// The style keys per node kind with their steps, for the editor and the assistant:
/// {"section": <object schema>, "block": <object schema>}; every key optional, nullable.
pub fn style_schema() -> Value;
```

Stored shape: a section keeps its keys flat, as `band` and `spacing` are (`"gap": "m"` beside `"band": "muted"`); a block carries `"style": {"space_after": "l"}`, skipped when empty. `to_node` and `from_node` map both ways; a block's `Style` with only `None`s is stored as no `style`. `Page::check` adds `("/doc/sections/{i}/hide_from", "style.value")` (or the block's `/style/hide_from`) when `hide_from` is at or below `hide_below` (hidden everywhere). `x-style` enters `VOCABULARY` as `"x-style", Field, Object, "the style keys each node kind accepts, with their steps (added by the kernel)"`; `doc_schema` sets it to `node::style_schema()`. In `change.rs`, `apply_tree`'s `styled: &dyn Fn(&str) -> bool` becomes `style_allowed: &dyn Fn(&str, &str) -> bool` and is asked per key of the merged style; `apply` passes `node::style_allowed`; `ops_schema` gives `Style.style` the union of the two kind schemas.

Edits of earlier tests, each because this stage changes the rule it pinned (never drop an assertion otherwise):
- `crates/core/tests/node.rs: a_style_has_only_todays_two_keys` becomes `a_style_has_only_the_known_keys`: `{"shadow": "m"}` is Err; `{"gap": "m"}` and `{"surface": "brand"}` are Ok.
- `node.rs: from_node_refuses_what_todays_shape_cannot_hold`: "style on a block" becomes "style `{gap}` on a block -> `style.not_allowed`"; add "`space_after` on a section -> `style.not_allowed`".
- `crates/core/tests/page_change.rs: the_errors_name_the_op`: `style {"gap":"m"} -> style.unknown` becomes `style {"shadow":"m"}`; "style on a block -> style.not_allowed" becomes "style `{"gap":"m"}` on a block"; `a_move_four_levels_down_works`' closure becomes `|_, _| false`.

- [x] **Step 1: Write the failing tests**

```rust
// crates/core/tests/node.rs
#[test] fn section_style_round_trips_through_the_tree() {
    // a section {gap: m, width: narrow, hide_below: tablet} and a block {style: {space_after: l}}:
    // to_node puts them in style; from_node gives the same PageDoc; JSON of the section has the keys flat
}
#[test] fn a_block_without_style_is_stored_as_before() {
    // every pack page: serde_json::to_value(PageDoc::from_node(&doc.to_node())) has no "style" key anywhere
}
#[test] fn a_raw_value_in_a_style_is_refused() { /* {"gap": "13px"} -> Err; {"gap": 12} -> Err */ }
#[test] fn hidden_everywhere_is_refused() { /* hide_below desktop, hide_from tablet -> style.value */ }
#[test] fn section_and_block_schemas_allow_unknown_keys() {
    // the page schema's $defs Section and Block have no "additionalProperties": false
    // (a binary from before this stage reads a styled page and ignores the style)
}
// crates/core/tests/page_change.rs
#[test] fn style_ops_set_and_clear_steps() {
    // Style {id: "section-1", style: {"gap": "l"}} then {"gap": null}: stored section has gap, then none;
    // Style on a block {"space_after": "m"} -> block.style; {"space_after": null} -> no "style" key
}
// crates/core/tests/definition.rs
#[test] fn the_page_schema_carries_the_style_keys() {
    // the page schema's doc field has "x-style" with "section" and "block"; check_schema(page schema) == []
}
```

Add to `crates/core/tests/fixtures/page_ops.json` three cases: "set a section gap" (ops `[{op: "style", id: "section-1", style: {gap: "m"}}]`), "hide a block on phones" (`{op: "style", id: "<block>", style: {hide_below: "tablet"}}`), "clear a section width" (`style: {width: null}`). The dashboard's diff (Task 12) must emit exactly these.

- [x] **Step 2: Run them and see them fail.** `cargo test -p karb-core --test node --test page_change --test definition`. Expected: does not compile (`SpaceStep` not found).
- [x] **Step 3: Implement.**
- [x] **Step 4: Refresh `schemas.json` on purpose.** `cargo test -p karb-core --test theme_scale the_page_and_theme_schemas` fails; regenerate with `UPDATE_GOLDEN=1` for that test only and read the diff: only the new Section fields, the Block `style`, the `Style` keys and `x-style`, all in the `page` half; the `theme` half must not move. Commit it in this task.
- [x] **Step 5: Run them and see them pass.** `cargo test -p karb-core --test node --test page_change --test definition --test site --test site_edit --test changeset --test translatable --test theme_scale && cargo test -p karb-server --test page_snapshots --test language_public --test demo_packs --test pack_targets --test kernel_invariants`. Expected: all pass; the goldens and `packs.txt` unchanged.
- [x] **Step 6: Commit**

```bash
git add crates && git commit -m "feat(site): a section's and a block's style name steps of the site's scales (#670)"
```

### Task 10: The style a page uses is drawn, and only that

**Files:**
- Create: `crates/server/src/style.rs`
- Modify: `crates/server/src/lib.rs` (`pub mod style;` or `mod style;` as the other modules are declared), `crates/server/src/public.rs` (`render_page_in`: the section context gains `gap`, `width`, `hide_below`, `hide_from`; the page context gains `page_css`), `themes/default/page.html` (attributes, the `head_style` block), `themes/default/base.html` (`<style>{{ theme.css }}</style>` becomes `<style>{{ theme.css }}</style>{% block head_style %}{% endblock %}` on the same line, so an empty block adds no byte)
- Test: `crates/server/tests/node_style.rs`

**Interfaces:**
- Produces:

```rust
// crates/server/src/style.rs
/// One use of a style key on a page: where it sits and the step it names.
pub enum StyleUse<'a> { Section { key: &'static str, step: &'static str },
                        Block { id: &'a str, key: &'static str, step: &'static str } }
/// The rules for exactly the uses given, deduplicated and in a fixed order, with values
/// from the site's scales; "" when there are none. Logical properties only.
///   section gap m:          section[data-gap="m"]>.block{margin-block-end:<space m>}
///   section width narrow:   section[data-width="narrow"]{max-inline-size:<width narrow>;margin-inline:auto}
///   block space_after l:    .block[id="<id>"]{margin-block-end:<space l>}
///   hide_below tablet:      @media not all and (min-width:<screen tablet>){<selector>{display:none}}
///   hide_from tablet:       @media (min-width:<screen tablet>){<selector>{display:none}}
/// where <selector> is section[data-hide-below="tablet"] (or data-hide-from) or .block[id="<id>"].
pub fn node_css(scales: &Scales, uses: &[StyleUse]) -> String;
```

`page.html`'s section tag gains, after the `data-space` attribute and only when set: ` data-gap="{{ section.gap }}"`, ` data-width="{{ section.width }}"`, ` data-hide-below="{{ section.hide_below }}"`, ` data-hide-from="{{ section.hide_from }}"`; and `{% block head_style %}{% if page_css %}<style>{{ page_css }}</style>{% endif %}{% endblock %}` (with `page_css` a safe string: every part is a step name, a checked value or a block id `[a-z0-9-]`). A block's style needs no template change: every block template's root carries `id="{{ block.id }}"` and the class `block` (checked by the test below). Pages rendered from a built storefront package (`themes/active`) keep their old copy of `base.html` until the package is rebuilt, so on those sites node style renders its attributes and no rule; say so in the pull request.

- [x] **Step 1: Write the failing tests** in `crates/server/tests/node_style.rs` (setup as `crates/server/tests/looks.rs` does, a page created with `page.create`)

```rust
#[tokio::test] async fn a_page_without_style_has_no_style_rule() {
    // a page with sections and blocks and no style: the body has no "data-gap" and exactly the <style>
    // elements it had before (count "<style>" on the same page under 3a's code: copy the number)
}
#[tokio::test] async fn a_section_gap_uses_the_sites_space_step() {
    // section gap m: data-gap="m" on the section and `section[data-gap="m"]>.block{margin-block-end:1rem}`;
    // then theme scales {"space": {"m": 1.5}}: the same page has `margin-block-end:1.5rem`
}
#[tokio::test] async fn hiding_follows_the_sites_screens() {
    // block hide_below tablet: `@media not all and (min-width:40rem){.block[id="b1"]{display:none}}`;
    // theme scales {"screen": {"tablet": 42}}: 42rem
}
#[tokio::test] async fn only_the_steps_a_page_uses_are_emitted() { /* gap m on two sections: the rule once; no rule for l */ }
#[test] fn node_css_uses_logical_properties_only() {
    // node_css over every key and step: no "left", "right", "top", "bottom", "margin:", "width:" (only inline-size)
}
#[test] fn every_block_template_has_its_id_and_the_block_class() {
    // every_block.html (stage 2 golden): for each "<type>-<variant>" id, the element with that id has class "block"
}
#[tokio::test] async fn two_sites_with_different_scales_render_differently_and_pass_contrast() {
    // two sites, the same page (sections with gap m and a block with space_after l), the same preset;
    // site B: scales {"space": {"m": 2, "l": 3}, "radius": {"card": 1.5}, "screen": {"tablet": 36}, "type": {"display": 4.5}}:
    // the bodies differ; both themes' derive().all_pass(); GET /v1/theme/derive for B has verdict.pass true
}
```

- [x] **Step 2: Run them and see them fail.** `cargo test -p karb-server --test node_style`. Expected: `style` module not found.
- [x] **Step 3: Implement.**
- [x] **Step 4: Run them and see them pass, and nothing else move.** `cargo test -p karb-server --test node_style --test page_snapshots --test scale_snapshots --test language_public --test changesets_api --test theme_preview --test looks --test public_site`. Expected: all pass; every golden and snapshot unchanged.
- [x] **Step 5: Commit**

```bash
git add crates themes && git commit -m "feat(site): the style a page uses is drawn from the site's scales, and only that (#670)"
```

### Task 11: The assistant knows the steps

**Files:**
- Modify: `crates/core/src/agent/turn.rs` (`INSTRUCTIONS` gains one sentence), `crates/core/tests/agent_turn.rs`

The sentence: "Style values are named steps, never sizes: a section takes gap, width, hide_below and hide_from, a block takes space_after, hide_below and hide_from; the site decides how large each step is." The operation schema already lists the keys and their steps (Task 9). The assistant never writes a raw value: there is none to write (`a_raw_value_in_a_style_is_refused`).

- [x] **Step 1: Write the failing test**

```rust
// crates/core/tests/agent_turn.rs
#[tokio::test] async fn the_assistant_can_set_a_section_gap() {
    // script: read__page, then page__change {page_id, ops: [{op: "style", id: "section-1", style: {gap: "l"}}]}, then text:
    // one changeset with ops[0].command "page.change"; its simulated after has sections[0].gap == "l"
}
#[tokio::test] async fn the_style_schema_the_assistant_sees_lists_every_step() {
    // the page__change tool's parameters: the style schema's gap enum == ["0","2xs","xs","s","m","l","xl","2xl","3xl"]
}
```

- [x] **Step 2: Run, see fail, implement, run.** `cargo test -p karb-core --test agent_turn && cargo test -p karb-server --test agent_api --test s2_exit`. Expected: all pass; `chat_roundtrip_returns_reply_and_changeset` unchanged.
- [x] **Step 3: Commit**

```bash
git add crates && git commit -m "feat(agent): the assistant styles a section or a block by step name (#670)"
```

### Task 12: The dashboard

**Files:**
- Modify: `web/dashboard/src/lib/SchemaForm.svelte` (a `group` widget), `web/dashboard/src/lib/entityPayload.ts` (`emptyFor` gives `{}` for an object field with `properties`), `web/dashboard/src/lib/types.ts` (`FieldSchema` gains `properties?`; the page doc types gain the section keys and `Block.style`; `x-style`), `web/dashboard/src/lib/widgets/Blocks.svelte` (section and block style), `web/dashboard/src/lib/pageOps.ts` (`diffDoc` maps the new keys), `web/dashboard/src/lib/messages/ui.ts` and `messages/en/ui.ts` (the two summaries), `web/dashboard/src/lib/messages/index.ts` (`FIELDS`, beside `block.variant`) and `messages/en/index.ts` (`FIELDS`) for `scale.order`, `web/dashboard/src/routes/settings/ThemePreview.svelte` (nothing, if the draft already carries every field: check), `web/dashboard/e2e/settings.spec.ts`, `web/dashboard/e2e/content.spec.ts`
- Test: `web/dashboard/src/lib/SchemaForm.test.ts`, `web/dashboard/src/lib/entityPayload.test.ts`, `widgets/Blocks.test.ts`, `pageOps.test.ts`

What each part does:
- **`group` widget.** `widgetFor`: an object-typed field with `properties` and no `x-widget` is `group`. It renders a `<details>` (closed while every value inside is empty) with a `<summary>` of the field's `x-label` and a nested `<SchemaForm bare idPrefix="{id}-" schema={field} bind:value={value[name]} errorCodes={under(errorCodes, '/' + name)} />`. It works at any depth, so `scales` (families inside) needs nothing else. No new `x-` keyword.
- **Theme screen.** Nothing screen-specific: the theme group's schema now carries `heading_face`, `body_face` (selects) and `scales` (a group of groups of numbers); the live preview already posts the whole draft.
- **Section and block style in the page editor.** Under each section's band swatches, a `<details>` «ظاهر بخش» holding a bare `SchemaForm` over `field['x-style'].section`, minus `surface` (the swatches) and plus `space_block` shown as `spacing`; under each block's fields, a `<details>` «ظاهر بلوک» over `field['x-style'].block`. Both bind to a local copy and write back only a non-empty value, deleting the key on `null` or `''` (as `setBand` does), so opening and closing them changes nothing.
- **The diff.** `diffDoc`'s style step: a section's `gap`, `width`, `hide_below`, `hide_from` compare like `band` (same key names in `style`); a block's `style` object compares key by key; a removed key is `null`.
- **Messages.** `scale.order`: «ترتیب اندازه‌ها درست نیست: هر پله باید از پلهٔ پیش از خود بزرگ‌تر باشد.» / "The steps are out of order: each step must be larger than the one before it."

- [x] **Step 1: Write the failing tests**

```ts
// SchemaForm.test.ts
it('renders an object field as a group of its fields', ...)       // scales.space.m is a number input inside a <details>
it('a group stays closed while it is empty and opens when it has a value', ...)
// entityPayload.test.ts
it('an object field starts as an empty object', ...)             // emptyFor({type:'object', properties:{}}) deep-equals {}
// widgets/Blocks.test.ts
it('a section gap is set from the section style form', ...)      // choose «m» -> value.sections[0].gap === 'm'
it('opening and closing a style form changes nothing', ...)       // value deep-equals before
it('a block style is written under style and removed when cleared', ...)
// pageOps.test.ts: the three new shared cases of Task 9 pass with the existing 'emits exactly the operations of every shared case'
```

```ts
// e2e/content.spec.ts
test('page editor: a section gap is sent as a style operation', async ({ page }) => {
	// as 'page editor: saving sends operations, not the page' (part 2b): open the section style of section 1,
	// choose the gap step «m», save; body.ops == [{op:'style', id:'section-1', style:{gap:'m'}}]
});
// e2e/settings.spec.ts
test('theme: own sizes are a closed group that opens and keeps its values', async ({ page }) => { ... });
```

- [x] **Step 2: Run them and see them fail.** `pnpm -C web/dashboard test -- SchemaForm entityPayload Blocks pageOps`.
- [x] **Step 3: Implement.**
- [x] **Step 4: Run them and see them pass.** `pnpm -C web/dashboard test && pnpm -C web/dashboard check && pnpm -C web/dashboard lint:styles && cargo test -p karb-core --test page_change`. Expected: all pass.
- [x] **Step 5: Screenshots.** The theme form (`settings-theme-*`, `settings-theme-custom-360-light`) and the page editor (`page-editor-*`) gain closed `<details>` rows, so their baselines change. CI's `dashboard-e2e` job regenerates nothing by itself: regenerate them with `pnpm -C web/dashboard e2e:update` under the Docker lock of the brief's rules, then open every changed image and check that the only difference is the new closed rows; list them in the pull request. No `site-e2e` baseline may change.
- [x] **Step 6: Commit**

```bash
git add web/dashboard && git commit -m "feat(dashboard): own sizes in the theme form; section and block style in the page editor (#670)"
```

### Task 13: A phone still holds at the extreme values

**Files:**
- Create: `web/dashboard/e2e-site/scales.spec.ts`
- Modify: `web/dashboard/e2e-site/brands.json` (a site `scales` on the next free port, the `karbaft` theme plus the largest allowed `space`, `type` and `width.narrow` values and the smallest allowed `screen` values), `web/dashboard/e2e-site/serve.mjs` only if a new site needs registering there (read how `looks` is served)

```ts
test('extreme scales: no horizontal scroll at 360 px, axe clean, no foreign requests', async ({ browser }) => {
	// as looks.spec.ts: light and dark, 360 and 1280; the catalogue page; page width == viewport width;
	// axe has no violation; every request stays on the site's origin. No screenshot baseline.
});
```

- [x] **Step 1:** Write it; it runs in CI's `site-e2e` job. Run it locally only under the Docker lock and only if asked.
- [x] **Step 2: Commit**

```bash
git add web/dashboard/e2e-site && git commit -m "test(site-e2e): a site at the extreme scale values still fits a phone (#670)"
```

### Task 14: Records and the line limit of 3b; the draft pull request

**Files:**
- Modify: `docs/adr/0035-scale.md` (an amendment section), `KERNEL.md`, `crates/core/tests/architecture.rs`

- [x] **Step 1: Set the limit to what 3b added**, as in Task 7, against `origin/feat/ui-scale` and its limit. Comment: "Raised to N by Scale opened, a site's own step values and style that names steps (UI primitives stage 3b, `core-change`, #670): about M lines (A before, B after)."
- [x] **Step 2: Amend the ADR.** A site may set its own step values within platform ranges (rung 2) and its heading and body face; a section takes `gap`, `width`, `hide_below`, `hide_from` and a page block `space_after`, `hide_below`, `hide_from`, each naming a step; the rule for them is emitted per page and only for what the page uses; raw values are refused. Consequences: rung 3 waits for the fenced module; per-screen values and layout wait for map stage 5; shadow waits (S8).
- [x] **Step 3: Ledger.** Add "section and block style" to the consumers of the Scale row; add `x-style` to the vocabulary row if it lists keywords.
- [x] **Step 4: Run the kernel's own checks.** `cargo test -p karb-core --test architecture --test sdk_boundary --test theme_scale --test node --test page_change --test definition`. Expected: all pass.
- [x] **Step 5: Commit, push, open the draft**

```bash
git add docs KERNEL.md crates/core/tests/architecture.rs
git commit -m "docs: Scale opened in the ADR and the ledger; kernel limit set to the measured size (#670)"
git push -u origin feat/ui-scale-style
gh pr create --draft --base feat/ui-scale --head feat/ui-scale-style --title "feat(theme): a site's own step values and style that names steps (UI primitives stage 3b) (#670)" --body-file <file under .claude-drafts/>
```

The body says it stacks on 3a, lists each test binary run and its result, both line counts, the screenshots regenerated in Task 12 and that each was opened, the storefront rebuild note of Task 10, and that it waits for the `core-change` label, for 3a to merge and for the order of U12.

---

## Back-out

- **3b alone:** revert it. 3a strips `scales`, `heading_face` and `body_face` when it reads a theme (Task 7), so a site that set them renders with its preset choices again. Section keys and block `style` are ignored by 3a's reader (no `additionalProperties: false`; `section_and_block_schemas_allow_unknown_keys`), so styled pages render unstyled.
- **3a and 3b:** a binary from before this stage cannot read a theme with the new keys (`deny_unknown_fields`) and falls back to the platform's default theme, losing the brand colours. Before reverting 3a, save each affected site's theme without those keys (with 3a running, opening and saving the theme form does it, because 3a reads without them), then revert.
- The map's back-out line for stage 3 ("scale fields are optional ... so stored theme settings stay valid") is right only with this shim; see the report.

## PR #662 (each industry pack gets its own look) and the other changes in the same files

- **#669 (typefaces):** in the base by Task 0's merge. Task 6 converts its per-pair font loading to data; `type_pairs.txt` proves the bytes, and its site-e2e baselines (`type-pairs.spec.ts`) must not change.
- **Part 2b:** in the base. Task 9 extends its `Style` operation and its case file; the edits of its tests are listed in Task 9.
- **#662:** not in the base. It changes `packs/*/pack.json` (looks, density, motion, variants, bands, spacing) and the `two-brands` site-e2e baselines. None of this stage's new snapshots reads `packs/`, so #662 cannot break them. Only stage 2's `packs.txt` (and `pack_fields.txt` if a pack's text moved) changes with it: whoever brings #662 into a branch of this program regenerates those two files in that merge, in a commit of its own, never in a stage 3 code commit. If #662 reaches `feat/ui-change` before Task 0, it is simply part of the base and `packs.txt` already includes it; it then adds coverage, because the packs exercise looks through every task of 3a.

## The kernel line limit

| Part | Kernel lines (estimate) | Where they go |
|---|---|---|
| 3a | about +80 | `theme/scale.rs` about +190 (types, data loading, `Scales::of`, `statics`, faces, fonts, looks, `look_css`); `derive.rs` about −35 (the `match` arms); `site/theme.rs` about −90 (the `choice!` macro, four `*Choice` copies and their `Default` impls, `LookChoice` to `LookId`, plus the shim); `theme/mod.rs` about +15 (labels); `site/page.rs` about −25 (the second `Band`) |
| 3b | about +340 | `scale.rs` about +150 (`ScaleValues`, `values_schema` from the ranges, `check_order`, applying values, faces, the three step enums); `node.rs` about +90 (`Style` keys, `style_allowed`, the mapping, `style_schema`); `page.rs` about +40 (fields, the hide check, `x-style`); `change.rs` about +20; `site/theme.rs` about +30; `definition.rs` and `agent/turn.rs` about +5 |
| Stage 3 | about +420 | |

The map estimated about +50 (+150 −100). This plan comes out higher because the map did not count node style (keys, step names, the mapping between a section's flat keys and the tree), the site's own values with their ranges and order check, the face choice, or the forward-compatibility shim; it does count the −100 the map expected from the enum copies. The data (about 250 lines of JSON) and the per-page rule generator (`crates/server/src/style.rs`, about 80) sit outside `crates/core/src` by design. Stage 1 was estimated at +190 and measured +341; part 2a at about +300 and measured +397. Take this table as a floor, not a promise: expect +400 to +800. Each part's last task sets the measured number. The map's table should be updated with the measured numbers after both parts land (a documents change, not in this stage's pull requests).

## Not in this stage

- **Waits for map stage 4 (Binding, Action):** `bind` and `on` stay refused.
- **Waits for map stage 5 (layout and compositions):** stack, grid, columns, box; per-screen values (columns per breakpoint); a block's own radius, shadow or padding; rebuilding the storefront package from data (U11) and moving its variables onto the scales; saving a site's combination of scales as a named look others can pick.
- **Waits for map stage 6 (motion):** motion as a timeline, entrance effects per node, reduced motion as a publish-time check over the emitted CSS. This stage only moves today's three motion values into data.
- **Waits for the fenced-hatch module (RFC stage 0) and a publish-time check:** rung 3 (a raw value on a typed property), rungs 4 and 5.
- **A founder decision:** shadow as a scale (S8, option b).
- **Not planned:** the dashboard's own tokens (`web/dashboard/src/lib/tokens/tokens.css`) on the scales; the brand presets as a data file (`theme/presets.rs` stays; it is colour, not scale).

## What is not hidden

- 3a changes how every public page's CSS is produced while producing the same bytes. Each move is guarded by a snapshot taken before it, but it touches what karbaft.ir and every customer site render.
- About 86 percent of `looks.html` (30 rules) stays template. A look is "data" only for its 25 values; its motif is still developer-written, and a new motif is a template change.
- Screen sizes are template values, not CSS variables, because `@media` cannot read a variable. A theme package that copied `base.html` before this stage (the storefront's built `themes/active`) keeps its literal breakpoints and lacks the `head_style` block until it is rebuilt.
- A site's own values can make a site ugly, never unreadable: colour is untouched, body size is fixed, ranges and order are checked and a phone layout is tested at the extremes. Taste is not checked.
- The numbers above are estimates.
