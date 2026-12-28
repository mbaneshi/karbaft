# The merge gate: handover to CI throughput investigation (2026-12-28)

From session 4. You lead release and test from here. Written 07:20 our time.

## What it is

A verdict made from result files that machines wrote for one exact tree, in place of waiting for our own runner.

| Script | Job |
|---|---|
| `scripts/mac-check` | runs the parts; publishes results (`MAC_CHECK_RESULTS`, `MAC_CHECK_PUBLISH=<session>`); `--only a,b` for a share; `--drift` compares with `ci.yml` without running (`--list` does not compare) |
| `scripts/ci-verdict` | judges the published results of HEAD's tree |
| `scripts/ci-merge` | merges one pull request on a verdict; `--would` rehearses |
| `scripts/wait-verdict` | stand-in for the release script's CI wait: `WAITCI=<this checkout>/scripts/wait-verdict` |
| `scripts/ci-gate.sh` | what the repository variable `CI_MAC_GATE` switches |

Judge with the same `mac-check` that ran: results of another version are ignored. Blob `97ceaaed` is `mac-check` at `310b9aafb` and later; `af967060` is `29fb6fd6e`.

## Proven

- The six test sets (`scripts/test-mac-check`, `test-check-verdict`, `test-ci-verdict`, `test-ci-merge`, `test-wait-verdict`, `test-ci-gate.sh`) pass on macOS and on Linux, with stand-in tools.
- The verdict step on real results (tree `6e2138f8a`, run 14860, gate `29fb6fd6e`): pass with all files, refusal with one taken away, refusal with one of another tree. See the top of `scripts/test-check-verdict`.
- `wait-verdict` read real GitHub job results of `dev` `c7f3845da` correctly, including a job skipped on `dev` and found in the pull request's run. The verdict itself was a stand-in in that trial.
- `mac-check --drift` passes on the v0.18.36 train (`38eab3e61`).

## Not proven

- `ci-merge` has never merged a real pull request, and `wait-verdict` has not, to my knowledge, released one.
- `ci-merge` reads the pull request with `gh pr view`, which needs GraphQL: a cloud session cannot run it (HTTP 403, seen there). Run it where GraphQL works, or change it to REST first.
- A verdict put together from shares of several machines has not passed once on real files.
- The `deploy` and `boundary` requirement with the real run of a pull request.

## Before it may enter `dev`

1. The founder's yes. The switch staying off does not replace it.
2. This branch conflicts with `dev` in `.github/workflows/ci.yml` (158 commits behind at 07:16). Its `ci.yml` also predates the `boundary` job's place in `check`'s needs. Redo the workflow part on today's `dev` and run `mac-check --drift` there.
3. A tree that changes `ci.yml` or the check scripts is never taken on a verdict: this change needs a green ordinary run.
4. `ci/every-test-runs` (`455ef2515`) also edits `ci.yml` and adds the job `tools-tests-docker-hub-npm`; only the gate from `310b9aafb` on knows it. It is for its own version of changes to the check.

## Turning the switch

- `CI_MAC_GATE` is a repository variable; only the exact word `true` turns it on. It is the founder's to set, under the repository's Actions variables. Any other value, or no variable, is off.
- On: a pull request with code runs nothing on our own runner; the full run follows on `dev` after the merge, and no release goes without it. A change to the check still runs as before.
- Not needed for the cloud-result release (FD-74, FD-75): `ci-merge` and `wait-verdict` work from a checkout of this branch with the switch off.
