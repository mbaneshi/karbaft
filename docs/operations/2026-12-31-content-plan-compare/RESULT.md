# The row Content plan, `c5b661c3f` against `dev` `ceca9c04f` (v0.18.54)

**Same, but for the two agreed differences.**

Made-up data only. The messenger is a fake server on 127.0.0.1; the config's token is the word `fake`. Builds: `mcp` with `content`, and `mcp` without it.

| Run | Exit code | Count |
|---|---|---|
| `contentplan.py run`, old | 0 | 351 observations, 0 stopped |
| `contentplan.py run`, new | 0 | 351 observations, 0 stopped |
| `contentplan.py diff old new` | 1 | 8 differ |

## The 8 differences

- **Agreed, 6:** with content off, and after the subscription's end, `/v1/commands` lacks the four plan commands (2; the other commands are byte-equal and in the same order); after the end the four answer `subscription.ended` (409) where they said `module.disabled` (404) (4).
- **Timing, 2:** the website's publication records are written by a subscription that runs on its own. Where they fall among the send's rows and events differs between runs: three repeats of each program gave both results, and the events are the same set.

## What was asked

| | Result |
|---|---|
| 1. The four commands: answers, refusals, events; site language fa, en, pt, each asked in the three; either side of midnight in Lisbon, Kiritimati, Pago Pago, Kathmandu and Tehran | same, to the byte after ids and times of day |
| 2. One send; two due at once; ok, chat not found, 400, 401, 403, 429, 500, a body that is not JSON, no message id, a cut line, 8 s late, never | same: one call each; refused or unclear as before; a second call only when asked with `again` |
| Killed between the call and finish | same: not sent again; `sending`, then `unclear` after two minutes; the waiting one goes |
| Killed between claim and call (the row written as claim leaves it) | same: no call, then `unclear` |
| 30 kills at chosen and random moments | both: 30 sent, one call each |
| Content off with a send waiting, then on; a post unpublished while waiting; no bot | same |
| 3. Content off, and the subscription's end | the two agreed differences, nothing else |
| 5. A plan made by v0.18.54, used here, back, and here again | same as staying on v0.18.54 |
| A build without content, fresh and on a database with a plan and a waiting send, then content again | same |

## 4. Five idle minutes, content on, a bot configured

| | Old | New |
|---|---|---|
| CPU | 0.67 s | 0.67 s |
| SQL statements | 1,114 | 1,122 |
| of them the sending loop's | 60 + 60 | 60 + 60 |

The 8 extra statements are one more tick of jobs within the window.

## Limits

- The clock was set with libfaketime for the plan, zone, door and subscription runs.
- The gap between claim and call is too short to hit from outside; it was made in the database.

Handover: docs/operations/2026-12-31-content-plan-compare/RESULT.md | for: 5, contract-crate, F | run: python3 contentplan.py diff old-ceca9c04f.json new.json
