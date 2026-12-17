# Language layer slice 2b: every page block and its list items translatable, plus a dashboard view

> Execute inline with `superpowers:executing-plans`. Spec: `docs/superpowers/specs/2026-12-17-language-layer-design.md`, ADR `docs/adr/0028-language-layer.md`. Issue draft: `language-layer-2b-list-items`.

**Goal:** a page with cards, FAQ, services, team and the other built-in blocks can be translated and published in a second language, and an owner can do it on a dashboard screen.

**Why (found while planning):** slice 2a translates only `hero` and `text`; any page with another built-in block cannot be published in a second language (`translation.incomplete`/untranslatable). That is most real pages.

## Rulings (made at planning time)

- **R1 No item ids; content-addressed paths.** The issue draft said "stable ids". Giving every list item an id needs an `id` field on nine item structs, a page-save hook, a backfill for existing pages and editor changes. A list-item translation is instead keyed by the block, the list, the prop and a hash of the base text: `block:<id>/<list>/<prop>#<hash16>` (hash = `source_hash` of that prop's base text). Reordering, inserting and deleting items cannot attach a translation to the wrong item. Cost: editing the base text of an item orphans its translation (it shows the base text again and the dashboard lists it as missing) instead of showing a stale one; two items with identical text share one translation. Existing paths (`block:<id>/<prop>`) are unchanged.
- **R2 Which props.** Visible text only, never links, image sources, ids, phone/email, form targets. Table in `translatable.rs` (`SPECS`).
- **R3 Module blocks** (shop, booking widgets from modules) stay untranslatable: pages with them still cannot be published in a second language (slice 4).
- **R4 Dashboard** reads and writes through the existing commands (`translation.set` / `translation.delete`); one read endpoint returns base text, translation and state per path. No new kernel table.

## Tasks

1. **Core: `SPECS` table + list paths.** Extend `page_fields`, `apply_page`, `untranslatable_blocks` in `crates/core/src/site/translatable.rs`. Tests (`crates/core/tests/translatable.rs`): every built-in page block type has a spec or is explicitly listed as having no text; list items produce `#hash` paths; reorder keeps each translation with its text; deleting an item drops only its path; identical texts share a path; edited base text shows as missing; links/src are never listed.
2. **Core: command validation.** `translation.set` accepts the new paths, refuses a hash that matches no current base text (`translation.unknown_field`), and a page with cards/FAQ is publishable once complete. Tests in `crates/core/tests/translation.rs`.
3. **Server: render.** `/en/<slug>` shows translated list items. Test in `crates/server/tests/language_public.rs` with cards and FAQ.
4. **Importer + template.** `karb translations import` already takes paths; add `karb translations missing --lang <l>` printing a JSON template (path, base text) for every untranslated field. Docs: `docs/guides/translations-file.md`.
5. **Read API for the dashboard.** `GET /api/translations/{lang}/{type}/{id}` (permission `translation:write`) returning `{fields:[{path,label,base,text,state}],published}`; state is `missing|done|orphan`. Tests in `crates/server/tests`.
6. **Dashboard screen.** `web/dashboard/src/routes/translations`: language tabs, page list with progress, side-by-side editor, publish toggle. Persian-first RTL; no foreign assets. Vitest for the pure helpers; e2e smoke if the existing suite has a pattern.
7. **Docs, budget, gate.** ADR 0028 slice 2b paragraph, `KERNEL.md` if needed, F20 budget if core grows, `cargo fmt/clippy/test`, web checks.

## Review focus

- Page with an item whose text is empty or whitespace.
- Two blocks with the same list text.
- Page where a block id is missing.
- Persian site byte-identical (golden test).
- Pool: no new connection held across pool calls (slice 2a lesson).
