# UI Primitives Stage 6b-2: The First Two Dashboard Screens Drawn from a Node Document, Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**The kernel does not change.** Nothing under `crates/core` is touched: no `core-change` label, no claim file under `crates/core/line-budget/`, no migration. Every gap 6b-1 left is filled in the dashboard, in the server's view Definitions (data under `crates/server/src/views/`) or by keeping a piece of the screen in its route. If a step seems to need a kernel line, stop that step and report it.

**Goal:** Two of today's screens draw their content from a Node document through `ViewTree`, behind a switch that is off on merge: the Bazdid overview (`/bazdid`: four stat cards in a grid and the trend report panel, all over the read `bazdid.overview`) and the Daftar table screen (`/daftar/t/<table>`: one `list-detail` over `daftar.browse`, which opens its detail and the entity form in its own sheet). With the switch off, nothing differs at all. With it on, the existing screenshot baselines of `bazdid.spec.ts` and `patterns.spec.ts` pass unrefreshed under a second Playwright project that shares the snapshot names, and four new baselines of the Daftar table screen, made by today's route before any other change, pass under both projects.

**Architecture:** A screen document is a JSON file shipped with the dashboard, `web/dashboard/src/lib/screens/<screen>.json`: `{screen, arguments, root}`, where `root` is a view tree as ADR 0047 defines it and `arguments` names the few holes the route fills from the address (a table's name, a row to open, the range in words). A server test reads every file at test time and checks it with `karb_core::view::check_view`, as written and with its arguments' examples filled in (no `include_str!`). The route keeps the screen's frame: its header, its range, what must be loaded before anything can be drawn, and its whole-screen waiting, failed and empty states. Once the route has what the content needs, it hands the tree a read provider made of what it loaded (`givenReads`) and `ViewTree` draws the content. The switch is `TREE_SCREENS` in `web/dashboard/src/lib/screens/index.ts`, overridable per browser by `localStorage['karb.screens.tree'] = '1'`; the gallery's entry page takes the same local switch as its default drawing, so `patterns.spec.ts` runs untouched under the second project.

**Tech Stack:** SvelteKit 2 with Svelte 5 runes, vitest with jsdom and `@testing-library/svelte`, Playwright 1.66; Rust 2024 for one new test file and three small data edits. No new dependency.

**Spec:** the stage 6 index `2026-12-21-ui-primitives-stage6.md` (part 6b-2; X9 where a screen document lives, X10 the switch, X11 how a view gets data, X12 actions; the contracts table row "Screens identical until switched"); ADR 0047 (`docs/adr/0047-views.md`); the 6b-1 plan `2026-12-21-ui-primitives-stage6b1-views.md` (Y1 to Y16 and what it built); FD-27 (everything visible is a catalog entry; behaviour parity).
**Status:** part of stage 6, approved by the founder on 2026-12-21 with the index's defaults. The decisions Z1 to Z14 below are this plan's defaults and wait for his eye. **Issue:** #670 (UI primitives program).
**Code read:** `/Users/bm/svelte-rust-stack/.worktrees/ui-stage6b1-views` at `fd2de8d6` (the tree that merged as #750 (motion as data and dashboard views as Definitions, stages 6a and 6b-1), `dev` `c4feb460`). `origin/dev` is at `f693866e`: it adds only #760 (approve a message draft or a page change from the inbox card), eight files: three under `web/dashboard/src/routes/inbox/`, `web/dashboard/e2e/inbox.spec.ts` and its four baselines. Reading and `grep` only; nothing compiled, nothing run.

## The pull request

| Part | Branch | Base | What it does | Behaviour | Kernel |
|---|---|---|---|---|---|
| 6b-2 Screens on the tree | `feat/ui-screens` | `dev` | Two screen documents and an English twin; the server's check of them; `screens/index.ts` (the documents, their arguments, the switch); `givenReads`; `label` on `view-grid`; two more fields on the Bazdid read and one more fact flag on `stat-card`; the list's state handed to its toolbar snippet; the two routes behind the switch; the gallery's default drawing under the local switch; a second Playwright project; a screenshot spec of the Daftar table screen | None until a switch is turned on. `GET /v1/views` serves one more prop, one more fact flag and two more field names (descriptions only) | None: no label |

One pull request into `dev`, body saying `Part of #670`, opened as a draft.

## Global Constraints

- **Never merge, never update a branch from `dev`, never run `gh pr update-branch`;** only the session `release-agent` merges. Issue and pull request comments and edits only through `~/.local/share/karbaft-ops/gh-karbaft` (`pr-comment`, `pr-edit`, `pr-ready`; body files under the scratch directory or `.claude-drafts/`). If the base moves, report it; do not rebase a pushed branch. Never add the `core-change` label (this part needs none).
- **No kernel change.** `git diff --name-only origin/dev...HEAD -- crates/core` prints nothing at every commit. Kernel growth, in any later part, is a claim file under `crates/core/line-budget/`, never an edit of the limit constant.
- **Nothing visible changes.** At every commit, without `UPDATE_GOLDEN` or `--update-snapshots`, every PNG under `web/dashboard/e2e/__screenshots__/` and `web/dashboard/e2e-site/__screenshots__/` and every golden under `crates/server/tests/fixtures/golden/` and `crates/core/tests/fixtures/` passes with its file untouched. The only files expected to move are named in "Proof that nothing visible changes".
- **A baseline is only ever written by the project `chromium`.** `--update-snapshots` always goes with `--project=chromium`. The tree project must match files it did not write. Playwright also writes a baseline that is missing while it fails the test, so a spec that joins the tree project's list has its baselines made and committed from `chromium` first (Task 1 does this before the second project exists).
- **No regex over `innerHTML` or markup anywhere, tests included** (CodeQL flags it): a test that compares drawings removes nodes from a cloned tree and walks attributes.
- **No new door to data.** No route is added. The reads are names for routes that exist; the routes keep their own permission checks. A screen argument never fills a fact.
- **The Dockerfile rule** (`deploy/Dockerfile`; CI does not build the image): the dashboard stage copies only `web/dashboard/`, so the screen documents live there and the dashboard imports nothing outside it; the server test reads them from disk at test time and embeds nothing.
- Local runs: `export CARGO_BUILD_JOBS=3`; **one cargo target folder for this worktree alone** (`export CARGO_TARGET_DIR=/Users/bm/.cache/karbaft-ui-stage6b2-target`; if it holds another branch's build, clear it first); `df -h /` before any command that compiles Rust, and **stop under 40 GB free** (take the dashboard-only steps, leave the Rust steps to CI and say so); `pnpm -C web/dashboard install --frozen-lockfile && pnpm -C web/dashboard build` before any `karb-server` test in a new worktree. Docker e2e only under the standing lock, as one shell command: `until mkdir ~/.local/share/karbaft-ops/e2e.lock 2>/dev/null; do sleep 20; done; trap 'rmdir ~/.local/share/karbaft-ops/e2e.lock' EXIT; <command>; rmdir ~/.local/share/karbaft-ops/e2e.lock`. Below, "under the lock" means exactly that form.
- A test that boots a site in the test process takes that file's one lock when the file also has piece tests. The new server test file boots no site and has no piece test, so it takes none; do not add a site boot to it.
- zsh is the shell: quote globs, use absolute paths. `pnpm`, never `npm`. Plain English in comments and documents, no em dashes. Dashboard wording stays in `web/dashboard/src/lib/messages/*` with its English counterpart; a screen document's own words have an English twin (Z3).

## Review Focus

1. **Off means untouched** (Tasks 5, 6): each route's markup of today is the `{:else}` branch, line for line; `TREE_SCREENS` is all `false`; without the local switch the gallery draws as before. `bazdid.spec.ts` and `patterns.spec.ts` are not edited.
2. **On means the same pictures** (Task 7): under `chromium-tree` the 14 baselines of `bazdid.spec.ts`, the 16 of `patterns.spec.ts` and the four new ones of `daftar-table.spec.ts` pass without a refresh; `git status` shows no PNG changed.
3. **The Daftar baselines are today's** (Task 1): they are made and committed before any other file changes.
4. **Facts only through paths** (Task 2): every number and series on the Bazdid screen is `{{item.<field>}}` into `bazdid.overview`; an argument names a filter or a prop that is not `x-fact`.
5. **Permissions are the route's, unchanged** (Task 6): reveal, export and edit are offered by the same expressions as today; a loader is passed or not passed; the server routes enforce.
6. **The previous period shows only when the address asks** (Task 5): the route gives the tree the item without `previous` unless `compare=1`, as its cards do today.

## Decisions this part takes (defaults, for the founder's eye)

The first option is the default. Each was taken on the code as it stands on `dev`.

| # | Question | Default | Other option(s) | Why the default |
|---|---|---|---|---|
| Z1 | Who reads, and who draws the waiting, failed and empty states | **(a)** The route, as today: it reads once, keeps its header, range, pre-load and its whole-screen states, and gives the tree a provider made of what it loaded (`givenReads`). The document draws the content once the route has it | (b) The tree reads for itself through `apiReads` and draws every state | With (a) the screen is identical in every state by construction, not only in the state the baselines show, nothing is fetched twice and the renderer stays as 6b-1 built it. (b) needs renderer work that does not exist: one waiting state for several views that share a read (today each bound node draws its own skeleton or error panel, so the four cards would show four), a retry on a failed read, one request for five views, and a place for a whole-screen empty state. That work belongs with 6b-3, whose answers have no route around them |
| Z2 | The shape of a screen document | **(a)** `{screen, arguments, root}`: `root` is the view tree; `arguments` declares each hole the route fills, as `{node, where}` (a filter of that node's bind) or `{node, prop}` (a prop of that node), with an `example`; `fill(doc, values)` sets only declared arguments | (b) The bare root node, edited freely by the route | A `where` takes literals only, so one document for every Daftar table needs the table's name set at run time. Declared arguments let the server test check the document both as written and filled in, and keep a route from setting anything else |
| Z3 | A document's words in two languages | **(a)** The words are in the document; a document that has words has an English twin `screens/en/<screen>.json` of the same shape, chosen by `LOCALE` as the message files are; a vitest pins every word to today's message files in both languages | (b) The document holds message keys and the route fills the words | A document without its words cannot pass `check_view` (`label` and `title` are required) and reads poorly to a person or the assistant. The twin follows the rule the message files already have |
| Z4 | Bazdid facts the read did not offer (the labels under a trend strip, the panel's series) | **(a)** Two more fields on `bazdid.overview`, `ends` and `trend`, built by `bazdidItem` exactly as the route builds them today; `stat-card.ends` becomes `x-fact` so it may hold a path | (b) The route sets them as arguments | They are facts from the read (days and counts), so they travel the way facts do; arguments stay for what the address says. For the assistant later, `ends` must then be a path, which is what X16 wants |
| Z5 | The name of the totals for assistive technology (today a `<section aria-labelledby>` with a visually hidden `h2`) | **(a)** `view-grid` gains an optional prop `label`: with it the grid sits in a section named by a visually hidden `h2`; without it the markup is today's | (b) Leave it out when the tree draws | The screen's outline for a screen reader stays the same. One optional string; no gallery fixture uses it, so no baseline moves. `view-stack` gets the same prop with its first consumer |
| Z6 | A read for the Bazdid report rows (`bazdid.report`) | **(a)** Not built: the overview screen reads `GET /v1/bazdid/overview` only (Y8 stands) | (b) Declare it now | No consumer in this part |
| Z7 | Actions (`on`) in a screen document (X12) | **(a)** None: the Daftar screen is one `list-detail` node, which opens the entity form in its own sheet and saves through the entity's own commands, run by the person (Y11 stands; `check_view` keeps refusing `on`) | (b) A view `acts` and an `on` in the document | Nothing on these two screens needs it, and (b) is a kernel change to `crates/core/src/view.rs` |
| Z8 | What the Daftar route knows that a document cannot say (who may reveal, export or edit; the filter a link sets; the export button and what it exports) | **(a)** The route gives them with the read's answer: `RecordsSource` gains `filters` (the starting filters) and `actions` (the toolbar snippet); a loader is present or absent as today. `ListDetail` hands its `actions` snippet what the list shows (`{q, filters, visible}`), so the export needs no two-way binding | (b) New props in the `list-detail` Definition; (c) a callback prop | Functions and snippets are never data (index). The snippet argument is one line in `ListDetail` and changes no drawing |
| Z9 | The switch (X10) and the gallery | **(a)** X10 as written, plus: the gallery's entry page takes the local switch as its default drawing (`?view=` still wins) | (b) `patterns.spec.ts` appends `?view=tree` itself under the second project | `patterns.spec.ts` opens a gallery page, not a screen. With (a) both spec files stay untouched, which is the plainest proof |
| Z10 | The second Playwright project | **(a)** `chromium-tree`: the fixture option `tree: true` sets the local switch before every page loads (an automatic fixture); it runs `bazdid.spec.ts`, `patterns.spec.ts`, `daftar-table.spec.ts` and `screens.spec.ts`; `pnpm e2e:update` is pinned to `--project=chromium` | (b) `storageState` in the project; (c) every spec under both projects | The option uses the mechanism `open()` already uses for the colour mode. Running every spec twice doubles the e2e time for screens no document touches. The pin keeps the tree project from ever writing a baseline |
| Z11 | A screenshot of the Daftar table screen itself | **(a)** A new spec `e2e/daftar-table.spec.ts` with four baselines, made by today's route as the first code task and then held by both projects | (b) Only `patterns.spec.ts` (the index) | No e2e opens `/daftar/t/<table>` today; `patterns.spec.ts` proves the pattern in the gallery, not the route. A baseline made before the change and matched after it is a real proof |
| Z12 | Where the server check lives | **(a)** A new file `crates/server/tests/screens.rs` with no feature gate, no site boot and no lock: it installs the view Definitions and checks files | (b) Inside `views.rs` | `views.rs` is behind `cfg(all(feature = "leads", feature = "shop"))`; the screen check must also run in the CI legs that leave modules out |
| Z13 | A decision record | **(a)** One new record for this part (screen documents and their arguments, the frame and the content, the twin, the switch). Its number is settled at build time (Task 8) | (b) Amend ADR 0047 | ADR 0047 lists 6b-2 under "What waits"; X9, X10 and Z1 to Z3 are decisions it does not hold |
| Z14 | Catalog entry versions | **(a)** None is bumped (`view-grid`, `list-detail`) | (b) Bump and refresh their gallery baselines | The version shows in every gallery page's summary line, so a bump moves baselines; no existing drawing or behaviour changes (the rule 6b-1 followed) |

## What 6b-1 left, and what this part does about it

| What a screen needs | Where today's code has it | This part | Kernel |
|---|---|---|---|
| A read for the Bazdid report rows (Y8: `bazdid.report` waits; six report routes, six row shapes) | Not on the overview: it calls `overview()` only | Not built (Z6) | no |
| The trend panel's data as one fact (`report-panel.data` is `x-fact` and takes one whole path) | The route builds a `series` object from `o.trend` | Filled: field `trend` on `bazdid.overview` (Z4) | no |
| The two labels under a card's trend strip (`stat-card.ends` is not a fact, so a path there is `view.path`) | The route computes `ends` from the first and last day | Filled: `ends` becomes `x-fact`; field `ends` on the read (Z4) | no |
| The totals' name | `<section aria-labelledby="bz-totals">` and a hidden `h2` | Filled: `label` on `view-grid` (Z5) | no |
| The range in words (the panel's caption) | `rangeText(range)` from the address | Filled: a screen argument (Z2) | no |
| The table's name and the row to open | `page.params.table`, `?by=&v=` | Filled: screen arguments (Z2) | no |
| Words in two languages | `BAZDID` is `bilingual(fa, en)` | Filled: an English twin (Z3) | no |
| One request for five views; one waiting state and one failed state with a retry for the four cards; a whole-screen empty state that hides the panel | The route's `Loaded<Overview>` and its `{#if}` | Scope cut (Z1): the route keeps the read and these states. The tree-only way is listed under "What waits" | no |
| Actions (X12; Y11 refuses `on` on every view node) | The form's save | Not needed (Z7) | no (a view `acts` would be: not taken) |
| Daftar permissions (reveal, export, edit) | `allowed(perms, ..)`, `canEdit` | The route's, unchanged (Z8) | no |
| Search and paging | Inside `ListDetail`, through `load(q, search)` | Nothing to fill | no |
| The sheet and the entity form | Inside `ListDetail` (`Sheet`, `EntityForm`) | Nothing to fill: no `entity-form` node, no `daftar.row` | no |
| The export button and what it exports | A snippet in the toolbar; `bind:q`, `bind:filters`, `bind:visible` | Filled: `RecordsSource.actions`; the snippet receives the list's state (Z8) | no |
| The filter a link sets | `filters = [{column, op: 'eq', value}]` | Filled: `RecordsSource.filters` (Z8) | no |
| A project that turns the switch on | One Playwright project | Filled (Z10) | no |
| The gallery under the switch | `?view=tree` only | Filled (Z9) | no |

## The two screen documents

Both pass `check_view(root, Writer::Person)` once Task 2 has extended the Definitions. Every node carries `props` (the kernel's `Node` writes it always, and the server test compares each document with its own re-serialization).

`web/dashboard/src/lib/screens/bazdid-overview.json`:

```json
{
  "screen": "bazdid-overview",
  "arguments": {
    "range": { "node": "trend", "prop": "caption", "example": "از ۱۸ آبان ۱۴۰۵ تا ۱۷ آذر ۱۴۰۵" }
  },
  "root": {
    "id": "", "type": "view", "props": {},
    "children": [
      {
        "id": "totals", "type": "view-grid",
        "props": { "gap": "m", "min": "card", "label": "خلاصه" },
        "children": [
          { "id": "visitors", "type": "stat-card",
            "props": { "label": "بازدیدکنندگان", "value": "{{item.visitors}}", "previous": "{{item.previous_visitors}}",
                       "series": "{{item.visitors_by_day}}", "ends": "{{item.ends}}" },
            "bind": { "from": "bazdid.overview" } },
          { "id": "views", "type": "stat-card",
            "props": { "label": "بازدید", "value": "{{item.views}}", "previous": "{{item.previous_views}}",
                       "series": "{{item.views_by_day}}", "ends": "{{item.ends}}" },
            "bind": { "from": "bazdid.overview" } },
          { "id": "avg-time", "type": "stat-card",
            "props": { "label": "میانگین زمان دیده‌شدن", "value": "{{item.avg_seconds}}",
                       "previous": "{{item.previous_avg_seconds}}", "format": "duration" },
            "bind": { "from": "bazdid.overview" } },
          { "id": "bounce", "type": "stat-card",
            "props": { "label": "نرخ پرش", "value": "{{item.bounce_rate}}", "previous": "{{item.previous_bounce_rate}}",
                       "format": "percent", "better": "down" },
            "bind": { "from": "bazdid.overview" } }
        ]
      },
      { "id": "trend", "type": "report-panel",
        "props": { "title": "روند روزانه", "data": "{{item.trend}}",
                   "emptyTitle": "در این بازه داده‌ای نیست",
                   "emptyText": "آمار از روزی که بازدید روی این سایت راه افتاد جمع می‌شود. بازدیدکنندگانی که «ردیابی نکن» (GPC یا DNT) را روشن کرده‌اند فقط در شمار بازدیدها می‌آیند؛ بازدیدکننده، مسیر و زمانشان ثبت نمی‌شود." },
        "bind": { "from": "bazdid.overview" } }
    ]
  }
}
```

Its words are today's, copied from `web/dashboard/src/lib/messages/bazdid.ts`: `totals.label` is `BAZDID.section.overview`, the four card labels are `BAZDID.visitorsTitle`, `BAZDID.views`, `BAZDID.avgTime`, `BAZDID.bounce`, the panel's are `BAZDID.trend`, `BAZDID.emptyTitle`, `BAZDID.emptyWhy`. `web/dashboard/src/lib/screens/en/bazdid-overview.json` is the same file with those eight words taken from `web/dashboard/src/lib/messages/en/bazdid.ts`: `Summary`, `Visitors`, `view`, `Average time on page`, `Bounce rate`, `Daily trend`, `No data in this range`, and `Stats are collected from the day visitor tracking started on this site. Visitors who turned on "do not track" (GPC or DNT) are counted only in the view totals; their visitor, path and time are not recorded.` (its two inner quotation marks escaped in JSON). `arguments` is equal in both files. The vitest of Task 3 pins all sixteen words to the message files, so a copy that is off by one character fails there.

`web/dashboard/src/lib/screens/daftar-table.json` (no words of its own, so no twin):

```json
{
  "screen": "daftar-table",
  "arguments": {
    "table": { "node": "rows", "where": "table", "example": "site_post" },
    "open": { "node": "rows", "prop": "openKey", "example": "tax-1405" }
  },
  "root": {
    "id": "", "type": "view", "props": {},
    "children": [
      { "id": "rows", "type": "list-detail", "props": { "idPrefix": "daftar-" }, "bind": { "from": "daftar.browse" } }
    ]
  }
}
```

**How `check_view` checks them (X9).** `crates/server/tests/screens.rs` calls `karb_server::views::install()` (the three reads, then the ten Definitions; the same again is a no-op), then walks `web/dashboard/src/lib/screens/` on disk, the `en/` folder included. For each file: the envelope has exactly `screen`, `arguments`, `root`, and `screen` is the file's stem; `root` reads as a `karb_core::site::node::Node` and equals its own re-serialization (`Node` ignores unknown keys, so this is what turns a misspelt key into an error); `check_view(&root, Writer::Person)` is empty; every argument names a node in the tree and exactly one of `where` (a filter the read named in that node's `bind.from` declares, `view::read`) or `prop` (a property of that node's Definition schema that is not `x-fact`, `view::view`); with every argument's example set as `fill` sets a value, `check_view` is still empty; an English twin has the same `screen` and `arguments`, and the same tree once the word props (`label`, `title`, `caption`, `emptyTitle`, `emptyText`, `note`, `hint`, `error`, where they hold a literal) are blanked in both; a Persian document that holds a word prop has a twin.

## The switch (X10)

`web/dashboard/src/lib/screens/index.ts` holds `TREE_SCREENS: Record<ScreenName, boolean>`, both `false` on merge, and `useTree(screen)`, which is true when that entry is true or when `localStorage['karb.screens.tree'] === '1'`.

- **A developer** turns every screen on in one browser from the console: `localStorage.setItem('karb.screens.tree', '1'); location.reload()`, and off with `localStorage.removeItem('karb.screens.tree')`. To try one screen in a local build, set its entry in `TREE_SCREENS` to `true` and do not commit it.
- **The e2e** turns it on with the project `chromium-tree`, whose option `tree: true` makes an automatic fixture run `page.addInitScript(() => localStorage.setItem('karb.screens.tree', '1'))` before every page loads.
- **For everyone:** a later one-line pull request that sets one entry to `true`, after the founder has looked.

## Contracts and their tests

| Contract | Proved by (file: test) | Task |
|---|---|---|
| The Daftar table screen has a picture of today | e2e `daftar-table.spec.ts: daftar table <width> <mode>` (four new baselines, made before any change) | 1 |
| Every screen document is a view tree the kernel accepts | `crates/server/tests/screens.rs: every_screen_document_passes_check_view`, `a_screen_document_is_written_as_the_kernel_reads_it` | 2 |
| Arguments are declared, legal, and never a fact | `screens.rs: an_argument_names_a_filter_or_a_prop_that_is_not_a_fact`, `a_screen_filled_with_its_examples_still_passes`; vitest `screens.test.ts: fill sets only what the document declares` | 2, 3 |
| Two languages | `screens.rs: the_english_twin_differs_only_in_words`; vitest `screens.test.ts: the words of the Bazdid overview are today's messages, in both languages` | 2, 3 |
| The dashboard's copy of the Definitions is current | `crates/server/tests/views.rs: the_dashboard_copy_of_the_views_is_current` (unchanged test, refreshed file) | 2 |
| A document names only what exists | vitest `screens.test.ts: each screen document names only registered views` | 3 |
| Off on merge | vitest `screens.test.ts: the switch is off for every screen on merge`, `the local switch turns every screen on` | 3 |
| The read offers what it declares | vitest `ViewTree.test.ts: bazdidItem holds exactly the fields the read declares` | 4 |
| The gallery still draws through the tree as before | vitest `ViewTree.test.ts: renders each fixture through its registered component` (unchanged); e2e `catalog.spec.ts` (all 224 baselines, unrefreshed) | 4 |
| Bazdid: the same behaviour both ways | vitest `bazdid.test.ts`: the four `bazdid overview` tests under `describe.each` (as today, from its document) | 5 |
| Bazdid: the same nodes | vitest `bazdid.test.ts: draws the same cards and the same panel as the route`, `names the totals as the route does`, `waiting, failed and empty are the route's own drawing`, `without compare shows no previous period even when the answer carries one`, `the caption is the range in the address` | 5 |
| Daftar: the same behaviour both ways | vitest `daftar.test.ts`: the five `Daftar table screen` tests under `describe.each`, and `a link to a column that is not the key filters the list` | 6 |
| Daftar: the same nodes | vitest `daftar.test.ts: the document draws the same screen as the route`, `with the switch on the route fills its document with the table and the row to open` | 6 |
| The switch reaches the app in the second project | e2e `screens.spec.ts: the switch decides who draws the Bazdid overview`, `the switch decides how the gallery draws a composable entry` | 7 |
| Screens identical until switched, and identical when switched | e2e `bazdid.spec.ts`, `patterns.spec.ts`, `daftar-table.spec.ts` under `chromium` and `chromium-tree`, unrefreshed | 7 |
| No kernel change, SDK only | `git diff --name-only origin/dev...HEAD -- crates/core` empty; `architecture.rs: f20_core_stays_within_its_line_budget`, `sdk_boundary.rs: modules_use_only_the_sdk` (unchanged) | 8 |

## File Structure

| File | Responsibility | Task |
|---|---|---|
| `web/dashboard/e2e/daftar-table.spec.ts` (create); `web/dashboard/e2e/__screenshots__/daftar-table.spec.ts/daftar-table-{360,1280}-{light,dark}.png` (create) | Today's Daftar table screen, mocked, screenshotted, axe, one keyboard walk | 1 |
| `web/dashboard/src/lib/screens/bazdid-overview.json`, `en/bazdid-overview.json`, `daftar-table.json` (create) | The screen documents | 2 |
| `crates/server/tests/screens.rs` (create) | The check of every screen document (X9) | 2 |
| `crates/server/src/views/view-grid.json`, `stat-card.json` (modify) | `label` on `view-grid`; `ends` is a fact | 2 |
| `crates/server/src/views.rs` (modify) | `bazdid.overview` declares `ends` and `trend` | 2 |
| `web/dashboard/e2e/fixtures/views.json` (regenerate) | The served list for tests and the e2e mock | 2 |
| `web/dashboard/src/lib/screens/index.ts`, `screens.test.ts` (create) | `SCREENS`, `fill`, `TREE_SCREENS`, `useTree`, `localTree` | 3 |
| `web/dashboard/src/lib/view/reads.ts`, `index.ts` (modify) | `givenReads`; `RecordsSource.filters`, `.actions`; `bazdidItem` gains `ends`, `trend` | 3, 4 |
| `web/dashboard/src/lib/view/ViewGrid.svelte`, `ViewGrid.catalog.ts`, `adapters.ts`, `ViewTree.test.ts` (modify) | `label`; the list-detail adapter hands on `filters` and `actions` | 4 |
| `web/dashboard/src/lib/components/patterns/types.ts`, `ListDetail.svelte`, `ListDetail.catalog.ts`, `patterns.test.ts` (modify); `web/dashboard/src/lib/testing/ListActionsProbe.svelte` (create, test only) | `ListState`; the `actions` snippet receives it | 4 |
| `web/dashboard/src/lib/testing/drawing.ts` (create) | Test helper: a drawing without Svelte's markers and with generated ids numbered in order | 5 |
| `web/dashboard/src/routes/bazdid/+page.svelte`, `bazdid.test.ts` (modify) | The overview behind the switch | 5 |
| `web/dashboard/src/routes/daftar/t/[table]/+page.svelte`, `web/dashboard/src/routes/daftar/daftar.test.ts` (modify) | The table screen behind the switch | 6 |
| `web/dashboard/playwright.config.ts`, `e2e/fixtures.ts`, `package.json` (modify); `e2e/screens.spec.ts` (create) | The second project, the `tree` option, the pinned update, the guard | 7 |
| `web/dashboard/src/routes/dev-kit/catalog/[id]/+page.svelte` (modify) | The local switch as the default drawing; `data-view="tree"` on a tree-drawn fixture | 7 |
| `docs/adr/<number>-screens-on-the-tree.md` (create), `docs/adr/README.md`, `KERNEL.md` (modify) | Records | 8 |

Not touched: anything under `crates/core`; `e2e/bazdid.spec.ts`; `e2e/patterns.spec.ts`; `e2e/catalog.spec.ts`; `ViewTree.svelte`; `ViewNode.svelte`; `registry.ts`; `apiReads.ts`; `galleryReads.ts`; `crates/server/src/api/`.

## Interfaces (fixed against `dev`)

```ts
// web/dashboard/src/lib/screens/index.ts
export type ScreenName = 'bazdid-overview' | 'daftar-table';
/** One hole the route fills: a filter of the node's bind, or one of its props. */
export interface ScreenArgument { node: string; where?: string; prop?: string; example: unknown }
export interface ScreenDocument { screen: ScreenName; arguments: Record<string, ScreenArgument>; root: ViewNode }
/** Each screen's document, in the language of this page load (the English twin where one exists). */
export const SCREENS: Record<ScreenName, ScreenDocument>;
/** Which screens draw from their document for everyone. All off on merge (X10). */
export const TREE_SCREENS: Record<ScreenName, boolean>;
export const TREE_KEY = 'karb.screens.tree';
/** The browser's own switch: every screen that has a document draws from it. */
export function localTree(): boolean;
export function useTree(screen: ScreenName): boolean;      // TREE_SCREENS[screen] || localTree()
/** The document's tree with the given arguments set, as a copy. `undefined` leaves an argument
 *  unset; a name the document does not declare throws. */
export function fill(doc: ScreenDocument, values?: Record<string, unknown>): ViewNode;

// web/dashboard/src/lib/view/reads.ts
export interface RecordsSource { /* as today, and */
  /** The filters the list starts with (a link from another table). */
  filters?: Filter[];
  /** Extra toolbar buttons (export); receives what the list shows. */
  actions?: Snippet<[ListState]>;
}
/** A read provider made of what a screen already loaded: nothing is fetched (stage 6b-2). */
export function givenReads(given: { item?: Item; records?: RecordsSource }): ReadProvider;
// bazdidItem(o) gains: ends (the first and last day as axis labels, or undefined when the
// trend has one day or none) and trend (a report panel's `series` data: both daily series).

// web/dashboard/src/lib/components/patterns/types.ts
/** What a list shows now: the applied search, the filters and the visible columns. */
export interface ListState { q: string; filters: Filter[]; visible: string[] }
// ListDetail.svelte: actions?: Snippet<[ListState]>, rendered as {@render actions?.({ q, filters, visible })}

// web/dashboard/src/lib/view/ViewGrid.svelte: props { gap?, min?, label?: string, children? }

// web/dashboard/e2e/fixtures.ts
export interface Options { tree: boolean }   // default false; the project chromium-tree sets true
```

```rust
// crates/server/src/views.rs, reads(): the fields of "bazdid.overview" gain, at the end:
"ends", "trend",
```

```json
// crates/server/src/views/view-grid.json: "x-order" gains "label" at the end; properties gain
"label": { "type": "string", "x-label": "نام گروه" }
// crates/server/src/views/stat-card.json: the property "ends" gains
"x-fact": true
```

---

## Part 6b-2 (branch `feat/ui-screens`)

### Task 0: The worktree, a green base, what differs

No code changes.

- [x] **Step 1: The worktree.** `git fetch origin dev`. Create `/Users/bm/svelte-rust-stack/.worktrees/ui-stage6b2-screens` on a new branch `feat/ui-screens` from `origin/dev` (no tracking); copy `.sid-identity` and `.envrc`, `direnv allow .`, append `ui-stage6b2-screens<TAB>feat/ui-screens` to `~/.local/share/karbaft-ops/lanes.tsv`. Commit this plan as `docs/superpowers/plans/<the day it is committed>-ui-primitives-stage6b2-screens.md` as the first commit (`docs(plan): UI primitives part 6b-2, the first two dashboard screens drawn from a Node document (#670)`).
- [x] **Step 2: Confirm the base.** `df -h /` first (under 40 GB free: dashboard-only, say so). `pnpm -C web/dashboard install --frozen-lockfile && pnpm -C web/dashboard build`, then `cargo test -p karb-core --locked --test view --test architecture && cargo test -p karb-server --locked --test views --test bazdid --test daftar --test docker_embeds`, then `pnpm -C web/dashboard check && pnpm -C web/dashboard test`. Expected: all pass. A failure is the base's: stop and report.
- [x] **Step 3: Read and note differences** from this plan's names, for the pull request: `crates/core/src/view.rs` (`check_view`, `bind_check`, `props_check`: a path is allowed on an `x-fact` prop of a node that binds a scalar read with fields); `crates/server/src/views.rs` (`reads()`, owners `bazdid` and `daftar`); `crates/server/src/views/{view-grid,stat-card,report-panel,list-detail}.json`; `web/dashboard/src/lib/view/` (`ViewNode.svelte`, `adapters.ts: listDetail, plain, layout, resolve`, `reads.ts: bazdidItem, RecordsSource, ReadProvider`); `src/routes/bazdid/+page.svelte` and `load.svelte.ts`; `src/routes/daftar/t/[table]/+page.svelte` and `describe.ts`; `src/lib/components/patterns/ListDetail.svelte` (the props block and `{@render actions?.()}`); `src/routes/dev-kit/catalog/[id]/+page.svelte` (`mode`, `fromTree`); `playwright.config.ts`; `e2e/fixtures.ts`; `package.json` (`e2e:update`).
- [x] **Step 4: The decision record's number.** `gh pr view 758 --json state` (#758 is "migration checksums one file each, migrations named by time, decision records numbered by issue"). If it has merged, the record is `docs/adr/0670-screens-on-the-tree.md` and this pull request adds no row to the table in `docs/adr/README.md`. If not, take the next number free on `origin/dev` and on every open branch (`git ls-tree --name-only origin/<branch> docs/adr/`). Found on 2026-12-22: #758 is open; `dev` ends at 0047; open branches hold 0043 (#753, versioned documents), 0049 (#766, subscriptions), 0050 (#764, read projection), 0051 (#767, runs with an owner); the AI lane plan on `dev` reserves 0048 to 0052; so the first free number by hand is 0053. No migration is added, so the migration naming of #758 does not matter here.
  **At build time (2026-12-22):** #758 was open when this step was first checked and merged about fifty minutes later, while the part was being built. The record is therefore `docs/adr/0670-screens-on-the-tree.md`, numbered by its issue, and this pull request adds no row to the table in `docs/adr/README.md` (the release pull request adds it with `scripts/adr-index --write`).

### Task 1: A picture of the Daftar table screen as it stands

Nothing but a new spec and its baselines: no source file changes, so the baselines are today's.

**Files:** Create `web/dashboard/e2e/daftar-table.spec.ts`; create the four PNGs under `web/dashboard/e2e/__screenshots__/daftar-table.spec.ts/`.

The spec mocks, on top of `e2e/fixtures.ts` (a later `page.route` wins, as `bazdid.spec.ts` does): `GET /v1/daftar/tables` (one editable entity table `note`, label «یادداشت‌ها», columns `id` (key), `version` (integer), `data.title` («عنوان»), `data.phone` («تلفن», masked, not sortable), `rows: 3`; and one personal table); `GET /v1/daftar/tables/note/rows` (three rows, `next: null`); `GET /v1/daftar/tables/note/rows/{key}` (that row); `GET /v1/daftar/tables/note/rows/{key}/history` (`{items: []}`); `GET /v1/modules` (one enabled module whose entity is the record Definition of `note`: `kind: 'record'`, `type: 'note'`, `version: 1`, `label: 'یادداشت'`, `label_plural: 'یادداشت‌ها'`, `title_field: 'title'`, and a `schema` with `title` and `phone`, the shape `daftar.test.ts` already uses in `MODULES`). `GET /v1/auth/me` stays the fixture's (`perms: ['*:*']`), so the export button, reveal and edit all show. `settle(page)` waits for no `[aria-busy="true"]` and for the grid «یادداشت‌ها» to hold four rows.

- [x] **Step 1: Write the tests:**

```ts
// web/dashboard/e2e/daftar-table.spec.ts
for (const size of SIZES) for (const mode of MODES)
  test(`daftar table ${size.width} ${mode}`, async ({ page, external }) => {
    // mock; setViewportSize(size); open(page, '/daftar/t/note', mode); settle;
    // toHaveScreenshot(`daftar-table-${size.width}-${mode}.png`, { fullPage: true })
  });
for (const mode of MODES)
  test(`axe: daftar table ${mode}`, async ({ page, external }) => { /* open, settle, no violation */ });
test('daftar table: a row opens in the sheet from the keyboard', async ({ page, external }) => {
  // focus the first column's header button, ArrowDown, Enter: the dialog shows the row's
  // title, the history list, the edit button and the reveal button of the masked field;
  // Escape closes it and the export button is in the toolbar.
});
```

- [x] **Step 2: Run under the lock and see the four screenshot tests fail** (no baseline yet): `bash web/dashboard/scripts/e2e-docker.sh daftar-table.spec.ts`. The axe and keyboard tests pass. Playwright writes a missing baseline while it fails the test, so the four files may already be there after this run.
- [x] **Step 3: Make exactly those four baselines** on purpose, under the lock: `bash web/dashboard/scripts/e2e-docker.sh daftar-table.spec.ts --update-snapshots`. Open all four PNGs and look: the page header with «یادداشت‌ها» and the two links, the line of table facts (rows, class, «ویرایش‌پذیر», the technical name), the search field, the export and create buttons, three rows (cards at 360), RTL, nothing clipped, both modes.
- [x] **Step 4: Run the spec once more without the flag** under the lock: all pass. `git status`: one new spec, four new PNGs, nothing else.
- [x] **Step 5: Commit.** `test(dashboard): a screenshot test of the Daftar table screen as it stands (#670)`.

### Task 2: The two screen documents and the server's check

**Files:** Create `web/dashboard/src/lib/screens/bazdid-overview.json`, `web/dashboard/src/lib/screens/en/bazdid-overview.json`, `web/dashboard/src/lib/screens/daftar-table.json`, `crates/server/tests/screens.rs`; modify `crates/server/src/views/view-grid.json`, `crates/server/src/views/stat-card.json`, `crates/server/src/views.rs`; regenerate `web/dashboard/e2e/fixtures/views.json`.

- [x] **Step 1: Write the three documents** as in "The two screen documents", and **the failing tests** (no feature gate at the top of the file; helpers `dir()`, `documents()` returning `(stem, language folder or "", Value)` sorted, `find(root, id)`, `filled(doc)` that sets each argument's example into `bind.where[<filter>]` or `props[<prop>]`, `setup()` calling `karb_server::views::install().unwrap()`):

```rust
// crates/server/tests/screens.rs
#[test] fn every_screen_document_passes_check_view() {
    // setup(); documents() takes only the .json files (from Task 3 on the folder also holds
    // index.ts and its test) and finds exactly bazdid-overview, en/bazdid-overview and
    // daftar-table; for each: the object's keys are exactly screen, arguments, root;
    // screen == the file's stem; check_view(&node, Writer::Person) == [] (print file and errors).
}
#[test] fn a_screen_document_is_written_as_the_kernel_reads_it() {
    // for each: serde_json::to_value(&node)? == doc["root"] (a misspelt key or a node without
    // props fails here); the root is {id: "", type: "view", props: {}}.
}
#[test] fn an_argument_names_a_filter_or_a_prop_that_is_not_a_fact() {
    // for each argument: find(root, node) is Some; exactly one of where, prop; an example is set;
    // where: the node has a bind and view::read(bind.from).filters contains it;
    // prop: view::view(node.type).schema["properties"][prop] exists and its "x-fact" is not true.
}
#[test] fn a_screen_filled_with_its_examples_still_passes() {
    // check_view(&node_of(filled(doc)), Writer::Person) == [].
}
#[test] fn the_english_twin_differs_only_in_words() {
    // WORDS = [label, title, caption, emptyTitle, emptyText, note, hint, error]; a word is a
    // WORDS prop holding a string that is not a path. A fa document with a word has en/<stem>.json;
    // an en file has a fa file; screen and arguments are equal; with every word set to "" in both,
    // the two roots are equal.
}
```

- [x] **Step 2: Run and see them fail.** `cargo test -p karb-server --locked --test screens`. Expected: `every_screen_document_passes_check_view` fails on `bazdid-overview` only, with a schema error on the grid's props (`label` is not a prop of `view-grid` yet), `view.path` at `/view/children/0/children/0/props/ends` and `/view/children/0/children/1/props/ends` (`ends` is not a fact yet) and `repeat.field` at `/view/children/1/props/data` (`trend` is not declared yet); `daftar-table` passes already. Any other error is a mistake in a document: fix the document.
- [x] **Step 3: Implement** the three data edits of "Interfaces": `label` in `view-grid.json`, `"x-fact": true` on `ends` in `stat-card.json`, `"ends", "trend"` at the end of the fields of `bazdid.overview` in `crates/server/src/views.rs`. Nothing else in those files moves; each JSON file still ends with a newline.
- [x] **Step 4: Refresh the dashboard's copy and read the diff.** `UPDATE_FIXTURES=1 cargo test -p karb-server --locked --test views the_dashboard_copy`; `git diff web/dashboard/e2e/fixtures/views.json` shows exactly three changes (the `label` property and its `x-order` entry on `view-grid`; `x-fact` on `stat-card.ends`; two field names on `bazdid.overview`). Paste the diff into the pull request.
- [x] **Step 5: Run** `cargo test -p karb-server --locked --test screens --test views --test vocabulary --test docker_embeds --test bot_api` and `pnpm -C web/dashboard test` (the gallery's fixtures still equal the Definitions'; `ViewTree.test.ts` still passes). Expected: pass.
- [x] **Step 6: Commit.** `feat(server): two screen documents checked by check_view; view-grid takes a name, the Bazdid read offers the trend and its ends (#670)`.

### Task 3: The dashboard's screen module and `givenReads`

**Files:** Create `web/dashboard/src/lib/screens/index.ts`, `web/dashboard/src/lib/screens/screens.test.ts`; modify `web/dashboard/src/lib/view/reads.ts`, `web/dashboard/src/lib/view/index.ts`, `web/dashboard/src/lib/view/ViewTree.test.ts`.

- [x] **Step 1: Write the failing tests:**
  - `screens.test.ts: each screen document names only registered views`: for every document (import the three JSON files directly, twin included) and every node below the root: `VIEWS[node.type]` exists and `e2e/fixtures/views.json` holds a Definition of that type; a `bind.from` is a read in that file; every whole-string `{{item.<field>}}` prop names a field that read declares; ids are unique in the document.
  - `the switch is off for every screen on merge`: every value of `TREE_SCREENS` is `false`, its keys equal the keys of `SCREENS`, and `useTree(name)` is `false` for each with an empty `localStorage`.
  - `the local switch turns every screen on`: after `localStorage.setItem(TREE_KEY, '1')`, `useTree` is `true` for each; any other value leaves it `false`; clear it in `afterEach`.
  - `fill sets only what the document declares`: `fill(daftar, {table: 'note', open: 'n1'})` gives node `rows` the bind `{from: 'daftar.browse', where: {table: 'note'}}` and the prop `openKey: 'n1'` beside `idPrefix`; `open: undefined` leaves `openKey` out; `fill(bazdid, {range: 'x'})` sets `caption` on `trend` only; a name the document does not declare throws; the document passed in is unchanged (compare with a deep copy taken first); two calls return two separate trees.
  - `the words of the Bazdid overview are today's messages, in both languages`: a table of `[node id, prop, message key]` for the eight words; the Persian document against `BAZDID` (`$lib/messages/bazdid`; vitest runs in Persian), the twin against the raw English export (`BAZDID` of `$lib/messages/en/bazdid`).
  - `ViewTree.test.ts: givenReads answers at once from what the screen loaded`: `givenReads({item}).item(bind)` is that item and not a promise; `givenReads({records}).records(bind)` is that source; `givenReads({}).item(bind)` is `undefined`; a `stat-card` bound to `bazdid.overview` with `value: '{{item.visitors}}'` draws its number in the first frame through `givenReads({item: {visitors: 7}})`.
- [x] **Step 2: Run and see them fail.** `pnpm -C web/dashboard test -- screens ViewTree`.
- [x] **Step 3: Implement** `index.ts` as in "Interfaces": the three JSON imports; `SCREENS['bazdid-overview']` is the twin when `LOCALE === 'en'` (`$lib/i18n`), else the Persian file; `localTree()` guards `typeof localStorage` and a throwing `getItem`; `fill` copies with `structuredClone(doc.root)`. `givenReads` in `reads.ts` (`item: () => given.item`; `records` returns the given source or throws `screen: no records given`; `items: () => []`), exported from `view/index.ts`.
- [x] **Step 4: Run** `pnpm -C web/dashboard check && pnpm -C web/dashboard test`. Expected: pass.
- [x] **Step 5: Commit.** `feat(dashboard): screen documents with declared arguments, their switch (off), and a read provider made of what a screen loaded (#670)`.

### Task 4: What the kit and the renderer hand through (no drawing changes)

**Files:** Modify `web/dashboard/src/lib/view/ViewGrid.svelte`, `ViewGrid.catalog.ts` (one sentence in `summary`; `version` stays `1.0.0`), `reads.ts`, `adapters.ts`, `ViewTree.test.ts`; `web/dashboard/src/lib/components/patterns/types.ts`, `ListDetail.svelte`, `ListDetail.catalog.ts` (the `slots` line, in words), `patterns.test.ts`; create `web/dashboard/src/lib/testing/ListActionsProbe.svelte` (test only).

- [x] **Step 1: Write the failing tests:**
  - `ViewTree.test.ts: a named grid is a section with a hidden heading; without a name it is the grid alone`: a `view-grid` node with `label: 'خلاصه'` holding one `stat-card` draws a `region` named «خلاصه» that holds a level 2 heading «خلاصه» with the class `kit-visually-hidden` and the `.view-grid` with its card; the same node without `label` draws no `section` and no heading.
  - `bazdidItem holds exactly the fields the read declares`: the sorted keys of `bazdidItem(OVERVIEW)` (`galleryReads.ts`) equal the sorted `fields` of `bazdid.overview` in `e2e/fixtures/views.json`; `ends` is `[axisLabel(first day), axisLabel(last day)]`; with a one-day trend `ends` is `undefined`; `trend` deep-equals the object today's route builds (`shape: 'series'`, `label: BAZDID.trendDesc`, the two series with ids `visitors` and `views`, labels `BAZDID.visitors` and `BAZDID.views`, points `{x: day, y}`).
  - `the list-detail adapter hands on the starting filters and the toolbar snippet`: `listDetail(node, {state: 'records', source})` holds `source.filters` and `source.actions` when the source has them and neither key when it has not.
  - `patterns.test.ts: the toolbar snippet receives what the list shows`: a small test component `web/dashboard/src/lib/testing/ListActionsProbe.svelte` (beside `EchoWidget.svelte`) renders `ListDetail` with the props it is given and an `actions` snippet that prints its argument's `q`, `filters.length` and `visible.length` in one element; with the sales fixture it shows the starting state, and the new search text after typing in the search field and waiting for it to apply.
- [x] **Step 2: Run and see them fail.** `pnpm -C web/dashboard test -- ViewTree patterns`.
- [x] **Step 3: Implement.** `ViewGrid.svelte`: `label` as an optional prop; `const uid = $props.id()`; with a label, `<section aria-labelledby="{uid}-label"><h2 id="{uid}-label" class="kit-visually-hidden">{label}</h2>` around the unchanged `<div class="view-grid gap-{gap} min-{min}">`; without one, exactly today's markup; no new style rule. `bazdidItem`: `ends` and `trend`, with the expressions of `src/routes/bazdid/+page.svelte` lines 26 to 28 and 59 to 66 (`axisLabel` from `$lib/components/data/format`, the words from `$lib/messages/bazdid`). `RecordsSource`: `filters`, `actions`. `adapters.ts: listDetail`: `filters: s.filters, actions: s.actions` inside the `defined({..})` it already returns. `types.ts`: `ListState`. `ListDetail.svelte`: the type of `actions` and `{@render actions?.({ q, filters, visible })}`; update its doc comment and the `slots` line of `ListDetail.catalog.ts` in words only; `version` stays `1.0.0`. If `pnpm check` refuses the Daftar route's parameterless `{#snippet actions()}` against `Snippet<[ListState]>`, give that snippet an unused parameter; it draws the same.
- [x] **Step 4: Run** `pnpm -C web/dashboard check && pnpm -C web/dashboard test && pnpm -C web/dashboard lint:styles && pnpm -C web/dashboard tokens:check`. Then under the lock, without `--update-snapshots`: `bash web/dashboard/scripts/e2e-docker.sh catalog.spec.ts patterns.spec.ts daftar-table.spec.ts`. Expected: all pass (the 224 gallery baselines with the `tree:` tests, the 16 pattern baselines, the four of Task 1); `git status` shows no PNG changed.
- [x] **Step 5: Commit.** `feat(dashboard): a grid may carry a name, the Bazdid read's item carries the trend, a list hands its toolbar what it shows (#670)`.

### Task 5: The Bazdid overview behind its switch

**Files:** Create `web/dashboard/src/lib/testing/drawing.ts`; modify `web/dashboard/src/routes/bazdid/+page.svelte`, `web/dashboard/src/routes/bazdid/bazdid.test.ts`.

`drawing(el)` returns the element's markup for comparison: it clones the node, removes every comment node with a `TreeWalker` (Svelte's block markers), and walks every attribute of every element of the clone, renumbering the ids `$props.id()` makes (`c<number>`, alone or followed by `-`, also after `#`) in order of first appearance inside that clone; then the clone's `outerHTML`. The renumbering works on one attribute value at a time, never on serialized markup. `settle()` is the helper of `ViewTree.test.ts`, moved here and imported there. Before relying on it, print one drawing and confirm the generated ids have that shape; if another shape appears, extend the attribute walk, not a pattern over markup.

- [x] **Step 1: Write the failing tests** in `bazdid.test.ts`:
  - Wrap the existing `describe('bazdid overview', ..)` in `describe.each([['as today', false], ['from its document', true]])('bazdid overview, %s', (_, tree) => { .. })` with `beforeEach` setting or removing `localStorage[TREE_KEY]` and `afterEach` removing it. The four test bodies stay, except that the three waits on `findByTestId('totals')` become `await screen.findByRole('article', { name: BAZDID.visitorsTitle })`, which both drawings have (`data-testid="totals"` stays on today's markup).
  - New `describe('bazdid overview from its document', ..)`:
    - `draws the same cards and the same panel as the route`: with `?compare=1` and the same mocked answer, render with the switch off, settle, keep `drawing()` of each `article.stat` and of `section.report`; unmount; render with the switch on, settle; the four cards and the panel are equal, in order. In the tree drawing `.view-grid` is present and `[data-testid="totals"]` is not; in today's it is the other way round.
    - `names the totals as the route does`: both drawings have a `region` named `BAZDID.section.overview` holding a level 2 heading with that name and the four cards.
    - `waiting, failed and empty are the route's own drawing`: with the switch on, while the read is pending, after it rejects, and for an answer with zero views and zero visitors, `drawing(container)` equals the drawing with the switch off in the same state.
    - `without compare shows no previous period even when the answer carries one`: the mocked answer holds `previous`, the address has no `compare`: every card says `KIT_DATA.noPrevious` in both drawings.
    - `the caption is the range in the address`: the panel shows `rangeText({from: '2026-12-02', to: '2026-12-08'})` in both.
- [x] **Step 2: Run and see them fail.** `pnpm -C web/dashboard test -- bazdid`. Expected: every `from its document` case and the new describe fail (the switch changes nothing yet); `as today` passes.
- [x] **Step 3: Implement** in `+page.svelte`, adding to the script and wrapping the markup; today's markup moves into the `{:else}` branch with no line changed:

```svelte
<script lang="ts">
	// today's script, and:
	import { fill, SCREENS, useTree } from '$lib/screens';
	import { bazdidItem, givenReads } from '$lib/view/reads';
	import ViewTree from '$lib/view/ViewTree.svelte';

	/** The overview from its document (UI primitives stage 6b-2), once the read has answered with data. */
	const tree = useTree('bazdid-overview');
	// The previous period shows only when the address asks to compare, as on the cards today.
	const reads = $derived(o && !empty ? givenReads({ item: bazdidItem(range.compare ? o : { ...o, previous: null }) }) : null);
	const doc = $derived(fill(SCREENS['bazdid-overview'], { range: rangeText(range) }));
</script>

{#if tree && r.status === 'ready' && reads}
	<ViewTree root={doc} {reads} />
{:else}
	<!-- today's markup: the totals section, then the report panel -->
{/if}
```

- [x] **Step 4: Run** `pnpm -C web/dashboard check && pnpm -C web/dashboard test && pnpm -C web/dashboard lint:styles`. Expected: pass.
- [x] **Step 5: Commit.** `feat(dashboard): the Bazdid overview draws from its document behind a switch that is off (#670)`.

### Task 6: The Daftar table screen behind its switch

**Files:** Modify `web/dashboard/src/routes/daftar/t/[table]/+page.svelte`, `web/dashboard/src/routes/daftar/daftar.test.ts`.

- [x] **Step 1: Write the failing tests** in `daftar.test.ts`:
  - Mock `$lib/screens` so `fill` can be watched without changing it: `vi.mock('$lib/screens', async (orig) => { const real = await orig<typeof import('$lib/screens')>(); return { ...real, fill: vi.fn(real.fill) }; })`. This file's `beforeEach` calls `vi.resetAllMocks()`; in vitest 5 that puts a mock back to the function it was made with, so the wrapper keeps filling. Confirm it on the first run; if `fill` returns nothing after a reset, set it again in `beforeEach` with `vi.mocked(fill).mockImplementation(real.fill)`.
  - Wrap `describe('Daftar table screen', ..)` in `describe.each([['as today', false], ['from its document', true]])` as in Task 5; the five test bodies stay as they are.
  - Add inside it `a link to a column that is not the key filters the list`: `state.url` is `/admin/daftar/t/note?by=data.title&v=سلام`; `daftar.browse` is last called with `filters` naming column `data.title`, `op: 'eq'`, that value (through `toBrowseQuery`: a JSON string), and no dialog opens.
  - New `describe('Daftar table screen from its document', ..)`:
    - `the document draws the same screen as the route`: signed in with `['*:*']`, render with the switch off, wait for the grid and its row, settle, keep `drawing(container)`; unmount; the same with the switch on; the two are equal (header, table facts, toolbar with the export and create buttons, the grid, the pager).
    - `with the switch on the route fills its document with the table and the row to open`: with `?by=id&v=u7` on the table `users`, `fill` was called with `SCREENS['daftar-table']` and `{table: 'users', open: 'u7'}`; with the switch off `fill` was never called.
- [x] **Step 2: Run and see them fail.** `pnpm -C web/dashboard test -- daftar`.
- [x] **Step 3: Implement** in `+page.svelte`. Script, added (today's lines stay, except that the body of `exportNow` moves into `exportShown` so both drawings export the same way):

```ts
import { fill, SCREENS, useTree } from '$lib/screens';
import type { ListState } from '$lib/components/patterns';
import { givenReads, type RecordsSource } from '$lib/view/reads';
import ViewTree from '$lib/view/ViewTree.svelte';

const tree = useTree('daftar-table');
const doc = $derived(fill(SCREENS['daftar-table'], { table: name, open: openKey }));
/** What today's markup passes to ListDetail, as the read's answer: a loader is present or absent by the same permissions. */
const source = $derived<RecordsSource | null>(
	table && entity
		? {
				entity,
				load: tableLoader(table.name),
				loadRow: rowLoader(table.name),
				loadHistory: historyLoader(table.name),
				reveal: allowed(perms, PERM_REVEAL) ? revealer(table.name) : undefined,
				link: linkTo,
				loadValue: canEdit ? valueLoader(table.entity_type!) : undefined,
				run: canEdit ? commandRunner : undefined,
				filters: $state.snapshot(filters) // a plain copy: the list never writes into the route's state
			}
		: null
);
const exportNow = () => exportShown({ q, filters, visible });
async function exportShown(s: ListState) { /* today's body, reading s.visible, s.filters, s.q */ }
```

  Markup: a top-level snippet, and the tree beside today's `ListDetail` inside the existing `{#key table.name}`:

```svelte
{#snippet exportAction(s: ListState)}
	{#if allowed(perms, PERM_EXPORT)}
		<Button loading={exporting} title={DAFTAR.exportHint} onclick={() => exportShown(s)}>{DAFTAR.export}</Button>
	{/if}
{/snippet}
<!-- the failure branch, the skeleton, the header and the table facts: as today -->
{#key table.name}
	{#if tree && source}
		<ViewTree root={doc} reads={givenReads({ records: { ...source, actions: exportAction } })} />
	{:else}
		<!-- today's <ListDetail ..> with its bindings and its actions snippet, no line changed -->
	{/if}
{/key}
```

  The provider is made in the markup because the snippet is in scope there. `source` and `doc` are read only in the tree branch, so with the switch off neither is computed.
- [x] **Step 4: Run** `pnpm -C web/dashboard check && pnpm -C web/dashboard test && pnpm -C web/dashboard lint:styles`. Expected: pass.
- [x] **Step 5: Commit.** `feat(dashboard): the Daftar table screen draws from its document behind a switch that is off (#670)`.

### Task 7: The second Playwright project, and the proof

**Files:** Modify `web/dashboard/playwright.config.ts`, `web/dashboard/e2e/fixtures.ts`, `web/dashboard/package.json`, `web/dashboard/src/routes/dev-kit/catalog/[id]/+page.svelte`; create `web/dashboard/e2e/screens.spec.ts`.

- [x] **Step 1: Write the guard and the project.**
  - `e2e/fixtures.ts`: `export interface Options { tree: boolean }`; `test = base.extend<{ external: string[]; treeSwitch: void } & Options>({ tree: [false, { option: true }], treeSwitch: [async ({ page, tree }, use) => { if (tree) await page.addInitScript(() => localStorage.setItem('karb.screens.tree', '1')); await use(); }, { auto: true }], external: .. })`. Nothing else in the file changes.
  - `playwright.config.ts`: `defineConfig<Options>`; a second project after `chromium`: `{ name: 'chromium-tree', testMatch: /(bazdid|patterns|daftar-table|screens)\.spec\.ts$/, use: { ...devices['Desktop Chrome'], tree: true } }`, with a comment that it draws every screen from its document against the same baselines (`snapshotPathTemplate` holds no project name) and never writes one.
  - `package.json`: `"e2e:update": "bash scripts/e2e-docker.sh --update-snapshots --project=chromium"`.
  - `e2e/screens.spec.ts`, run by both projects:

```ts
test('the switch decides who draws the Bazdid overview', async ({ page, external, tree }) => {
  // mock /v1/bazdid/overview (two days, totals above zero); open(page, '/bazdid', 'light'); wait for
  // the article «بازدیدکنندگان»; expect(page.locator('.view-grid')).toHaveCount(tree ? 1 : 0);
  // expect(page.locator('[data-testid="totals"]')).toHaveCount(tree ? 0 : 1);
  // localStorage['karb.screens.tree'] is '1' exactly when tree.
});
test('the switch decides how the gallery draws a composable entry', async ({ page, external, tree }) => {
  // open(page, '/dev-kit/catalog/stat-card', 'light'); wait for the first [data-fixture];
  // expect(page.locator('section.fixture[data-view="tree"]')).toHaveCount(tree ? 3 : 0);
  // with ?view=tree the count is 3 in both projects.
});
```

- [x] **Step 2: Run under the lock and see the gallery guard fail:** `bash web/dashboard/scripts/e2e-docker.sh screens.spec.ts`. Expected: the Bazdid test passes in both projects (Task 5 built it; the tree project finds `.view-grid`, `chromium` finds `[data-testid="totals"]`); the gallery test fails in both (no section carries `data-view` yet, and the gallery does not read the switch).
- [x] **Step 3: Implement** in the gallery's entry page: `const mode = $derived(page.url.searchParams.get('view') ?? (localTree() ? 'tree' : null));` (`localTree` from `$lib/screens`), and `data-view="tree"` on the `<section class="fixture">` of the tree branch (the `{:else if def}` block). Nothing else on the page changes; without the local switch and without `?view=` it draws as before.
- [x] **Step 4: The proof, under the lock, without `--update-snapshots`.** First the tree project alone: `bash web/dashboard/scripts/e2e-docker.sh --project=chromium-tree`. Expected: every test of the four specs passes against the committed baselines. Then the whole dashboard suite, both projects: `bash web/dashboard/scripts/e2e-docker.sh`. Expected: all pass. `git status` shows no PNG changed and no new PNG; `git diff --stat origin/dev -- web/dashboard/e2e/bazdid.spec.ts web/dashboard/e2e/patterns.spec.ts web/dashboard/e2e/catalog.spec.ts` is empty. A screenshot that differs under `chromium-tree` is a bug in the tree drawing to fix; it is never refreshed.
- [x] **Step 5: Commit.** `test(dashboard): a second Playwright project draws the screens from their documents against the same baselines (#670)`.

### Task 8: Records, the whole set, the draft pull request

- [x] **Step 1: The decision record** (the number of Task 0 Step 4): `docs/adr/<number>-screens-on-the-tree.md`, titled `# <number>: Screens on the tree: a screen's content as a view document with declared arguments, its frame in the route, behind a switch · two-way`, its next paragraph starting `**Status.**`. Context (ADR 0047's "What waits"; the index's X9, X10, X11, X12). Decision: where a screen document lives and its shape (X9, Z2); how `check_view` checks it at test time; the frame and the content (Z1); words and the twin (Z3); what the Bazdid read and two Definitions gained (Z4, Z5); what the Daftar route keeps (Z7, Z8); the switch and the second project (X10, Z9, Z10). What is checked (the contracts table). Back-out. What waits (the list in "What is not hidden"). If #758 (decision records numbered by issue) has not merged, add the record's row to the table in `docs/adr/README.md`; if it has, add none.
- [x] **Step 2: `KERNEL.md`.** In the Proposed row `View`, the consumers cell becomes: "the gallery's tree mode (stage 6b-1); the Bazdid overview and the Daftar table screen, behind a switch (stage 6b-2); next: the assistant's answers (6b-3)". No other line.
- [x] **Step 3: No kernel change, and the Dockerfile rule.** `git diff --name-only origin/dev...HEAD -- crates/core`: nothing (so no claim file under `crates/core/line-budget/` and no label). `git diff origin/dev...HEAD -- crates themes packs | grep -E 'include_str!|include_bytes!|#\[folder'`: nothing. `git diff --name-only origin/dev...HEAD -- '*build.rs'`: nothing. `grep -rn "crates/" web/dashboard/src/lib/screens web/dashboard/src/routes/bazdid web/dashboard/src/routes/daftar/t`: no import of a file outside `web/dashboard/`. `cargo test -p karb-server --locked --test docker_embeds`. Say so in the pull request: the documents are inside `web/dashboard/`, which the dashboard stage copies, and the server reads them only in a test.
- [x] **Step 4: The whole set, before any push.** `df -h /` first; under 40 GB free, stop and report which of these were left to CI. In this order:
  1. `cargo fmt --all --check`; `cargo clippy --all-targets --locked -- -D warnings`.
  2. The whole default workspace suite to the end: `cargo test --workspace --locked --no-fail-fast`.
  3. The CI legs that leave modules out: `cargo clippy -p karb-server --all-targets --locked --no-default-features -- -D warnings`; `cargo test -p karb-server --locked --no-default-features`; `cargo test -p karb-server --locked --no-default-features --features leads`; `cargo test -p karb-modules --locked --no-default-features`. `screens.rs` has no feature gate and must pass in each; it applies no pack (a test that applies a pack needing a module is behind `cfg(feature = ...)`).
  4. `pnpm -C web/dashboard check && pnpm -C web/dashboard test && pnpm -C web/dashboard lint:styles && pnpm -C web/dashboard tokens:check`.
  5. `grep -rnE "innerHTML[^;]*\.replace\(|\.replace\(/<" web/dashboard/src web/dashboard/e2e`: no new hit (the one in `ViewTree.test.ts` that renumbers ids was there before; `drawing.ts` has none).
  6. Under the lock, no `--update-snapshots`: the whole dashboard e2e (both projects), then the site e2e (`pnpm -C web/dashboard e2e:site:docker`; nothing it draws is touched, so if disk or time does not allow, leave it to CI and say so).
  Clear the cargo target folder when the branch is done.
  **Run on 2026-12-22, all passed.** Items 1 and 2 (`cargo test --workspace --locked --no-fail-fast`: 2,795 passed, none failed, 9 ignored), the three clippy invocations of `ci.yml`, item 3 (`cargo test -p karb-server --locked --no-default-features`: 657 passed; the same with `--features leads`: 703 passed; `cargo test -p karb-modules --locked --no-default-features`: passed), item 4 (1,121 dashboard unit tests), item 5, and item 6 (the dashboard e2e under both projects: 722 passed, no PNG changed; the site e2e: 51 passed, no PNG changed). The two whole feature legs and the site e2e ran last, after disk space came back: the first pass had stopped 3 GB above the 40 GB floor with only `screens.rs` run in those two feature sets. The site e2e ran from a scratch copy of the committed tree, because in the worktree its Linux build reused another worktree's kernel build from the shared Docker volume (that build was newer than this worktree's files) and did not compile. The cargo target folder was not cleared: the build brief forbids deleting it.
- [x] **Step 5: The founder's look** (local, not committed, not a gate). A throwaway spec `web/dashboard/e2e/zz-look.spec.ts` (deleted after the run, never committed) that, with the option `tree: true` (`test.use({ tree: true })`), opens `/bazdid?compare=1` and `/daftar/t/note` with the mocks of `bazdid.spec.ts` and `daftar-table.spec.ts` at 1280 light and saves `page.screenshot` to `test-results/look/` (the Docker script copies `test-results` back). Copy the two files to `/Users/bm/svelte-rust-stack/.claude-drafts/ui-program/screens/`, open each beside its baseline (`bazdid-overview-1280-light.png`, `daftar-table-1280-light.png`) and say what was seen; name the paths in the pull request and the report.
- [x] **Step 6: Push and open the draft.** `git push -u origin feat/ui-screens`; `gh pr create --draft --base dev --head feat/ui-screens --title "feat(dashboard): the Bazdid overview and the Daftar table screen drawn from view documents, behind a switch (UI primitives stage 6b-2) (#670)" --body-file <file under .claude-drafts/>`. The body follows `.github/pull_request_template.md`: what and why (X9, X10; Z1 to Z14); `Part of #670`; the box (engine: none; customer space: none; dashboard: the documents, the switch, the two routes; server: two Definitions and one read's fields, descriptions only); how it was checked (each run and its result; that no kernel file changed; that no existing PNG, golden or fixture moved except `views.json`, with its diff; the four new baselines and what was seen; the tree project's result; the look files' paths; Task 0's differences); that the switch is off and how to turn it on; that it needs no label. Report the number with a description in parentheses, and stop: no merge.

---

## Proof that nothing visible changes

**With the switch off (the merge state), nothing differs.** Each route draws its markup of today from the `{:else}` branch; `ViewGrid` without `label` and `ListDetail` draw the same nodes; the gallery draws as before without the local switch. Proved by the project `chromium` over the whole dashboard suite, unrefreshed: every PNG under `web/dashboard/e2e/__screenshots__/` (among them 224 of `catalog.spec.ts`, 64 of `content.spec.ts`, 14 of `bazdid.spec.ts`, 16 of `patterns.spec.ts`).

**With the switch on, the same baselines pass unrefreshed** under `chromium-tree`, which shares the snapshot names:

- `e2e/__screenshots__/bazdid.spec.ts/` (14): the overview drawn from its document, `bazdid-overview-360-light.png`, `bazdid-overview-360-dark.png`, `bazdid-overview-1280-light.png`, `bazdid-overview-1280-dark.png` (at `/bazdid?compare=1`); and, unaffected by any document, `bazdid-sources-{360,1280}-{light,dark}.png`, `bazdid-places-{360,1280}-{light,dark}.png`, `bazdid-live-empty-{360,1280}-light.png`. The spec's 16 axe tests and its keyboard tests run too.
- `e2e/__screenshots__/patterns.spec.ts/` (16): `sales-detail-`, `sales-form-error-`, `case-detail-`, `case-form-error-`, each at `{360,1280}-{light,dark}.png`: the `list-detail` view through `ViewTree`, with its detail sheet open and its entity form showing a server error, plus the keyboard walk of both businesses and the axe tests.
- `e2e/__screenshots__/daftar-table.spec.ts/` (4, new in Task 1): `daftar-table-{360,1280}-{light,dark}.png`, made by today's route before any other change.

**Expected to move, each named, with why:**

| File | Change | Why |
|---|---|---|
| `web/dashboard/e2e/__screenshots__/daftar-table.spec.ts/daftar-table-*.png` | 4 created | Today's Daftar table screen (Z11), made by `chromium`, opened and looked at |
| `web/dashboard/e2e/fixtures/views.json` | regenerated | `label` on `view-grid`, `x-fact` on `stat-card.ends`, two fields on `bazdid.overview`; the diff is read and pasted |
| `web/dashboard/package.json` | `e2e:update` gains `--project=chromium` | Only one project may write a baseline |
| `docs/adr/README.md` (unless #758 (decision records numbered by issue) has merged), `KERNEL.md` | one row, one cell | Records |

No existing PNG, golden or schema fixture is refreshed. `e2e/bazdid.spec.ts`, `e2e/patterns.spec.ts` and `e2e/catalog.spec.ts` are not edited.

## Back-out

The switch is off on merge, so the merged state draws as before. To remove the part: revert the pull request. Nothing is stored: no migration, no row, no setting; the documents, the screen module, the second project, the four new baselines, the `label` prop and the two fields go with it. If a later pull request has turned a switch on, set that entry of `TREE_SCREENS` back to `false` first (one line) or revert that pull request first. 6b-3 does not depend on this part.

## The kernel line estimate

| Task | Kernel lines | Where the lines are |
|---|---|---|
| 0 to 8 | **0** | Server: about 6 lines of data in two Definitions and one field list, and a test file of about 200 lines. Dashboard: about 250 lines of code (`screens/index.ts` 70, `ViewGrid` 10, `reads.ts` 35, the two routes 60, the gallery 3, fixtures and config 20, `drawing.ts` 40), three documents of about 150 lines, and about 450 lines of tests |

No claim file, no label.

## What is not hidden

- The route still holds the frame: the Bazdid route keeps its read, its range and its waiting, failed and empty drawings; the Daftar route keeps its header, the line of table facts, its pre-load and its permissions. The document draws the content. A screen drawn by a document alone needs renderer work that waits (below).
- `apiReads` is still used by no screen; it is proven by its vitest and waits for 6b-3.
- **What waits:** the tree reading for itself on a screen (one waiting and one failed state for views that share a read, a retry, one request for several views, a whole-screen empty state); `bazdid.report` and the six report screens; `on` in a screen document, with the first view that acts (a kernel change then); the record list `/e/[type]` and its editor; a document the owner or the assistant edits (X9's other option); `label` on `view-stack`; marking a view's word props in its Definition (`x-translatable`) so the twin's check reads the Definition and not a list of prop names; turning a switch on for everyone, one line, after the founder looks.
- The words of the Bazdid overview now exist twice, in the message files (for today's markup) and in the documents; a vitest fails when they drift. When a switch is on for good and today's markup is deleted, the message entries can go.
- `givenReads` answers whatever `bind` a node carries from the one answer it was given; the Daftar document is still filled with the table's name, so the document says what is read, and a vitest watches that.
- The proof for the Daftar route is new: its four baselines are from today's route, made in Task 1; before this part no e2e opened that screen.
- The tree project adds about sixty tests to the dashboard e2e job (34 of `bazdid.spec.ts`, 14 of `patterns.spec.ts`, seven of `daftar-table.spec.ts`, two of `screens.spec.ts`).
- `GET /v1/views` serves three small changes to descriptions. No route, permission or value changes.

## Where the index, the 6b-1 plan and the code disagreed (the code wins)

1. **Index: "14 baselines in `e2e/__screenshots__/bazdid.spec.ts`" as the overview's proof.** Four of the 14 show the overview (at `/bazdid?compare=1`); eight show the sources and places screens and two the empty live screen.
2. **Index: the overview is "four `StatCard`s and one `ReportPanel` over `overview()`".** The route also has a labelled section with a hidden heading around the cards, one skeleton and one error panel with a retry for all four, an empty state that replaces the cards and hides the panel, a caption from the range in the address, `ends` computed from the trend's first and last day, and `previous` shown only when the address has `compare=1` (the e2e mock answers `previous` either way).
3. **Index: "`ListDetail` with `EntityForm` in its sheet" as two things to compose.** `ListDetail` opens `EntityForm` in its own `Sheet`; the screen is one `list-detail` node. The route also has a page header with two links, a line of table facts, the export button as a toolbar snippet, `bind:q`, `bind:filters`, `bind:visible` for the export, a row opened or a filter set from `?by=&v=`, and a `{#key}` per table.
4. **Index: `patterns.spec.ts` runs under `chromium-tree` "against the same baselines" by the switch alone.** `patterns.spec.ts` opens the gallery page `/dev-kit/catalog/list-detail`, not a screen; the gallery draws through the tree only at `?view=tree`. Z9 makes the local switch the gallery's default.
5. **Index: "the two routes (an `{#if useTree(..)}<ViewTree ..>{:else}` today's markup `{/if}`)" and "loading, empty and error states are the component's own, as today".** `StatCard` has no such states; `ViewNode` draws a skeleton or an error panel per bound node, with no retry, and `apiReads` asks once per node. Z1 keeps those states in the route.
6. **Index X12 against 6b-1's Y11.** X12 allows `on` in a screen document; the code refuses `on` on every view node (`view.rs: check_with`, `view_acts` is always false). Neither screen needs it.
7. **Index X11: four dashboard reads with `bazdid.report`.** The code declares three (`crates/server/src/views.rs: reads()`); the overview needs only `bazdid.overview`.
8. **The 6b-1 plan: the reads' owner is `server`.** The code registers them under `bazdid` and `daftar`, because `register_read` wants the name to start with its owner.
9. **The 6b-1 plan: `list-detail` props `pageSize`, `idPrefix`, `openKey`.** The Definition also has `searchable`.
10. **The 6b-1 plan's file list.** `apiReads` is its own file `apiReads.ts`, not part of `reads.ts`; `ViewNode.svelte` exists and does the per-node work; `view/` has one test file, `ViewTree.test.ts`.
11. **The 6b-1 plan: `docs/adr/0044-views.md`.** The record is `0047-views.md`; the header comment of `crates/server/src/views.rs` still says ADR 0044 (not changed here).
12. **The 6b-1 plan: 164 baselines of `catalog.spec.ts` and 41 entries.** The folder holds 224 PNGs and the spec lists 48 entries (the overlay fixtures of #618 (the catalog's one descriptor) arrived with `dev`).
13. **Index: move `CORE_LINE_BUDGET` per commit; the shared cargo target folder; a 60 GB floor.** Since #737 (kernel limit as one claim file per pull request) growth is a claim file; this week's rule is one target folder per worktree and a 40 GB floor. None of the three bites here: no kernel line.
14. **Index and 6b-1 plan: a screen document is described only as a tree.** The dashboard is bilingual (`$lib/i18n: bilingual`), so a document that holds words needs a twin (Z3); and `Node` ignores unknown keys, so the server test compares each document with its own re-serialization.

## How this plan was checked

Read in `/Users/bm/svelte-rust-stack/.worktrees/ui-stage6b1-views` at `fd2de8d6`, reading and `grep` only, nothing compiled or run: `crates/core/src/view.rs` (all: `ViewDecl`, `ReadDecl`, `register`, `register_read`, `view`, `read`, `check_view`, `check_with`, `bind_check`, `props_check`, `schema_check`, `rules`, `apply`); `crates/core/src/site/node.rs` (`Node` and its serde attributes, the limits), `site/change.rs: id_ok`, `site/source.rs: Bind`, `validate.rs: schema_errors`, `definition.rs` (`VOCABULARY`, `x-order`, `x-fact`); `crates/core/line-budget/README.md` and the file list; `crates/core/tests/view.rs` (imports and test names); `crates/server/src/views.rs`, `src/api/views.rs`, `src/views/{stat-card,view-grid,list-detail,entity-form,report-panel}.json`, `src/lib.rs`, `Cargo.toml` (features), `tests/views.rs` (all), `tests/docker_embeds.rs`, the list of test files, `src/api/bazdid.rs` and `src/api/daftar.rs` (routes and permissions); `deploy/Dockerfile` (the dashboard stage); `.github/workflows/ci.yml` (the legs) and `core-change.yml` (which paths are kernel); `KERNEL.md` (the View row); `docs/adr/0047-views.md`. The dashboard: `src/lib/view/` (every file), `src/lib/api/views.ts`, `api/bazdid.ts`, `api/daftar.ts`, `src/routes/bazdid/{+page.svelte,+layout.svelte,load.svelte.ts,range.ts,RangeControl.svelte,labels.ts,bazdid.test.ts}`, `src/routes/daftar/t/[table]/+page.svelte`, `daftar/describe.ts`, `daftar/daftar.test.ts`, `src/lib/components/patterns/{ListDetail.svelte,ListDetail.catalog.ts,ReportPanel.svelte,ReportPanel.data.ts,types.ts,index.ts}`, `components/data/StatCard.svelte`, `data/format.ts: axisLabel`, `data/table.ts: fromDaftar`, `components/catalog.ts`, `catalog.test.ts`, `components/kit.css` (`.kit-visually-hidden`), `src/lib/i18n.ts`, `messages/bazdid.ts` and `messages/en/bazdid.ts` (the eight words), `src/lib/menu.ts: allowed`, `src/routes/dev-kit/catalog/[id]/+page.svelte`, `e2e/{bazdid,patterns,catalog,content}.spec.ts`, `e2e/fixtures.ts`, `e2e/fixtures/views.json` (types and read fields), `playwright.config.ts`, `package.json`, `scripts/e2e-docker.sh`, `vite.config.ts`, the baseline names and counts per spec folder. On GitHub (read only): `origin/dev` at `f693866e` and its difference from `fd2de8d6`; the state and body of #758 (migration checksums one file each, migrations named by time, decision records numbered by issue) and its text for `docs/adr/README.md`; `docs/adr/` on `dev` and on the open branches; which open pull requests touch the files this part changes (#753 (versioned documents) touches `web/dashboard/e2e/fixtures.ts`, `KERNEL.md` and `docs/adr/README.md`; #763 (the assistant proposes record changes) and #764 (read projection) touch `KERNEL.md`).

Not determined, because nothing was run: that the grid in a named section is pixel for pixel today's totals section (Task 7 proves or refutes it); that `svelte-check` takes a parameterless snippet where `Snippet<[ListState]>` is asked (Task 4 gives the fallback); that `c<number>` is the only shape of generated id in the two routes' drawings (Task 5 says to print one first); the exact code the schema check gives for an undeclared prop (Task 2 Step 2 names it loosely); whether #758 merges before this part is built (Task 0 Step 4 covers both cases).
