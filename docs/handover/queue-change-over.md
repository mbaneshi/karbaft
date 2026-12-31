# Changing the queue over to `claude/queue-same-tree`

Do this only on 5's word, after F2 has read it, after #1630 is in `dev`, in a gap with **no tree half done**.
`mac-check` changes, so its mark does (`0741d20b` now, `47182371` after), and a result of the other mark counts for nothing.
So all change in the same gap: the six machines **and whoever merges** (`ci-merge` judges by the `mac-check` in its own checkout).

## The lines

`Q` is the checkout the machine's loop runs `scripts/check-queue` from (the folder the loop `cd`s into).

Stop first, if the loop runs `check-queue` without `--once`: kill the process of that script only, and let its piece end.
A loop that calls `check-queue --once` needs no stop; change over between two pieces.

    git -C "$Q" rev-parse HEAD        # note it: the way back
    git -C "$Q" fetch -q origin claude/queue-same-tree && git -C "$Q" checkout -q --detach 4ca4256ed

Back:

    git -C "$Q" checkout -q --detach <the noted commit>

It took when both say so:

    git -C "$Q" rev-parse --short=9 HEAD                          # 4ca4256ed
    git -C "$Q" hash-object scripts/mac-check | cut -c1-8         # 47182371

and the next result the machine publishes has a `checker=` line beginning `47182371`.
`git --version` has to be 2.38 or later; with an older one the machine works as before and drops the stacked heads.

## Who changes what

| Machine | Who |
|---|---|
| `steward-worker-3` | worker 3 (I can; `Q=/home/user/queue-new`, now at `d6a3615b0`, a `--once` loop) |
| `steward-worker-2`, `shop`, `export`, `ci-throughput`, `mbaneshi-karbaft` | each one's own session or owner; I cannot reach their disks |
| the merger (session 1) | session 1, the checkout it runs `ci-merge` from |

## Also comes with it

The branch stands on CI's `claude/trusting-cray-sgnwz2`, so a machine on `d6a3615b0` also gets CI's later changes to
`check-share`, `boundary-rises` and their tests, not only this repair.

## Not tried yet

The change-over has not been run on any machine. It is tried on `steward-worker-3` first, when 5 says so.
