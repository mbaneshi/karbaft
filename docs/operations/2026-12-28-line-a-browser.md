RED: line A (claude/line-a-look 2e45b8764): browser-site 155 green, 3 failed, 14 did not run. No reference picture is among the failures; the dashboard suite is still running.

| Test | |
|---|---|
| `e2e-site/looks.spec.ts:66` | all looks on karbaft |
| `e2e-site/scales.spec.ts:90` | extreme scales (comfortable) |
| `e2e-site/scales.spec.ts:90` | extreme scales (compact) |

**One cause.** `looks` and `scales` take every block that `/v1/modules` names and make a page of them. The new `badge` stands in that list with its examples, but
storing it is refused: `/data/doc/sections/31/blocks/0/type: style.not_yet`. So the page is never made. (`catalogue` is green because it leaves the group `layout` out.)

- 14 tests did not run: two more of `looks`, two more of `scales`, and `header-stay`, which waits for all others. **The pictures of `looks` and `header-stay` were not
  compared**, neither green nor different. They run separately after the suites, with `badge` left out of the page in a throwaway copy of the two tests.
- Two ways out, for line A's owner: the served list doesn't name a block nobody may store yet, or the two tests leave it out by name or store the page themselves (`makeStoredPage`).
  Leaving out the whole group `layout` is no way out: it takes other blocks off the page too. The first way also matters outside the tests: whoever reads `/v1/modules`
  is offered a block that is then refused.
- Nothing was repaired, no picture updated.
