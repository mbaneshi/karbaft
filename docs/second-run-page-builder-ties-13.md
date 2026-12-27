# Second-session run: `refactor/page-builder-ties` at a5eb6a0c8

Session 13, 28 December 2026, 02:33 Tehran. I wrote nothing on that branch. Cloud container, 4 processors, one run each.

**Verdict: the code is right, the branch is red.** One lint error from the last commit stops CI: `crates/core/tests/architecture.rs:509`, `/// (for: F)` right after
a numbered list ("doc list item without indentation"). One empty `///` line before it repairs it: with that line both clippy runs below pass. After that repair I have nothing against the merge.

## Run

| What | Result |
|---|---|
| `cargo fmt --all --check` | passes |
| `cargo test -p karb-core --locked --no-fail-fast` | 1,253 passed, 0 failed, 2 ignored, 218 s with the build |
| `scripts/ci-test --workspace --locked --exclude karb-core` | 3,478 passed, 0 failed, 10 ignored, 436 s |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | **red**, the line above; passes with the empty line added |
| the same with `--features mcp` | **red**, same line; passes with it |

**Not run:** the test legs with other features (`mcp,charges,content,channels`; `cad`; no default features; `leads` alone), the browser suites, the release build, the joined tree with the next bundle.

## Read: every commit after 60481b4e7

- **"Moved word for word": yes.** Compared by the lines taken away and added: only `use` lines, full paths (`serde_json::Value` for `Value`), doc text and file heads differ.
- **"Paths kept": yes for the moves after 60481b4e7.** `sdk.rs` is byte for byte the one in `dev` b812767b8, and what it names is re-exported.
  On the whole branch one public path of `karb_core` outside the sdk is gone: `karb_core::storage::config` (its three types are at `karb_core::storage`). 7a74934c1 says so; nothing in the repository used it.
- **The number:** session 5's `lexcircle.py` gives 17,848 too, 29,111 lines free of page builder and module list. Bundle 4: 37,534.

## The one move that is worse for the reader

**`base_lang_in` in `text.rs` (1ad4e8685).** `text.rs` held pure rules for text: no database, no table. It now reads the `settings` table by name and knows how the
`languages` group is stored. The tie to settings is not gone, it has become a table name inside a string, where neither the count nor the compiler sees it: whoever changes that group finds
its reader in the text rules. Before, it stood beside the readers of `layout`, `country` and `currency`.
Better, at the same count: a small file of its own, as `lane.rs` and `inbox_item.rs` got. Not a reason to hold the branch.

A smaller one: `AGENT_MESSAGE_DAYS` in `bot_link.rs` (16230c2ea). All other retention periods stand in `retention.rs`; this one, a promise about personal data, is now only pointed to from there.
`retention.rs` already calls `bot_link::sweep`, so it could hand the number over instead.

## Planted mistakes: five, four caught

| Mistake | Caught by |
|---|---|
| `text.rs` refers to `crate::settings` | `the_kernel_circle_may_only_shrink` |
| agent messages kept 89 days, not 90 | `retention_sweeps_bot_turn_after_90_days` |
| the site's base language read from a wrong key | `arabic_base_stores_settings_as_typed`, `a_card_of_a_person_who_is_gone_says_so_in_the_sites_language` |
| `lane = "foreign"` read as Iran | `a_site_without_a_lane_is_iran_and_an_unknown_lane_is_refused` |
| a feature sold for a year runs 364 days | **nothing**: all kernel tests and the server's `entitlement` (29) stay green |

The last gap is older than this branch: the function only moved. The rest of the server's suite was not run with it.
