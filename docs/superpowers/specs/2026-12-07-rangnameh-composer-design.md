# Rangnameh and the Composer: owner-shaped sites on professional guarantees

**Status:** approved (FD-18, 2026-12-07); build order amended by FD-25 (dashboard kit before R2). **Date:** 2026-12-07. **Builds on:** ADR 0021 (token structure), `ARCHITECTURE_BASELINE.md` §20 (Rangnameh), platform spec `2026-12-06-platform-design.md` §2–3 (site model, changesets). **Changes:** FD-10's timing (see "Decided by the owner").

## Intent

What people see is the product. A business owner judges Karbaft by how their site looks on a phone and how easy it is to change, not by the engine. This spec turns the site model into something an owner can shape themselves, like building with Lego, while everything that makes a site professional stays guaranteed by the platform and cannot be switched off.

It must be right for the long run: the block contract and the token model become one-way doors once real customers' pages depend on them, so they are designed before any screen.

## Why now

The founder used the dashboard on the lab copy of karbaft.ir (2026-12-07) and found the UI and UX unacceptable. Today:
- the dashboard has five screens, all generated from JSON Schema (`SchemaForm`); a page is edited as a raw list of blocks in a generic form; there is no preview while editing, no menus, no media;
- the site has four tokens (`primary`, `accent`, `radius`, `scale`) and one 99-line `base.html` with four block types and no layout choices;
- the public pages are not designed for phones first.

## Goals

1. **Mobile first.** The phone layout (360 px wide) is the primary design; wider layouts are enhancements.
2. **Guarantees, not settings.** Accessibility (WCAG 2.2 AA), RTL, readable contrast, touch targets, keyboard focus, load budget, SEO basics, security headers and Jalali dates hold on every site whatever the admin chooses.
3. **Lego composition.** Admins build pages from a curated catalogue of blocks, choose each block's layout variant, and reorder, add and remove blocks.
4. **Live preview.** Every edit shows immediately in a phone frame and a desktop frame, rendered by the same server code that renders the public site.
5. **Brand by tokens.** Admins set palette, type, roundness and density within platform-defined ranges; invalid combinations are refused with a reason.
6. **One editing path.** People and the AI agent edit through the same draft, preview and publish path, with one history and one audit trail.
7. **Visitor comfort.** Visitors can choose light or dark mode, text size and reduced motion, for themselves only.

## Non-goals

- A free canvas (drag anything anywhere). Ruled out by the platform spec; it breaks mobile, RTL and agent editing.

> *lifted, 28 December 2026, FD-80: this default is no longer a refusal; the rule is now "allowed, with measuring" (FD-80, `docs/architecture/reviews/2026-12-07-fable/FOUNDER_DECISIONS.md`). The text above stays as written.*
- Visitor accounts, favourites or sign-in. Visitors get appearance preferences only (founder, 2026-12-07).
- Custom CSS or HTML from admins in v1. A later, explicitly unsafe escape hatch may come; it is not designed here.
- Third-party themes or a theme marketplace.
- Multi-locale sites (needed by mbaneshi.ir and sample-customer-1.example, FD-17a step 6); the token and block design must not prevent it.

## Anti-goals (failure even if it works)

- An admin can produce an unreadable or inaccessible site.
- The preview differs from what publishing produces.
- A platform update silently changes the look of published pages (fixes may change behaviour and accessibility; a redesign never arrives without the owner choosing it).
- The composer works on desktop only.
- Anything loads from a foreign host (fonts, icons, scripts).

## Constraints

Iranian providers only; no foreign runtime assets (fonts and icons vendored); Persian-first RTL and Jalali; one binary, `cloud` and `onprem` identical; SvelteKit dashboard embedded in the binary; public pages rendered by the Rust server (minijinja) with no Node at runtime; Rangnameh token structure as ADR 0021 states it.

## The three layers of control

| Layer | Owns | Protected by |
|---|---|---|
| **Platform (us)** | The guarantees; the block catalogue and its variants; the token structure and each settable token's allowed range; palette presets (Orosi first); default manifests | Code, versioned with the binary; every block and variant passes the gates before release |
| **Site admin (the business owner)** | Pages and their blocks, variants and content; menus; brand tokens within ranges; which visitor preferences to offer; publishing | Drafts with live preview; validation that refuses guarantee-breaking choices with a reason; history and restore |
| **Visitor** | Light/dark, text size, reduced motion, among the options the admin offers | Stored only in the visitor's browser (`localStorage`); never sent to the server; never changes content |

**Precedence:** platform guarantees > admin choices > pack defaults > platform defaults. Visitor preferences apply on top, only where offered, and cannot break a guarantee (both colour modes of every manifest pass the contrast gate).

## Part 1: tokens (Rangnameh v1)

Implements ADR 0021 and baseline §20 for the public site first.

- **Tiers:** primitive (OKLCH palette ramps, neutrals, type scale, space, radius, elevation, motion, breakpoints) → semantic (surface, text, accent, state, focus, border) → component (per block, optional). Decorative tokens are never used for text, controls or state.
- **Source:** DTCG JSON in the repo, compiled at build time to CSS custom properties, a TypeScript module (dashboard) and a Rust module (renderer). No runtime token compilation from source files.
- **What admins set (the "brand"):** a palette preset or a custom primary and accent colour; a type pair from the vendored set; roundness (none / soft / round); density (compact / comfortable). Each maps to primitive values the platform derives: an admin picks a colour, the platform derives the ramp and both modes. Admins never edit semantic tokens directly.
- **Validation:** deriving a manifest runs the contrast check over every semantic text/surface pair in light and dark. The derivation first adjusts the shades it derives (tints, dark-mode variants, text-on-colour) so that most picks pass; the admin's exact colour is kept wherever it is used as a brand fill. A choice is refused only when the exact colour cannot serve its role at all (for example, as a button background with any readable text colour); the field error names the pair, the measured ratio and a suggested nearest passing colour.
- **Storage:** the `theme` settings group gains a v2 schema (the brand choices above); the derived manifest is computed, not stored. `ThemeTokens` v1 values migrate: `primary`/`accent` → custom colours, `radius` → nearest roundness step, `scale` → dropped in favour of the visitor text-size preference (default size is a platform guarantee).
- **Versioning:** a published site pins the token-derivation version it was published with; a platform update that changes derivation shows the admin a "design update available" preview instead of changing the live site (anti-goal 3).
- **Colour themes per band (prior art: Squarespace, Shopify colour schemes):** from the admin's brand the platform derives a small set of named colour themes (e.g. `light`, `muted`, `brand`, `inverse`), each a complete, contrast-checked set of surface, text, accent and border roles in both modes. Section bands choose a theme by name; nothing on a page picks raw colours.

## Part 2: the block contract v2

- **A block is `{id, type, variant, props}`.** `variant` is new; missing means the type's default variant, so existing pages stay valid without a data migration.
- **The platform declares each block type** in Rust (as `BlockDef` does today) with: label, icon, props schema (with `x-` annotations for the editor), a list of variants (id, label, thumbnail, template), and the limits the guarantees need (max items, required alt text, heading level rules).
- **Sections become layout bands:** a section has a background role (`surface`, `muted`, `accent`, `inverse`) and spacing (`tight`, `normal`, `loose`); the platform picks the actual colours from the manifest, so every band stays readable.
- **Site chrome is blocks too:** header (logo, menu, call-to-action) and footer (contact links, Enamad seal slot, legal links) are site-level block slots with variants, edited in the same composer.
- **Menus:** a `nav` settings group (ordered items: label, page or URL, optional children one level deep); the header renders it. This fixes the "only Blog in the menu" gap.
- **v1 catalogue** (each with 2–3 variants): header, footer, hero, text, cards, image-with-text, image, call-to-action band, FAQ, testimonials, contact links (phone, Bale, email, map link), posts list, and the existing form block (still gated by the leads module and H0). Media (image upload, resize, AVIF/WebP) is required by image blocks and is part of this work, stored through the blob seam with local disk first.
- **Shipped variants are immutable in look (founder, 2026-12-07).** Once a variant is released, later releases may change it only for bug, accessibility, performance or security fixes, which apply to every site automatically. A redesign ships as a **new variant**; the old one keeps rendering as before. The dashboard tells the admin "a new layout is available for this block", and switching is an ordinary draft edit with preview. Variants can be marked deprecated (hidden from the catalogue) but are never removed while a page uses them. Screenshot tests of shipped variants are the guard: a visual diff on an existing variant fails CI unless the change is labelled as a fix. (Prior art: Shopify and WordPress pin themes and make updates opt-in; Squarespace pins major versions; this gets the same safety without carrying old template versions in the binary.)
- **Every variant ships with:** a 360 px and a 1280 px screenshot test in RTL, an axe check, both colour modes, and an agent-readable description (what it is for, when to use it), which the AI agent reads when proposing pages.

## Part 3: the Composer (the dashboard)

- **Layout:** on a phone, two tabs (Structure, Preview) with the edit sheet sliding up; on a desktop, three panes: structure outline, live preview, properties of the selected block.
- **Structure outline:** sections and blocks as a list; add (a catalogue sheet with thumbnails, searchable, grouped by purpose), move up and down and drag on desktop, duplicate, delete, change variant (a visual picker).
- **Properties:** generated from the block's schema as today, but with purpose-built widgets: image picker, link picker (pages, posts, phone, Bale), rich text with a Persian-aware toolbar, list editor for cards and FAQ items. **Rich text stays Markdown in storage** (the toolbar writes Markdown); it is safe to render, diff-friendly and what the agent already edits.
- **New page operations** (added to the simulated set so drafts and agent changesets share them): `page.move_block`, `page.remove_block`, `page.duplicate_block`, `page.set_variant`, and section operations (add, move, remove, set band).
- **Preview:** an iframe of the server-rendered draft, in a phone frame (default) or a desktop frame, updating within a second of an edit; clicking a block in the preview selects it in the outline.
- **Drafts cover the whole site (founder, 2026-12-07; prior art: Webflow, Wix, Framer, Shopify unpublished themes).** Brand, colour themes, `nav`, header and footer slots and visitor-preference options are edited in the same draft as pages. Changesets gain settings operations (`settings.set` per group, with the group's version as the staleness base), and the preview renderer accepts draft settings, so the brand screen previews any page in both modes before anything goes live.
- **Drafts and publishing:** opening a page for editing starts a draft, implemented as a changeset authored by the human; edits replay through the same simulation the agent's changesets use, so preview equals publish. **Publish** applies it (`Auto` for humans with the permission, through a publish command that runs the same simulation; `Ask` for agents as today). Unpublished drafts survive reloads. **One open draft per editor per site;** it gathers ops and is compacted on publish. If the pages it touches changed since the draft began (another person, or an approved agent changeset), publish rebases when the changes do not overlap and otherwise stops and shows both versions side by side for the editor to choose. **History:** each publish is a site-level revision (the pages and settings it changed); restore creates a new draft from a published revision, so restoring is previewed and audited like any edit.
- **Brand screen:** palette presets as swatches, colour pickers with the contrast verdict live, type pairs shown in Persian, roundness and density toggles, all previewed on the home page in both modes.
- **The dashboard itself** is restyled with the Karbaft manifest (same token structure), RTL, mobile first.

## Part 4: visitor preferences

A small, vendored, inline script and CSS on public pages: a preferences control (in the header variant that includes it) offering the options the admin enabled; choices stored in `localStorage` and applied as attributes on `<html>` before first paint; defaults follow `prefers-color-scheme` and `prefers-reduced-motion`. Works with JavaScript off (system defaults apply). No cookie, no request.

## Guarantees and gates (CI)

Contrast script over every semantic pair of every preset in both modes; axe on every block variant; Playwright screenshots at 360 and 1280 px, RTL, both modes; a Lighthouse budget on the karbaft pack's home page (performance ≥ 90 on mobile, accessibility 100); no external hosts in rendered HTML (extends the existing check); touch targets ≥ 44 px; one `h1` per page.

## Build order

This fits FD-17a and the H0 order, with the founder's chosen sequencing: this spec and its plan are written while H0-2…H0-4 are built; implementation starts after H0-4.

1. **R1 tokens:** DTCG source, generator, derivation, contrast validation, `theme` v2 with migration, Orosi light and dark, public `base.html` on tokens.
2. **R2 blocks:** contract v2 (variant, section bands, header/footer slots, `nav`), media upload, the v1 catalogue with gates, karbaft pack updated.
3. **R3 composer:** human drafts as changesets, outline, catalogue sheet, variant picker, widgets, live preview, publish, brand screen.
4. **R4 polish:** visitor preferences, dashboard restyle, agent catalogue descriptions.

Each step ships to karbaft.ir (customer zero) before the next starts.

## Approaches considered

| Approach | Verdict |
|---|---|
| **Server-rendered preview of the draft in an iframe** (the real renderer, fed the changeset) | **Chosen.** Preview equals publish by construction; reuses changeset simulation; one renderer |
| A Svelte copy of the public renderer for instant client-side preview | Rejected: two renderers drift; violates anti-goal 2 |
| Public pages rendered by SvelteKit SSR | Rejected: needs Node at runtime; breaks the one-binary rule |
| Free canvas | Rejected by the platform spec and the founder (Lego, curated variants) |

## Decided by the owner

- Drafts cover site-wide state: brand, menus, header, footer and visitor options are previewed and published like pages (2026-12-07).
- Shipped block variants never change their look; fixes apply automatically, redesigns arrive as new variants the owner opts into (2026-12-07).
- Owners pick a palette; the platform derives colour themes that section bands choose (2026-12-07).

- Mobile first; guarantees are not settings; Lego composition with live preview (2026-12-07).
- Three layers: platform, site admin, visitor (2026-12-07).
- Visitors get appearance preferences only, no accounts (2026-12-07).
- Curated variants, no free canvas (2026-12-07).
- UI becomes core product work: FD-10's "after the first paying customer" is replaced by "spec now, build after H0-4" (2026-12-07; recorded as FD-18 with this spec).

## Calls made by Claude (check these)

- Admins set brand choices, never semantic tokens; the platform derives both modes.
- `scale` is dropped from admin tokens; text size becomes a visitor preference.
- Published sites pin their token-derivation version.
- Header and footer are block slots edited in the composer.
- Media upload is in scope (R2), local disk first. There is no blob seam in the code yet; R2 builds it (trait with local-disk adapter; Arvan S3 later).
- Rich text stays Markdown in storage.
- Contrast: derivation adjusts derived shades first; refusal only when the exact colour cannot serve its role.
- Drafts: one per editor per site; rebase on publish when changes do not overlap, otherwise side-by-side choice; restore creates a draft.
- The plan includes updating ADR 0021 (timing), baseline §20, `.claude/CLAUDE.md` (current-phase line) and FOUNDER_DECISIONS (FD-18) once this spec is approved.
- Lighthouse budget: mobile performance ≥ 90, accessibility 100.

## Left to the builder

Exact variant designs per block; the type pairs offered (vendored, Persian-capable); the drag interaction details; the generator tooling (must run in CI without network); image sizes and formats; debounce timing of the preview.

## Open questions for the owner

None blocking. The headless Svelte primitive library choice stays gated by ADR 0021's RTL keyboard and Persian-calendar check.
