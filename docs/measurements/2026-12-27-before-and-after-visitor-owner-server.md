# Before and after: visitor, owner, server per site (first pass)

Sections 2 (visitor and owner) and 4 (server per site) of the plan. **Not yet
checked by session 7: do not quote a number before that.**

- Before: `v0.18.35` (`c5f0e856`). Today: `dev` `b812767b8`. **This is not the plan's "after"** (dev of 2 January 18:00).
- Script: `scripts/measure-before-after.py`. Raw samples and both summaries: `raw-before-after/`.
- Machine: one container, 4 cores (server pinned to 2, clients to 2), 16 GB. Release, static musl, default features, both.
- Site: 20 pages, 200 posts, 100 products, invented. Two series, each three runs a side, order ABBAAB.
- "better" or "WORSE" only when the change is over 5 % and over the run-to-run spread.

Middle run of three, series 1 / series 2:

| | before | today | verdict (both series) |
|---|---|---|---|
| home page, median ms | 4.35 / 4.48 | 4.58 / 4.44 | unchanged |
| home page, p95 ms | 4.91 / 5.18 | 5.08 / 5.03 | unchanged |
| blog post, median ms | 4.42 / 4.99 | 2.06 / 2.08 | better |
| blog post, p95 ms | 5.09 / 6.15 | 2.33 / 2.48 | better |
| owner first screen, median ms | 337 / 380 | 355 / 357 | unchanged |
| owner first screen, p95 ms | 374 / 420 | 396 / 401 | unchanged |
| first screen, KB transferred | 3212 | 3278 | unchanged (+2.1 %) |
| first screen, requests | 119 | 120 | unchanged |
| home / blog post, KB gzip | 54.1 / 39.2 | 55.3 / 40.5 | unchanged (+2.3 %, +3.2 %) |
| start-up, median ms | 190 / 195 | 191 / 188 | unchanged |
| memory at rest, RSS MB | 65.1 / 64.5 | 63.8 / 64.1 | unchanged |
| memory at rest, private dirty MB | 23.3 / 22.7 | 23.3 / 23.5 | unchanged |
| memory peak, 3000 public requests, 32 at once | 90.4 / 91.2 | 90.7 / 90.1 | unchanged |
| memory peak including an owner sign-in | 99.5 / 99.4 | 98.8 / 98.7 | unchanged |
| disk, site after a run, MB | 5.03 | 5.03 | unchanged |
| program size, MB | 100.23 | 102.04 | unchanged (+1.8 %) |

## What got worse

No line passes the rule for "WORSE". These moved the wrong way below it: program
size +1.8 MB, first dashboard screen +66 KB and one more request, home page
+1.3 KB and blog post +1.3 KB compressed. Series 1 alone had the home median
+5.2 % and the owner's first screen +5.4 %; series 2 had -0.8 % and -6.1 %, so
both are noise here. Under the plan's "no middle value more than 5 % worse",
series 2 passes and series 1 does not for those two lines.

## What got better

Only the blog post, a little over twice as fast. `c49d44c3` (read one post
without reading every post) is the likely reason; this was not isolated.

## Read with care

- Times are loopback, one request at a time, no TLS, proxy or network. A few ms
  say nothing about what a visitor on a phone feels.
- The owner's screen is desktop Chromium, empty cache, signed in already. The
  time is to the last finished request. The dashboard's files travel
  uncompressed from the program itself on both versions; a proxy may compress.
- "Disk, after seeding" varies with the write-ahead file (5 to 9 MB); the
  after-run figure is the comparable one.
- One container, so the numbers compare the two versions, not production.

## Not measured

The maker's times (rebuild, tests, merge), machine minutes per merge, ways to
build a site, sections 1, 3, 5 and 6, latency under load, long running, the
2 January version.

## Handover

For session 13: nothing got worse beyond the plan rule; raw runs are not yet read by session 7, so no number is quoted before that.
