RED: line A (claude/line-a-look 2e45b8764): browser-site 155 green, 3 failed, 14 did not run. No reference picture is among the failures; the dashboard suite is still running.

| Test | |
|---|---|
| `e2e-site/looks.spec.ts:66` | all looks on karbaft |
| `e2e-site/scales.spec.ts:90` | extreme scales (comfortable) |
| `e2e-site/scales.spec.ts:90` | extreme scales (compact) |

**One cause.** These tests take every block that `/v1/modules` names and make a page of them. The new `badge` stands in that list with its examples, but
storing it is refused: `/data/doc/sections/31/blocks/0/type: style.not_yet`. So the page is never made.

- 14 further tests of the same files wait behind it and did not run: **the pictures `look-…` and those of `scales` were not compared**, neither green nor different.
- Two ways out, for line A's owner: the served list doesn't name a block nobody may store yet, or the tests store their page as `badge.spec.ts` does (`makeStoredPage`).
  The first also matters outside the tests: whoever reads `/v1/modules` is offered a block that is then refused.
- Nothing was repaired, no picture updated.
