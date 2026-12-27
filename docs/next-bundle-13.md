# What is ready for the next bundle

00:55 Tehran, 28 December. Base: bundle 4, `df675dcc8` (#1404, not merged yet; `dev` is `b812767b8`). Session 5 names the bundle; this is a list.

All four merge cleanly on the base, one after the other in this order. Joined tree `61dd27fd`; the checks below ran on `441ae70e`, which
differs from it by one line of FOUNDER_DECISIONS.md.

| Piece | Head | Changes | By its author | By session 13, on the joined tree | Missing |
|---|---|---|---|---|---|
| #1405 (founder's delegation, FD-70 and FD-71) | fdcb06f30 | 1 text file | – | – | nothing; the head moved at night, its short CI is for an earlier head |
| #1406 (list of what sessions left for each other) | de6d56808 | 2 files, script and its test | – | its test passes | its own CI still waits for `web` |
| `local/module-ties` (dashboard code stops naming modules) | d08ff8c65 | 26 files, dashboard only | vitest 1,832; svelte-check 0; browser suite 1,038 on ed49312ce only | vitest 1,834 passed, svelte-check clean | browser suite on the second commit; the bundle's CI would run it |
| `refactor/event-golden-and-names` (stored names and waiting approvals survive) | 9a7cff317 | 6 files, tests and one CI line, no source | names list ran; the last note on the rows is "written, not yet run" | event log, waiting changeset and key proposal, names list (features mcp, charges, content, channels): all passed | history holds 12 "trial join" commits: join the diff, not the history |

Clippy `--workspace --all-targets -D warnings` with default features passes on the joined tree. **Not run by me:** the whole server suite, the other feature sets, browser suites.

Not ready: `refactor/page-builder-ties` is not on GitHub.

Later, and only together: `claude/home-keeps-everything` bb00654ee with `claude/rehearsal` 1fe73994f. The second says a rebuild from a home
fails when the first is there alone. The first writes new files into a site's home, so it needs session 5's word as a stored shape.

## 02:01: the joined tree was red

"CI throughput" ran the bundle's tree 5cf153af whole (de9af30eb): one test red, `switches` in `karb-module-appointments`, from `local/module-ties`
(`switches.rs:149`, a path). My own checks of the joined tree had not run the modules' tests, so they could not see it. "Merges cleanly and my
checks pass" is no word for the whole. Session 2 repairs, session 1 waits, session 5 makes the new tree. The tree `61dd27fd` above is no longer the one to compare with.
