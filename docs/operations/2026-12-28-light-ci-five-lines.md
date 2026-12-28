# The heavy tests leave GitHub (2026-12-28)

The founder said yes on 28 December, in this order: the six-session run ends once, whole and green; one real merge with `ci-merge` is done correctly; then this is merged. If the cloud test fails later, it is turned back within the same hour.

1. **What changes:** `web`, `rust`, `dashboard-e2e` and `site-e2e` keep their text and get one condition: they run when somebody starts the workflow by hand, or while the repository variable `CI_HEAVY` is `true`. `mac-check --drift` still reads them.
2. **What stays automatic:** `changes`, `boundary`, `deploy` and the collecting job, now called "check (light checks only)". New: `record`, a warning on `dev` when something was merged past `ci-merge`.
3. **What decides a merge:** `scripts/ci-merge`: the whole green result for exactly that tree, `deploy` and `boundary` of that commit, and one share run again (below). In place of the result: a green full run on GitHub of exactly that commit. A release: `scripts/wait-verdict`, by the same two proofs.
4. **A change to the check itself** is never taken on a verdict, only on a full run. A line taken from the list in `scripts/boundary-check` counts as one; a line added does not.
5. **The second look:** when every part of a tree has a green result, `scripts/ci-draw` draws one of the six shares from the hash of those results. Each part is run again from a fresh checkout by a machine that did not run that part; the counts must be the same; the merge waits. It cannot prove that the checkout was fresh or that a session is who its name says.

## The way back

- **Who notices:** session 1, because nobody else merges; `5` in its hourly brief as the second pair of eyes.
- **The sign:** a tree that should be merged has no whole verdict 60 minutes after its first start mark ("no passing result", "did not end"), and giving the missing parts to another machine did not help. A red test is not this sign.
- **The switch, the founder's own:** repository variable `CI_HEAVY` = `true` (GitHub: Settings, Secrets and variables, Actions, Variables). No merge is needed. From then on every new run is the full set, and `ci-merge` and `wait-verdict` take it. Deleting the variable goes back to the cloud. No session sets it.
- **One run only, also the founder's button:** Actions, `ci`, "Run workflow", choose the branch. The sessions on the Mac may not start a workflow.
- **The honest limit:** the rule turns back at once. A full result still takes its 45 to 100 minutes plus the runner's queue.
- **For good:** `git revert` of the one commit "ci: the heavy jobs run only by hand or by the switch".

## Before it is merged

- The release script on session 1's machine must be told to ask `wait-verdict`: `WAITCI=<checkout>/scripts/wait-verdict`. If it goes on asking whether the `ci` run of `dev` is green, it would release on light checks alone.
- One rehearsal of the way back with a clock.
- This change's own pull request runs light, by its own `ci.yml`. Proof for this one merge: a full run started by hand on its branch if GitHub takes the start before `dev` has the trigger (not tried). Otherwise with `CI_HEAVY` on for this one pull request: that works before the merge, because the pull request's own `ci.yml` reads the variable, and it is not less than today's rule.

## Until `dev` has the gate

`scripts/ci-merge --judge <commit>` names the reviewed judge. It is refused as soon as `dev` has `scripts/ci-gate.sh`, and when the judge is in the history of the commit to merge. The merge itself is `gh pr merge --merge --match-head-commit`; everything else is read over REST.
