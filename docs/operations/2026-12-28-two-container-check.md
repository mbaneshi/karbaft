# The check in two containers: ready, NOT run (2026-12-28)

State: **0 runs, no measured time.** The second container is a second cloud session, and
starting one waits for the founder's go. Session 5 puts the question.

A correction: earlier reports said a person must start each session. This session does have a
tool that can create another cloud session (`create_session`). It was not used or tried. So the
open point is permission, not that it is known to be impossible.

## The halves (all 21 parts, none twice)

| Container | Parts | Calculated |
|---|---|---|
| A | web, tests-a-d, tests-e-o, tests-p-z, tests-unit, tests-doc, without-leads, module-list, cad, cad-module | about 23 min |
| B | fmt, binary, release, mcp, all-features, clippy, clippy-mcp, clippy-without-leads, clippy-cad, browser-site, browser-dashboard | about 23 min |

## Commands, the same in both, with its own PARTS

B needs Docker running first (`dockerd`). `TREE` is the ref to test, `W` an empty folder.

```bash
git fetch origin dev claude/trusting-cray-sgnwz2 "$TREE:refs/heads/to-check"
git worktree add "$W/scripts-from" origin/claude/trusting-cray-sgnwz2
git worktree add "$W/tree" to-check
mkdir -p "$W/.cargo" && cp "$W/tree/.github/ci-cargo.toml" "$W/.cargo/config.toml"
export BROWSER=1 CI_TEST_PROGRAMS=4 MIN_FREE_GB=10 MAC_CHECK_SWEEP=1 CARGO_TARGET_DIR=$W/target MAC_CHECK_RESULTS=$W/results
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_PROFILE_DEV_STRIP=symbols CARGO_PROFILE_TEST_STRIP=symbols
cd "$W/tree" && time bash "$W/scripts-from/scripts/mac-check" --only "$PARTS"
```

Each session commits its `results` folder to its own branch. Then, in a checkout of the tested tree:

```bash
bash "$W/scripts-from/scripts/check-verdict" "$W/results" "$W/results-of-the-other"
```

The scripts include session 4's repair 4d192a8fc (a cargo that is ending is waited for). Both must use the same commit of them, or check-verdict refuses. Tried so far: `mac-check --only fmt`
on tree 5cf153af (3 s, pass), after which check-verdict gave FAIL and counted the 20 missing parts.
The fetch from GitHub and passing results between two sessions have not been tried.
