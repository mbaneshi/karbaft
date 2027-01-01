# `/sales/numbers`: the figures summed on the server

On paper, no code. For F to read before anything is built. cell-design's half page was not at hand when this was written.

## Today

The page reads every `crm_opportunity` and `crm_activity` row, `crm.payments` and `crm.stage_history`, and sums them in the browser (`routes/sales/numbers/logic.ts`). It says itself that past a few hundred deals it needs a read on the server.

## Which read

One command, `crm.numbers`, no input, permission `crm_opportunity:read`, never an agent's to run alone, like `crm.payments`. It is not a `NamedRead` of `claude/named-reads`: that one gives rows of one record type, and these are sums over four.

Figures that need activities are `null` unless the caller also holds `crm_activity:read` (`ctx.actor.can`), which the page shows as «unknown», as it does now when that read is refused.

## Which fields, and what the server sums itself

The server takes "today" and each instant's day in the time zone of `next_follow_up`, the one the page uses now.

| Field | Content | Server sums |
|---|---|---|
| `days` (14) | `day, calls, messages, replies, demos` | activities by kind and day (`outreach_sent` counts as a message) |
| `weeks` (8) | `week` (its Saturday), the four counts, `won` | the same by week; deals by the week of `won_at` |
| `totals` | `open, with_demo, won, won_value_rial, lost, goal, contacts, replies, reply_rate` | deals by present stage; contacts and reply rate over the 14 days |
| `commercial` | `qualified, conversations?, demos_prepared, demos_presented?, proposals, negotiations, paying, unverified, collected_rial` | the founder's counts; paying = distinct businesses with a payment that is not voided |
| `legacy`, `lost_reasons` | `{stage, count}`, `{reason, count}` | grouping; reasons most frequent first |
| `at_stage` | `{stage: count}` | deals by present stage |
| `since`, `conversion` | date; `{from, to, entered, moved}` for five steps | recorded stage changes only, nothing inferred from the present stage |
| `sources` | `{source, deals, paying}` | deals and paying businesses by source |

The browser keeps the words, Persian digits, Jalali dates, toman, the percent sign, and the order of stages on screen.

## Bytes won

- `logic.ts`, which would go: 4,049 B minified, **1,737 B gzip** alone (vite's transform and minify).
- The page's four reads become one; a few hundred bytes of glue at most.
- Expect about 1,500 B for this page, not measured on a built page. The earlier 3,830 B is gzip of source and ranks pages; it is not what a visitor saves.
- Other pages: nothing, unless they call the same command.

## What the work costs and keeps

- One command with server tests taken from `numbers.test.ts`'s cases; the page; its browser fixture and 4 pictures of the screen if any pixel moves.
- Same answers required, two places to watch: the week starting Saturday (kept, also for a site that is not Iranian), and the tie order of equal lost reasons, sorted today with the Persian collation.
- Only counts leave the server: the page no longer receives the deal and activity rows.

## To decide

1. A command now, or wait until named reads can sum.
2. The permission rule above.
