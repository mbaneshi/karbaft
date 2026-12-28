# Second run: `claude/leave-members-2` (the server registers the entitlement commands)

**Verdict: passes.** The same commands, the same declarations and the same behaviour as before. Head `4a64ca716`, from `1c9149d0b`.

## Are the same commands registered?

Yes. A temporary test (not committed) started the site on both heads and wrote out every command with its description, permission, autonomy, visitor flag, `reads` flag and input schema, plus the list an owner (`*:*`) gets and the list the owner's agent gets (the assistant's tools are built from that list). The two files are equal in all five builds.

| Build of `karb-server` | Commands, base and head | Agent's list | Equal |
|---|---|---|---|
| default features | 292 | 186 | yes |
| default + `mcp,charges,content,channels` | 354 | 215 | yes |
| `leads` only | 174 | 92 | yes |
| karbaft.ir (`leads,appointments,shop,licenses,journeys,redirects,seo,aliases`, FD-60) | 281 | 179 | yes |
| no features | 163 | 84 | yes |

The three commands, the same on both heads and in every build:

| Command | Permission | Autonomy | Visitor | Owner's list | Agent's list |
|---|---|---|---|---|---|
| `entitlement.purchase` | `entitlement:purchase` | never | no | yes | no |
| `entitlement.grant` | `entitlement:grant` (and only the system actor may run it) | never | no | yes | no |
| `entitlement.expire` | `entitlement:system` | never | no | yes | no |

They are now registered earlier in `build_parts` than before. The registry is a map that panics on a second registration, so the order changes nothing.

## Behaviour

One script of 20 calls (a shop price, a fake gateway, amounts made up), default features, run on both heads: the outputs are equal line by line (results, errors, balance, entitlement rows, event count, the shop's state).

| Case | Result, both heads |
|---|---|
| A role without the right buys, grants, expires | refused, missing permission |
| Agent; anonymous visitor | refused, also a visitor handed the permissions |
| Buy with an empty wallet; with a price other than the one shown | `insufficient_funds`; `price_changed`; nothing written |
| Buy, then the same again | charged once; `already_held` |
| Owner grants | refused: only the operator |
| Operator grants, then the same again | both accepted, two rows, no charge (as before) |
| Expire, then again, before and after the end | nothing switched off before; the module goes off after; the second run changes nothing |
| Buy after the end | accepted, on again |

## Planted faults (in a copy, on `4a64ca716`, then removed)

Run against seven test files of `karb-server` with the four features: `entitlement`, `names_list`, `api_contract`, `h0_safety`, `agent_tools`, `jobs`, `commands_api` (80 tests).

| Fault | Red |
|---|---|
| `entitlement.grant` left out | 12 tests: `entitlement`, `names_list` |
| `entitlement.purchase` left out | 14 tests: `entitlement`, `names_list` |
| `entitlement.expire` left out | 76 tests, all seven files (the daily job names it) |
| `entitlement.grant` registered twice | 76 tests, all seven files: `duplicate command: entitlement.grant` |

`names_list` is only compiled with the features. Without them, `entitlement` is the one of these seven that sees a missing `grant` or `purchase`.

## The full run, on exactly `4a64ca716`

| What | Result |
|---|---|
| `scripts/ci-test --workspace --locked --features mcp,karb-server/charges,karb-server/content,karb-server/channels` | 4,836 passed, 0 failed, 12 ignored; 1 documentation example, ignored |
| `cargo clippy --workspace --all-targets --locked` with the same features, `-D warnings` | clean |
| `cargo clippy -p karb-server --all-targets --locked --no-default-features --features leads -D warnings` | clean |
| `cargo fmt --all --check` | clean |
| `scripts/boundary-check` | exit 0 |

## Not run

- **This is not a `scripts/mac-check`**, so not "full run" in `NOW.md`'s sense: no browser tests, no dashboard checks, no `cad` build, no deploy tests.
- The test run without the four features; the author's commit reports it.
- The counts of lines, doors and calls (3,300 / 49 / 18): this base has no map test.

## At the join

As the author says: add `server/entitlements.rs` under "Stays: server" in `LEAVES.md`, or the map test is red.

## How it was run

Rust 1.100.1, without debug symbols and incremental files. Base and head were each built in their own build folder.

For whoever does the next second run: **do not share one `CARGO_TARGET_DIR` between two worktrees.** Cargo took one head's build for the other's: the first comparison here compared a program with itself, and four planted faults read green. Both were redone.

Handover: docs/operations/2026-12-28-second-run-leave-members-2.md | for: 13 and 5 | run: scripts/ci-test --workspace --locked --features mcp,karb-server/charges,karb-server/content,karb-server/channels
