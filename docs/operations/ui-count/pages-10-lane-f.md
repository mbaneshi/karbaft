# Page repairs, lane F, the ten pages (28 December)

Base `train/v0.18.39` `927426c563d8`, branch `claude/lane-f-pages-10`. Repairs only. Stopped after six pages: release checks went first.

**Done: inbox, outbox, crm, crm/queue, crm/import, crm/notice. Remaining: sales, sales/numbers, end-users, colleagues.**

(a) no sideways scroll at 360 px, (b) keyboard, (c) light and dark, (d) Persian, English, Portuguese, (e) waiting, empty, failed.

**(e) is left on every page.** No common way from `Karbaft platform audit` was on origin when this work started (not looked for again after).

## Per page

| page | broken | repaired | left, and why |
|---|---|---|---|
| inbox | before-and-after table gave a long value one letter a line at 360; focus fell to the page after a decision | three equal columns on a phone; focus goes to the card, or the one in its place | (e). The table is `routes/inbox/Preview.svelte`, which the agent page shows too: same fault and repair seen there at 360, dark, three languages |
| outbox | focus fell to the page after "send again" | focus goes to the card | (e) |
| crm | board 3568 px wide inside 328; amounts grouped with the Arabic mark in en and pt; focus lost after a stage change | stages one under another on a phone; grouping follows the language; focus back to the stage select | (e); the draft dialog scrolls 3 px sideways in pt (seen, cause not looked for) |
| crm/queue | page 416 px (en), 373 px (pt); focus lost after approve, mark sent, reject | column may shrink, long state label wraps; focus to the card | (e) |
| crm/import | a file with a possible duplicate never showed its preview (`props_invalid_value`); the table 750 to 800 px wide at 360 | checkbox takes a plain boolean; rows stand as blocks on a phone | (e); focus after "import" not tried; no unit test added for the preview |
| crm/notice | a long unbroken name made the page 507 px wide | the column may shrink and the name wraps | (e); focus after preview and send not tried |

## In shared parts (not edited; for `Karbaft platform audit`)

| file under `web/dashboard/src/lib` | symptom | seen on |
|---|---|---|
| `components/Button.svelte` | `loading` disables the button, so keyboard focus falls to the page; so does a `disabled={busy}` from the page | every page that acts; repaired around it on inbox, outbox, crm/queue |
| `ChangesetCard.svelte` | its buttons are disabled while busy, so a failed decision leaves focus on the page | inbox, agent |
| `components/Badge.svelte` | `white-space: nowrap`: a long label widens its card | crm/queue (wraps there by a rule of the page) |
| `components/patterns/Conversation.svelte` | the message box's placeholder sits on the right in Portuguese (seen in a picture only) | agent |

## Seen on the four remaining pages, not repaired

- sales: `routes/sales/money.ts` groups amounts with the Arabic mark in English and Portuguese (same fault as crm had).
- colleagues: after Escape on the one-time link dialog the focus is on the page, not on its button; `.error` uses `--color-danger`, which the tokens do not define (read in the code).

## What was run

- `pnpm check`: 0 errors. `pnpm lint:styles`: clean.
- `vitest`: inbox, outbox, agent 90 passed; crm, sales 193 passed.
- Playwright, against pictures made from the base on this box (committed pictures untouched): `inbox.spec` 15 passed; `notice.spec` and `sales.spec` 41 passed.
- A throwaway script per page at 360 px, fa/en/pt, light and dark, with made-up data: widths, axe, Persian left in en/pt, Tab through every control. No axe fault on the six pages.
- Before and after pictures, not committed: `/tmp/claude-0/s/054043784275/scratchpad/pages-10/{before,after}/` (no "before" of the notice preview step).
