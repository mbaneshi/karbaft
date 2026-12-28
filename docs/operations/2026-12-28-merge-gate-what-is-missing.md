# The merge gate (ci/verdict-gate, 19036e764): what is missing before it may enter dev (2026-12-28)

Nothing was switched on and nothing of it was changed. **In short: the scripts are ready and proven on real releases; `ci.yml` has to be joined by hand,
one line of the guard is missing, and two yeses are the founder's.**

## Proven

- Tried in a throwaway folder on dev 302c6c80e: the only file in conflict is `.github/workflows/ci.yml`, in five places. In all five both sides only added
  something; keeping both gives a valid file. `check` keeps dev's `boundary` in its needs.
- On that join `mac-check --drift` says "no drift", and ten test sets are green: wait-verdict, ci-gate, check-verdict (40 cases), ci-verdict,
  ci-merge, mac-check, ci-closed, ci-features, ci-legs, ci-scope. shellcheck and actionlint are not on this machine and did not run.
- Used on five real releases today (v0.18.36 to 40). The judge refused rightly: a wrong Node, a run without an end, a branch without dev's tip.
- A check shared by three machines passed for the first time on v0.18.39 and v0.18.40.

## Missing, in order

| | What | Who |
|---|---|---|
| 1 | Join today's dev into the branch, keep both sides in `ci.yml`, `--drift` again | 4 |
| 2 | `scripts/ci-gate.sh`: its list of check files lacks `scripts/wait-verdict` and `scripts/test-wait-verdict`. A change to them would go through the gate they are part of | 4 |
| 3 | `mac-check` refuses at the start when Node is not the version of `ci.yml`. Today two machines worked 25 minutes for nothing | 4 |
| 4 | A green ordinary run on GitHub for the join, because it changes `ci.yml` | 4, then 1 |
| 5 | **The founder's yes to the entry**, the switch `CI_MAC_GATE` staying off | the founder |
| 6 | **The founder's separate yes to the switch** | the founder |

`ci/every-test-runs` (455ef2515) also edits `ci.yml`: one of the two goes first, the other is joined again.

## To know before the switch

- **A result can be forged.** Whoever may push can write a green record. The gate protects against mistakes, not against intent.
- The new job `record` costs one GitHub minute for each push to dev.
- `ci-merge` needs GraphQL, which cloud sessions don't have: the last step stays with session 1.
- A machine that may not write to `check-results` can't share a check (session 15 today).
- An idle cloud machine is restarted and loses docker; under 10 GB free `mac-check` stops. Both are said in the run, neither looks like a pass.
- Page pictures are blind on long pages (`pictures-v0.18.42/README.md`). A green browser suite means less than it seems there.
