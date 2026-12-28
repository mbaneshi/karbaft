# From the last change to a released build: v0.18.34 and v0.18.35 (measured 2026-12-28)

Times are Tehran, 25 and 26 December. "Work" is a machine or a person doing the step; "waiting" is nothing happening to it.
Sources: **git** commit and tag times; **GH** run, job and pull request times; **notes** session 1's handoff notes.
The first site to run both releases was karbaft.ir. No customer site moved with them.

## v0.18.34 (a one-line fix and its note): 4 h 39

| step | when | work, min | waiting, min | source |
|---|---|---|---|---|
| last commit | 22:17:25 | | | git |
| pull request opened | 22:17:31 | 0 | 0 | GH |
| check, jobs one after another | 22:17 to 01:39 | 178 | 24 (the machine had other runs) | GH |
| merge | 01:40:25 | 0 | 1 | GH |
| full run on dev (web and both browser suites again) | 01:40 to 02:42 | 51 | 11 | GH |
| tag | 02:42:54 | 0 | 0 | git |
| release binaries built and staged | to 02:52 | about 9 | | notes |
| backup, commands handed over, founder installs | to about 02:56 | 1 | 3 (his password) | notes |
| **total** | | **about 239** | **about 39** | |

## v0.18.35: 3 h 39 from the last change

| step | when | work, min | waiting, min | source |
|---|---|---|---|---|
| last commit (a fix inside the bundle) | 07:08:03 | | | git |
| pushed to the open pull request | 07:08:11 | 0 | 0 | GH |
| check, jobs one after another | 07:08 to 09:47 | 158 | 1 | GH |
| merge | 09:47:28 | 0 | 0 | GH |
| full run on dev (web and both browser suites again) | 09:47 to 10:33 | 45 | 1 | GH |
| tag | 10:33:19 | 0 | 0 | git |
| build, stage, backup, upgrade of karbaft.ir | to 10:47 | about 14 (not separable) | | notes |
| **total** | | **about 217** | **about 2** | |

Before that last change: the bundle's first run was cancelled after 62 minutes for the fix (GH).
One piece of this release (the inbound intake) had its last commit at 02:54, reached dev at 06:02 and karbaft.ir at 10:47:
7 h 53 for that piece.

## Since then
- dev no longer repeats the suites after a merge: under 1 minute from the first bundle on (session 1's bundle times).
  That removes the 45 to 62 minutes above.
- The update check before tagging (branch claude/release-lock, not in dev) adds a step: 7 minutes by its own note.
- Expected path today, from a bundle's last change: check about 150, merge, dev under 1, tag, build about 10,
  update check 7, upgrade: about 170 minutes. The check is nearly all of it. This line is an estimate.

## What could run beside each other instead of after each other
| now one after the other | beside | saves about | what it needs first |
|---|---|---|---|
| update check, then tag | run it during the pull request's check, on the tree the merge will make | 7 min | promote accepts a result for a tree, not a commit |
| tag, then build | build during the check, same tree | 10 min | the binary carries the commit id, which the merge changes: stamp the tree, or rebuild |
| release note, upgrade commands, backup | write during the check | a few min | nothing |
| the check's jobs on one machine | a second machine, or a verdict made elsewhere | most of 150 min | see below |

**A verdict made elsewhere (ci/verdict-gate, switched off) would not shorten this.** It lets the merge happen sooner, but
then dev must run everything on the merge machine before a release may be tagged: about 150 minutes, moved, not saved.
It gets faster only with a faster or second test machine, or if a release may rest on the verdict (the founder's call).
