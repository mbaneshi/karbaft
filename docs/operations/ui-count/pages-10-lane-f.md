# Page repairs, lane F, the ten pages (28 December)

Base `train/v0.18.39` `927426c563d8`, branch `claude/lane-f-pages-10`. Repairs only.

**All ten pages gone through: inbox, outbox, crm, crm/queue, crm/import, crm/notice, sales, sales/numbers, end-users, colleagues.**

(a) no sideways scroll at 360 px, (b) keyboard, (c) light and dark, (d) Persian, English, Portuguese, (e) waiting, empty, failed.

**(e) is left on every page.** No common way was on origin when this work started. It is there now (`origin/claude/common-states`, `1de1f91ea` and `b86940fd8`); it is not in this branch's base and was not merged in here.

## Per page

| page | broken | repaired | left, and why |
|---|---|---|---|
| inbox | before-and-after table gave a long value one letter a line at 360; focus fell to the page after a decision | three equal columns on a phone; focus goes to the card, or the one in its place | (e). The table is `routes/inbox/Preview.svelte`, which the agent page shows too: same fault and repair seen there at 360, dark, three languages |
| outbox | focus fell to the page after "send again" | focus goes to the card | (e) |
| crm | board 3568 px wide inside 328; amounts grouped with the Arabic mark in en and pt; focus lost after a stage change | stages one under another on a phone; grouping follows the language; focus back to the stage select | (e); the draft dialog scrolls 3 px sideways in pt (seen, cause not looked for) |
| crm/queue | page 416 px (en), 373 px (pt); focus lost after approve, mark sent, reject | column may shrink; focus to the card | (e). The long state label needs the shared badge to wrap (#1433, `d9c1409ab`): this page's own rule is taken out, so without that change it scrolls sideways again in en and pt |
| crm/import | a file with a possible duplicate never showed its preview (`props_invalid_value`); the table 750 to 800 px wide at 360 | checkbox takes a plain boolean; rows stand as blocks on a phone | (e); focus after "import" not tried. Unit test: `routes/crm/import/import.test.ts` (fails on the base with `props_invalid_value`) |
| crm/notice | a long unbroken name made the page 507 px wide | the column may shrink and the name wraps | (e); focus after preview and send not tried |
| sales | amounts with the Arabic mark in en and pt; a telephone number broken over two lines at 360; no line between today's rows (`--color-border` is not a token) | comma in Latin script; number kept whole; `--color-border-default` | (e). The row of stages scrolls sideways on a phone, by the page's own design |
| sales/numbers | in pt the daily table was wider than a phone and could not be scrolled by keyboard; the arrow between two stages pointed backwards in en and pt | the daily table is focusable, as the weekly one is; the arrow follows the direction | (e). Both tables scroll inside themselves |
| end-users | focus fell to the page after erasing | focus goes to the search field | (e); the table head on a phone (shared, below) |
| colleagues | focus fell to the page after closing the one-time link, and after switching a person on or off; `.error` named `--color-danger`, not a token | focus back to the button, or to the person's row; `--color-state-danger` | (e); "no connection" is Persian in en and pt (shared, below) |

## In shared parts (not edited; for `Karbaft platform audit`)

| file under `web/dashboard/src/lib` | symptom | seen on |
|---|---|---|
| `components/Button.svelte` | `loading` disables the button, so keyboard focus falls to the page; so does a `disabled={busy}` from the page | every page that acts; repaired around it on inbox, outbox, crm/queue |
| `ChangesetCard.svelte` | its buttons are disabled while busy, so a failed decision leaves focus on the page | inbox, agent |
| `components/Badge.svelte` | `white-space: nowrap`: a long label widens its card (repaired in #1433, not in this base) | crm/queue |
| `components/data/DataTable.svelte` | at phone width all head cells are hidden when no column sorts, leaving an empty head row (axe `aria-required-children`, critical or serious) | end-users |
| `api/core.ts` | `NETWORK_ERROR` is a Persian sentence in every language | colleagues, outbox |
| `components/patterns/Conversation.svelte` | the message box's placeholder sits on the right in Portuguese (seen in a picture only) | agent |

## Seen in the code, not repaired

- `routes/fleet/requests/DomainDialog.svelte` names `--color-border` too (not one of the ten pages).

## What was run

- `pnpm check`: 0 errors. `pnpm lint:styles`: clean.
- `vitest` at the end: sales, colleagues, end-users, crm 204 passed.
- Playwright `sales.spec`, `colleagues.spec`, `end-users.spec` against pictures made from the code before the four last commits: 56 passed, 4 differ, all `sales desk` pictures (360 and 1280, light and dark), 3 px taller: today's rows now have their lines.
- `vitest`: inbox, outbox, agent 90 passed; crm, sales 193 passed.
- Playwright, against pictures made from the base on this box (committed pictures untouched): `inbox.spec` 15 passed; `notice.spec` and `sales.spec` 41 passed.
- A throwaway script per page at 360 px, fa/en/pt, light and dark, with made-up data: widths, axe, Persian left in en/pt, Tab through every control. No axe fault left except end-users' table head (shared).
- Before and after pictures, not committed: `/tmp/claude-0/s/054043784275/scratchpad/pages-10/{before,after}/` (no "before" of the notice preview step).
- Focus after the dialog steps of colleagues, end-users and the sales row was tried with Enter and Escape. Controls inside closed "more" sections of sales were not tabbed through.
