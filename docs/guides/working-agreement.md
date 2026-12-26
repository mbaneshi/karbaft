# Working agreement: how the founder and the agents ship

**Status:** approved 2026-12-15 (FD-50). Proposed 2026-12-14 (PR #296).

## Why

On 2026-12-14 the work moved fast, but the way it moved cost too much:

| What happened | Root cause |
|---|---|
| The landing form was live and "worked", yet no alert ever left the site (SMS worker never started) | "Done" meant merged, not checked end to end on the live site |
| v0.16.1 went up without the leads module; a second session's v0.17.0 overwrote staged files; a release stopped on another session's uncommitted edits | Two sessions acted on the same server and the same checkout |
| PRs went out of date again and again, ~20 min of CI each time | Strict branch protection + slow CI + merging one PR at a time |
| The founder ran ~30 server commands and many merges, labels and checks | The founder is in the loop for every step |
| "What's next?" and "are you sure?" had to be asked several times | No single place shows the current state |

## The agreement

1. **One status page.** A pinned GitHub issue, *Now*, kept current by the agent that ships: what is live (version, features), what is in flight (PR, owner, next step), and **the founder's queue**. Chat answers point to it instead of rebuilding the picture. *(Since 2026-12-26, FD-68: it is `NOW.md` on the branch `supervisor`, printed by `.claude/skills/takeover/supervisor now`, because sessions may not edit issues.)*

2. **One lane per session.** Exactly one session owns releases and production (staging, upgrades, server checks); it is named on the *Now* issue. Other sessions open PRs and nothing more: they never stage a release, never edit the main checkout, never remove a worktree they did not create. Each session works in its own worktree; the main checkout stays clean.

3. **Done = verified on the live site.** After every upgrade a smoke check runs on the server: health and version, the key public pages, and **one test request through the real form, confirmed in the outbox as sent**. A release is not "done" until that passes. `karb status` warns when requests arrive but no alert target is set.

4. **One command per upgrade.** `sudo karbaft-ops upgrade <version>` does the site, the hub and the smoke check together and prints one verdict. The release script stages for it and refuses a feature set that differs from production's.

5. **One founder queue a day.** The agent collects everything only the founder can do (server commands, decisions) into one message on the *Now* issue, ordered and with exact commands, instead of interrupting all day. Urgent production issues are the only exception.

6. **A second session is the approval.** A kernel change is run by a session that did not write it, and the PR says who, at which commit, what was run and what was found; the agent then merges it the moment CI is green (FD-63, 2026-12-23; before that the founder's `core-change` label). Batches of PRs go through one batch PR (merge commit) so CI runs once.

7. **CI fast enough not to matter.** Parallel CI jobs (#252) stay; docs-only PRs skip the code checks. Target: a code PR green in ≤ 10 minutes.

## What stays as it is

- Every production change still needs the founder's go (FD-34, ADR 0024): the agent prepares, the founder runs or approves. The exceptions are exactly the ones FD-50 delegates: merging a kernel PR a second session has run once CI is green (FD-63), `karbaft-ops upgrade` on karbaft.ir, and the three `karb-host-ops` verbs on arvan-box (`deploy/README.md`).
- Public promises (legal text, prices) still get one founder read.
- Strategic work still goes design → plan → build; tactical work goes issue → PR.

## To build, once approved

- The *Now* issue and its upkeep (no code).
- The smoke check and `karbaft-ops upgrade` (ops scripts; the wrapper change needs the founder's install, as today). `karbaft-ops upgrade` and `karb-host-ops` are built in the FD-50 PR; the end-to-end form check of point 3 is still to build.
- The `karb status` alert-target warning (#6 on the task list).
- Agent instructions updated (`.claude/CLAUDE.md`) with points 2, 5 and 6.
