# Why a bundle takes about 150 minutes on the merge machine (2026-12-28)

Jobs run one at a time on ubu, so they add up: 146.3 min.

| job | wall | prepare + dashboard build | compile (rustc) | running tests |
|---|---|---|---|---|
| rust (test) | 42.7 | 0.8 | 12.2 | 29.3 |
| rust (cad: clippy, mcp, every feature) | 21.6 | 0.8 | 12.2 | 8.6 |
| rust (release) | 16.9 | 0.8 | 7.5 | 8.3 |
| rust (without-leads) | 16.2 | 0.7 | 7.8 | 7.4 |
| rust (lint) | 6.5 | 0.7 | 5.6 (clippy) | - |
| dashboard-e2e | 22.1 | 0.7 | - | 21.4 |
| site-e2e | 15.4 | 0.8 | 3.3 | 11.1 |
| web | 4.9 | 0.5 | - | 4.4 |
| TOTAL | 146.3 | 5.8 | 48.6 | 90.5 (tests 53.6, browsers 32.5, web 4.4) |
Clean-up: 0.0 in every job. deploy (5.5) runs on GitHub beside it.

Same work, container (4 cores) against ubu:
| work | container | ubu | times |
|---|---|---|---|
| main Rust tests, running+compiling | 580 s | 2,505 s | 4.3 |
| dashboard browser suite | 394 s | 1,284 s | 3.3 |
| public browser suite | 279 s | 666 s | 2.4 |

## What one mac-check job would save on ubu (ESTIMATE, not measured)
- preparation once instead of eight times: about 4 min
- public browser suite beside clippy: about 5 min
- compile shared between feature sets: 0 to 8 min (ubu already keeps the libraries; our crates differ per feature set)
EXPECTED: 130 to 138 min for a bundle. Not 42, not 15.

## What follows
The layout of the jobs is not the cause: the same work is 2.4 to 4.3 times slower on this machine, also where
nothing is built. The machine is older (i7-4770HQ) and was at a load around 9 (the supervisor's reading, not
measured here). Running the whole check as one job there was considered and dropped: 10 to 15 minutes are not
worth changing the required check.
