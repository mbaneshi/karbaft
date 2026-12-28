# The heavy tests leave GitHub: five lines before `ci.yml` is touched (2026-12-28)

For `5`. Nothing in `ci.yml` is changed yet. My own brief from the founder says "do not modify workflows", so this waits for the founder's own yes.

1. **What changes:** `web`, `rust`, `dashboard-e2e` and `site-e2e` keep their text and get one more condition: they run only when somebody starts the workflow by hand (`workflow_dispatch`). `mac-check --drift` still reads them.
2. **What stays automatic:** `changes`, `boundary`, `deploy` and the collecting job, on a pull request and on `dev`. The collecting job's name becomes "check: light checks only", and its first line says where the whole test is (`check-results/<tree>`).
3. **What decides a merge:** `scripts/ci-merge` alone: the whole green result for exactly that tree, plus `deploy` and `boundary` of that commit. A release: `scripts/wait-verdict`. A green colour on GitHub decides nothing.
4. **A change to the check itself** is still never taken on a verdict. It needs the full run, started by hand on that branch; `ci-merge` will then look for that run too. This change gets one last ordinary run, and `7` reads its diff.
5. **The way back:** one commit taken back gives today's behaviour. What gets worse: nobody is told by GitHub when somebody merges past `ci-merge` (the job `record`, a warning, can come with it).

## Already done, on this branch

- `ci-merge` and `ci-jobs` use REST only. `scripts/test-ci-merge` refuses any other call. Rehearsed read-only on #1487 (v0.18.49): it read the pull request and its jobs.
- Versions tested at the same time: N+1 stands on the head of N. It is refused before N is in `dev`, and goes back with a red N. After N is merged and `dev` is taken into N+1, the tree is the same and its results count. If anything else entered `dev` in between, they do not. Three faults planted in the script were each caught (4, 19 and 5 tests red).
- The merge itself was never tried with REST on the real repository, only on a stand-in. Session 1's next merge is the first.

## One thing for the queue now

#1488 (sample names in ten documents) entered `dev` at 21:53, after 4d456c5bd. A document changes the tree too. So v0.18.49 has to take `dev` in **before** its next whole run, and nothing, documents included, may enter `dev` between that run and its merge.
