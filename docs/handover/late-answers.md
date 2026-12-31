# Asked again before the first answer is there: where it was real

A page asks for A, the person goes on to B, and A's answer comes last. The 93 pages and parts that load while they stand were listed; those whose choice or address can change without the page ending were read, and are here. Each fault was red in a test first.

| Place | How one gets there | What stood there | What a person could lose |
|---|---|---|---|
| `/e/[type]/[id]`, the record form | narrow: the service form's link, Back and Forward | A's text at B's address | **B's text**, overwritten on save. Mended apart: `claude/record-form-late` |
| `/appointments` | ordinary: "next day" twice | an older day's bookings | nothing stored; the wrong patient is rung. Mended apart: `claude/appointments-day` |
| `/charges`, the expenses | ordinary: another building | the first building's expenses and total | nothing stored; a wrong sum is read. "Put back" there acts on the other building's line |
| `/charges`, the month | ordinary: another month or building | guarded already, but the old month's debts stood under the new month until the answer came | nothing stored; "paid" there offers the old month's amount |
| `/settings/[group]` | ordinary: two groups in the menu, quickly | the first group's form at the second's address | **a change by someone else**: a late save of the first group put its version on the second, so "changed elsewhere" was said falsely, or missed |
| `/content/week` | ordinary: "next week", then "this week" | the week asked for before | nothing: each day carries its date |
| `/channels`, who to write to | ordinary: typing | people who match the shorter word | nothing: each has a name |
| `/studio/[id]` | only Back and Forward | the first carousel, until the second was read | **the second's text**: what was typed meanwhile was saved into it by itself (found by G) |
| `/charges/unit/[id]`, `/daftar/t/[table]` | only Back and Forward | the first one's | nothing was found that is stored wrongly |

**Mended here**, all but the first two rows. Two of them have the other half as well: until the new building or month has answered, no amount of the old one stands there, and the expenses no longer say "none, 0" while they are being read.

**Sound already:** the tables (`DataTable`), a record picker's search, the products, the orders, the translations, a conversation, past bookings, closed days, the previews of colours and header, document history; the shop's editors and the orders begin anew for each record.

## The answer to a write

A save, a publishing or a deletion answers late as well, and used to act on whatever page was open by then. Two rules now, in place of a guard for each answer:

1. **A page of its own for each address** (`+layout.svelte` with `{#key}`): the record form, the settings groups, the studio; the shop's pages had it. It reads its address once. What it still waits for can only reach itself.
2. **`whileHere()`** (`lib/whileHere.ts`) for going on after a write: who has left is not pulled back. The shop's editor, the studio, a page from a pattern.

A write that fails after its page was left is said by name, what did not happen first: "A: Not saved. …".

**To have the first rule everywhere without thinking:** one `{#key}` in the root layout over the route and its parameters (not the query) would give every page a page of its own; it needs the whole run of browser tests, so it is a head of its own.

Test: `web/dashboard/src/routes/lateAnswers.test.ts`. The next page that reads by a choice can be added there in ten lines.
