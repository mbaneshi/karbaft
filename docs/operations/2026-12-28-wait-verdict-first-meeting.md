# wait-verdict on real results: REFUSED (2026-12-28, 01:28 UTC)

Tree 08924f46761075074c267faeef46bf2fba7a303e, commit 1e2118ab0. The whole output, the same with
ci/verdict-gate 4ed7cd272 and 29723957c:

```text
failure
wait-verdict: a release is made from dev, not batch/bundle-5
```

It stops at the branch name and reads no result. Called for a branch other than dev, it can never
say yes, however green the tree is.

## Would shares 1 to 3 count? No

`CHECK_RELEASE=1 check-verdict` (29723957c) on their three cold runs: all 13 parts "ignored, run by
another version of mac-check", then `CHECK FAIL: 21 problem(s)`. They were made with an older mac-check
(c0d721b1; the gate's is dca204db). They also have no Node version, no log and no end mark. Being
from different machines is not the reason. So a new share 4 beside them could not complete a verdict.

## What runs instead

The whole check, one machine, Linux, Node 26.15.1. First with 4ed7cd272, cold, begun
00:49 UTC; straight after it with 29723957c, warm. mac-check changed between these two versions, so each run
counts only for the judge of its own version. (The change is the `boundary` part, which this tree does not have.)

**Not published yet.** The scripts push a new branch `check-results/<tree>/...`. This session may push only to its
own branch and has asked the founder. Until then the results lie in its container and no merger can see them.
