# How many sites one machine carries (2026-12-27)

Dev `81fddd6d`. One `karb serve` process and one SQLite file per site. Script: `scripts/measure-sites-per-machine.py`.

**Answer:** memory runs out first. About **550 sites** fitted in 13.6 GB of free memory; one more site costs about **22 MB of private memory (23.6 MB all told)**. Above about 565 sites the kernel started killing sites.

## Setup

- 4 cores, 16,087 MB, no swap. The test ran under a memory limit of 13,674 MiB (13,561 free at start), so the machine itself was not filled.
- Release build, static musl as `deploy.sh` builds it, stripped (81 MB), all default modules. The production list for karbaft.ir at the last metrics row had eight modules.
- Ten packs in turn (`dental`, `salon`, `restaurant`, `law-office`, `engineering`, `handicrafts`, `mobile-shop`, `professional`, `one-page`, `dental-leads`) with their sample data.
- At rest: 20 s settle, then processor time over 30 s. Under load: 6 page views and 1 form a minute per site for 60 s, each visitor with its own forwarded address. The load generator ran on the same 4 cores. No proxy, no TLS, no SMS or AI provider.

## By number of sites

| Sites | PSS/site MB | private/site MB | all PSS MB | idle CPU (cores) | load CPU (cores) | view p50/p95 ms | form p50/p95 ms | start all s |
|---|---|---|---|---|---|---|---|---|
| 1 | 86.8 | 21.6 | 87 | 0.000 | 0.001 | 4.6 / 6.8 | 4.6 / 4.6 | 0.2 |
| 10 | 28.4 | 21.9 | 284 | 0.004 | 0.009 | 4.8 / 7.3 | 4.4 / 5.6 | 0.4 |
| 25 | 24.4 | 21.7 | 609 | 0.006 | 0.026 | 5.1 / 9.7 | 4.2 / 5.7 | 1.2 |
| 50 | 23.1 | 21.7 | 1,154 | 0.013 | 0.048 | 5.1 / 9.2 | 4.2 / 5.1 | 2.3 |
| 100 | 22.4 | 21.7 | 2,242 | 0.027 | 0.091 | 4.5 / 9.5 | 4.0 / 4.8 | 3.9 |
| 200 | 22.1 | 21.7 | 4,420 | 0.047 | 0.178 | 4.4 / 9.1 | 3.9 / 4.6 | 7.8 |
| 300 | 22.0 | 21.7 | 6,591 | 0.077 | 0.272 | 4.6 / 9.6 | 3.9 / 4.9 | 12.6 |
| 400 | 21.9 | 21.7 | 8,768 | 0.110 | 0.337 | 4.0 / 9.4 | 3.6 / 4.2 | 19.3 |
| 500 | 21.9 | 21.7 | 10,947 | 0.135 | 0.430 | 4.2 / 9.4 | 3.6 / 4.6 | 20.1 |
| 550 | 21.9 | 21.8 | 12,049 | 0.159 | 0.568 | 4.9 / 14.0 | 4.3 / 8.4 | 24.6 |

Every request answered 200 (views) or 303 (forms). At 550 sites 135 MB were left.

**Where it stopped:** memory. A first run that went on past 500 towards about 566 sites had sites killed by the kernel (memory limit of the test). 550 was then run on its own and held.

- One site restarted while the others run: ready in 0.19 s at every N.
- Per site: about 28 open files, 14 threads, 25 system file handles. None of these came near a limit.
- Heavier load, 400 sites at 60 views a minute each (about 400 requests/s): 1.8 cores, p95 9.7 ms. One page view costs about 3 ms of processor time, one form 2.4 ms.
- `TOKIO_WORKER_THREADS` 1 or 2 at 100 sites: fewer threads, no memory saved.
- A glibc build at 100 sites: 24.7 MB private per site against 21.7 for musl.

## Against `docs/metrics.md`

The rows there are RSS of one site: 32.1 MB (v0.14.2), 66.6 MB (v0.18.32, eight modules, live data). Here one site reads 87 MB RSS with the program's file freshly cached and about 58 MB in later runs. Most of that is the program's code, which sites of the **same binary** share; only the 22 MB private part repeats per site. Sites pinned to different versions each pay for their own code once per version.

## The three largest savings

From a heap profile of one idle site (valgrind massif on the glibc build, about 18 MB of heap). Every saving figure is an estimate; none was tried.

1. **SQLite connections, about 5.4 MB of heap** (prepared statements 2.9, schema 1.0, other 1.5). Each site allows 8 connections (`crates/core/src/db.rs`, `max_connections(8)` in `open`) and 7 were open at idle; each keeps its own schema, statements and page cache. A pool of 2 to 3: estimate 3 to 4 MB a site.
2. **JSON values built at start, about 4 MB** (entity schemas and definitions, e.g. `EntityDef::of` in `crates/core/src`). Building them on first use, or keeping them as strings: estimate up to 2 to 3 MB.
3. **Page templates, about 3.4 MB, compiled twice**: `Renderer::with_modules` in `crates/server/src/render.rs` calls `load_templates` for `env` and again for `error_env`. Compiling the error set on first use: estimate 1.5 MB.

A smaller one: `AppState` is cloned for each route layer and holds a map of entity definitions by value (`BTreeMap<String, Arc<EntityDef>>`, `crates/core/src/agent/turn.rs`); estimate 0.6 MB or more.

## Not measured (unknown)

- Disk. A fresh site is 1.6 to 2.1 MB of database. With 30 daily database copies, 550 sites would need tens of GB before uploaded files (estimate); on a small disk this could run out before memory.
- Memory after dashboard use (an earlier `docs/metrics.md` row saw a browser session raise RSS from 28.8 to 52.3 MB), after days of running, or with real data.
- One systemd unit per site with its own cgroup, the reverse proxy with hundreds of routes, TLS, providers, nightly backups running together.
- A machine filled without the test's memory limit: estimate 620 to 650 sites on 16 GB.
