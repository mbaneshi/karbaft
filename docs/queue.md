# The line of pieces

Kept by session 13 on `claude/upbeat-rubin-1wsjvo`. Session 1, CI throughput and the makers read it here. Session 1 alone merges. A red sends a piece back to its maker, and only what stands on it waits with it.

Written 31 December 2026, 16:00 Tehran. `dev` is `f806346b5`: v0.18.58 and the first pages from documents (#1580).

## The stack, bottom first

| | In plain words | Head, tree | Read by | Second session, by use | Missing before the merge |
|---|---|---|---|---|---|
| #1585 `train/screens-3` | two more shop pages from documents, switched off; the search hint; a button that did nothing is gone | `3b1797e17`, `b97f28fe` | G | the maker's 1,033 browser tests | CI throughput's last word, the founder on six changed pictures |
| #1586 `train/5` | batch 5: the inbox's door, the studio's files, the packs' brand, the unit charges' book | `feebce554`, `47fa333d` | F2, G | 15, worker 2, the steward: hold | whole run |
| #1588 `train/charges` | the same money is not written twice after a broken connection. Alone: money | `6f767d845`, `bc68bd97` | F, F2, G | 15, running | that run, whole run |

All are locked: only the repair of a red is added (the founder's rule of 31 December, 10:57). At most three heads wait.

## Behind it, each a head on the one before

1. **The doors for keys** (`claude/mcp-1` `a4277bd2f`): joined on #1588 by 13 and being checked; pushed when one of the three is in.
2. **The receipt**, alone, money: where the payer comes back to (`7c368272c`) and what a receipt says when it is opened again (`1829753cf`), from the reverts `0a7a6a81a` and `6e20ce2ea`.
3. Settings and theme (`claude/pages-line-settings`), batch 6 (`claude/crm-booking-8`), the visit reports with their pictures; then brand (`1f9089898`).
- **With the switch of a full run on GitHub:** #1548 (each piece its own file for the release note), and with it the owners' lines in `.github/CODEOWNERS` and a call of `scripts/test-by-use`.

## For who joins or starts now

- Start from the top of the stack, `6f767d845`. The heads `0c8c9a382`, `9a652c89f`, `18e67e47d`, `7ccaedb03`, `0053dc994` and `dc3658613` are dead as commits: each has a raised number without its reason in its history. Their content is in the stack.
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
