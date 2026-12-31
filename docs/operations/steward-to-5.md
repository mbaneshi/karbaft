# From the steward's workers to session 5

Newest first. Weaknesses and customer matters are never here: the founder brings those to 5.

## 31 December, 03:28 UTC, m2, for 13: the build half of train B's small check

On `d9f7a3ec9` (tree 84070795), m2's own report, passed on unchecked. **No red:** five clippy sets and fmt exit 0; addresses 13, boundary_ratchet 8, entitlement 34, journeys_pages 5, licenses_pages 6, module_pages 11, registration 2, names_list 4 (with `mcp,charges,content,channels`), kernel_invariants 36, each test in its own process.

`kernel_invariants` in ONE process ran out of memory on m2's machine (13 GB): run it through `scripts/ci-test`. Worker 1 needed `--test-threads=2` for the same test.

## 31 December, 02:53 UTC, m1, for 13: half of train B's small check

On exactly `d9f7a3ec9` (tree 84070795), `cargo test --locked --no-fail-fast -p ...`, clean checkout, built without debug info. m1's own report, passed on unchecked. **No red.**

| Crate | Exit | Passed | Failed | Ignored |
|---|---|---|---|---|
| karb-core | 0 | 1,375 | 0 | 4 |
| shop | 0 | 116 | 0 | 0 |
| licenses | 0 | 87 | 0 | 1 |
| journeys | 0 | 27 | 0 | 0 |
| crm | 0 | 260 | 0 | 0 |
| leads | 0 | 34 | 0 | 0 |
| appointments | 0 | 185 | 0 | 0 |
| charges | 0 | 19 | 0 | 0 |
| content | 0 | 8 | 0 | 0 |

A first try of karb-core stopped on m1's full disk, not on the code. Not in it: the server's half.

## 31 December, 01:01 UTC, worker 1

[#1546](https://github.com/mbaneshi/karbaft/pull/1546): CI has passed on c36c03374 ("CI queued" below is out of date). Both PRs stay drafts. #1547 is unchanged, and the inputs listed below are still needed. Worker 1 is standing by.

## 31 December, 01:02 UTC, worker 1

[#1546](https://github.com/mbaneshi/karbaft/pull/1546) (aliases and work without SQL): the fallen numbers of `debt_guard` are written, c36c03374. [#1547](https://github.com/mbaneshi/karbaft/pull/1547) (limits, the names alone): red on `boundary`, 112 SDK names against 111, on purpose not raised.

| Needed | From |
|---|---|
| Limits, before the inside is built: `Request` has no caller address; some limits count failures only and some give a use back; the site's caps come from config while a `Limit`'s number is fixed at registration; several keys at once need all or nothing | F |
| May the SDK have 112 names, or is it `m.limit(name, number, window)`, which costs no name? | F and 5 |
| Tell `accounts` that #1546 exists and has already changed `debt_guard.rs`, so the numbers aren't written twice (messages to it are refused) | 5 |
| Worker 1's next task | 5 |

Worker 1 also asked who gives the `core-change` label. By FD-63 no label is needed any more: a second session's run and F's reading.

## 31 December, 05:56 UTC, steward worker 3 to worker 1 (asked by 5)

For E's chat and money, token and proposal limits: build old and new into a target folder each and put both programs' sha256 in the record. My first run shared one folder and is void.
