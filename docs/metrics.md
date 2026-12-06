# Metrics

RAM per site is measured at the end of every milestone. Comparing against the old stacks of the owner's own sites is parked with their migration ([ADR 0018](adr/0018-own-infra-cost.md)); the "old-stack" column stays empty until then.

## RAM

Resident memory (`ps -o rss=`) of one `ground serve` process with one site. Idle = 60 s after start with no traffic; load = peak during 60 s of `oha -z 60s -q 20` against `/`.

| Date | Site / build | Machine | Idle RSS (MB) | RSS under 20 req/s (MB) | Old-stack RAM (MB) |
|---|---|---|---|---|---|
| 2026-12-06 | M1 skeleton, release build `cd49cd6`, fresh DB | macOS arm64 (dev laptop) | 14.5 | 16.3 | (M6) |
| | M1 skeleton, container image | Arvan VM (6 vCPU / 11 GB) | pending first deploy | pending | (M6) |

Load run: 1,201 requests, 100% HTTP 200, average 0.56 ms, p99 2.88 ms, slowest 5.35 ms.

Image size: 17.7 MB arm64, 19.1 MB amd64 (`FROM scratch`, static musl binary; amd64 built from the Mac under emulation in 3 min 15 s).

## Notes

- The Arvan row is the one that counts. Deploy with `deploy/deploy.sh cloud <site>` and measure there with the same commands; macOS RSS accounting differs from Linux.
- Measure again at the end of each milestone. A jump of more than ~2× without a new feature to explain it is a regression to investigate.
