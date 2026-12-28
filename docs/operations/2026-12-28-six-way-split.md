# The whole check on six cloud sessions at once: the trial (2026-12-28)

> **This page is on the branch `claude/trusting-cray-sgnwz2`, not on `dev`:** `git fetch origin claude/trusting-cray-sgnwz2 && git show FETCH_HEAD:docs/operations/2026-12-28-six-way-split.md`
>
> **Do not run 39a3de54a** (`train/v0.18.50` as it is now). It is not complete; the complete form has another commit. Unfinished versions are prepared on `next/<version>`, and `train/<version>` is pushed only when complete.
>
> **v0.18.49 is whole and green.** Nobody needs to run a piece of it, except the drawn share (below).

## Before: v0.18.49, measured

Commit 456e93afd, tree cc2a4aaf1. 22 parts, 11,163 tests, no red, `CHECK PASS`. First start 22:13:49 Tehran, last end 22:39:41: **25 min 52 s**. The work is 4,464 s; divided by six machines 12 min 24 s, by the five that took part 14 min 53 s.

| Run | Start (UTC) | Wall, s | Building, s | Testing, s |
|---|---|---|---|---|
| CI throughput | 18:43:49 | 816 | 202 | 598 |
| steward worker 3 (public browser suite beside cargo) | 18:43:58 | 692 | 494 | 429 |
| Mbaneshi karbaft, first | 18:44:10 | 548 | 160 | 370 |
| Mbaneshi karbaft, second | 18:53:22 | 471 | 158 | 296 |
| shop | 18:50:42 | 665 | 277 | 381 |
| export, first | 18:50:44 | 532 | 331 | 183 |
| export, second | 18:59:39 | 602 | 321 | 264 |

- **Building 1,943 s (44 %), testing 2,521 s (56 %).** Set-up outside the parts is about 16 s a run on a warm machine.
- **Waiting:** two machines began seven minutes late, because my message did not reach them. From the first start to the last end the five machines together stood still for about 3,400 of 7,760 s.
- The three longest parts: browser-dashboard 582 (all testing), without-leads 530 (160 building), release 514 (331 building). tests-p-z was 503 (243 building).
- So the most time is freed by (1) starting by itself and taking the longest piece first, (2) the dashboard browser suite. Building once for all is third: it can save at most the 44 %, less the time to send the output.

**Browser suite, measured on the same tree:** the same 1,046 tests, all green, take 425 s with four workers in place of two (582 s). `check-share` now asks for four. No test and no picture is changed. (Once, on one machine, while small script tests ran beside it.)

## The drawn share of v0.18.49

`scripts/ci-draw`: tests-p-z, release, cad-module, fmt (they were export's). Run again from a fresh checkout: CI throughput tests-p-z, cad-module, fmt; steward worker 3 release.

On `dev` 4d456c5bd (tree bf5b392f2). Once. Each publishes; `ci-verdict` puts it together. Nothing is removed or loosened.

`5` gave the shares out itself; this is what ran. Times are UTC, seconds are the script's own.

| Share | Session | Folder | Start | End | Length | Parts, seconds |
|---|---|---|---|---|---|---|
| 1 | CI throughput | warm | 18:20:49 | 18:36:11 | 15:22 | browser-dashboard 593, cad 163, clippy-mcp 112, boundary 19 |
| 2 | shop | warm | 18:21:02 | 18:32:47 | 11:45 | tests-e-o 376, web 136, all-features 117, tests-unit 48 |
| 3 | nobody in the split | | | | | binary, clippy, tests-doc, clippy-cad |
| 4 | Mbaneshi karbaft | half warm | 18:21:56 | 18:41:01 | 19:05 | without-leads 564, tests-a-d 502, module-list 51 |
| 5 | steward worker 3 | cold | 18:20:21 | 18:33:36 | 13:15 | mcp 249, browser-site 237, clippy-without-leads 125 (first build 293) |
| 6 | export | cold | 18:20:32 | 18:40:03 | 19:31 | tests-p-z 621, release 430, cad-module 76, fmt 9 |

## Result

- **Five shares: every part green. First start to last end: 20 min 40 s** (18:20:21 to 18:41:01), warm and cold together. The slowest warm share took 15:22, the slowest cold one 19:31, the half warm one 19:05. Calculated had been about 10 minutes.
- **The trial is not whole.** Share 3 has no result in the split. The founder's first condition ("ends once, whole and green") is therefore not met yet.
- `check-verdict` under the release rule: with the five shares alone FAIL, "no passing result" for binary, clippy, tests-doc and clippy-cad, and nothing else. With steward worker 3's earlier whole run of the same tree (3326) added: PASS, 22 parts, 11,094 tests. So the tree is green, and the judge puts six runs of five sessions together correctly.

## Why it was slower than calculated

- Share 1: the dashboard suite took 593 s against 379 and 414 s before. I ran other script tests on the same machine meanwhile; probably that, not proved.
- Shares 4 and 6: the test groups took about twice as long as in run 3326 (tests-a-d 502 against 217, tests-p-z 621 against 301). They had to build their test programs first; how much of it is the machine is not measured.

## What went wrong, and the rule from it

- Share 3 went to a session that may not publish (steward worker 2, probably) and nobody noticed for 14 minutes. **Before a split starts, each machine publishes its start mark; a share without one within two minutes is given to another.** The starts were there for five, not for six.
- #1488, ten documents, entered `dev` two minutes after the start. From then on no machine could start a share of this tree, so share 3 could not be made up for, and every run ended with "dev moved" and exit 1 although no part was red. **Nothing enters `dev` between the start of a split and the merge.**

## Next

The clean trial is v0.18.49 itself, when its head is ready with `dev` taken in: six shares, all start marks seen. That serves the queue and the founder's condition at once. steward worker 3 was asked to time share 3 on `dev` 2a71e2df2 (documents apart the same code); that time is added here and is no part of the verdict.

## v0.18.49, all six, from 22:15 Tehran

Commit 456e93afdbc47bcd7832da25801ec1bec3396125, tree cc2a4aaf1181ddfeafb84721eb2caba4f8d4deba (take the commit from `claude/upbeat-rubin-1wsjvo`; `5`'s go). Script and settings as above. Nothing enters `dev` until it is merged. A red part goes to `13` and `5` at once; the others go on.

| Machine | Parts |
|---|---|
| CI throughput | `browser-dashboard,clippy-mcp,cad,boundary` |
| shop | `tests-e-o,web,all-features,tests-unit` |
| Mbaneshi karbaft | `without-leads` first by itself, then `tests-a-d,module-list` |
| export | `release` first by itself, then `tests-p-z,cad-module,fmt` |
| steward worker 3 | `binary,clippy,tests-doc,clippy-cad,browser-site,mcp,clippy-without-leads` (two shares: it can publish) |
| steward worker 2 | none until it may push to `check-results/...` |
