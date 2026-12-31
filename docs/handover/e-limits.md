# E-LIMITS: the assistant's move, the limits and faults that were left

**Verdict: holds.** Train/1 `756475cee` against train/2 `206476e48`.

## The two programs

SHA-256 of the test binary that ran the chat scenarios, built with `--locked`:

- old `b7bd683fbd308d8e59054b4308155dbfe8f43ce4a4bfdcc81a915f8f43efd7a1`
- new `5416c7b959116f08631d959b13c09658c5db4bdafc7e33e4ba7fdf68883bfa37`

## What was tried

Invented data, the tests' fake model, no provider and no key. Ids and times
masked, then answers and table rows compared.

| Limit, reached | What it did, old and new the same |
|---|---|
| money, all roles, per day | 3 model calls, the fourth run over budget, alerts at 50, 80, 100 |
| money, one role, per day | 2 model calls, two runs over budget, the role's alerts at 50, 80, 100 |
| money, one run | no model call, all four runs over budget |
| cap of waiting proposals, set to 1 | one proposal waiting, the next one refused |

These four ran the lead follow-up on a runner the test builds over the booted
site, with the real alert sink. A token limit: the budget settings have none.

The chat scenarios, wide and tight day budget, chat engine switched off and on
(reads, a proposal and its approval, refusals, the cap of model calls, a
caller that goes away, two calls at once, a restart, no money):

- Chat engine switched off: four lines differ, all a sequence number
  (`server.user_switched_off`, `seq`). It also differs between two runs of the
  new program.
- Chat engine switched on, wide: one run had 20 lines in another order (a
  wallet hold's events against a run's creation). A second run of both had no
  difference.

## Faults planted in the new source

- An alert allowed to go twice: caught (the day and role alerts repeated).
- The day's spend stored as zero: caught (no run stopped, no alert).

The old side of the limit runs used a copy of the old server's alert sink, made
for the test. The scenario tests are not committed.

## Again on the whole batch: dev against train/2

**Holds.** Old `dev` `87636e632` (before batch 2), new `train/2` `55924c08f`.
The same scenarios; each side its own checkout and target, the files touched
before the build.

| Program | old | new |
|---|---|---|
| chat scenarios | `a9eeccb6f4a336e11ca1ae4d97e97bb49d065f6d8e850a40731be36579716a8a` | `3b912b6c41c21e33ecbf035018afecfd350ae03453ac06d7d114cbc7f45fac9b` |
| limit runs | `d196a9ac0656144211b46d00552de3e3af14f955ae21049dd1b8f2497bc8a3e9` | `81ea18e8c88af8f3fa86204b4cc9740b523acfc11d9721a751cd9d3657594e18` |

The four limits are reached and answer the same. Engine switched on: no line
differs. Switched off: two lines, the same `seq` number as above. No token
limit was tried: the budget settings have none.

Planted fault on the new side (an alert allowed to go twice, program
`d331fbe3f12b99dd01a44fe28e14ca9fec7fed9cfbf67778b5ff926a17527a1b`): it shows.
