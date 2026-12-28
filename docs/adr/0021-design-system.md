# 0021 — One token structure, separate theme manifests (Rangnameh) · two-way

**Decision (approved 2026-12-07, FD-10).** One design-token source in the Design Tokens Community Group format (primitive, semantic and component tiers, plus a decorative layer never used for text, controls or state), compiled to CSS custom properties, TypeScript and Rust. Theme manifests map semantic tokens per mode and are versioned like packs: Karbaft's dresses the marketing site and dashboard, each customer's dresses its public site. Shared primitives come from a headless, accessible Svelte library, adopted only after an RTL keyboard and Persian-calendar check. Orosi light and dark first. Gates: contrast script, axe, screenshots, Lighthouse budget.
**Timing.** ~~Built after the first paying customer~~. **Amended 2026-12-07 (FD-18):** specified now, built after H0-4, in the four steps of `docs/superpowers/specs/2026-12-07-rangnameh-composer-design.md`; the public site and Composer first, then the dashboard restyle.

> *Free-canvas part of FD-18 lifted, 28 December 2026, FD-80: overlap and layering are now "allowed, with measuring" (`docs/architecture/reviews/2026-12-07-fable/FOUNDER_DECISIONS.md`). The rest of FD-18, including the timing above, stands.*
**Why.** Five surfaces (marketing site, dashboard, public themes, docs, demos) would otherwise drift; sharing the structure while keeping manifests separate lets each brand differ without forking components.
**Supersedes** `docs/architecture/REVIEW_ROUND_2.md` §G ("do not unify admin and public tokens"). Details: `docs/architecture/ARCHITECTURE_BASELINE.md` §20.

## Headless library check (2026-12-08)

Run by the dashboard-kit lane (W1-B, issue #83) against **Bits UI 2.24.0** (Svelte 5, headless, MIT) with `@internationalized/date` 3.12 (Apache-2.0) as its date library. Method: a throwaway route inside `dir="rtl" lang="fa"`, driven by Playwright in headless Chromium at 1280 px and at 360 px with touch emulation; the API was mocked and every request leaving the local origin was recorded.

| Check | Result |
|---|---|
| **Menu** (dropdown, `dir="rtl"`) | Pass. Enter opens on the first item; Arrow Up/Down, Home/End move; in RTL **Arrow Left opens a submenu and Arrow Right closes it**; Escape closes and focus returns to the trigger. Needs the direction set explicitly (below). |
| **Select** | Pass. Arrow keys, Home/End and typeahead move the highlight (`aria-activedescendant` style, focus stays on the trigger); Enter selects; Tab closes; focus returns to the trigger. |
| **Combobox** | Same keyboard engine as Select; pass. |
| **Tabs** | Pass. Direction is read from computed `direction`, so in RTL Arrow Left moves to the next tab; Home/End work. |
| **Dialog** | Pass. Tab cycles inside the dialog (focus trap), Escape closes, focus returns to the trigger. |
| **Calendar / date and range picker** | **Fail.** Jalali month names, Persian weekday initials, a Saturday week start and month navigation are correct with a `PersianCalendar` value and `locale="fa-IR"`. But day numbers render in Latin digits by default, and **the grid ignores direction: Arrow Left always moves one day back**, which in an RTL grid moves the focus visually to the right. |
| **Touch at 360 px** (popover, menu, used for sheets) | Pass. Tap opens, an outside tap closes, content is placed inside the viewport. |
| **Network** | Pass. No request left the local origin; everything is bundled. |
| **Size** | The probe page (calendar, tabs, menu, select, dialog, popover, Floating UI, the date library) built to 232 kB, 61 kB gzipped, as one lazily loaded route chunk. |

**Caveat found while building:** Bits UI's floating wrapper (popover, select, menu content) sets `dir="ltr"` unless told otherwise, whatever the page's `dir`. The dashboard sets it once with `<BitsConfig dir="rtl">` in `routes/+layout.svelte`; a Playwright test pins RTL arrows inside a popover.

**Ruling.** Bits UI passes for menu, select, combobox, tabs, dialog (and sheet, built on its dialog), popover and tooltip. These are built on Bits UI with our own markup and styles, "own the code" style: the wrappers live in `web/dashboard/src/lib/components/`, and screens import only the wrappers, never `bits-ui` directly, so the library can be swapped per component. **The Jalali date and date-range picker are built in-house** (`DatePicker`, `DateRangePicker`, `JalaliCalendar`), using `@internationalized/date`'s `PersianCalendar` only for date arithmetic, with direction-aware arrow keys and Persian digits. Bits UI's calendar can be reconsidered if it starts reading direction in its grid.

## Theme dimensions (2026-12-08, #82, FD-27)

The site theme (`theme` settings v2, `crates/core/src/site/theme.rs`) stores the owner's choices only; one Rust function (`crates/core/src/theme/`, `derivation_version` 1) derives every semantic token from them, in light and dark and for the four band schemes (`light`, `muted`, `brand`, `inverse`). The renderer, the CI contrast gate (`every_preset_passes_every_pair`, plus the dashboard manifest in `crates/server/src/tokens.rs`) and the dashboard's live verdict (`POST /v1/theme/derive`) all call it. The nine dimensions:

| Dimension | Allowed values | Where it applies | Output | v1 |
|---|---|---|---|---|
| Brand colours | preset `orosi` (default), `firouzeh`, `anar`, `zafaran`, `sang`, or `custom` with `primary` and `accent` (`#rrggbb`) | every `color.*` role and band | OKLCH-derived surfaces, text, edges, states and focus in both modes; the exact primary is the light inverse fill and the brand band, the exact accent the call-to-action fill; text on a colour is derived, never fixed white; a colour that cannot serve its role is refused with the pair, ratio and nearest passing colour | built |
| Type pair | `vazirmatn` (800 headings), `vazirmatn-display` (900 headings), `vazirmatn-system` (700 headings, system body) | body and headings | `font.body`, `font.heading`, `font.heading-weight` | built (Vazirmatn is the only vendored Persian face; no foreign font is added) |
| Roundness | `sharp` (2 px), `soft` (8 px, default), `round` (24 px) | controls and cards | `radius.control`, `radius.card` | built |
| Density | `compact`, `comfortable` (default) | page, card and block spacing | `space.inset.*`, `space.gap.*` | built |
| Motion | `none`, `subtle` (default), `expressive` | hover lift and transitions | `motion.fast`, `motion.base`, `motion.distance`; all zero under `prefers-reduced-motion` | built |
| Border | e.g. hairline / none / strong | card and control edges | `border.width.*` | added when the first block needs it |
| Depth | e.g. flat / raised | card and overlay shadows | `shadow.*` levels | added when the first block needs it |
| Icon style | Phosphor `regular`, `fill`, `duotone` | icons in blocks | the sprite symbol set | added when the first block needs it |
| Layout | per block variant | one block | the block's variant | belongs to blocks (R2), not the theme |

Migration v1 → v2 (migration 0015, and `ThemeSettings::upgrade_value` on read, on write and in packs): `primary`/`accent` → `custom`, `radius` → nearest roundness step (a tie goes to the less round step), `scale` dropped (text size becomes a visitor preference). Contrast thresholds are WCAG 2.x AA: 4.5:1 for text, 3:1 for UI edges and the focus ring, measured on the emitted 8-bit colour.

## Amendment: brand v1.0 dashboard manifest (2026-12-09, #121, FD-28, FD-29)

The dashboard manifest (`design/tokens/manifests/dashboard.json`) now sets every colour role in both modes from neutral primitive ramps (`ink`, `ivory`, `teal`, `saffron`, `lapis`; no brand names in tokens). Light: ivory page, white raised, deep turquoise for `surface.inverse`, `text.brand` and `focus.ring`, saffron `accent.default` with ink `on-accent`, `saffron.700` (`#9A6700`) for `accent.edge`, lapis `state.info`. Dark: page `#0A181D`, raised `#11262D`, ivory text, bright turquoise brand and inverse. Red, green and amber states are unchanged; the data series are unchanged except `data.other-dark`, one grey step lighter (`#6E7079`) to keep 3:1 on the new dark raised surface. Beyond `PAIRS`, `crates/server/src/tokens.rs` also gates text on hover and selected surfaces, the focus ring on sunken, and `accent.edge` at 3:1 in both modes. Under FD-29 (tokens and assets, plus only the component edits the gate forces) one component changed: the bazdid tab underline reads `accent.edge`. The logo set and its build script live in `brand/karbaft/`, outside every engine crate.
