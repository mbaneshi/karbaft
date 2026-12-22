# UI Primitives, gap G1: a full-width section. Plan

**Goal.** A page section can be `width: full`: a box placed directly in it (above all a box with a backdrop image) runs from edge to edge of the screen, while its text and every other block stay on the page's measure. Gap G1 of the proof site's list (`docs/adr/0045-the-proof-site.md`), decision E2 (b) of `2026-12-21-ui-primitives-stage5e-proof.md`. **Issue:** #670 (UI primitives program). The founder approved fixing G1 on 2026-12-21.

**No existing page changes.** A page that does not set `width: full` keeps its exact bytes. Every golden, fixture and screenshot baseline passes unrefreshed, except the two this plan names in Task 1.

**Code read** (worktree `ui-g1-section-width`, `origin/dev` at `646e7bc2`): `theme/scale.rs` (`steps!`, `WidthStep`), `site/node.rs` (`Style`, `SECTION_STYLE`, `style_allowed`, `style_schema`), `site/page.rs` (`Section`, `Page::lenient`), `site/change.rs` (`Store::run`), `agent/turn.rs`; `server/src/style.rs`, `public.rs` (`render_page_in`), `pages_cli.rs`, `main.rs`; `themes/default/base.html`, `page.html`, `blocks/box.html`; the tests named below; `StyleFields.svelte`, `Blocks.test.ts`, `e2e/content.spec.ts`, `e2e-site/layout.spec.ts`.

## Decisions (defaults, for the founder's eye)

The first option is the default.

| # | Question | Default | Other option(s) | Why the default |
|---|---|---|---|---|
| G1-1 | Which nodes take `width: full` | **(a)** A section only: one more step of `WidthStep`, which only a section's `width` uses | (b) Also a key of the box | A box directly in a full section already runs edge to edge; a second place for the same choice would need its own measure rules |
| G1-2 | What runs edge to edge in a full section | **(a)** Only a box placed directly in it (its colour, backdrop, veil and height). Every other block keeps the page's measure | (b) Every block stretches. (c) Image blocks and grids too | (b) leaves text with no measure at 1280 px and touching the screen at 360 px; (c) is additive later |
| G1-3 | How the box's text keeps a readable measure | **(a)** The box's inline padding becomes the page's gutter (never less than the card inset), so its content sits on the same lines as every other section's content; its block padding (`pad`) stays | (b) The gutter plus the box's own inline pad. (c) A max width on the box's children | (b) needs one custom property per pad step and indents the text from the page's lines; (c) breaks `align` and stretches buttons |
| G1-4 | How the section reaches the edges | **(a)** On a page that uses the step, the measure moves from `main` to its sections: `main` loses its max width and inline padding, each section gets the gutter as inline margin, a full section gets none. Percentages of the page's own box only, no viewport unit | (b) A breakout, `margin-inline: calc(50% - 50vw)`, with `overflow-x: clip` on `body`. (c) A grid on `main` | `100vw` counts a visible scrollbar, so (b) scrolls sideways on desktops unless overflow is clipped for the whole page; (c) stops margins collapsing between sections, which moves vertical spacing. (a) cannot overflow by construction and keeps block layout |
| G1-5 | Where the rules live | **(a)** In the page's own `<style data-page-style>`, emitted once and only when a section uses the step (`crates/server/src/style.rs`) | (b) Static rules in `base.html` | (b) changes every page's bytes |
| G1-6 | Vertical room | **(a)** Unchanged: the page's top inset stays above a first full section | (b) A first full section sits flush under the header | (b) belongs with the header that floats over the hero (G4, the chrome as nodes) |
| G1-7 | The box's corners | **(a)** The box keeps its own `radius`; the owner picks «بی‌گردی» for a clean edge | (b) Square corners forced in a full section | A forced value would silently override a step the owner chose |
| G1-8 | An older binary | **(a)** A back-out command, `karb pages unfull [--dry-run]`, as motion has `unmotion` | (b) No tool, the record explains | See "An older binary" below: without it the page could not be edited after going back |
| G1-9 | The Persian label | **(a)** «تمام پهنا، لبه تا لبه», beside «باریک، برای خواندن» | (b) «تمام صفحه» | (b) is already the height step's label |
| G1-10 | The assistant | **(a)** The step is in its style schema (generated), and one sentence says what it does and that only a box runs edge to edge | (b) The schema alone | The schema cannot say which block stretches |
| G1-11 | The proof packs | **(a)** Unchanged (`fixtures/proof/*`, `sites/houshkar.ir/pack.json`); the storefront proof's hero adopts the step in a later data change | (b) Change the proof now | The brief; a pack change moves `proof.txt` and twelve baselines |

## The CSS (one bundle, emitted once per page that uses the step)

`P` is the site's `width.page`, `N` its `width.narrow`, both from the site's scales.

```
main{max-inline-size:none;padding-inline:0;--page-gutter:max(var(--space-inset-card),calc((100% - P)/2 + var(--space-inset-card)))}
main>section{margin-inline:var(--page-gutter)}
main>section[data-width="narrow"]{margin-inline:max(var(--page-gutter),calc((100% - N)/2))}
main>section[data-width="full"]{margin-inline:0}
main>section[data-width="full"]>*{margin-inline:var(--page-gutter)}
main>section[data-width="full"]>.l-box{margin-inline:0;padding-inline:var(--page-gutter)}
```

- Every other section is exactly as wide as before: `min(100%, P) - 2 × inset` for a plain one, `min(N, that)` for a narrow one (today's narrow rule stays; the third rule only replaces its `auto` margin).
- Logical properties only, symmetric on the inline axis, so right to left needs nothing more.
- At 360 px the gutter is the card inset (as `main`'s padding was), so the box touches both edges and its text keeps the inset. At 1280 px the box spans the screen and its content is `P - 2 × inset` wide.
- Both themes: the box's colours come from its `surface` and `scrim` as today; nothing colour related is added.
- `>*` and not `>.block`: a module block's root (the shop's) carries no `block` class.

## An older binary

A binary without the step reads a stored page two ways. The public page reads it leniently (`Page::lenient`): the unknown width alone reads as absent, so the section shows on the page's measure and keeps its band, spacing, gap, hiding and blocks. The editor's `page.change` reads it strictly (`change.rs: Store::run`) and answers "stored page corrupt" for the whole page. So the owner gets `karb pages unfull [--dry-run]`: one `page.change` per page that clears `width` on every full section (one revision; every other key stays). A test stands in for the older binary with a step this binary does not know.

## Tasks, tests first

| # | Task | Files | Tests (file: test) |
|---|---|---|---|
| 0 | Base green; kernel lines before (37,298) | none | `cargo test --workspace --locked --no-run`, then the named binaries below |
| 1 | The step (kernel): `WidthStep::Full` with its label; the two doc comments | `crates/core/src/theme/scale.rs`, `site/node.rs`, `site/page.rs` | `crates/core/tests/node.rs: a_section_takes_width_full_and_a_block_does_not`, `an_unknown_width_step_reads_as_no_width_and_only_that`; `page_change.rs: a_full_width_is_set_and_cleared_by_a_style_op`; `layout.rs: the_section_and_block_style_forms_are_unchanged` (its `SECTION_FORM` gains the step: named change 1); `theme_scale.rs: the_page_and_theme_schemas_are_unchanged` (`fixtures/schemas.json` refreshed: named change 2, diff pasted in the pull request) |
| 2 | The CSS | `crates/server/src/style.rs` | `crates/server/tests/node_style.rs: a_full_width_section_emits_its_rules_once`, `a_page_without_full_width_emits_nothing_new`, `full_width_follows_the_sites_own_widths`, `node_css_uses_logical_properties_only` (extended; also no `vw`) |
| 3 | The back-out | `crates/server/src/pages_cli.rs`, `main.rs` | `crates/server/tests/cli.rs: unfull_clears_every_full_width`, `unfull_dry_run_writes_nothing`; `node_style.rs: a_width_step_this_binary_does_not_know_shows_on_the_measure_and_refuses_edits` |
| 4 | The assistant: one sentence | `crates/core/src/agent/turn.rs` | `crates/core/tests/agent_turn.rs: the_style_schema_the_assistant_sees_lists_every_step` (extended: `width` is `narrow`, `full`; the sentence) |
| 5 | The editor: the step in the section's fold (schema driven; a component change only if a test asks for one) | `web/dashboard/src/lib/widgets/Blocks.test.ts`, `web/dashboard/e2e/content.spec.ts` | vitest `a section's width may be full`; dashboard e2e `page editor: a full width is sent as a style operation` (a test-local schema, as motion's, so no baseline moves) |
| 6 | In a browser | `web/dashboard/e2e-site/full-width.spec.ts` (new) | Below |
| 7 | Records | `docs/adr/0670-full-width-section.md` (new), `KERNEL.md`, `docs/adr/0045-the-proof-site.md` (G1 marked done), `crates/core/line-budget/670-full-width-section.txt` (new) | `crates/core/tests/architecture.rs: f20_core_stays_within_its_line_budget` |
| 8 | The whole set, then the draft pull request | none | The brief's list, each to the end |

Kernel lines (estimate): about +6 (the step and its label, two doc comments, the assistant's sentence). The claim file holds the measured number.

## The proof in a browser (Task 6)

`full-width.spec.ts`, modelled on `layout.spec.ts` (pages made through the API on the brand sites `serve.mjs` starts). Two pages with the same sections: `full-width` (a plain text section; a full section holding a box with a backdrop, a heading, a paragraph and a button, and a text beside the box; a narrow section) and `full-width-off` (the same, without the step).

- For the three brands, light and dark, 360 and 1280 px: right to left; no sideways scroll; the box touches both edges of the screen; its heading and the text beside it lie inside the lines of the plain section's text; the plain and the narrow section are exactly as wide as on `full-width-off`; on `full-width-off` the box stops at the measure; axe clean; nothing loaded from another host.
- With the page's box made 17 px narrower than the screen (what a visible scrollbar does), still no sideways scroll.
- Baselines (made in the Playwright container, each file deleted first): `full-width-{light,dark}-{360,1280}.png` and `full-width-off-light-1280.png`, on the brand `karbaft`.
- For the founder: the two 1280 px light pictures copied to `/Users/bm/svelte-rust-stack/.claude-drafts/ui-program/g1/`.

## Back-out

On each site whose pages hold the step: `karb pages unfull --config <cfg> --dry-run`, then without `--dry-run`; then revert the pull request. No migration, no stored shape changed.

## What is not hidden

- Only a box directly in the full section runs edge to edge; a box inside a stack or grid there stays on the measure.
- The rules are written for the default theme's page frame (`main` holding the sections). A theme package that draws its own frame needs its own rule before it offers the step.
- The proof packs do not use the step yet (G1-11), so the storefront proof's numbers do not move in this change.

## As built (2026-12-22)

- Kernel lines: 37,298 before, 37,303 after (+5, not the estimated +6); the claim is `crates/core/line-budget/670-full-width-section.txt`.
- No dashboard component changed (Task 5): the section's fold is drawn from the schema, so its two tests passed as written.
- Task 6's fixture box is aligned to the start, so its title and text are checked to start on the page's line and end inside the measure; the text beside the box is checked to share both lines.
- `dev` moved after the branch was cut at `646e7bc2`; nothing from it was taken in.
