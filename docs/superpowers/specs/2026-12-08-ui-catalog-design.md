# The UI catalog: one catalog, one way to change, one test suite

**Status:** approved by the founder, 2026-12-08 (FD-27). **Builds on:** ADR 0021, `2026-12-07-rangnameh-composer-design.md` (Rangnameh), `2026-12-08-three-boxes-dashboard-kit-design.md` (dashboard kit, Bazdid, Daftar). **Changes:**
- Rangnameh Part 1: five theme choices in v1; derivation lives in Rust.
- The kit spec Part 2: catalog entries and the conformance suite.

This document describes the end state. Build order stays in the roadmap issues (#82, #87, #89 first).

## Intent

Karbaft must serve any industry. An architect, a shop and a law office get sites that look truly different, while their staff learn one way to work with lists, forms, calendars and reports. People and the AI agent both build sites with a live preview, and nothing they do can break the rest of the system. On a one-person team this only holds if consistency is enforced by structure, not by care.

## The catalog

Everything visible is a **catalog entry** of one of four kinds:

| Kind | Surface and renderer | Examples | Initial estimate |
|---|---|---|---|
| Component | Dashboard (Svelte kit) | button, Jalali date picker, dialog, data table, chart | ~35 |
| Pattern | Dashboard, data-driven | list → detail, form, calendar, board, chart panel, wizard, timeline, stat | ~8 |
| Block | Public site (Rust/MiniJinja) | hero, cards (bento variant), Orosi intro, pricing, gallery, booking form | ~25 |
| Pack | Both | an industry: entities, pages, a theme preset, workflows | one per industry |

The counts are first estimates, not limits. A module may add specialised entries, such as a 3D product viewer or a booking calendar, through the same path.

**One description per entry, next to its code.** It records:
- id, kind, surface and version;
- props schema;
- the layout variants that are allowed;
- the theme choices it reads;
- slots;
- behaviour on phones (container queries) and at each motion level;
- permissions;
- fixtures (sample props and data);
- for data-driven entries, the **data and operation contract** (below).

Blocks extend today's registry (`crates/core/src/site/blocks.rs`: typed props, JSON Schema, template). Dashboard components and patterns get a description module that the `/dev-kit` gallery reads.

**Generated from the description, never written twice:**
- the editor's property panel (as `SchemaForm` does today);
- the agent's allowed operations;
- the gallery page;
- the conformance tests.

**Who does what:** people, the agent, modules and packs only **compose** entries. Only developers **add** entries, and an entry exists only once it passes the conformance suite. Industries are packs; the catalog grows when a real consumer needs something (KERNEL.md rule of two).

## Data and operation contract (founder rule 2)

Every data-driven entry declares the following. This covers dashboard patterns and public blocks alike: a booking form, a lead form, a product list.

- the **data shape** it reads or collects: scalar, series, ranking or records, with typed fields;
- the **command** it calls, by name, through the existing command layer;
- the **error codes** it can show, each with its message in Persian. Example: a booking form shows "this time is already booked".

Rust is the authority for business rules, permissions and personal-data masking. An entry never decides those itself.

## Preview: faithful and isolated (founder rule 1)

- **Faithful.** Preview renders everything from the draft that would be published: pages, theme, block variants and settings. It uses the same renderer as the live site.
  - **Gap found in the code:** `api/changesets.rs` `preview` renders the draft page, but `public::base_ctx` reads the theme from the live settings. #82 closes this. The draft's settings operations feed the preview context, and a test changes the draft brand colour and sees it only in the preview.
- **Isolated.** Interactions in preview behave as they would live: validation runs and the visitor sees the success or error result. Side effects are simulated, though, and never performed:
  - no SMS or outbox message;
  - no order, lead or booking row;
  - no quota or wallet use;
  - no analytics.

  The renderer marks a preview request. Capability calls in that context go to a simulation sink that records what *would* happen and shows it in the editor.
- **One change format** for people and the agent: changesets with operations, simulated before apply. The agent always runs in `Ask` mode with a before/after preview.
  - Non-overlapping concurrent edits rebase.
  - Overlapping edits are shown side by side for a person to choose.
  - Publishing is atomic and audited, and creates a site revision that can be restored.
- **Pinning.** A published site keeps its derivation and catalog versions. Platform changes reach it as a "design update available" preview.

## Conformance suite (founder rule 4)

Every entry is rendered from its fixtures against every combination of:
- three deliberately different brand presets;
- light and dark;
- 360 and 1280 px;
- motion none and full.

Evidence per combination:
- screenshot against the approved baseline;
- axe clean;
- **behaviour parity across brands:** the same keyboard path reaches the same result, the same error is announced, and the accessibility tree is identical. The tree and the screenshots are evidence; the keyboard walk is the test;
- no hard-coded colour, size or radius;
- public blocks within the effects budget.

A module or pack can add entries but cannot bypass the suite.

**First run: "two brands, one page".** Today's home page and blocks are rendered with the Karbaft theme and a fictional law-office theme. The test covers:
- draft colour change → preview → contrast verdict → publish;
- a deliberately light accent colour;
- the v1→v2 upgrade on the H0-15 fixture database.

**First pattern proof: "one pattern, two businesses".** Daftar's list → detail serves a sales-like entity (amount column) and a case-like entity (client column). Filters, paging, keyboard use and phone cards behave identically.

## Theme and preferences (decisions carried in)

- **Derivation once, in Rust.** One function turns theme choices into every semantic token in both modes, plus the band colour schemes. Three things use it: the server renderer, a cargo test over every preset (the CI contrast gate), and the dashboard's live verdict, which it gets from the server. `tokens.mjs` keeps compiling the static tiers and the fixed dashboard manifest.
- **Three stores:**
  1. **Site theme (`theme` v2).** Brand colours (a preset, or custom primary and accent), type pair, roundness, density, motion, and the derivation version. All nine dimensions are recorded with their allowed values, where they apply and what they output. Five are built in v1; border, depth and icon style are added when the first block needs them, and layout belongs to blocks.
  2. **Block instance.** Variant, band scheme and block options.
  3. **Personal preference.** Dashboard light/dark and density; visitor colour mode, text size and reduced motion. Kept in the browser now, and in the user profile later.

  Name and logo are site identity, not theme. The dashboard look stays fixed (Karbaft), with no per-customer accent colour.
- **Icons.** One vendored Phosphor subset (MIT; regular, fill and duotone) is used by both renderers. It replaces the kit's hand-drawn set.

## Effects budget (founder rule 3)

- Every public block is complete without JavaScript; text and actions are in the HTML.
- **Amended by FD-51 (2026-12-17):** all JavaScript loaded automatically on a public page is capped by tier, gzipped: 10, 35 (default) or 100 KB.
- Specialised features, such as a 3D viewer or particles, load only on the visitor's request, with their own documented budget and a static fallback.
- Reduced motion and touch get the static or subtle version.
- Only permissively licensed code enters: MIT, Apache-2.0, BSD or ISC. Svelte Bits (MIT + Commons Clause) is a visual reference only.

## Agent-built views (later, an experiment)

The agent answers with a **view description**: catalog patterns and components plus data references. It never writes HTML or code.
- Rust resolves the data with permissions and masking; the dashboard renders it with the kit.
- Changing a range happens in the UI, without calling the agent again.
- A missing component becomes a "catalog gap" issue for a developer.

This experiment starts after #87/#89 ship the first patterns.

## Boundaries of the next work

| Issue | In scope | Out of scope |
|---|---|---|
| #82 tokens | Rust derivation; theme v2 and migration; draft theme in preview; base.html and the 4 blocks on tokens; Phosphor subset; kit stand-in tokens absorbed; the two-brands test; dashboard hard-coded colours removed | New blocks; the composer |
| #87 data components | Data table, charts, stat card, Iran map, JSON/diff viewer as catalog components with descriptions, gallery entries and conformance | Screens |
| #89 Daftar UI | List → detail and form patterns on #87; the two-businesses test | Agent views |
| Later | Preview side-effect sink (with the first public data block beyond the lead form), R2 blocks, composer, agent view experiment | |
