# The line of pieces

Kept by session 13 on `claude/upbeat-rubin-1wsjvo`. Session 1, CI throughput and the makers read it here. Session 1 alone merges. A red sends a piece back to its maker, and only what stands on it waits with it.

Written 31 December 2026, 17:43 Tehran. `dev` is `28a0f374d`: v0.18.58 and, since then, the pages from documents, batch 5, the rent pages' repair, the keys' doors (#1590) and the receipt (#1591).

## The stack, bottom first

| | In plain words | Head, tree | Read by | Second session, by use | Missing before the merge |
|---|---|---|---|---|---|
| #1592 `train/settings` | theme, layout and header settings in `karb-pages`; the product's page from a document, switched off; the keys' API 1.5.0 | `039dbfc39`, `ece53f39` | G, contract-file | 15, running | that run, whole run |
| #1593 `train/6` | batch 6: booking writes through the record hook, crm reads by the kernel's records | `f0a06ed23`, `d62347cb` | F, F2, G, m1 | the steward: explained | whole run |

All are locked: only the repair of a red is added (the founder's rule of 31 December, 10:57). At most three heads wait.

## Behind it, each a head on the one before

1. **Five dashboard pages as whole pieces** (`292627b38`), without the notice; joined by 13 on batch 6 (`260194e18`, not pushed).
2. Batch 8 with batch 7 inside, the visit reports with their pictures, brand.
- **With the switch of a full run on GitHub:** #1548 (each piece its own file for the release note), and with it the owners' lines in `.github/CODEOWNERS` (left out of the pieces on purpose, a file under `.github` closes the gate: theme, markdown, views, `/crates/pages/  @mbaneshi`) and a call of `scripts/test-by-use`.

## For who joins or starts now

- Start from the top of the stack, `f0a06ed23`. The heads `0c8c9a382`, `9a652c89f`, `18e67e47d`, `7ccaedb03`, `0053dc994` and `dc3658613` are dead as commits: each has a raised number without its reason in its history. Their content is in the stack.
- A head that touches a record's schema or labels: also `scripts/ci-test -p karb-server --locked --features karb-server/mcp,karb-server/charges,karb-server/content,karb-server/channels`. With `mcp` alone `api_contract` does not run. A changed description moves `API_VERSION`.
- `git ls-files | grep -E '\.(orig|rej)$'` prints nothing: a merge's leftover came in once (13's own).
- A head whose stack below is just being merged waits for the last of those merges.
- `scripts/boundary-rises` on your own branch before you name a head: exit 0. It cost four heads on 31 December.
- After a join also `cargo clippy --workspace --all-targets` also with `-p karb-server --no-default-features`, and `scripts/test-ci-features`: a test file that needs a feature no step of `ci.yml` gives runs nowhere, and the check is red. Batch 4 had both.
- `scripts/join-current` after a join and before a push. From `d1839a041` on it runs `boundary_ratchet`, `command_list`, `brand_only` and `contract_matches` too.
- Before every push of a head: `scripts/ci-test -p karb-server --locked --no-default-features`, about 8 minutes on a small machine and 17 GB of disk. It would have shown all four reds of 31 December.
- "Take the commits, not the branch" is said of `claude/upbeat-rubin-1wsjvo` only: its program files are not kept.
- New lines for an owner go into `docs/releases/v0.18.59.md`; v0.18.58's note is closed.

## Always, for the makers

- A piece that adds or moves a command, a named read or a view brings the recorded lists with it: `KARB_UPDATE_MAP=1 cargo test -p karb-modules --test system_map`, `NAMED_READS` in `debt_guard.rs`, the list in `crates/server/tests/views.rs`.
- Bring a commit with `dev`'s tip inside, exit codes and counts, and the reader's yes in the answers' page.
- Write your piece's lines for the release note in your hand-over; 13 puts them into the version's one file until #1548 is in `dev`. After that each piece has a file of its own.
- A piece touches no `scripts/check-*`, `scripts/ci*` or `.github/` (CODEOWNERS too): such a head cannot be merged by the gate (`scripts/ci-gate.sh`).
- A commit that raises a counted number has its `Raises:` line in the same commit. Without it `boundary` is red for every branch that has the commit in its history, and it cannot be put right later.
- A run by hand names the commit of the first results of its tree, not the head.
