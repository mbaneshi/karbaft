**Passes: every order placed from a shown page stored that page's sentence, letter by letter. One gap: the branch's own test stays green with "always the base language" planted.**

# Second run: the consent sentence of a shop order, in the buyer's language

Subject: branch `claude/shop-consent-language`, commit `11c01f06830e80392c6464a812a303a2fefd1144`, base `8a78d4726`. The branch was not changed and nothing was merged.

## What was run

The whole workspace on exactly this commit, features `mcp,charges,content,channels`: 4840 passed, 0 failed, 13 ignored (475 result lines, all 393 integration test files). Run in batches to fit the disk: `--lib --bins`, `--doc`, then the integration tests in six groups. The dashboard was built with pnpm from this commit.

Temporary probe tests (removed afterwards), all through the form with no script:

| Point | Result |
| --- | --- |
| Base language fa, ar, en, pt, each with the other three as ready second languages (16 pages) | Stored sentence equals the one in the page's HTML on all 16. The form posts back to the same language's address. A send without the tick stores nothing, and the page that comes back shows the same sentence. pt shows and stores the English sentence. |
| Extra fields in the send naming a sentence or a language | Ignored. |
| Same form sent twice, then again at another language's address | One order, its sentence unchanged. |
| Older order with other words, then a base language change, a new order, a status step and the retention run | The older sentence is unchanged. The diff adds no migration and rewrites no stored row. |
| Tick empty or blank | Refused, no order. |
| Order made by the owner by command on an English site | Stores the English sentence (before this change: Persian), whatever the command named. |

## Planted faults (each reverted)

| Fault | Branch's `shop_order_path` (31 tests) | With the probes |
| --- | --- | --- |
| Always the base language (the request's language ignored) | 31 passed: **not seen** | red |
| No request language means Persian (the old behaviour) | 1 red | not run |
| The sentence is not found | 1 red | the order is accepted with an empty sentence |

## Orders over HTTP, and the rule for an order made by hand

- An order arriving over HTTP with a key goes through the same command: `crates/server/src/api/keyed.rs:510` builds the request with no language and files it into the same registry, so the same create step chooses the sentence (read in the code; no separate HTTP run).
- The by-command path stores the base language's sentence and ignores a sentence named by the caller (probe above, English site).
- Planted "no request language means Persian": the probe for the by-hand order turns red; the shop module's tests all pass (their by-hand order is on a Persian site); `shop_order_path` turns 1 red, through the public form, which shares the line. So a branch test sees the fault, but none asserts the by-hand order itself. Tests for this and for point 1 are on branch `claude/consent-tests`.

The verdict is unchanged.

## For the author

1. **Test gap.** The branch's test covers base-language pages only (`enabled: []`). A case that orders from a second-language page would hold the other half of the rule. The other tests that touch `agreed_to` (the shop module's own and `kernel_invariants`, 36 passed) stay green with that fault too.
2. **No guard for a missing sentence.** Nothing refuses an order whose sentence comes out empty. It cannot happen as built (the sentence is compiled in) and the branch's test would turn red if it did, but the code itself does not refuse.
3. **Limits of what "the sentence shown" means.** In edge conditions outside an ordinary browser's path, or when a language setting changes while a form is open, the stored language is not bound to the page that was read. Details were given to the coordinator.
4. **After the order is placed.** Protection of the stored sentence against later edits predates this change and was looked at; details were given to the coordinator.
5. A site that overrides the checkout template with its own words would still store the built-in sentence (read in the code, not run; predates this change).

## What was not run

A real browser; clippy and fmt; the dashboard's own checks and end-to-end suites; shell tests; other feature sets; an upgrade of a database written by an older binary.
