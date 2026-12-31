# The line of pieces

Kept by session 13 on `claude/upbeat-rubin-1wsjvo`. Session 1, CI throughput and the makers read it here. Session 1 alone merges. A red sends a piece back to its maker, and only what stands on it waits with it.

Written 31 December 2026, 10:39 Tehran. `dev` is `8072a7405`: v0.18.55 (A, C, B), batches 1 and 2, and step 1 of WHO (#1567).

## The stack, bottom first

Each head stands on the one before it. A merge below waits until the head above it is whole, or is done before its first piece.

| | In plain words | Head, tree | Read by | Second session, by use | Missing before the merge |
|---|---|---|---|---|---|
| #1570 `train/who-2` | a customer's own records go and are given out with them | `bb1b2f594`, `8b898441` | F, F2 | 15: holds (`a9b7a04d8`) | the repeats of its run |
| #1571 `train/look` | the dashboard's new look | `df76d5212`, `cefbd266` | G | the 1,066 browser tests; worker 3 on the approve buttons at 360: reachable | whole run |
| #1572 `train/3` | batch 3: public side, packs, views, files, words and base in libraries; crm and booking through the kernel | `4ccb064c4`, `e9104beb` | G | crm, booking, shop, channels, content: 16 scenarios, only the three known differences | worker 3 on the control room, the assistant and settings, whole run (15 on the public pages: the same) |
| #1573 `train/who-3` | a signed-in customer sees and changes only their own records | `e6dcb2807`, `6cdd730a` | F2; the founder on the name | 15 | that run, whole run |

`scripts/move-only` was asked about the eight moves of batch 3: it answers NOT to all, so each needs its run by use.

## Behind it

- **Alone:** the page tree (`865c9e560`), then brand (`1f9089898`).
- **Batch 4**, joined by steward worker 1 on `e6dcb2807`: mcp (`6da2c2ccb`, `a322dda41`), crm and booking's fourth step (`e9b875bdc`, with booking's counts `33100f725`), reads of one record type (`3b9f22a29`, `31bd52a5a`), the outbox pause (`98da4d48f`), the files service with its addresses' step (`claude/files-step-files-b`), `by-use` with `--config` (`96a56affc`), the tests of 15 (`0190e08ad`) and cell-spec (`db659b63c`).
- **Batch 4 or 5, one line of commits:** `claude/pages-line`, joined by contract-file on `e6dcb2807`: karb-pages, theme, `pages.look`, the dashboard's shell, onboarding. It is taken from there, not from the single branches.
- **With the switch of a full run on GitHub:** #1548 (each piece its own file for the release note), and with it the owners' lines in `.github/CODEOWNERS` and a call of `scripts/test-by-use`.

## For who joins or starts now

- Start from the top of the stack, `e6dcb2807`. The heads `0c8c9a382`, `9a652c89f`, `18e67e47d`, `7ccaedb03`, `0053dc994` and `dc3658613` are dead as commits: each has a raised number without its reason in its history. Their content is in the stack.
- `scripts/boundary-rises` on your own branch before you name a head: exit 0. It cost four heads on 31 December.
- `scripts/join-current` after a join and before a push.
- "Take the commits, not the branch" is said of `claude/upbeat-rubin-1wsjvo` only: its program files are not kept.
- New lines for an owner go into `docs/releases/v0.18.57.md`; v0.18.56's note is closed.

## Always, for the makers

- A piece that adds or moves a command, a named read or a view brings the recorded lists with it: `KARB_UPDATE_MAP=1 cargo test -p karb-modules --test system_map`, `NAMED_READS` in `debt_guard.rs`, the list in `crates/server/tests/views.rs`.
- Bring a commit with `dev`'s tip inside, exit codes and counts, and the reader's yes in the answers' page.
- Write your piece's lines for the release note in your hand-over; 13 puts them into the version's one file until #1548 is in `dev`. After that each piece has a file of its own.
- A piece touches no `scripts/check-*`, `scripts/ci*` or `.github/` (CODEOWNERS too): such a head cannot be merged by the gate (`scripts/ci-gate.sh`).
- A commit that raises a counted number has its `Raises:` line in the same commit. Without it `boundary` is red for every branch that has the commit in its history, and it cannot be put right later.
- A run by hand names the commit of the first results of its tree, not the head.
