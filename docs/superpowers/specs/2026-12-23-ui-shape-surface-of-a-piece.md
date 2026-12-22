# Shape: the surface of a piece (lines, shadow, fills and hover as named steps)

Date: 2026-12-23. Part of #670 (the UI primitives program). One note for five small things that together make a piece look finished: a line, a shadow, a fill, and what a link or a button does under a pointer. A builder holds the pull requests against this note; a reviewer checks them against the same note. Code read on `dev` at `b0a0c356` (nothing compiled, nothing run). Every path is relative to the repository root.

"Rules for whoever builds this" in `docs/superpowers/plans/2026-12-22-ui-expressiveness-steps-badge-connector.md` apply to every pull request below, all twelve, unchanged. The form of this note follows `docs/superpowers/specs/2026-12-22-ui-shape-drawings.md`.

## What it is

Five closed lists, each a style key a person writes in the editor and the assistant writes through `page.change`, never a raw value:

| Item | Key | Where it sits | Status in this note |
|---|---|---|---|
| A line on a box, and lines between a container's children | `border`, `divide` | box; stack, grid, box | Taken in as ruled (the lines-and-order pull request). Not restarted here |
| A shadow | `shadow` | box now; image and frame once Part A has landed | New |
| A fill made from the site's own palette | `surface` (the palette steps) | section, box | Part A already shapes it. This note adds only the header edge (below) and says what stays out |
| What a link or a button does under a pointer | `hover` | any page block, as today | Three steps added to the two that exist |
| The stripe under the header | `header_edge`, a field of the `chrome` settings group | the header | New |

## What the code does today (checked, `dev` at `b0a0c356`)

| Fact | Where |
|---|---|
| A node's look is `Style`, 18 optional step keys, unknown keys refused. No key named `border`, `divide`, `shadow`, `size` or a palette step exists. Part A (steps on a node) and the lines-and-order pull request are not on `dev` | `crates/core/src/site/node.rs:62-137` |
| `hover` has two steps, `lift` and `glow`, on any page block at any depth, not on a section. Both are written only when the site's motion base is not zero. `lift` is also gated by a hover-capable pointer and by reduced motion; `glow` is a 2 px ring in `--color-accent-edge` on a hover-capable pointer, and it replaces the whole `box-shadow` of the node | `crates/core/src/theme/scale.rs:126`, `crates/server/src/style.rs:79-102` |
| Apart from the key, the theme itself moves things under a pointer: every `.btn` and `button` lifts by `--motion-distance` and draws a one-colour edge shadow (`themes/default/base.html:101-104`); a `.card` lifts (`:107`); a quiet button does not (`:180`) | `themes/default/base.html` |
| Link hover exists only in the chrome and the footer: a menu link draws a 2 px bar that scales in, and takes the brand colour (`base.html:72-74`); a footer link turns brand coloured and underlined (`:170`). A link in running text has no hover style at all (it is underlined by the browser) | `themes/default/base.html` |
| No page block can set a shadow. Shadows come from four looks (`soft`, `bento`, `nature` blurred; `neo` a hard offset on cards, forms, the hero and every button), from the header bar (always, `base.html:67`), from `glow`, and from the button's hover edge. The platform also derives a token, `--shadow-overlay`, in both modes; the public theme does not use it, the dashboard does | `themes/default/looks.html:2-8`, `crates/core/src/theme/derive.rs:462-486` |
| The only owner-writable line is the box variant `card`, which carries the hairline class. The theme also draws lines on forms, notices, the table of contents, the frequently-asked rows, the hours table, the price list, the actions box and the quiet button; most looks restyle them. The `divider` block is a level line. `border` and `divide` do not exist | `themes/default/base.html:106-156`, `crates/server/src/style.rs:170-172` |
| Colour steps on a node: the four bands (`light`, `muted`, `brand`, `inverse`) only. A band is a scheme of twelve tokens, derived per mode, every text pair passing 4.5 to 1 | `crates/core/src/theme/derive.rs:40-58,71-103` |
| Gradients: one, the header's edge. It is 3 px, drawn by every `.site-nav` (both header variants and the built-in fallback), runs `accent`, `brand text`, `accent edge`, `accent` across 300 percent of the bar, and drifts (40 times the motion base, about 8 s); it stands still when motion is off or reduced. Its colours are tokens, so it follows the brand and the mode. An owner cannot change or remove it. The `orosi` look also lays a 135 degree gradient behind a mask, as decoration, and `section.band` uses a conic gradient only as a flat colour trick | `themes/default/base.html:67-70,182`, `themes/default/looks.html:11` |
| The derived CSS of 648 theme combinations is frozen by hash | `crates/core/tests/theme_scale.rs: derived_css_is_unchanged_for_every_choice` |
| Rules for node style are emitted per page, only for what the page uses, into `<style data-page-style>`, with logical properties only | `crates/server/src/style.rs`, `crates/server/src/public.rs` |

## Where it lives

- **Kernel** (`crates/core/src`): the step enums `Shadow` and the wider `Hover` in `theme/scale.rs`; the keys in `site/node.rs` (`Style`, `STYLE_KEYS`, `style_allowed`, labels); one sentence per key in `agent/turn.rs`; the chrome field in `site/chrome.rs` and the kernel `header` block's prop in `site/blocks.rs`.
- **Blocks module** (`crates/modules/blocks/src/layout.rs`): the `box` entry declares `shadow` beside its other keys. No kernel line for that.
- **Server**: `crates/server/src/style.rs` writes the rules; `crates/server/src/public.rs` hands the header template its edge; `crates/server/src/pages_cli.rs` and `main.rs` carry the back-out.
- **Theme**: `themes/default/blocks/header.html` writes one attribute on the bar; `themes/default/base.html` writes the edge rules, only when the site chose one. No other template changes. No script.
- **Dashboard**: nothing by hand. The style forms and the settings form are generated; wording goes in `web/dashboard/src/lib/messages/*.ts` with its English counterpart.

## The keys

| Key | Written where | Allowed values |
|---|---|---|
| `border` | the `style` of a `box` | `around`, `above`, `below`, `start`, `end` (as ruled) |
| `divide` | the `style` of a `stack`, a `grid` or a `box` | `line` (as ruled) |
| `shadow` (new) | the `style` of a `box`; later of an `image` and a `frame` | `none`, `soft`, `lifted`, `hard` |
| `hover` (wider) | the `style` of any page block, as today | `lift`, `glow`, and now `grow`, `underline`, `bar` |
| `header_edge` (new) | the settings group `chrome`, a flat field | `drift`, `still`, `line`, `none`; absent means `drift` |

**What a pack writes.**

```json
{ "id": "tile", "type": "box", "variant": "card", "props": {},
  "style": { "surface": "tone-2", "radius": "card", "shadow": "hard", "hover": "grow" },
  "children": [
    { "id": "tile-link", "type": "button", "props": { "label": "…", "href": "/repair" },
      "style": { "hover": "underline" } } ] }
```

The assistant writes the same with `{"op": "style", "id": "tile", "style": {"shadow": "hard"}}`. `header_edge` is a field of the generated `chrome` settings form.

## Each step in words

### `shadow`

A shadow is drawn outside the box, follows its `radius` and `shape`, and never changes its size or what is next to it (a shadow adds no scrollable overflow). It uses colours the derivation already wrote, so no derived token is added and the 648 frozen results do not move.

| Step | What it is | Built from |
|---|---|---|
| `none` | no shadow; it also removes the shadow a look gives the box (a quiet page on the `soft` look) | nothing |
| `soft` | a close, light shadow: a resting card | `--color-overlay-scrim`, a small offset and blur |
| `lifted` | clearly above the page | `--shadow-overlay`, the platform's own two-layer shadow, defined for light and dark |
| `hard` | a solid offset block with no blur, a sticker | the ink of the ground the box stands on (see below), offset 0.375rem towards the end of the line and down |

- **`hard` follows the writing direction.** The offset goes to the inline end: right to left puts it on the left. It is written with one custom property flipped by the page's `dir`, so no physical word appears in the emitted CSS.
- **The colour of `hard`** is the `--color-text-default` of the scheme the box stands in. A box that sets no `surface` reads its own; a box that sets one reads the enclosing section's, copied to a custom property on the section, because the box's own scheme would give the shadow the box's own ink. A sweep proves it reads against the ground (guarantee 7).
- **With `hover: glow`.** The ring is added to the shadow, not put in its place: a page that uses both gets the composed rule; a page that uses `glow` alone gets today's bytes.
- **Forced colours.** A shadowed box is given a one pixel system-colour edge in forced-colours mode, where shadows are not drawn.
- **What a look does.** The node's rule is more specific than a look's rule on `.card`, so the key wins; without the key the look is what it is.

### `hover`, three more steps

| Step | Where it makes sense | What it does | Motion |
|---|---|---|---|
| `grow` | a card, a button, an image | scales to 1.03 by the property `scale`, which composes with `lift` (a transform) and with an entrance | Gated exactly as `lift`: hover-capable pointer, reduced motion off, motion base not zero |
| `underline` | a link, a button, a heading or paragraph with a link, a container of links | the link under the pointer is underlined, in its own colour | None. It is a style change, so it is drawn with motion off too |
| `bar` | the same | the menu's own bar: a 2 px line in `--color-text-brand` draws in under the link | The drawing uses the site's fast transition, which is zero when motion is off or reduced: the bar still appears, at once |

- `underline` and `bar` act on the link under the pointer: the block itself when it is a link (a button), else the links inside it. A block with no link draws nothing and keeps the key (the same rule as `reverse_from`), so `add`, `remove` and `move` never fail on it.
- **The keyboard gets the same.** `underline` and `bar` are also drawn on `:focus-visible`: they are cues, not decoration. (`lift`, `glow` and `grow` stay pointer-only; the focus ring is the keyboard's cue for them, as today.)
- **Contrast.** None of the three changes a colour of text or of its ground. The bar is `--color-text-brand`, which the derivation proves at 4.5 to 1 on page, raised and sunken surfaces and on every band.

### `header_edge`

The stripe under the header, as a choice: `drift` (today), `still` (the same stripe without the drift), `line` (a one pixel line in `--color-border-strong`, which the derivation proves at 3 to 1 on page and raised), `none` (no stripe; the bar's three pixels of room for it go too). Absent is `drift`, and a site that sets nothing renders today's bytes: the attribute is written only for the three other values.

## Fills: what this note adds to Part A

Part A (`feat/ui-node-steps`) already shapes the palette: six tones and three two-stop blends, taken by `surface` on a section and on a box, with every text colour proven on every point of every accepted blend (its decisions E14 and E15 and the tests of `crates/core/tests/theme_palette.rs`). This note only extends it in one way and refuses three others.

- **Added:** the stripe's choice (`header_edge`, above). A blend as the stripe is later (it needs the chrome to register a blend as a use of the page); the four values here need nothing from Part A.
- **A block that is not a section or a box does not get a `surface` key.** A heading, a paragraph, a button and an image stand on the ground of the container they are in, and the contrast of their text is proven against that ground. A leaf with its own fill would need its own proof for every text role. The one leaf whose fill is its point, the button, keeps the accent pair the derivation checks. A tinted card or panel is a box with a `surface`; a tile in a wall is a box in a grid.
- **Still out:** a blend's direction or third stop (a ruled point of the rulings, one sketch of seven), a gradient behind text on a picture that fades towards one edge (the text sits where the veil is thin on some frames, so it is not provable; the box's `scrim` steps stay the flat veils), radial and conic fills, a gradient on text.

## Border and divide, as ruled

Built in the lines-and-order pull request (`feat/ui-lines-and-order`, one pull request with `reverse_from`, a section's `space_after` and two fitted `tracks` presets). Summary of what a builder holds it to:

- `border` is a hairline on a box: all round, or one edge named by the writing direction (`above`, `below` on the block axis; `start`, `end` on the inline axis). It follows `radius` and `shape`; on a box of variant `card` it wins on the edges it names. `divide` is a hairline in each gap between a container's children, along rows and columns, however they fold; the children's boxes do not move.
- One colour and one weight: `--color-border-strong`, 1 px, the token that reads 3 to 1 on the page and card surface of every scheme, bands and palette steps included.
- Output: `border` is one shared rule per step on `.l-box[data-border="<step>"]` with logical properties. `divide` uses the browser's own gap rules on the container; where a browser lacks them the gaps are drawn as today, with no line (the other option, borders on the children, is a ruled decision).
- Out: a line's colour or weight as a step, dashed or double lines, a line on a leaf or a section, a line drawn by a look's motif.

**What this note adds to them.** (1) A box with `border` and `shadow` draws both, the line inside the shadow. (2) `border: around` and `shadow: hard` together are the sticker; the line is inside the offset block. (3) The back-out for `border` and `divide` is the narrowed `karb pages unstyle` of that pull request; this note's keys use the same command (back-out below).

## Two more steps from the site's own tones: a text fill and a wash

Two sites already live from a gradient filling a heading's letters and from a soft wash of several colours behind the page. Part A's blends cover a gradient on a surface (a section, a box); they do not cover these two. Both are closed steps built from the site's own tones, kernel work, and they extend Part A's palette and its contrast gate.

**A text fill (`text_fill`).** A Style key on a `heading` (not on running text), taking a blend step (`blend-1` to `blend-3`, the blends the theme already holds). The letters are filled with the blend, drawn with a clipped background, and the solid text colour stays under it as the fallback. Which part of a heading: the whole heading in this version (a heading is a plain-text leaf; a part of a line needs inline marks in headings, which is its own later step with the inline mark note). Contrast: the heading must stand on a surface the blend's worst point reads against: the gate checks every point of the blend (the same enumeration Part A uses for a blend) against the surface the heading stands on, at 3 to 1 for a heading at the `xl` step or larger (large text) and refuses the key on a smaller size (`style.value`); a blend that fails on its page's surface is refused when the page is saved, naming the pair. Where the browser does not support clipped backgrounds, in forced-colours mode and in print the heading is plain solid text (the fallback colour is the default text colour), so it is whole and readable. No movement: the fill is still under reduced motion because it never moves (a drifting fill is a separate, later question). Kernel about +15 lines (the key and its label), the gate extension about +25.

**A wash (`wash`).** A closed fill for a section or the page: two to four soft blobs of the site's tones over a pale base, drawn as stacked radial gradients (no blur filter, so it is cheap and prints). It enters as two more values of the surface list Part A defines (`wash-1`, `wash-2`), each described in the theme's palette group as a base tone and two to four blob tones with fixed positions, so a page names a step and never a colour. A section takes it as its `band`; the page takes it as its ground (the ground then accepts `wash-1` or `wash-2`, in light mode only, as the plain ground is). Contrast: every blob and the base are held to the paper range (light, hardly tinted: lightness at least 0.93 and chroma at most 0.04 at their centres, the same range the plain ground has), so the text on a wash is derived once, against the darkest point of the wash, and passes everywhere on it by construction; a wash outside the range is refused when the theme is saved. In dark mode the wash is not drawn and the page's dark ground stands. Still under reduced motion; whole in print (the wash is printed as its base colour only). Kernel about +60 lines (the two surface values, the palette storage, the range gate).

**A button with a gradient fill** (the pill buttons on those sites) needs no new step: the `button` joins the `badge` in taking the `surface` key (Part B's rule that a leaf may declare a look key), so `surface: blend-1` fills a button with the same contrast gate; the label's colour is derived against the blend's two ends.

**Tests:** the gate over every point of a text fill and of a wash in light mode (101 samples plus the exact ends); a heading at a size below `xl` with `text_fill` is refused; with no clipped-background support, in forced colours and in print the heading is solid text (rule text asserted and a browser check under `forced-colors`); the wash is absent in dark mode and in print; a page without either renders its exact bytes and the 648 frozen theme results do not move. Back-out: both widen `karb pages unstep`.

Trades: the two sites above (a founder's own), the salon and the mobile shop for the text fill on their one big line; the wash for the salon page and as a quiet ground for the law office's alternative.

## Guarantees, each with the test that holds it

New Rust tests go in `crates/server/tests/surface_steps.rs` and `crates/core/tests/surface_steps.rs` (new); the browser proof in `web/dashboard/e2e-site/surface.spec.ts` (new), modelled on `e2e-site/full-width.spec.ts`.

| # | Guarantee | Held by |
|---|---|---|
| 1 | **A closed list.** A raw shadow, colour or gradient is refused (`style.value`); a key only where it is taken | `crates/core/tests/page_change.rs: a_raw_shadow_is_refused`, `crates/core/tests/node.rs: shadow_is_a_boxs_only_until_a_leaf_declares_it` |
| 2 | **A page that uses none gets today's bytes**, including the header | `surface_steps.rs: a_page_without_the_new_keys_renders_todays_bytes`; the goldens listed below, unrefreshed |
| 3 | **The 648 frozen theme results do not move.** No derived token is added; no pair is added to `PAIRS` | `crates/core/tests/theme_scale.rs: derived_css_is_unchanged_for_every_choice`, `crates/core/src/theme/v1_snapshot.txt` |
| 4 | **The phone contract: nothing overflows a 360 px page** with a hard shadow at the page edge, `grow` on a full-width tile, and a box with `border`, `divide` and `shadow` at `pad` `0` | `surface.spec.ts: nothing scrolls sideways at 360 px` on the three brand sites and the two that hold every scale at its extreme (`scales`, `scales-compact` of `e2e-site/brands.json`) |
| 5 | **A shadow moves nothing.** Every box and every neighbour has the same rectangle with and without the key | `surface.spec.ts: a shadow moves nothing` |
| 6 | **Right to left.** `hard` goes to the inline end in both directions; `start` and `end` borders mirror; the emitted CSS holds no physical word | `crates/server/tests/node_style.rs: node_css_uses_logical_properties_only` and `layout_render.rs: layout_css_uses_logical_properties_only`, their lists grown by the new keys; `surface.spec.ts: hard shadow is mirrored in Persian and English` |
| 7 | **`hard` reads on its ground.** Its colour against the ground behind it is at least 3 to 1 for every section band, every box surface and both modes | `surface.spec.ts: a hard shadow reads on every ground`, sweeping section band (4 and the palette steps) by box surface (none, 4 bands) by mode, reading the computed colours back |
| 8 | **`glow` and `shadow` compose; `glow` alone is today's rule** | `surface_steps.rs: glow_keeps_the_shadow`, `glow_alone_is_unchanged` |
| 9 | **Reduced motion and motion off.** `grow` and `bar`'s drawing are not written when the site's motion base is zero and do not run under reduced motion; `underline` and the bar's final state still show | `crates/server/tests/common/motion.rs: motion_breaches` over a fixture page holding every hover step; `surface_steps.rs: hover_steps_follow_the_motion_setting` |
| 10 | **The keyboard gets `underline` and `bar`.** The same cue on `:focus-visible` | `surface.spec.ts: underline and bar show on focus` |
| 11 | **A hover step on a block with no link draws nothing and is kept** | `surface_steps.rs: underline_on_a_block_without_a_link_draws_nothing`; `crates/core/tests/node.rs: a_hover_step_is_never_refused_for_its_block` |
| 12 | **Contrast of text is untouched.** No text colour, no ground changes; the bar is a token already paired | `crates/core/tests/theme_palette.rs` (Part A) unchanged; `surface.spec.ts`: axe clean in light and dark on three brands for a page holding every step |
| 13 | **The header edge.** Each value draws what it says in both header variants and the fallback; `line` reads 3 to 1; `none` leaves no gap; the default is byte-identical | `surface_steps.rs: header_edge_default_is_todays_bytes`, `header_edge_values_in_both_variants`; `surface.spec.ts: the edge line reads` |
| 14 | **Forced colours** give a shadowed box an edge | `surface.spec.ts: a shadowed box keeps an edge in forced colours` |
| 15 | **No script, nothing from another host, same accessibility tree** for every brand | `surface_steps.rs: the_keys_add_no_script`; `surface.spec.ts` (the reusable parts of `steps.spec.ts`) |
| 16 | **Order of rules.** The node's shadow beats a look's; a look without the key is unchanged | `surface.spec.ts: a node shadow beats the look` under `soft`, `neo`, `bento`, `nature`, `classic` |

## A person and the assistant get the same powers

- **The editor.** The style forms are generated from the step lists, so `shadow` appears on a box and `hover` lists five steps with no component change. `header_edge` is a select in the generated `chrome` form.
- **The assistant.** The `style` operation's schema is generated and lists the keys. `INSTRUCTIONS` in `crates/core/src/agent/turn.rs` gains one sentence each, for example: "A box may take a shadow (soft, lifted, hard, none): a card's depth; hover grow makes a card or button a little larger under a pointer; hover underline or bar marks a link under a pointer. Never write a colour or a shadow value." The assistant is not offered `chrome` settings today, so it does not set `header_edge`; this note does not widen that.

## What stays out

A free shadow value, a shadow colour, a spread or blur as a step (the three steps are the vocabulary); a shadow on a section, a heading, a paragraph or a button (a button's depth is its own hover); an inner shadow; text shadow; a `tint` hover that changes a surface (the derivation pairs the hover surface only with default text, so a tinted card holding muted or brand text is unproven; adding the pairs would move the 648 results); a hover that changes opacity (it lowers contrast); a press state; a hover on a section; a link style for running text (an in-text link must stay distinguishable from its surrounding text without colour alone, so underline-on-hover only is refused there); a blend as the header edge (later); the footer's or the header's own ground (the chrome as nodes).

## Back-out

- `karb pages unstyle --key <key> [--type <type>] [--value <step>] [--dry-run]`, the command of the lines-and-order pull request (it takes `--type` and `--value` to narrow). Run `--key shadow`, `--key border`, `--key divide`, and `--key hover --value grow --value underline --value bar` with `--dry-run`, then without, on each site, before going back to an older binary; then revert. `lift` and `glow` are left alone by the `--value` filter.
- `header_edge`: set it back to the default in the settings form, so the group is stored without the key. An older binary does not know the field, cannot read a `chrome` value that holds it, and draws the default header and footer; so this is done before going back, never after.
- No migration; no stored shape changes. An older binary keeps a block's other keys and shows the block without the key it does not know (Part A's rule).

## Size and cut

| Pull request | Branch | Carries | Kernel | Label |
|---|---|---|---|---|
| 1 | `feat/ui-lines-and-order` (written elsewhere) | `border`, `divide` and its neighbours | about +60, already counted | yes |
| 2 | `feat/ui-shadow-hover` | `shadow` on `box`; `hover` `grow`, `underline`, `bar`; the assistant's sentences; `unstyle` narrowing used | about +45 (enum 12, `Style` field and keys 8, labels and schema 10, `Hover` steps 8, turn sentences 7) | yes |
| 3 | `feat/ui-header-edge` | `header_edge` and the three rules | about +20 (a chrome field, a `header` prop, the check) | yes |
| 4 | `feat/ui-shadow-leaves`, after Part A merges | `shadow` declared by `image` and `frame` | none (the blocks module declares it, using Part A's rule that a leaf may declare a key) | no |

Measured estimates of earlier stages were 1.2 to 2 times the written ones. Each kernel pull request adds its claim file `crates/core/line-budget/670-<name>.txt`. Pull requests 2 and 3 may be one if a reviewer prefers (about +65). The first can start now; the fourth waits for Part A.

## Which of the five trades needs which step

| Step | Trade that needs it most | Why |
|---|---|---|
| `border`, `divide` | law office | a page of rules and margins with no boxes: a rule between cases, a line under a heading |
| `shadow: soft` and `lifted` | dental | soft rounded cards, a calm lift |
| `shadow: hard` | mobile shop | chunky tiles and stickers |
| `surface` blends (Part A) | salon | saturated plum to peach, ribbons of colour |
| `header_edge` | law office | a masthead with no decoration: `none` or `line` |
| `hover: grow` | mobile shop | tiles that answer a finger |
| `hover: underline` | law office | text links that read as type |
| `hover: bar` | surveyor | the field-book panel's own tabs and rows |

The surveyor's square, dense pages need `border` and `divide` and a `hard` shadow only for the corner pins' panel, which `border: around` covers.

## What must not move, and what moves

**Pass unrefreshed at every commit:** `crates/core/tests/fixtures/derived_css.txt` (648 combinations); `crates/core/src/theme/v1_snapshot.txt`; under `crates/server/tests/fixtures/golden/`: `home.html`, `page.html`, `not_found.html`, `every_block.html`, `packs.txt`, `pack_fields.txt`, `packs_v2.txt`, `proof.txt`, `looks.txt`, `type_pairs.txt`, `choices.txt`, `bound_blocks.txt`, `form_outcomes.txt`, `block_errors.txt`, `layout_block_errors.txt`; every screenshot under `web/dashboard/e2e-site/__screenshots__/` and `web/dashboard/e2e/__screenshots__/` (there is none of the chrome form).

**Named moves, each its own commit with its diff read:** `crates/core/tests/fixtures/schemas.json` (page half: `Style` gains `shadow`; `hover` gains three steps; `x-style` of `box` gains `shadow`; theme half none; settings half: `chrome` gains `header_edge`); `crates/server/tests/fixtures/golden/layout_catalogue.json` and `crates/core/tests/layout.rs: the_primitives_declare_their_layout` (`box` lists `shadow`); `crates/core/tests/node.rs: the_motion_form_lists_its_steps`; `crates/core/tests/fixtures/page_ops.json` (new cases, appended); `web/dashboard/e2e/fixtures/settings.json` (`crates/core/tests/settings_form.rs: dashboard_fixture_is_current`); `crates/server/tests/fixtures/golden/catalogue.json` only in pull request 4.

## Decisions (defaults)

| # | Decision | Default | Other options | Why |
|---|---|---|---|---|
| S1 | How many shadow steps | **(a)** Three and `none` | (b) Two; (c) a free value | The five trade directions ask for a soft one, a lifted one and a sticker; `none` is needed to switch a look's shadow off |
| S2 | What colours a shadow | **(a)** Tokens the derivation already wrote | (b) A new derived token | (b) moves all 648 hashes |
| S3 | Where `shadow` is allowed first | **(a)** `box`, then image and frame after Part A | (b) Everything at once | A leaf declaring a key needs Part A's kernel rule |
| S4 | A fill on a leaf | **(a)** No; fills belong to a section or a box | (b) A `fill` key on a button | (b) needs its own contrast proof per text role |
| S5 | Hover steps | **(a)** `grow`, `underline`, `bar` | (b) Add `tint`; (c) add `press` | `tint` is unproven for muted and brand text; `press` needs the pressed state, a second proof |
| S6 | Keyboard parity | **(a)** For the two link cues only | (b) For all five | The focus ring is already the cue for the lifting steps |
| S7 | Header edge values | **(a)** `drift`, `still`, `line`, `none` | (b) Add a blend after Part A | The blend needs the chrome to register a palette use |
| S8 | Colour of `hard` | **(a)** The ink of the section for a box with its own surface, the box's own otherwise | (b) `--color-border-strong` | (b) is also band-remapped and changes the same way; (a) is swept by guarantee 7 |

## The founder's decisions

1. The `core-change` label on pull requests 1 to 3 (kernel).
2. The look of the three new hover steps and the three shadows, once he has seen the proof page beside the dental and mobile-shop sketches.
3. Whether a law office or any site may remove the header stripe (`none`): it is the one decoration every site has had since the first release.
4. The Persian wording of the new labels, defaults for his eye: `shadow` «سایه» («بدون سایه», «ملایم», «بلند», «سخت»); `hover` «واکنش به اشاره‌گر» (adds «بزرگ‌شدن», «خط زیر پیوند», «نوار زیر پیوند»); `header_edge` «لبهٔ سربرگ» («متحرک», «ثابت», «خط نازک», «بدون لبه»).
5. Whether any shipped pack, piece or the proof site adopts the keys: the default is no, as before.

## What could not be determined without a browser

- How the 0.375rem offset of `hard` reads beside a `border: around` on a 360 px tile at the smallest `pad`; proved by sight, then by guarantees 4 and 5.
- Whether the section's copied ink gives 3 to 1 for every nested combination (a banded box inside a banded box); guarantee 7 sweeps it, and if one combination fails the cut is to refuse `hard` on a box whose parent is another box with its own surface.
- That `grow` and an entrance on the same block compose without a jump; the motion checker runs on the fixture page, and a sample is looked at.

## Checked while writing

Read on `dev` at `b0a0c356`: every file, type, function and test this note names as existing. The tests named `surface_steps.rs` and `surface.spec.ts`, the enum `Shadow`, the keys `shadow` and `header_edge` and the values `grow`, `underline`, `bar` do not exist yet.
