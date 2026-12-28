# The whole check on six cloud sessions at once: the trial (2026-12-28)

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
