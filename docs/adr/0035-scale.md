# 0035 — Scale: the design values a site is drawn with, as named steps held as data · two-way

> **Reference for the interface engine (FD-81, 28 December 2026):** `docs/architecture/UI_ENGINE.md`, written by F and approved by the founder. Designs about pages, style, layers and motion refer to it; where this text differs, that document counts.

**Status.** Accepted 2026-12-20 with the UI primitives program (#670; map `docs/superpowers/plans/2026-12-20-ui-primitives.md`, primitive 4; plan `docs/superpowers/plans/2026-12-20-ui-primitives-stage3-scale.md`, Part 3a), built in stage 3a. A kernel change: it needs the founder's `core-change` label. The number is provisional: the next free one at the time of the PR.

**Context.** Before this stage the values every public page is drawn with were written in four places: hard-coded `match` arms in `theme/derive.rs` (radius, space, faces, motion for each theme choice), copies of the four choice enums in `site/theme.rs` (only to carry Persian labels) and a second `Band` in `site/page.rs`, the custom-property part of each look's rule in `themes/default/looks.html`, and literals in `themes/default/base.html` (three breakpoints, two page widths, the largest heading size, one font branch per type pair). A site could not hold its own values, and a value could not be changed without a developer touching code.

**Decision.**

1. **Design values are named steps held as data.** `design/tokens/site-scales.json` holds derivation v1's steps (space, radius, type, width, screen) and the rows each theme choice selects (density's space roles, roundness, the type pairs and their faces, motion); `design/tokens/looks.json` holds the eleven looks (id, Persian label, the values each sets). Both sit with the token source of ADR 0021; `tokens.mjs` does not read them, so no generated file changes.
2. **The kernel resolves them** (`theme::scale`): `Css` (a checked CSS value, kept verbatim), `Scales::of(input)` (the steps with the rows of the site's choices applied), `Scales::statics` (the derivation's 14 non-colour tokens), `face`, `fonts_for`, `looks`, `look`. The derivation reads its non-colour tokens from `Scales`; its colour work is unchanged.
3. **The theme enums are presets over the scales.** `TypePair`, `Roundness`, `Density` and `Motion` keep their stored values and carry their Persian labels; their serde id selects a row of the data. The four settings copies and their macro go; `LookChoice` becomes `LookId`, checked against `looks.json`; there is one `Band`. The theme schema the dashboard reads is byte-identical.
4. **A look is values (data) plus a motif (template).** `ThemeSettings::look_css` writes the value part of the look's rule from `looks.json`; the motif rules (on `.card`, `.hero`, `form.lead`, pseudo-elements, SVG masks) stay in `looks.html`, because they style block markup that only a template holds until blocks are compositions (map stage 5).
5. **Screen sizes, page widths and the heading size are template values**, rendered from the scales into `base.html` and `looks.html` (`theme.screen.*`, `theme.width.*`, `theme.type.display`), because a `@media` query cannot read a CSS variable. No `@media` width is written by hand (a guard test).
6. **The faces a page loads come from its type pair's data** (`theme.fonts`: the files to preload and the `@font-face` blocks, Vazirmatn always first).
7. **A changed default is a new derivation version,** never an edit of `v1` in the data files; `derivation_version` stays 1.
8. **A forward-compatibility shim.** The theme denies unknown keys, so `ThemeSettings::upgrade_value` drops the keys the next stage writes (`scales`, `heading_face`, `body_face`) with a warning, and a theme written by stage 3b reads in this binary without the site's own values.

**Consequences.**
- No stored theme changes and nothing renders differently: snapshots taken before any value moved (the derived CSS of 648 theme combinations, the schemas, the every-block page under every look, type pair, roundness, density and motion) pass unchanged.
- The storefront theme package (`themes/storefront`) is untouched; the marker its build injects after is kept (a guard test). A package built from an older `base.html` keeps its literal breakpoints until it is rebuilt.
- Shadow is not yet a scale (plan decision S8): no rule reads a shadow step.
- About 86 percent of `looks.html` (the motifs) stays template; a new motif is still a template change.
- Stage 3b opens the scales: a site's own step values within ranges, a heading and body face, and node style that names steps.
- Reversal: revert. No stored data changed shape. Reverting stage 3a after 3b has written themes needs those keys removed first (the plan's "Back-out").

**Amendment, stage 3b (Scale opened, 2026-12-21, #670).** Built on the branch `feat/ui-scale-style`; a kernel change with its own `core-change` label.

- **A site may set its own step values (rung 2)** in the theme group's `scales`, in the map's shape (`{"space": {"m": 1.125}}`), within the platform ranges of `v1.ranges` (each step's Persian label, min, max and unit). The body size (`type.md`) and `radius.pill` are not site values. Steps are checked for order (space ascending; type sm <= 1rem <= lg <= xl; screen small < tablet <= desktop; width narrow <= page; motion fast <= base; `scale.order`). A step left to the platform is `null` in the form and stored absent. A site's own value beats its look's.
- **A site may set its heading and body face** (`heading_face`, `body_face`, one of the vendored faces); the page then loads and preloads those faces.
- **A node's style names steps.** A section takes `gap`, `width`, `hide_below` and `hide_from` (stored flat, beside `band` and `spacing`); a page block takes `style: {space_after, hide_below, hide_from}`. A raw value is refused (`style.value`), a key a node kind does not take is refused (`style.not_allowed`), and a style hidden on every screen is refused. The page schema carries `x-style` (the keys per node kind with their steps), and the assistant's `style` operation lists them.
- **The rule for node style is emitted per page and only for what the page uses** (`crates/server/src/style.rs`, logical properties only, after the look's rule). A page that uses none renders the same bytes as before.
- `LATER_KEYS` is empty: this binary reads every theme key it knows.

Consequences of the amendment: rung 3 (a raw value on a typed property) waits for the fenced module and a publish-time check; per-screen values and layout wait for map stage 5; shadow still waits (S8). The space range is set by measurement: the plan wrote every step up to 6rem, which let a site push its page and card insets past what a 360 px phone holds. The site e2e check at the extremes (every step from `2xs` to `2xl` at the top of its range together, the largest type, radius and widths, the smallest screens, in both densities) fits at 2.75rem and overflows at 2.875rem, so those steps stop at 2.75rem; `3xl` is vertical room only and keeps 6rem. Reversal of 3b alone: revert; 3a's reader drops the theme keys and ignores section and block style.

> *lifted, 28 December 2026, FD-80: this default is no longer a refusal; the rule is now "allowed, with measuring" (FD-80, `docs/architecture/reviews/2026-12-07-fable/FOUNDER_DECISIONS.md`). The text above stays as written.*
