# The next bundle, checked whole in a cloud container (2026-12-28)

**Verdict: RED**, one failing test, on tree `5cf153af858389195c66a942d087a82b1ffd46dc`
(`refs/sv/next-bundle-trial`; dev was b812767b8). 27 December 21:38:02 to 22:20:16 UTC:
**42 min 14 s**, deploy steps not included.

## The failure

`dashboard_engine_defaults_fixture_is_current` in `crates/modules/appointments/tests/switches.rs`.
Commit ed49312c (branch `local/module-ties`) moved `engine-defaults.json` from
`web/dashboard/src/lib/fixtures/` to `web/dashboard/src/routes/appointments/fixtures/`; line 149
of the test still reads the old path. It failed in all six runs of that test file.

With the new path in that one line the file passes (8 of 8) and fmt passes. Only that was
run again, not the whole check. The fix is NOT pushed anywhere: it belongs to that branch.

## Each part

| Part | Seconds | Result |
|---|---|---|
| web (dashboard checks, unit tests, build) | 93 | pass, 1,834 |
| fmt | 2 | pass |
| binary (first build, from nothing) | 277 | pass |
| tests-a-d | 197 | pass, 1,234 |
| tests-e-o | 207 | pass, 1,479 |
| **tests-p-z** | 176 | **FAIL: 1 failed, 1,413 passed** |
| tests-unit | 34 | pass, 605 |
| tests-doc | 7 | pass |
| without-leads | 288 | pass, 1,278 |
| module-list | 76 | pass, 3 |
| release (leads only) | 204 | pass, 1,365 |
| cad | 73 | pass, 49 |
| cad-module | 25 | pass, but this crate has no test: it only compiled |
| mcp, charges, content, channels | 146 | pass, 174 |
| all features (all three files) | 49 | pass, 67 |
| clippy, 4 builds | 132, 31, 58, 31 | pass |
| browser-site (beside clippy) | 279 | pass, 153 |
| browser-dashboard | 394 | pass, 1,038 |

It ran with an older mac-check than b64c59060. The two holes closed there did not apply:
both browser suites ran (counts above) and no tracked file differed after the run.

## The deploy job of ci.yml (21 steps, as an ordinary user, four at a time)

20 pass, **1 NOT RUN**: karb-backup under real systemd (systemd is not process 1 here).

Four of the 20 failed at first because of my set-up, and pass since:
- karbaft-ops and karb-host-ops: I ran as `nobody`, the user they take for a stranger.
- karb-offsite: `zstd` was missing; installed.
- shellcheck: passes with 0.11.0; 0.9.0, 0.10.0 and 0.12.0 report extra findings.
  Which version GitHub's machine has was not looked up. No file in `deploy/` differs from dev.

## Same verdict as the merge machine?

Not known yet: it has not run this tree. If the bundle is repaired first, its tree changes and
the comparison needs a new run here on the repaired tree.

## Several containers (CALCULATED, not measured)

From the parts above, plus about 200 s for the first build in each container. One simulated
container was measured on dev: the whole main Rust group from empty caches, 853 s.

| Containers | About | What limits it |
|---|---|---|
| 1 (measured) | 42 min | |
| 2 | 23 to 25 min | |
| 3 | 16 to 18 min | |
| 4 | 14 to 15 min | the main Rust group |

Cutting the main group in two costs a second first build (about 200 s) and brings its longest
half to roughly 9 min. That pays only from about the fifth container on.
Every cloud session has to be started by a person; starting several is not automatic.

One verdict: `mac-check --only a,b` writes a file per ended part, `check-verdict` joins them.
Tried on this run's real files (tree name rewritten for a throwaway copy): red because of tests-p-z,
and one problem more when the browser-site file was removed. That trial also showed
that it refused cad-module, which has no tests; it now allows that one part to count none. Not yet used with several containers.
