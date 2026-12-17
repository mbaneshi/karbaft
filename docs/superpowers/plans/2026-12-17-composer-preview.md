# Composer, first slice: edit a page beside its live preview

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans.

**Goal:** On a wide screen, the page editor shows the unsaved page drawn by the real renderer beside the form, updating as the owner edits; blocks can be reordered by dragging; a phone keeps the form with a button for the preview.
**Architecture:** The existing preview endpoint (`POST /v1/theme/preview`) learns to draw a draft page given in the request. The page editor reuses the theme screen's debounced preview frame. Reordering extends the block editor widget with pointer dragging next to its keyboard buttons.
**Tech Stack:** Rust (axum), SvelteKit 5, Vitest, Playwright.
**Spec:** `docs/superpowers/specs/2026-12-17-experience-program-design.md` (workstream 4, desktop first)

## Global Constraints
- The preview writes nothing and sends no visit (same as the theme preview).
- Persian, RTL; WCAG 2.2 AA; every drag has a keyboard equivalent (the existing move buttons).
- No new runtime dependency; no foreign asset.
- A draft page that fails `Page::check` is refused with the same field codes the editor shows.

## Review Focus
- A half-typed draft (invalid props): keep the last good preview, no flicker to an error.
- Rapid edits: an older response never overwrites a newer one.
- A draft whose slug matches a published page: preview shows the draft, never saves it.
- Dragging with the keyboard focus on a field: typing is not hijacked.
- Phone width: no preview column, no horizontal scroll.

### Task 1: Server draws a draft page
**Files:** Modify `crates/server/src/api/theme.rs`; Test `crates/server/tests/theme_preview.rs`
**Interfaces:** `PreviewBody` gains `draft_page: Option<Value>` (`{slug, title, doc}`).
- [ ] Tests: a draft with a new block draws it and the stored page is unchanged; a draft with an unknown block type or bad props returns 422 with the block's pointer codes; no draft keeps today's behaviour; a draft for a slug that has no stored page still draws.
- [ ] Run (FAIL); implement with `Page::check` then `public::render_page_drafts`; run (PASS); commit.

### Task 2: A page preview component
**Files:** Create `web/dashboard/src/routes/e/[type]/[id]/PagePreview.svelte`, `PagePreview.test.ts`; Modify `src/lib/api/settings.ts`
**Interfaces:** `previewDraftPage(draft: {slug, title, doc}, signal?) -> Promise<SitePreview>`; component props `{ draft: {slug, title, doc}, width: 'phone' | 'desktop' }`.
- [ ] Tests: debounces (one call for three quick edits); a 422 keeps the last good frame; an aborted older request is ignored; phone/desktop toggle changes the frame width.
- [ ] Implement on `PreviewFrame`; commit.

### Task 3: The page editor shows it
**Files:** Modify `src/routes/e/[type]/[id]/+page.svelte`; Test `src/routes/e/entity.test.ts`
- [ ] Tests: for type `page` on a wide screen the preview column appears and receives the unsaved draft; other types do not get one; below 1100 px a «پیش‌نمایش» button opens it in a sheet.
- [ ] Implement; commit.

### Task 4: Drag to reorder
**Files:** Modify `src/lib/widgets/Blocks.svelte`; Create `src/lib/widgets/reorder.ts`, `reorder.test.ts`
**Interfaces:** `reorder<T>(list: T[], from: number, to: number): T[]`.
- [ ] Tests: `reorder` moves forward and back, ignores out-of-range, never mutates its input; dragging a block handle moves it and announces «به جای n رفت»; the keyboard buttons still work; typing in a field never starts a drag.
- [ ] Implement with pointer events and a live region; commit.

### Task 5: Gates and PR
- [ ] `cargo test --workspace`, clippy, `cargo fmt --check`, `pnpm test`, `pnpm check`, dashboard e2e in Docker (baselines reviewed by eye); PR to `dev`.
