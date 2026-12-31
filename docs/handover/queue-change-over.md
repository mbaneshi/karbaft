# Changing the queue over to `claude/queue-same-tree`

**This page is history. The only one that counts is CI throughput's, docs/operations/2026-12-28-six-way-split.md: 65799859f for the machines, mac-check ceb81258.**

## The order

`ci-merge` judges with the `mac-check` of `dev`'s own tip, fetched each time (session 1, 31 December). So results of the
new mark count only once the new `mac-check` is in `dev`, and results of the old mark count for nothing from then on.

1. `claude/holds-on-dev` (from `dev`, only this change) is what gets merged. **`claude/queue-same-tree` is never merged**:
   it stands on CI's branch, which lacks `by-use`, `join-current` and `move-only` that `dev` has.
2. F2 reads that head.
3. It goes in with the repairs of the checks, tested by the unchanged setup, merged in a gap with **no tree half done**.
   A change of `mac-check` or `check-*` is one "of the check itself" (`ci-gate.sh`): the queue machines take no part of
   it, only a full run on GitHub counts.
4. Then the six machines change over, `steward-worker-3` first. They run `claude/queue-same-tree` (the newer queue);
   its `mac-check` is the same file as in `claude/holds-on-dev`, mark `47182371` (`0741d20b` before).

`dev`'s own `check-queue` has no maker runs and no `queue-status`; it gets the same rule, not those.

## Which file from where

The machines run CI's `check-queue` (with `try/*`, drafts and `queue-status`; `dev`'s has none of them). That stays.
Seen for `steward-worker-3` (`d6a3615b0`); that the other five run the same is not checked from here.

| File | Machines take it from | `dev` gets it from | Same file in both? |
|---|---|---|---|
| `mac-check` | `claude/queue-same-tree` | `claude/holds-on-dev` | yes, mark `47182371`; it must be |
| `holds.sh` | `claude/queue-same-tree` | `claude/holds-on-dev` | yes |
| `check-queue` | `claude/queue-same-tree` | `claude/holds-on-dev` | no: CI's newer one, `dev`'s older one, the same rule in both |
| `check-share` | `claude/queue-same-tree` | `claude/holds-on-dev` | no: CI's has more guards; the same `holds` line in both |
| `queue-status` | `claude/queue-same-tree` | not in `dev` | |

## The lines

`Q` is the checkout the machine's loop runs `scripts/check-queue` from (the folder the loop `cd`s into).

Stop first, if the loop runs `check-queue` without `--once`: kill the process of that script only, and let its piece end.
A loop that calls `check-queue --once` needs no stop; change over between two pieces.

    git -C "$Q" rev-parse HEAD        # note it: the way back
    git -C "$Q" fetch -q origin claude/queue-same-tree && git -C "$Q" checkout -q --detach a0a8c3926     # after step 3 only

Back:

    git -C "$Q" checkout -q --detach <the noted commit>

It took when both say so:

    git -C "$Q" rev-parse --short=9 HEAD                          # a0a8c3926
    git -C "$Q" hash-object scripts/mac-check | cut -c1-8         # 47182371

and the next result the machine publishes has a `checker=` line beginning `47182371`.
`git --version` has to be 2.38 or later; with an older one the machine works as before and drops the stacked heads.

## Who changes what

| Machine | Who |
|---|---|
| `steward-worker-3` | worker 3 (I can; `Q=/home/user/queue-new`, now at `d6a3615b0`, a `--once` loop) |
| `steward-worker-2`, `shop`, `export`, `ci-throughput`, `mbaneshi-karbaft` | each one's own session or owner; I cannot reach their disks |
| the merger (session 1) | nothing to switch: `ci-merge` takes `mac-check` from `dev` once the change is in |

## Also comes with it

The branch stands on CI's `claude/trusting-cray-sgnwz2`, so a machine on `d6a3615b0` also gets CI's later changes to
`check-share`, `boundary-rises` and their tests, not only this repair.

## Not tried yet

The change-over has not been run on any machine. It is tried on `steward-worker-3` first, when 5 says so.
