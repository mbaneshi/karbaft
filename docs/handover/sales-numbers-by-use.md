# The sales numbers page: run by use, old against new

31 December 2026, by m1. New: `claude/dashboard-sales-numbers` `147a9f0f8`. Old: `dev` `f47975323`.

**Verdict: every number is the same, and it can go in once finding 1 is accepted and finding 2 is repaired (one sentence in three languages).**

Two real servers (release build, each with its own dashboard, own folder, own target), one browser, the same made-up data. The whole text
of the page was compared, not a list of numbers. The browser stood in Tokyo time, so that nothing could lean on its zone.

The two programs' SHA-256 were not written down and the programs are deleted. That they were two: the old page asked the server 61 times at
3,000 deals and the new one 12 times, by `GET /v1/reads/...`, which the old program does not have.

## Findings

1. **After the subscription has ended the page now shows more.** Before: payments, money collected and the conversion between stages said
   "unknown", because their two commands are refused then (409); the deals' numbers were shown. Now all of it is shown.
   It fits the rule that the owner still reads their rows after the end, but it is not in the branch's list of changes. A yes is needed.
2. **The last sentence is no longer true.** The page still says the numbers are worked out in the browser and suit a few hundred
   opportunities (`numbersLimit`, Persian, English, Portuguese).
3. **For whoever joins:** the branch stands on `ecb8cdad3`. `module/registry.rs` there has not yet train B's weak gate (`f34ba46ea`);
   a join must keep dev's lines.
4. **Later, not now:** each of the two reads counts everything and gives a part, so a page counts twice. The activity read needs no
   payments and no stage changes. 0.4 s each at 3,000 deals.

## Differs as announced

- Without the right on activities: no daily table of zeros, "unknown" in the weekly table. The deals' numbers are the same.
- With the right on activities alone: the activities are shown; before, the whole page was an error.

## The same, letter for letter

| Tried | Data |
|---|---|
| 0, 3 and 3,000 deals, as owner and as a person with both rights | at 3,000: 6,777 activities, 951 payments (some voided), 14,432 stage changes |
| The last seconds of 1405 and the first of 1406 in Tehran; the turn to 1 Bahman | 300 deals each, from here on |
| Just before and after midnight in Lisbon; a new day in UTC but not yet in Los Angeles; Saturday beginning in Tehran | half of all moments lie within a minute of a midnight |
| The module off; a person with neither right | the same sentence, the same refusal |

In every set: deals without a stage or with an old one, won without an amount, with `null` and with 0, without a day or with one that is
none, lost without a reason and with equal counts of reasons, deleted businesses, payments without a business or of a deleted deal.

The page has no choice of a time range: 14 days and 8 weeks are all there is.

## Speed at 3,000 deals

| | Old | New |
|---|---|---|
| Until the last table stands, owner, median of 5 | 2.5 s | 1.1 s |
| Calls to the server | 61 | 12 |
| Received from the server | 3.9 MB | 0.5 MB (nearly all of it the frame) |

At 300 deals 0.6 -> 0.5 s. The two reads by themselves: 0.42 and 0.41 s. Asked wrongly: a filter 422, another name 404, signed out 401.

## Not tried

The phone's width and dark mode (the branch compared pictures) · English and Portuguese pages · a person who is the assistant ·
the whole test.

## Again

`sales-numbers-by-use/`: `run.cjs` (needs Playwright), `seed.py` (the data), `shift.c` (moves one process's clock). Set `BYUSE` to a folder
with `target-old/release/karb`, `target-new/release/karb` and `sales/` holding `seed.py` and `shift.so`
(`gcc -shared -fPIC -o shift.so shift.c`), then `node run.cjs`, or `node run.cjs "3000"` for one case.
