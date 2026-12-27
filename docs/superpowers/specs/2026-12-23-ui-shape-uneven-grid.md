# Shape: the uneven grid (`span` and `span_rows`, by screen)

Date: 2026-12-23. Part of #670 (the UI primitives program). A builder holds the pull request against this note; a reviewer checks it against the same note. Every path is relative to the repository root. "Rules for whoever builds this" in `docs/superpowers/plans/2026-12-22-ui-expressiveness-steps-badge-connector.md` apply to this pull request, all twelve, unchanged.

**Place in the package.** This note is item 4-1 of package 4 (`docs/superpowers/specs/2026-12-22-ui-shape-layout-reach.md`, from pull request #840 (the shapes of packages 4 and 5)), refined. Where the two differ, this note wins and item 4-1 is read as superseded. The differences: a span is a value by screen (it was one value for every screen), a span may be `1`, a cell that covers two rows spans two rows that keep the height of their own content (amended, see U3), and the questions of flow, phones, hidden cells and right to left are answered here. Items 4-2 to 4-5 are unchanged.

## What it is

Today every child of a `grid` is one equal cell. This adds two keys to a block that stands directly in a grid: how many columns its cell covers (`span`) and how many rows (`span_rows`). Each is a named step, and each may change by screen, as `columns` does. With them one grid says a bento: a large tile beside small ones, a tall tile beside two short ones, a strip that runs the full width, and the same page folds to a different arrangement on a phone.

It is a look key, not a new block. A person and the assistant write it through the `style` operation of `page.change`, like every other step. No page stored today renders differently.

## What the code does today

| Fact | Where |
|---|---|
| A grid's children are equal cells: `columns` `1` to `6`, by screen (`{base, tablet, desktop}`), or `tracks` (two columns, three presets) | `crates/core/src/theme/scale.rs`; `crates/server/src/style.rs` |
| A value by screen is `Responsive<T>`: one step, or `{base, tablet?, desktop?}`; the arms the owner leaves out carry from the smaller screen; `{base}` alone is refused (`style.value`) | `crates/core/src/theme/scale.rs`; `crates/core/src/site/layout.rs` (`base_alone`) |
| The two wider arms are written inside `@media (min-width: …)` of the site's own `screen.tablet` and `screen.desktop` | `crates/server/src/style.rs`; `design/tokens/site-scales.json` (`v1.screen`) |
| A node's look is `Style`, a struct of optional step enums with `deny_unknown_fields`; three style kinds (a section's keys, the keys every page block takes, the motion keys); each kind and each declaring type has its own generated form | `crates/core/src/site/node.rs` |
| A grid is `display: grid` with one column, its `columns` and `tracks` rules written per screen; its items stretch unless the grid's `align` says otherwise | `crates/server/src/style.rs` (`primitive("grid")`) |
| A block hidden on a screen (`hide_below`, `hide_from`) is `display: none` there, so it takes no cell | `crates/server/src/style.rs` |
| The rules of a page are emitted only for what the page uses, keyed by block id where they belong to one block, into `<style data-page-style>` | `crates/server/src/style.rs`, `crates/server/src/public.rs` |
| Emitted rules are refused if they hold a physical side or size (`left`, `right`, `-top`, `top:`, `bottom`, `margin:`, `{width:`, `;width:`, `height`) | `crates/server/tests/node_style.rs: node_css_uses_logical_properties_only`; `crates/server/tests/layout_render.rs: layout_css_uses_logical_properties_only` |
| `karb pages unmotion` and `unfull` clear a family of keys on every page | `crates/server/src/pages_cli.rs` |

## Where it lives

Kernel: two step enums in `crates/core/src/theme/scale.rs`; two keys, their labels and a fourth style kind, `place`, in `crates/core/src/site/node.rs`; two words in `crates/core/src/site/blocks.rs` (a catalogue entry may not declare a `place` key as its own; no base block may be named `place`); the two keys join the by-screen check in `crates/core/src/site/layout.rs`; one sentence for the assistant in `crates/core/src/agent/turn.rs`. Server: `crates/server/src/style.rs`, `public.rs`, `pages_cli.rs`, `main.rs`. Dashboard: one closed fold in `web/dashboard/src/lib/widgets/BlockCard.svelte` and its wording in `web/dashboard/src/lib/messages/*.ts` with the English twins. No template change. No script.

**Kernel line: yes, about +52 (45 to 75).** `Style` is a kernel struct that `Page::check`, `page.change` and the generated forms all read, so a key cannot live anywhere else. The pull request adds its claim file under `crates/core/line-budget/` and needs the founder's `core-change` label. A kernel-free way exists, decision U6; it is not the default.

## The keys

| Key | Written where | Allowed values |
|---|---|---|
| `span` | the `style` of any page block (kind `place`); one step, or by screen `{base, tablet, desktop}` | `1`, `2`, `3`, `4`, `full` |
| `span_rows` | the same; one step, or by screen | `1`, `2` |

Labels: kind «جای بلوک»; `span` «چند ستون» («یک ستون», «دو ستون», «سه ستون», «چهار ستون», «تمام ردیف»); `span_rows` «چند ردیف» («یک ردیف», «دو ردیف»). The Persian is a default for the founder's eye.

**The kind.** `PLACE_STYLE = ["span", "span_rows", "stay"]`: where a block stands among its neighbours (a third member, `stay`, was added to the kind when it was built; see "stay" below). `style_allowed` admits it on every page block; it is served as `x-style.place`, with a hint on each key, so the section form, the block form, the motion form and every container's form stay byte for byte (the reasoning of decision M5 of stage 6a, `docs/adr/0046-motion.md`).

**What it means.** A block that carries `span` and stands directly in a `grid` covers that many of the grid's columns on that screen (`full`: all of them; `1`: its own column, the same as no key). With `span_rows` `2` it also covers two rows. Anywhere else (a child of a `stack`, a `box`, a section) the keys are kept and draw nothing, so `move`, `unwrap` and `karb pages flatten` never fail on them.

**`stay`** (`off`, `on`; one value or by screen with `base` required). A block that carries `stay: on` on a screen stays in view while its parent scrolls: `position:sticky` with one block-start offset step, the site's own `space.gap-stack`. It works anywhere, not only in a grid. `align-self:start` is written only where the item stretches in the block direction (a grid cell, the item of a row stack); in a column (a stack, a box, a section) it is `align-self:auto`, so the item keeps its width. Turning `stay` off on a wider screen writes `position:relative;inset-block-start:auto;align-self:auto` (never `static`: a box with a scrim needs `relative` for its layer). Where the site's own header stays too, the block's offset is the header's clearance (`--stay-offset`, 6rem, the same room the header already keeps as `scroll-padding`), so the header does not cover the block's top edge; elsewhere it is the gap. A linked piece's instance may carry `span`, `span_rows` and `stay`: they are handed to the body's root, as `space_after`, `hide_below` and `hide_from` are.

## What the output does

The server knows the grid's columns on each screen: its `columns`, carried from the smaller screen where an arm is absent; `tracks` is one column on the base screen and two from the tablet screen; a grid with neither is one column. For every cell that carries one of the keys, it works out the effective value on each screen (an absent arm carries from the smaller screen) and writes, keyed by the cell's id, a rule on each screen where the answer differs from the smaller screen's:

```
.l>.block[id="<id>"]{grid-column:span <the smaller of the span and the grid's columns on that screen>}
.l>.block[id="<id>"]{grid-column:1/-1}        (full)
.l>.block[id="<id>"]{grid-column:auto}        (back to one column on a wider screen)
.l>.block[id="<id>"]{grid-row:span 2}         (only on a screen where the grid has two columns or more)
.l>.block[id="<id>"]{grid-row:auto}
```

(A grid's children are always inside the grid's own element, so the `.l>.block` form holds for every cell. The rule keyed by the grid itself, below, uses the selector spacing and motion already use: `section>.block[id="<id>"]` for a grid directly in a section, `.l>.block[id="<id>"]` for a nested one.) A cell therefore never asks for a column its grid does not have on that screen, and a grid that is one column on a phone stays one column whatever its cells say.

**Rows keep the height of their content.** A cell that covers two rows spans two rows, and the server writes no row height: the grid's rows stay as tall as their own cells (`grid-auto-rows` stays `auto`), and the cell shares its extra height between the two rows it covers. A tile of two rows is therefore as tall as the two rows it spans, however tall each is. (Amended after a measurement on a real sample page: with equal rows, `grid-auto-rows:1fr`, every row took the height of the tallest one, a wide picture card at the bottom; the grid grew from 793 to 1007 px, the two small cards beside the lead card held 214 px of empty space each where rows by content leave none, and the lead card's own empty space fell from 509 to 296 px. `rows: equal` stays an additive option, U3.)

**A tile fills its cell.** A block in a grid stretches to its cell unless the grid's `align` says `start`, `center` or `end`; a `box` (the usual tile) therefore fills the cell it spans, and its own surface covers it.

**The questions, answered.**

| Case | What happens |
|---|---|
| A phone | Spans are by screen, so a tile may be `full` on the base screen and `2` from the desktop screen, or one column wide and two rows tall on the base screen of a two-column grid. A span above the grid's columns on that screen is cut to the columns; a row span on a one-column screen draws nothing |
| More children than cells | The grid adds rows. Children are placed in stored order, and a cell never moves back before an earlier one. No child is dropped or hidden |
| A cell does not fit the rest of its row | It starts the next row and the cells after it follow; the room it leaves at the end of the earlier row stays empty. A pack whose spans add up to the columns leaves none |
| Dense packing | Not offered (decision U4): it would draw a later cell in an earlier gap, so the order on the screen would differ from the order a keyboard and a screen reader meet |
| A cell hidden on a screen | It takes no cell there; the cells after it place themselves as if it were absent. |
| Right to left | Columns count from the inline start, so the same stored page mirrors. The server writes no physical side |
| A grid with `tracks` | Its two columns are the columns: `full` and `2` cover both; `span_rows` works as in any grid. `tracks` with `columns` is still refused |
| A span outside a grid | Kept, draws nothing (decision U7) |
| A span of `1` | Stored as written, drawn as no key; it is how a wider screen goes back to one column |
| The gap | A cell that covers n columns also covers the n minus 1 gaps between them, as the grid does |

## What a pack writes

The mobile shop's first screen: a six-column bento on the desktop screen, a two-column one on the phone, written in the order the tiles read.

```json
{ "band": "brand", "width": "full", "blocks": [
  { "id": "bento", "type": "grid", "props": {},
    "style": { "columns": { "base": "2", "tablet": "4", "desktop": "6" }, "gap": "m" },
    "children": [
      { "id": "b-title", "type": "box", "variant": "card", "props": {},
        "style": { "surface": "light", "span": { "base": "full", "tablet": "2" }, "span_rows": { "base": "1", "tablet": "2" } },
        "children": [] },
      { "id": "b-device", "type": "box", "props": {},
        "style": { "surface": "tone-1", "span": { "base": "1", "tablet": "1", "desktop": "2" }, "span_rows": "2" },
        "children": [] },
      { "id": "b-buy", "type": "box", "variant": "card", "props": {},
        "style": { "surface": "inverse", "span": { "base": "1", "tablet": "1", "desktop": "2" } }, "children": [] },
      { "id": "b-fix", "type": "box", "variant": "card", "props": {},
        "style": { "surface": "light", "span": { "base": "1", "tablet": "1", "desktop": "2" } }, "children": [] },
      { "id": "b-where", "type": "box", "variant": "card", "props": {},
        "style": { "surface": "light", "span": { "base": "full", "tablet": "2" } }, "children": [] },
      { "id": "b-more", "type": "box", "props": {},
        "style": { "surface": "tone-2", "span": "2", "hide_below": "desktop" }, "children": [] },
      { "id": "b-links", "type": "box", "props": {},
        "style": { "surface": "tone-1", "span": "2", "hide_below": "desktop" }, "children": [] } ] } ] }
```

(The tiles' own children are left out. The palette steps and `surface` values are those of the plan's Part A.) What the grid draws, in stored order and reading from the inline start:

| Screen | Columns | Rows |
|---|---|---|
| Base (phone) | 2 | title (both columns); device (column 1, two rows) beside buy, then fix (column 2); where (both columns); the last two cells are hidden |
| Tablet | 4 | title (columns 1 and 2, two rows), device (column 3, two rows), buy (column 4), fix (column 4, second row), where (columns 1 and 2), the last two cells hidden |
| Desktop | 6 | title (1 and 2, rows 1 and 2), device (3 and 4, rows 1 and 2), buy (5 and 6, row 1), fix (5 and 6, row 2); third row: where (1 and 2), more (3 and 4), links (5 and 6) |

On the tablet screen the last row is the where tile alone with two empty columns beside it: spans that do not add up to the columns leave room, by the rule above. (A pack that wants none writes `span: "full"` on the tablet arm of `b-where`.)

The assistant writes `{"op": "style", "id": "b-device", "style": {"span": {"base": "1", "desktop": "2"}, "span_rows": "2"}}`, and `{"op": "style", "id": "b-where", "style": {"span": "full"}}`. It is told, in one sentence appended to `INSTRUCTIONS` in `crates/core/src/agent/turn.rs`: "A block inside a grid may take span (1, 2, 3, 4, full: how many columns its cell covers) and span_rows (1, 2), each one value or by screen; where the grid has fewer columns the cell takes what there is."

## Guarantees, each with the test that holds it

New Rust tests go in `crates/server/tests/layout_reach.rs` (new file) and `crates/core/tests`; the browser proof is `web/dashboard/e2e-site/layout-reach.spec.ts` (new), modelled on `e2e-site/full-width.spec.ts`: pages made through the API on the sites `e2e-site/serve.mjs` starts. Both are extended by later items of the package.

| Guarantee | Held by |
|---|---|
| **The phone contract: nothing overflows a 360 px page.** | `layout-reach.spec.ts: nothing scrolls sideways at 360 px`, on the three brand sites and on the two sites that hold every scale at its extreme (`scales`, `scales-compact` of `e2e-site/brands.json`), with a six-column grid whose cells span 4 and `full` and a one-column grid whose cells span 4 |
| **A cell never covers a column its grid does not have on that screen.** | `layout_reach.rs: a_span_never_exceeds_the_columns_of_its_grid_on_any_screen` (grids of 1 to 6 columns and of each `tracks` preset, every span value on each of three screens, every emitted rule read back); `a_row_span_is_dropped_on_a_one_column_screen` |
| **A span by screen carries from the smaller screen.** | `layout_reach.rs: an_absent_arm_carries_from_the_smaller_screen`, `a_cell_goes_back_to_one_column_with_span_one`; `crates/core/tests/page_change.rs: a_span_with_only_its_base_is_refused` |
| **A two-row cell spans two rows, and no row height is written.** | `place.rs: a_lead_card_takes_two_by_two_from_the_tablet_and_one_cell_on_a_phone` (the rule `grid-row:span 2` is there and no `grid-auto-rows` anywhere), `a_row_span_counts_for_nothing_on_a_one_column_grid`; in the browser, a two-row tile ends where the second of its rows ends, within 1 px |
| **No child is lost; the reading order is the stored order.** | `layout_reach.rs: every_child_is_drawn_once_in_stored_order`; in the browser, for each pair of neighbouring cells the row start never decreases and, within a row, the inline start never moves back, at 360 and 1280 |
| **Hidden cells take no place.** | `layout_reach.rs: a_hidden_cell_takes_no_cell`; the browser measures the shop bento at each of three screens with its last two cells hidden |
| **Right to left.** | `node_style.rs: node_css_uses_logical_properties_only`, one new batch with the same refused list; in the browser the same page in Persian and in English: every tile's rectangle is the mirror of its twin (its inline start measured from the opposite edge), within 1 px |
| **A tile fills the cell it covers.** | `layout-reach.spec.ts: a box fills the cells it spans` (the box's rectangle equals the cell's, with `align` unset), and `a grid that aligns to start lets a tile keep its own height` |
| **No raw value.** | `crates/core/tests/page_change.rs: a_raw_span_is_refused`, `a_span_of_five_is_refused`, `a_third_row_is_refused`; `crates/core/tests/node.rs: place_keys_are_allowed_on_every_page_block_only`; `crates/core/tests/layout.rs: a_container_may_not_declare_a_place_key_as_its_own` |
| **A span outside a grid is harmless.** | `layout_reach.rs: a_span_outside_a_grid_is_kept_and_draws_nothing`; `cli.rs` and `page_change.rs`: `move`, `unwrap` and `flatten` keep a page that holds one |
| **No script, nothing from another host.** | `layout_render.rs: no_layout_template_has_a_script` (unchanged); `layout_reach.rs: the_package_adds_no_script` (the count and the bytes of `<script` are equal with and without every span) |
| **Only what a page uses is emitted, and a page with no span gets today's bytes.** | `layout_reach.rs: a_page_without_a_span_renders_todays_bytes` (against a snapshot committed on the base alone, before any code moves), `only_the_spans_in_use_are_emitted` |
| **Every tile passes the conformance axes.** | `layout-reach.spec.ts`: three brands, light and dark, 360 and 1280, the same accessibility tree per brand, axe clean, nothing from another host; baselines on the brand `karbaft` only: `layout-reach-{light,dark}-{360,1280}.png` of the bento above |
| **The assistant and the editor get the same powers.** | `crates/core/src/site/change.rs: ops_schema` unions the kind (the schema fixture moves, below); `web/dashboard`: the fold is closed by default, shown on a block that stands in a container, and does not move any existing screenshot |

## What must not move, and what moves

**Pass unrefreshed at every commit:** `crates/core/tests/fixtures/derived_css.txt` and `crates/core/src/theme/v1_snapshot.txt`; under `crates/server/tests/fixtures/golden/`: `home.html`, `page.html`, `not_found.html`, `every_block.html`, `packs.txt`, `pack_fields.txt`, `packs_v2.txt`, `proof.txt`, `looks.txt`, `type_pairs.txt`, `choices.txt`, `bound_blocks.txt`, `form_outcomes.txt`, `block_errors.txt`, `layout_catalogue.json`, `catalogue.json`; `web/dashboard/src/lib/messages/field-codes.json`; `web/dashboard/e2e/fixtures/preview.json`, `settings.json`; every screenshot under `web/dashboard/e2e-site/__screenshots__/` and `web/dashboard/e2e/__screenshots__/`; the section, block and motion forms (`crates/core/tests/layout.rs: the_section_and_block_style_forms_are_unchanged`, `crates/core/tests/node.rs: the_motion_form_lists_its_steps`); the theme half of `crates/core/tests/fixtures/schemas.json`.

**Named moves, each its own commit with its diff read and pasted into the pull request:**

| File | Why |
|---|---|
| `crates/core/tests/fixtures/schemas.json` (page half) | `Style` gains `span` and `span_rows`; `x-style.place` appears; the `style` operation's union gains both |
| `crates/core/tests/fixtures/page_ops.json` | New cases, appended; no kind is added |

A diff in any other golden is a bug to fix. The generated files are regenerated with `UPDATE_GOLDEN=1`, never merged by hand.

## What stays out

A cell placed at a chosen row or column; named areas (a bento drawn as a 12 by 6 area template cannot be said; the six-column form above is the nearest a page can write); dense packing; a span over four columns; a third row (`span_rows` stays `1` and `2`: a bento taller than three rows nests a grid); a span on a child of a stack, a box or a rail; a span in units of the container; a grid that sets its own height or a block that takes the rest of its container's height (a separate item); a tile's contents sized by the cell.

## Back-out

`karb pages unstyle --key span --key span_rows --key stay [--dry-run]` (new, beside `unmotion` and `unfull` in `crates/server/src/pages_cli.rs`, and the one tool the later keys of the package reuse): one `page.change` per page that clears the named keys on every node, one version each, every other key kept. It prints `page <slug>: cleared <n>`. Run it with `--dry-run`, then without, on each site before going back to an older binary; then revert the pull request. A saved piece (composition) is never edited, so `unstyle` does not change one: it names every saved piece whose body still holds a named key and ends with an error instead of a clean success while any remain (`--dry-run` too). Each saved version is a row and a new version keeps the old row, so the steps are: replace the piece (a new version without the keys, its uses moved to it) or detach its uses; remove the old version (`composition.remove`, which refuses while a page or a piece still places it); then run `unstyle` again (after a detach, which copies the keys onto the page). An older binary cannot read a piece that holds a key and hides it on every page that links it (the page itself still shows). No migration; no stored shape changes.

An older binary does not know the keys. From Part A of the expressiveness plan on it keeps the block's other keys and shows the block without these two; before Part A it reads that block's whole style as none and refuses to edit the page. `layout_reach.rs: a_key_this_binary_does_not_know_refuses_no_public_page` stands in for the older binary. Tests: `crates/server/tests/cli.rs: unstyle_clears_only_the_named_keys`, `unstyle_dry_run_writes_nothing`.

## Size and cut

One pull request from `dev`, opened as a draft, saying `Part of #670` (the UI primitives program). About 850 changed lines (kernel about +52; server about 260; dashboard about 60; tests, fixtures and baselines the rest), one and a half working days. Commits, in this order: (1) the snapshot of today's bytes and the by-screen reader, committed alone on the base; (2) the two enums, the keys, the kind, the schema and the kernel tests; (3) the rules for spans and the caps; (4) hidden cells; (5) the editor fold and the words; (6) the back-out command; (7) the browser spec and its baselines.

## Decisions (defaults)

The first option is the default.

| # | Question | Default | Other option | Why the default |
|---|---|---|---|---|
| U1 | A span by screen | **(a)** A value by screen, `Responsive`, like `columns`: one step or `{base, tablet, desktop}` | (b) One value for every screen, cut to the grid's columns | One value cannot say "the whole row on a phone, a third of the grid on a desktop", nor "one column wide on a two-column phone, two columns wide on a six-column desktop". Both are the first screen of a shop; (b) leaves a phone with the desktop's idea cut down |
| U2 | `1` as a value | **(a)** Allowed, drawn as no key | (b) Absent only | A wider screen needs a way back to one column |
| U3 | Rows of a two-row cell | **(a)** Rows keep the height of their own content; the cell spans two of them (amended) | (b) A grid key `rows: equal` the owner sets, rows of equal height | Measured on a real page: equal rows made every row as tall as the tallest (grid 1007 px against 793, small cards 214 px empty against 0), because one wide picture card needed a tall row. Rows by content cost nothing and leave only the ordinary equal height of a row. (b) is additive, for a designer who wants identical rows |
| U4 | Flow | **(a)** Sparse, in stored order; no dense packing | (b) A grid key `flow: dense` | Reading, keyboard and screen-reader order stay the order the page was written in. (b) is additive and could be offered for a grid whose cells hold no link or input |
| U5 | Rows | **(a)** `1` and `2` | (b) Up to `3` or `4` | Three rows already say a bento; a taller one nests a grid. (b) is additive |
| U6 | Where the key lives | **(a)** Two style keys of a fourth kind, `place` | (b) A layout block `cell` that holds one block and carries the two as props | (b) needs no kernel line and no label, at the price of one more level in every tile's tree (the depth limit is 8), a wrapper the assistant has to remember, and a span that cannot be put on any block directly. It is the way to ship without the founder's label if the label is the bottleneck |
| U7 | A span outside a grid | **(a)** Kept, draws nothing | (b) Refused when saved | (b) makes `move`, `unwrap` and `karb pages flatten` fail on a page that holds one |
| U8 | A span above the grid's columns on a screen | **(a)** Cut to the columns there | (b) Refused when saved | One rule for every grid and screen, and no page can ask for a column that is not there |
| U9 | A note in the editor where a screen leaves empty cells | **(a)** None | (b) A quiet note on the grid's card | (b) needs a layout simulation in the dashboard; additive |
| U10 | Which grids | **(a)** Every grid, including those with `tracks` | (b) Only grids with `columns` | A grid of two tracks is still a grid; `full` on it is the common case |

## The founder's decisions

None migrates stored pages; none changes what an existing site shows.

1. The `core-change` label on the pull request (about +52 kernel lines), or the kernel-free `cell` block of U6 instead.
2. Whether a span by screen is what he wants the assistant and the owner to see (U1), the one change from the written shape of item 4-1.
3. The Persian wording of the two keys and the kind.

## What could not be determined without a browser

Each line is a contract a rule must keep; if the browser shows a rule above does not keep it, change the rule, keep the contract, and say so in the pull request.

- That a later screen's rule replaces an earlier one for the same cell as written, and that `grid-column:1/-1` covers both columns of a grid with `tracks`.
- That a two-row tile ends where the second of its rows ends in each engine, with rows that follow their content.
- That a box in a spanned cell fills it under every look, with each of the three brands' card styles.
- Firefox and Safari altogether: the site suite runs Chromium only.
- Not measured: the kernel line count (measure again on the branch, and correct the claim file); whether any dashboard screenshot moves (the new fold is closed by default, as the motion fold was).
