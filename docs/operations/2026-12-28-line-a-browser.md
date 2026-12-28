RED: line A (claude/line-a-look 2e45b8764) in browser-site, one cause; **browser-dashboard is GREEN (401 s)**. No existing reference picture differs beyond the tolerance.

| Test | |
|---|---|
| `e2e-site/looks.spec.ts:66` | all looks on karbaft |
| `e2e-site/scales.spec.ts:90` | extreme scales (comfortable) |
| `e2e-site/scales.spec.ts:90` | extreme scales (compact) |

**One cause.** `looks` and `scales` take every block that `/v1/modules` names and make a page of them. The new `badge` stands in that list with its examples, but
storing it is refused: `/data/doc/sections/31/blocks/0/type: style.not_yet`. So the page is never made. (`catalogue` is green because it leaves the group `layout` out.)

- 14 tests did not run: two more of `looks`, two more of `scales`, and `header-stay`, which waits for all others. **The pictures of `looks` and `header-stay` were not
  compared**, neither green nor different. Run separately since, before session 5's word that it isn't needed, with `badge` left out in a throwaway copy
  of the two tests: all 17 green, their pictures compared. So the badge is the only cause. This does not make 2e45b8764 green.
- Two ways out, for line A's owner: the served list doesn't name a block nobody may store yet, or the two tests leave it out by name or store the page themselves (`makeStoredPage`).
  Leaving out the whole group `layout` is no way out: it takes other blocks off the page too. The first way also matters outside the tests: whoever reads `/v1/modules`
  is offered a block that is then refused.
- Nothing was repaired, no picture updated.
- Stopped on this head. On the new head both suites run again, `looks` and `header-stay` included, and every page of the site is compared with `dev` pixel by pixel
  besides, because the tolerance doesn't see small shifts on long pages.
- A slip of mine: a red browser-site leaves `web/dashboard/test-results-site/.last-run.json` changed (the file is in git), and `mac-check` then refuses the next part on
  the same folder. The dashboard suite therefore started only at the second try.

Already done, both asked for again at 08:25 UTC: the inbox table at 25/30/45 (`pictures-v0.18.42/README.md`, part 5) and #1422 with #1423 on dev 67052936f, both green
(`2026-12-28-second-runs-1422-1423.md`).
