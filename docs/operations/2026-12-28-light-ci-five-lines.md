# The heavy tests leave GitHub (2026-12-28)

The founder said yes on 28 December, in this order: the six-session run ends once, whole and green; one real merge with `ci-merge` is done correctly; then this is merged. If the cloud test fails later, it is turned back within the same hour: the rule turns back at once; a full result still takes 45 to 100 minutes plus the queue.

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

## The rehearsal of the way back (2026-12-29, 00:10 Tehran)

By the revert, on a cloud machine, on a throwaway checkout of this branch on top of `dev` 74aa320a2, with a clock: checkout 1 s, `git revert` of the one commit 1 s without a conflict, `ci.yml` then byte for byte `dev`'s of today, ten test sets green and `--drift` clean in 42 s. **So the revert is ready within a minute.** Not rehearsed: opening its pull request and merging it. That one changes the check itself, so it needs a full run on GitHub: 45 to 100 minutes and the runner's queue. That is why the switch comes first in an emergency.

The switch was not rehearsed, because only the founder sets it. What it does: with `CI_HEAVY` = `true` every run that begins after it has the heavy jobs again; runs that ended before are not repeated, so a waiting pull request needs a new push (whether "Re-run all jobs" reads the new value is not tried). The condition is tested by `scripts/test-ci-light.sh`, on the text of `ci.yml`, not on GitHub.

## Known, and left as it is

`ci-merge`, `wait-verdict` and `check-queue` ask GitHub for the latest run of a commit. When a pull request is closed and opened again, that run can be one that says nothing. The way out is "Re-run all jobs" by hand.

## Before it is merged

- **For session 1, the release script on the Mac.** One thing changes: what it asks before it releases. Today `waitci.sh` waits for the `ci` run of `dev` to be green; after this change that run is light and green although no code was tested. In its place: `WAITCI=<checkout of dev>/scripts/wait-verdict`, called the same way (branch, commit; prints `success` and ends 0, else `failure` and 1). It is green only with the whole verdict for that tree, or a full run on GitHub, and with `deploy` and `boundary` green. Until this is in, nothing is released from a `dev` that has this change. It can be set today: tried on `dev` 74aa320a2 (v0.18.50), which does not have this change, it says `success`. It is `1`'s script and `1`'s decision.
- One full run of every job on this branch's final head, with `dev`'s tip in it, because the check itself changes. The founder sets `CI_HEAVY` = `true`; `dev`'s `ci.yml` does not read it, so it moves this pull request only; then it is marked ready, which starts the run with `deploy`. While it runs nothing is merged into `dev`. Afterwards `CI_HEAVY` is deleted, before the merge.
- `7` has read the scripts and `ci.yml` as they are here (29 December, 0e85afebe).

## Until `dev` has the gate

`scripts/ci-merge --judge <commit>` names the reviewed judge. It is refused as soon as `dev` has `scripts/ci-gate.sh`, and when the judge is in the history of the commit to merge. The merge itself is `gh pr merge --merge --match-head-commit`; everything else is read over REST.
