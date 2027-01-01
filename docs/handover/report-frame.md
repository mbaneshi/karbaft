# The report frame: two names, for F before the code

Group 3 of `docs/operations/2026-12-28-dashboard-pages-from-documents.md`. `view-tabs` and `view-footnote` exist.
Missing: the date range and the live refresh. Proposed names follow those two, not `range-bar`/`auto-refresh`.

```json
{ "id": "range", "type": "view-range", "props": { "label": "text:range", "compare": true } }

{ "id": "refresh", "type": "view-refresh", "props": { "every": 15, "live": "text:live", "paused": "text:paused" } }
```

| Question | Proposed answer |
|---|---|
| Where it stands | a child of the screen's root, above what it governs. At most one of each on a screen. |
| What the range holds | today's convention, unchanged: `range=today\|7d\|30d\|month`, or `from`+`to`, and `compare=1`, in the address. Default `30d`. |
| Which reads get it | every read on the screen that declares `from` and `to` as arguments. A document names no argument. |
| `compare` | `true` offers the switch; the read must declare `compare`. |
| Kept across tabs | yes: `view-tabs` already carries the query. |
| What refresh does | reads the screen's reads again every `every` seconds; stops while the tab is hidden; reads at once on return. Old values stay on screen. |
| Limits | `every` is 15 or more; a document cannot ask for less. Only reads, never a command. |
| Less motion, screen readers | nothing moves; the "updated" line is not announced on each read. |

Four pages follow with `view-range` (clicks, devices, pages, paths), one with `view-refresh` (live).

## For F

1. **The names.** `view-range`, `view-refresh`, or the plan's `range-bar`, `auto-refresh`?
2. **The range as read arguments.** Is "a read that declares `from`, `to` gets them from the address" enough, or
   should a bind say it (`"where": {"from": "address:from"}`)? The first adds no grammar; the second is visible.
3. **`/appointments/all`** is not covered by these two: its ahead/past switch is one screen with one argument, while
   `view-tabs` links screens. Either two screen documents (ahead, past) behind `view-tabs`, which needs no new name,
   or a switch node. I propose the two documents.

## Built (F's yes to the names, 5407835b4)

`view-range` is a view node. `bazdid.pages`, `.clicks` and `.devices` declare `from` and `to`; their pages are one
line each over the screen document (`routes/bazdid/reports.ts` holds the reads and their parts). A document that
writes `from` or `to` in a bind is refused (`server/tests/screens.rs`). No file of `server/src/bazdid` is touched.

`bazdid.live` follows the same way: no `view-refresh` name; the shared host (`ReportScreen.svelte`) reads the
document's `follow`, asks every 15 s (the same after an error) and not while a confirmation is open. The test that
tied a follow document to a timer in its route now ties it to the host (`screens.test.ts`). The devices document's
`xl` gap is `l`.

Left by hand: `paths`. Two documents one under the other would lose its order (entry pages, flows, exit pages), as
the two reads interleave; and `bazdid.paths` is not yet a named read.

Raised, accepted by 5: Dashboard shell 5,834 -> 5,898.
