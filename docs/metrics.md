# Metrics

RAM per site is measured at the end of every milestone. Comparing against the old stacks of the owner's own sites is parked with their migration ([ADR 0018](adr/0018-own-infra-cost.md)); the "old-stack" column stays empty until then.

## RAM

Resident memory (`ps -o rss=`) of one `karb serve` process with one site. Idle = 60 s after start with no traffic; load = peak during 60 s of `oha -z 60s -q 20` against `/`.

| Date | Site / build | Machine | Idle RSS (MB) | RSS under 20 req/s (MB) | Old-stack RAM (MB) |
|---|---|---|---|---|---|
| 2026-12-06 | M1 skeleton, release build `cd49cd6`, fresh DB | macOS arm64 (dev laptop) | 14.5 | 16.3 | — |
| 2026-12-06 | M1 + healthcheck, container image `9840d09` (19.2 MB), fresh DB | tailnet staging host (x86_64, Docker, `mem_limit 128m`) | 11.9 | 13.5 | — |
| 2026-12-07 | karbaft.ir, static musl binary without leads `94ec704` (26.6 MB), karbaft pack | Arvan VM (production), systemd `ground@karbaft`, `MemoryMax=96M` | 16.3 | 17.0 | — |
| 2026-12-10 | CRM v1 (W1-A2), release build `0d919b5` (34.7 MB), 123 businesses + 123 opportunities imported from the lead-scout CSV | macOS arm64 (dev laptop) | 26.9 (fresh DB: 25.0) | — | — |
| 2026-12-10 | karbaft.ir v0.12.0 (karb, after the ground → karb cutover), static musl binary `karb-v0.12.0-f.min` (40.9 MB), live data | dedicated server `karbaft` (Ubuntu 26.04, x86_64), systemd `karb@karbaft`, `MemoryMax=96M` | 32.1 (hub `karb-hub`: 8.9) | — | — |
| 2026-12-11 | H0 drill site `h0-b` (v0.13.0, `karb-v0.13.0-f.min`, 43.1 MB, same binary as production), fresh DB | arvan-box (Ubuntu 24.04, x86_64), systemd `karb@h0-b`, `MemoryMax=96M` | 27.7 | — | — |
| 2026-12-13 | karbaft.ir v0.14.0, static musl binary `karb-v0.14.0-f.min` (43.7 MB), live data | dedicated server `karbaft` (Ubuntu 26.04, x86_64), systemd `karb@karbaft`, `MemoryMax=96M` | 32.7 (hub `karb-hub`: 9.4) | — | — |
| 2026-12-13 | karbaft.ir v0.14.2, static musl binary `karb-v0.14.2-f.min` (43.7 MB), live data | dedicated server `karbaft` (Ubuntu 26.04, x86_64), systemd `karb@karbaft`, `MemoryMax=96M` | 32.1 (hub `karb-hub`: 9.4) | — | — |
| 2026-12-17 | CRM revenue funnel S1 (#415), release build `19d12c8` (41.5 MB, `--no-default-features --features leads`), fresh DB, then 5 businesses + 1 opportunity + 1 asset + 2 activities | macOS arm64 (dev laptop) | 28.8 (after a dashboard browser session: 52.3) | — | — |
| 2026-12-18 | journeys pages (#453), release build `1e06b98` (46.8 MB, default features: `licenses` and `journeys` on, `cargo build --release -p karb-server`), 4,902 licences imported, fresh DB 69 MB | macOS arm64 (dev laptop) | 34.9 | 36.2 | — |
| 2026-12-25 | karbaft.ir v0.18.32, static musl binary with eight modules `karb-v0.18.32-f.leads.appointments.shop.licenses.journeys.redirects.seo.aliases` (86.9 MB), live data | dedicated server `karbaft` (Ubuntu 26.04, x86_64), systemd `karb@karbaft`, `MemoryMax=96M` | 66.6 (hub `karb-hub`: 8.0) | — | — |

Load runs: macOS, 1,201 requests, 100% HTTP 200, average 0.56 ms, p99 2.88 ms. Staging, 1,200 requests from another machine over the tailnet, 100% HTTP 200, average 14.2 ms, p99 91.5 ms (mostly network).

Image size: 17.7 MB arm64, 19.1 MB amd64 (`FROM scratch`, static musl binary; amd64 built from the Mac under emulation in 3 min 15 s).

## Notes

- 2026-12-25, v0.18.32 on the dedicated server: read 2 h 36 min after the upgrade with ordinary visits, so not a no-traffic idle; no unit restarts. RSS is about twice the v0.14.2 reading (32.1 MB). Between them the build went from the leads module alone to eight modules and the binary from 43.7 to 86.9 MB; how much of the RSS is the binary's own pages was not measured. The cgroup view, which the limit enforces: `karb@karbaft` `MemoryCurrent` ≈ 28.4 MB, `MemoryPeak` ≈ 32.5 MB (`MemoryHigh=64M`, `MemoryMax=96M`); `karb-hub` ≈ 1.5 MB current, 2.7 MB peak.
- 2026-12-18, journeys pages on a laptop (macOS arm64), release binary with default features, a fresh site with all 4,902 licences (163,888 items) imported through `licenses.import` (database 69 MB): idle 34.9 MB read 60 s after start, after four page requests (`/`, a licence, `/assessment`, `/roadmap`), so it is not a no-traffic idle; 36.2 MB peak during 60 s at 20 req/s on `/` (1,201 requests, 100% HTTP 200, average 1.23 ms, p99 3.72 ms). The roadmap page alone at 20 req/s for 20 s: 100% HTTP 200, average 2.0 ms, p99 6.0 ms; RSS did not rise above the idle reading (macOS compresses memory, so the Linux cgroup row on arvan-box is the one that counts once the journeys build is deployed). The journeys module adds no table and keeps nothing between requests: its roadmap is built per request from one licence's rows. Not measured: how much of the difference from CRM v1 (26.9 MB on 2026-12-10) comes from the larger binary, the licence data or the module itself.
- 2026-12-13, v0.14.2 on the dedicated server: read 51 s after `karb-ctl upgrade` from `karb-v0.14.0-f.min` on the live site, right after the smoke test; no unit restarts. `v0.14.1` was tagged but never built for or installed on any host (the tag sits on a commit whose CI was red because of a timing-dependent test, fixed in #221).
- 2026-12-13, v0.14.0 on the dedicated server: read 66 s after `karb-ctl upgrade` on the live site, so it includes the smoke test and ordinary visits, not a no-traffic idle; 33.4 MB at 265 s. The upgrade went from `karb-v0.13.0-f.min` (43.1 MB) with zero unit restarts afterwards; v0.13.0 was not measured on this host.
- 2026-12-11, arvan-box (customer-site host) during the H0 exit drills: cgroup `karb@h0-b` `MemoryCurrent` ≈ 8.9 MB, `MemoryPeak` ≈ 10.2 MB; a second drill site with a few requests and one rollback peaked at 29.5 MB. Two sites plus the box's other services left 11 GB of 12 GB available.
- 2026-12-10, v0.12.0 on the dedicated server: cgroup `karb@karbaft` `MemoryCurrent` ≈ 10.3 MB, `MemoryPeak` ≈ 30.2 MB (`MemoryHigh=64M`, `MemoryMax=96M`); `karb-hub` ≈ 1.5 MB current, 2.5 MB peak (`MemoryMax=64M`). Cutover downtime measured at about 1–2 s.
- The Arvan row is the one that counts; macOS RSS accounting differs from Linux. Production runs as a systemd instance (ADR 0020), so the cgroup view is also recorded: on 2026-12-07 `ground@karbaft` showed `MemoryCurrent` ≈ 3.4 MB and `MemoryPeak` ≈ 6.0 MB under load, well inside `MemoryHigh=64M`. RSS above counts shared pages of the static binary; the cgroup figure is what the limit enforces.
- Measure again at the end of each milestone. A jump of more than ~2× without a new feature to explain it is a regression to investigate.
