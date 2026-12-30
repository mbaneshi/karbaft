# One "today of the site", on paper

Read from `dev` 52a085423; no code. The charges dialogs take it from `/v1/site/info` in #1505.

## The one helper

In `web/dashboard/src/lib` (beside `api/site.ts`):

- `siteZone(): Promise<string | null>` reads `siteInfo().timezone` (every signed-in person is given it, and the answer is kept).
- `siteToday(): Promise<string | null>` is that day as `YYYY-MM-DD`; the month and the Jalali forms are derived from it, not read from the device.
- `null` means unknown: a form leaves the day empty and asks; a list or a range waits, or says it cannot.
- No component passes its own zone, and nothing reads `new Date()` for a calendar day.

## Where it would be used

| Place | Today comes from | What it decides |
|---|---|---|
| `charges/PayDialog`, `Expenses`, `Leases` | site (#1505) | a day saved beside money; moves to the shared helper |
| `charges/unit/[id]/+page.svelte` (`thisMonth()`) | device | the month a charge is added to |
| `charges/+page.svelte` (`thisMonth()`, `monthOptions()`) | device | the month shown first and offered |
| `shop/OrderView.svelte` (return day, its `max`) | device | a day saved beside money |
| `lib/view/apiReads.ts:79` | UTC | a view widget's default range |
| `bazdid/RangeControl.svelte`, `bazdid/range.ts` (`readRange`) | device | ranges and the latest day offered |
| `SiteOverview.svelte` (7 days of visits) | device | the range asked |
| `appointments/+page.svelte` | device | the day shown, "today", the week |
| `appointments/closed/+page.svelte` | device | which closures are past |
| `lib/components/DatePicker.svelte`, `JalaliCalendar.svelte` | device | the "today" button and the marked day |
| `sales/+page`, `sales/numbers`, `sales/FirstContact`, `sales/Offer`, `crm/+page`, `crm/FollowUps` | site, from the CRM field's `x-timezone` | late, due, this week, the follow-up offered; same answer, other source |

Left as they are: ages and timers (`Date.now()` in fleet, inbox, bot links, caches, ids) are instants, not calendar days; `content/week` moves a day it was given and takes "today" from the server.

## Order, when it is built

1. The helper, with the dialogs of #1505 moved onto it (no change to see).
2. The places where a day or month is saved: unit charge, shop return.
3. Ranges and lists.
4. The date picker last: it is in every form, so its default has to be decided once (waiting for the zone, or showing no marked day until it is known).

## Later: a save pressed before the answer waits for it

Not built into a release. Today a press that comes before the site's answer says the date is not right and sends nothing; one presses again. A first try is on `claude/site-today-wait`. The form it has to take, in the charges dialogs, the unit's charge and the shop's return:

- Each opening of a dialog takes its own number, kept before the wait and compared after it: an answer for an earlier opening does nothing.
- Closing the dialog clears the busy state.
- `const d = await siteToday(); paidOn ??= d;`, so a day picked during the wait stays.
- A time limit, after which the person is asked for the day.
- A test each for: closed and opened for another record during the wait; an answer that never comes; a day picked during the wait.
