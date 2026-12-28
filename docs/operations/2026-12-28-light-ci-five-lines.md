# The heavy tests leave GitHub: five lines before `ci.yml` is touched (2026-12-28)

For `5`. The founder said yes on 28 December, in this order: the six-session trial ends once, whole and green; one real merge with `ci-merge` is done correctly; then this is merged. Until then it stays ready. If the cloud test fails later, it is turned back within the same hour.

1. **What changes:** `web`, `rust`, `dashboard-e2e` and `site-e2e` keep their text and get one more condition: they run only when somebody starts the workflow by hand (`workflow_dispatch`). `mac-check --drift` still reads them.
2. **What stays automatic:** `changes`, `boundary`, `deploy` and the collecting job, on a pull request and on `dev`. The collecting job's name becomes "check (light checks only)", and its first line says where the whole test is (`check-results/<tree>`).
3. **What decides a merge:** `scripts/ci-merge` alone: the whole green result for exactly that tree, plus `deploy` and `boundary` of that commit. A release: `scripts/wait-verdict`. A green colour on GitHub decides nothing.
4. **A change to the check itself** is still never taken on a verdict. It needs the full run, started by hand on that branch; `ci-merge` will then look for that run too. This change gets one last ordinary run, and `7` reads its diff.
5. **The way back:** one commit taken back gives today's behaviour. What gets worse: nobody is told by GitHub when somebody merges past `ci-merge` (the job `record`, a warning, can come with it).

## The way back

- **Who notices:** session 1, because nobody else merges; `5` in its hourly brief as the second pair of eyes.
- **The sign:** a tree that should be merged has no whole verdict 60 minutes after its first start mark (`scripts/ci-verdict` says "no passing result" or "did not end"), and giving the missing parts to another machine did not help. A red test is not this sign: that is the test working.
- **At once, without any merge:** `gh api -X POST repos/{owner}/{repo}/actions/workflows/ci.yml/dispatches -f ref=<branch>` runs the whole set on GitHub as before. Works from the moment the change is in `dev`.
- **Turning back:** `git revert` of the one commit "ci: the heavy jobs run only when started by hand". Tried on 28 December: `ci.yml` is `dev`'s again, byte for byte, ten test sets green, `mac-check --drift` clean.
- **Not settled:** an ordinary full run took 45 to 100 minutes on most of today's pull requests, so a revert that waits for one misses the hour. Proposal: the revert is merged on green light jobs, because it touches only the check and no product code; the old `ci.yml` then runs the whole set on `dev` by itself, and nothing is released before that run is green.

## Before it is merged

The release script on session 1's machine must ask `scripts/wait-verdict` (`WAITCI=`). If it goes on asking whether the `ci` run of `dev` is green, it would release on light checks alone.

## Already done, on this branch

- `ci-merge` and `ci-jobs` use REST only. `scripts/test-ci-merge` refuses any other call. Rehearsed read-only on #1487 (v0.18.49): it read the pull request and its jobs.
- Versions tested at the same time: N+1 stands on the head of N. It is refused before N is in `dev`, and goes back with a red N. After N is merged and `dev` is taken into N+1, the tree is the same and its results count. If anything else entered `dev` in between, they do not. Three faults planted in the script were each caught (4, 19 and 5 tests red).
- The merge itself was never tried with REST on the real repository, only on a stand-in. Session 1's next merge is the first.

## One thing for the queue now

#1488 (sample names in ten documents) entered `dev` at 21:53, after 4d456c5bd. A document changes the tree too. So v0.18.49 has to take `dev` in **before** its next whole run, and nothing, documents included, may enter `dev` between that run and its merge.
