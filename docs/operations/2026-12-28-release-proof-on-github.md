# A release proof on GitHub's own machines: on paper (2026-12-28)

**Answer: yes for speed, no for every release.** About **20 to 25 minutes** of waiting and about
**175 minutes** of quota per proof (150 to 200). At today's pace, releases cannot each have one. **One a week fits, but
only if the daily jobs shrink from about 148 to at most 37 minutes a day.** Nothing was started or changed on GitHub.

**Sooner than all of this:** session 5 counts about 1,490 minutes used since the repository became private. At 148 a
day, 2,000 is reached around 31 December. If GitHub then refuses jobs, `changes` and `check` do not run, and no pull
request can become green. Neither the real quota nor the spending limit has been looked up: only the owner sees them.

## One proof

Each part measured from empty caches on 4 cores (the shares and my own runs, tree 08924f46), then made slower
for 2 cores. Measured here with two cores: Rust 705 s against 401 s (**1.76**), dashboard
browser suite 544 s against about 400 s (**1.36**). Added per job: 1 to 2 minutes of preparation (assumed). Rounded up.

| Job | Minutes | Basis |
|---|---|---|
| rust tests a-d | 14 | measured on 2 cores, plus preparation |
| rust tests e-o | 16 | calculated |
| rust tests p-z, first half | 17 | calculated; this cut does not exist yet |
| rust tests p-z, second half, unit, doc | 18 | calculated; same |
| without leads | 16 | calculated |
| release (leads only), module list | 19 | calculated |
| cad, mcp, all features | 17 | calculated |
| fmt, four clippy builds | 14 | calculated |
| public browser suite, with its build | 18 | calculated |
| dashboard browser suite | 11 | measured on 2 cores, plus preparation |
| dashboard checks and build | 5 | calculated |
| deploy, with karb-backup under systemd | 6 | measured on GitHub, 24 to 26 December |
| changes, check | 2 | measured on GitHub |
| **Sum** | **173** | |

Waiting time: the longest job, 19 minutes, plus start and end. Check against history: the two full runs of 23
December took 62 and 52 minutes and 131 and 113 machine minutes, on 4 cores with caches kept from earlier runs.

## How many fit

Quota 2,000 a month (assumed), 10 % kept back. ci and release-image used 144, 136 and 163 minutes on
24, 25 and 26 December (each job rounded up): 4,400 a month, so the daily jobs alone are over it.

| Proofs a month | They take | Left for each day |
|---|---|---|
| 0 | 0 | 60 |
| 2 | 346 | 48 |
| 4 (weekly) | 692 | 37 |
| 8 | 1,384 | 14 |
| 10 | 1,730 | 2 |

There were 36 version tags in the 13 days to 26 December, nearly three a day. All of them would need about 14,000 minutes a month.

## What the daily jobs would have to become

| Today, a day | Minutes | Could be |
|---|---|---|
| deploy, 12 to 16 runs | 78 | once a day: 6 |
| changes and check, 27 to 58 jobs of a few seconds, each billed as a minute | 45 | one job instead of two: about 23 |
| release-image | 25 | weekly: about 2 |
| **Together** | **148** | **about 31** |

With 31 a day, five proofs a month fit. The price: deploy tests no longer run on GitHub for every pull request, so
they must run elsewhere before a merge, or a mistake is found up to a day later. In a cloud container 20 of the
21 steps pass; karb-backup needs systemd. That is a decision about coverage, not a detail.

## Known, and assumed

Known: job times and counts (GitHub's API); both two-core factors, one run each, on this container's cores;
peak memory 2.6 GB in the two-core Rust run; its build folder 5.6 GB. GitHub's documentation gives a private
repository 2 cores, 8 GB of memory and 14 GB of disk, a public one 4 cores and 16 GB.

Assumed: GitHub's cores are as fast as this container's; 2,000 minutes a month and rounding per job; that 13 jobs may
run at once; preparation time; no cache. Disk is a real limit: all main test programs together are 13 to 16 GB,
so `rust (test)` in one piece does not fit in 14 GB. In four pieces it should. Session 15's change makes it smaller
still, and faster, but by how much on two cores is not measured.

## What such a proof does and does not prove

GitHub keeps the log and the result, and a session cannot rewrite them. But a session can change the workflow file
or the tests themselves before the run. So the proof is worth something only if the
workflow that makes it is one the founder has approved, and someone compares it with the approved version each
time. Whether this plan can enforce that by a rule was not checked.
