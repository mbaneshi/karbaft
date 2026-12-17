# Dashboard Quality Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Every dashboard screen says what it is for, the menu follows the owner's tasks, lists are comfortable to work in, and Ctrl/⌘K goes anywhere.

**Architecture:** Front end only, in `web/dashboard`. A guide content table keyed by route feeds `PageHeader`; the menu and command bar both read `lib/menu.ts`; list improvements go into the one generic entity list.

**Tech Stack:** SvelteKit, Svelte 5 runes, Bits UI, Vitest, Playwright (Docker baselines).

**Spec:** `docs/superpowers/specs/2026-12-17-experience-program-design.md` (workstream 1)

## Global Constraints

- Persian UI, RTL, Jalali dates; all copy in `src/lib/messages/`.
- WCAG 2.2 AA; everything reachable by keyboard; reduced motion respected.
- No new runtime dependency; no foreign asset.
- Each new component has a `*.catalog.ts` entry (FD-27).
- Gate: `pnpm test`, `pnpm check`, `pnpm tokens:check`; screenshot baselines only via `pnpm e2e:update` (Docker), reviewed by eye.

## Review Focus

- A screen with no guide entry renders as today, never an empty box.
- Shortcuts must not fire while the user types in a field, or during Persian IME composition.
- `/` and `n` work on a Persian keyboard layout (match `event.code`, not the character).
- A user without a permission never sees that screen in the command bar.
- A dismissed guide stays dismissed per screen; blocked `localStorage` must not break the page.

---

### Task 1: Screen review (the founder's list drives the rest)

**Files:** Create: `docs/research/2026-12-17-dashboard-review.md`

- [ ] **Step 1:** Run a local site: `karb pack apply packs/dental`, add a user with `karb user add`, `karb serve`.
- [ ] **Step 2:** Photograph every menu screen at 1280 and 390 px.
- [ ] **Step 3:** One table row per screen: route, what confuses, proposed Persian title and sentence, table or panel need, severity (1–3).
- [ ] **Step 4:** The founder corrects the list. **Stop until they have.** Tasks 2–5 take their words from it.
- [ ] **Step 5:** Commit `docs(dashboard): screen-by-screen review`.

### Task 2: Every screen explains itself

**Files:**
- Create: `src/lib/messages/guides.ts`, `src/lib/components/patterns/ScreenGuide.svelte`, `ScreenGuide.catalog.ts`, `ScreenGuide.test.ts`
- Modify: `src/lib/components/frame/PageHeader.svelte`

**Interfaces:**
- Produces: `interface ScreenGuideText { why: string; example: string; steps: [string, string, string] }`; `guideFor(path: string): ScreenGuideText | null` (path without the base; `/e/<type>` keys by type); `ScreenGuide` props `{ path: string; text: ScreenGuideText }`.

- [ ] **Step 1: Failing tests:** `guideFor('/e/lead')` returns the lead guide; `guideFor('/nope')` returns `null`; the panel shows why, example and three steps; closing it keeps it closed after remount; with `localStorage.setItem` throwing it still closes; every entry of `buildMenu` for the dental modules has a guide.
- [ ] **Step 2:** `pnpm test ScreenGuide` — FAIL.
- [ ] **Step 3:** Implement. `PageHeader` looks the guide up from `page.url.pathname` and adds a «این صفحه چیست؟» button that reopens it.
- [ ] **Step 4:** Tests and `pnpm check` pass. Commit `feat(dashboard): screen guides`.

### Task 3: Menu by task

**Files:** Modify: `src/lib/menu.ts`, `src/lib/messages/shell.ts`, module `x-section` values only if the review requires; Test: `src/lib/menu.test.ts`

- [ ] **Step 1:** Write the grouping and labels agreed in Task 1 as the new expected list in `menu.test.ts` (run: FAIL).
- [ ] **Step 2:** Change `SECTION_IDS`, `SHELL.sections` and orders. Keep every `href` unchanged.
- [ ] **Step 3:** `pnpm test menu` passes. Commit `feat(dashboard): menu grouped by owner tasks`.

### Task 4: Command bar

**Files:** Create: `src/lib/components/frame/CommandBar.svelte`, `commands.ts`, `CommandBar.test.ts`, `CommandBar.catalog.ts`; Modify: `AppShell.svelte`

**Interfaces:**
- Produces: `interface Command { label: string; href: string; section: string }`; `buildCommands(sections: MenuSection[]): Command[]`; `matchCommands(all: Command[], query: string): Command[]`.

- [ ] **Step 1: Failing tests:** every visible menu entry is a command; `matchCommands` treats Arabic «ي/ك» as Persian «ی/ک» and ignores ZWNJ; `Ctrl+K` and `Meta+K` open, `Escape` closes and returns focus; arrows move, `Enter` navigates; an entry hidden by permission is absent.
- [ ] **Step 2:** Run — FAIL. **Step 3:** Implement on the Bits UI dialog; match on `event.code === 'KeyK'`.
- [ ] **Step 4:** Pass. Commit `feat(dashboard): command bar`.

### Task 5: Lists you can work in

**Files:** Modify: `src/routes/e/[type]/+page.svelte`; Create: `src/lib/components/patterns/RowPanel.svelte`, `RowPanel.catalog.ts`; Test: `src/routes/e/entity.test.ts`

**Interfaces:**
- Consumes: `DataTable` (`onrowopen`), `Sheet`, `EntityForm`.
- Produces: `RowPanel` props `{ type: string; id: string; onclose: () => void; onsaved: () => void }`.

- [ ] **Step 1: Failing tests:** opening a row shows it in a side panel and keeps the list behind; saving refreshes that row; «باز کردن کامل» goes to `/e/{type}/{id}`; `/` focuses search and `n` starts a new row, neither while typing in a field; a 409 on save shows the server's message and keeps the typed values; phone width opens the full page instead.
- [ ] **Step 2:** `pnpm test entity` — FAIL. **Step 3:** Implement.
- [ ] **Step 4:** Pass. Commit `feat(dashboard): side panel and shortcuts on lists`.

### Task 6: Verify and hand over

- [ ] **Step 1:** `pnpm test && pnpm check && pnpm tokens:check`.
- [ ] **Step 2:** `pnpm e2e:update` in Docker; review each changed baseline.
- [ ] **Step 3:** Run the local site again; photograph the same screens; put before and after side by side for the founder.
- [ ] **Step 4:** PR into `dev`. Merge only on the founder's go; release is a separate go.

## Not in this plan
Bulk actions and server-side filtering (needs API work, decided after Task 1), drag and drop and live preview (Composer), public-site looks (theme engine).
