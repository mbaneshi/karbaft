# Before and after: visitor, owner, server per site

Sections 2 (visitor and owner) and 4 (server per site) of the plan.

- Before: `v0.18.35` (`c5f0e856`). Today: `dev` `b812767b8`. **This is not the plan's "after"** (dev of 2 January 18:00).
- Script: `scripts/measure-before-after.py`. Raw samples and the summary: `raw-before-after/2026-12-27-series-of-six.*`.
- Counted as the plan says since 28 December (`d8c4509b`): one series, six runs a side, order ABBAABBAABBA, the middle of all six. All 12 count.
- Machine: one container, 4 cores (server pinned to 2, clients to 2), 16 GB. Release, static musl, default features, both.
- Site: 20 pages, 200 posts, 100 products, invented. The blog post is also measured on a site with 10 posts.
- Quiet machine: each run started with a one-minute load under 0.3 (all 12 did).
- "better" or "WORSE" only when the change is over 5 % and over the run-to-run spread. **Smallest change seen** is the larger of those two: a smaller change could not have been called.
- **Likely range** (plan section 2, `7dc3e8c35`): all 36 before/after pairs of the
  six runs a side, sorted, without the five lowest and the five highest; about
  95 %. It changes no verdict. It shows what "unchanged" can hide. Added to the
  saved runs afterwards; nothing was measured again.

| | before | today | change | likely range, % | smallest change seen | verdict |
|---|---|---|---|---|---|---|
| home page, median ms | 3.98 | 4.06 | +2.0 % | -2.2 to +10.5 | 12.5 % | unchanged |
| home page, p95 ms | 4.42 | 4.50 | +2.0 % | -4.7 to +15.6 | 20.1 % | unchanged |
| blog post **at 200 posts**, median ms | 4.26 | 1.95 | -54.3 % | -56.4 to -50.1 | 15.9 % | better |
| blog post **at 200 posts**, p95 ms | 4.74 | 2.16 | -54.5 % | -56.6 to -49.3 | 16.7 % | better |
| blog post at 10 posts, median ms | 1.97 | 2.03 | +2.7 % | -4.7 to +8.1 | 12.4 % | unchanged |
| blog post at 10 posts, p95 ms | 2.18 | 2.27 | +4.0 % | -9.8 to +11.5 | 23.3 % | unchanged |
| owner first screen, median ms | 330 | 332 | +0.6 % | -4.0 to +13.5 | 17.3 % | unchanged |
| owner first screen, p95 ms | 360 | 374 | +4.0 % | -6.2 to +17.5 | 25.5 % | unchanged |
| owner first screen, time to first content, median ms | 242 | 234 | -3.3 % | -6.6 to +11.7 | 17.4 % | unchanged |
| owner first screen, time to first content, p95 ms | 270 | 268 | -0.8 % | -10.4 to +14.7 | 28.1 % | unchanged |
| first screen, KB transferred | 3212 | 3278 | +2.1 % | +2.1 to +2.1 | 5 % | unchanged |
| first screen, requests | 119 | 120 | +0.8 % | +0.8 to +0.8 | 5 % | unchanged |
| home page, KB as sent (not compressed) | 54.06 | 55.32 | +2.3 % | +2.3 to +2.3 | 5 % | unchanged |
| blog post, KB as sent (not compressed) | 39.22 | 40.48 | +3.2 % | +3.2 to +3.2 | 5 % | unchanged |
| applying the pack, s | 1.66 | 1.69 | +1.5 % | -2.7 to +7.3 | 9.1 % | unchanged |
| start-up, median ms | 183 | 179 | -2.0 % | -5.3 to +3.6 | 9.3 % | unchanged |
| memory at rest, RSS MB | 61.3 | 61.4 | +0.2 % | -0.1 to +1.7 | 5 % | unchanged |
| memory at rest, private dirty MB | 23.1 | 23.3 | +1.0 % | +0.1 to +4.2 | 5 % | unchanged |
| memory peak, 3000 public requests, 32 at once, MB | 87.5 | 87.8 | +0.3 % | -0.6 to +1.3 | 5 % | unchanged |
| memory peak including an owner sign-in, MB | 95.8 | 96.1 | +0.4 % | +0.0 to +0.9 | 5 % | unchanged |
| memory at the end of the run, RSS MB | 73.14 | 73.68 | +0.7 % | -0.4 to +3.6 | 5.4 % | unchanged |
| disk, site after a run, MB | 5.04 | 5.04 | 0.0 % | -0.1 to +0.1 | 5 % | unchanged |
| program size, MB | 100.23 | 102.04 | +1.8 % | one file a side | 5 % | unchanged |

## What got worse

No line passes the rule for "WORSE"; the likely ranges show how large a
slowdown could still be hidden. These moved the wrong way below it: program
size +1.8 MB, first dashboard screen +66 KB and one more request, home page and
blog post +1.3 KB each, sent uncompressed.

One middle value is more than 5 % up: the data folder right after applying the
pack (7.07 to 9.12 MB). It depends on when the write-ahead file is folded in
(4.9 to 9.1 MB on the old version from run to run); after a run both are 5.04 MB.

## What got better

The blog post **at 200 posts**: a little over twice as fast. At 10 posts it is
unchanged, so the gain is that the time no longer grows with the number of
posts. `c49d44c3` (read one post without reading every post) is the likely
reason; this was not isolated.

## Read with care

- Times are loopback, one request at a time, no TLS, proxy or network. A few ms
  say nothing about what a visitor on a phone feels.
- The owner's screen is desktop Chromium, empty cache, signed in already. The
  time is to the last finished request. Pages and the dashboard's files leave
  the program uncompressed on both versions; a proxy may compress.
- One container, so the numbers compare the two versions, not production.

## An earlier pass, not counted

Two series of three runs a side were made before the counting rule was fixed
(`raw-before-after/2026-12-27-series1.*`, `-series2.*`). Their public-page sizes
were labelled "compressed"; they are not.

## Not measured

The maker's times (rebuild, tests, merge), machine minutes per merge, ways to
build a site, sections 1, 3, 5 and 6, latency under load, long running, the
2 January version.

## Handover

For session 13: at `b812767b8` no slowdown was found; this test cannot see small
ones. Home page: likely -2.2 to +10.5 % (middle), -4.7 to +15.6 % (p95). Owner's
first screen: likely -4.0 to +13.5 % (middle), -6.2 to +17.5 % (p95). Only the
blog post at 200 posts got faster. Session 7 has recalculated the twelve runs:
they match.

    NODE_PATH=$(npm root -g) python3 scripts/measure-before-after.py --before v0.18.35 --after <dev of 2 January 18:00> --work <empty directory>
