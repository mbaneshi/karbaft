# Shape: the `palettes` block, a few swatches that repaint the page for this visit

**What exists now** (read in the code at `a76d408cc`, 2026-12-28): not built; its pull request #1008 (letters filled with a blend, and a block of colour swatches) is open.

Date: 2026-12-23. Part of #670 (the UI primitives program). One page block that shows two to six named swatches; a tap on one repaints the whole page in that palette, for this visit only. Built on Part A (#869: the site's own tones), after it has merged. No kernel line, no label, no script needed. "Rules for whoever builds this" in `docs/superpowers/plans/2026-12-22-ui-expressiveness-steps-badge-connector.md` apply, all twelve, unchanged.

## What it is

A row of real buttons, each a named palette (for example «گرم», «شب», «دریایی»). The visitor taps one and the page's colours change at once: the surfaces, the text, the accent, every band and card. It is the most direct way to show a client their own colours on their own page, and it is what the salon page needs for a colour that drenches the page.

## Is it possible with no script?

Yes. The choice is carried by native radio buttons, and one rule per palette repaints the page when its radio is checked, using `:has()`:

```
html:has(#pal-2:checked){ --color-accent-default: …; --color-surface-page: …; … }
```

- The radios and their labels are the swatches (a `fieldset` with a `legend`); keyboard (arrow keys, Space) and screen readers work as for any radio group; no script.
- Where the browser does not support `:has()` (`@supports not selector(:has(a))`), the block is not drawn at all, so nobody sees buttons that do nothing: the page is whole in the site's own palette.
- What it cannot do without script is carry the choice to the next page: a radio resets when the page loads again. **This version is page-local on purpose.** An optional later step adds about 0.25 KiB of script (the budget today is 739 of 2,048 bytes) that keeps the choice in the browser's session storage for the visit (not a cookie, not sent anywhere, gone when the tab closes) and sets `data-palette` on the root of every page; it costs the CSS of the palettes on every page of the site, so it is its own decision.

## Where it lives

- Blocks module: one entry `palettes` (group `layout`) in `crates/modules/blocks/src/layout.rs`, props in `layout_props.rs`, template `themes/default/blocks/palettes.html`, a fixture, three catalogue goldens gaining one entry.
- Server: `crates/server/src/style.rs` writes the rules once per page that holds the block. For each palette the server runs the same colour derivation the theme uses (`ThemeSettings::derive`, the kernel's public function) on a copy of the site's theme with the palette's primary and accent, and keeps only the tokens that differ from the site's own, in light and in dark. No kernel change: the derivation is called, not edited.

## Props

| Prop | Allowed | Default |
|---|---|---|
| `title` | text, at most 80 characters, translatable | none |
| `choices` | 2 to 6 entries | required |
| `choices[].name` | text, at most 24 characters, translatable (the button's name) | required |
| `choices[].primary` | one of the site's palette tones (`tone-1` to `tone-6`) or `brand` | required |
| `choices[].accent` | one of the same | required |

A palette is made of the site's **own tones**, never of a raw colour on the page: the page names steps, the theme holds the values. The site's own palette is always the first choice (its name from the first entry is shown as «پیش‌فرض» if the owner does not name it), so the visitor can always go back.

## Guarantees, each with the test that holds each

1. **Contrast for every palette, light and dark.** The derivation's own gate runs on every palette in both modes (text pairs at 4.5 to 1, lines at 3 to 1, as for any theme); a palette the gate refuses is refused when the page is saved, naming the pair. Test: `crates/server/tests/palette_render.rs` gains a case per refusal and a case that every accepted palette's derived tokens pass `PAIRS` in both modes.
2. **Whole and readable without script.** With no script and with `:has()` unsupported the page is the site's own palette and the block draws nothing; with `:has()` it works. Test: render with scripts off; the site browser suite runs with `:has()` (Chromium) and asserts the block is absent under a forced no-support.
3. **Nothing is stored or sent.** No cookie, no request, no script in this version: the block adds no network call and no storage; a test asserts the rendered page has no `<script>` from the block and that its form has no `action`.
4. **Closed values only.** `primary` and `accent` take only tone names and `brand`; a hex value is refused from every write path. Test: `node_style.rs`-style batch for the block's props and the generic save.
5. **Phone and right to left.** At 360 px the swatches wrap, each at least the touch height, none clips; the first is at the inline start. Test: rectangle checks in `web/dashboard/e2e-site/layout.spec.ts`.
6. **Light.** The rules are written only on a page that holds the block, at most 12 KB uncompressed for six palettes in both modes (about 3 KB compressed); nothing on any other page; a test caps it.
7. **Nothing a visitor sees today changes.** A site without the block renders its exact bytes; the 648 frozen theme results do not move (the derivation is called, not changed); three catalogue goldens gain one entry each, named in the pull request.
8. **Same powers for a person and the assistant.** A catalogue entry with one description; the block picker, the outline, packs and the assistant's page operations offer it, with the tones as closed lists.

## What stays out

A free colour picker; a palette made of raw colours; the choice kept across pages in this version; the choice sent to the server or remembered between visits; a dark/light switch (the theme's own mode switch and `theme.mode` do that); a palette that changes fonts, shapes or layout (that is a look, a different thing); more than six palettes.

## Back-out

Remove the block from the page; nothing else is stored.

## Size and cut

One pull request, about 300 lines of Rust, template and rules, tests and baselines (three palettes, both modes, 360 and 1280). One to two days. It needs Part A (#869) on `dev` for the tone names. The session-storage step is a separate, later pull request.

## Decisions (defaults)

| # | Question | Default | Other option |
|---|---|---|---|
| W1 | Script or none | None (radios and `:has()`) | About 0.25 KiB of script to keep the choice for the visit |
| W2 | Page-local or the whole visit | Page-local first | The whole visit (needs the palettes' CSS on every page) |
| W3 | Where palettes get their colours | The site's own tones, by name | Raw colours on the page (refused by the rule that a page names steps) |
| W4 | Browsers without `:has()` | Draw nothing | Draw dead buttons |
| W5 | Derivation | The server calls the kernel's public derive on a copy of the theme | A new kernel function |

The founder's decisions: none needed for the first version; whether the choice should last for the whole visit (W2) is a product choice for him later.
