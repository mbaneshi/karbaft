# The line of pieces

Kept by session 13 on `claude/upbeat-rubin-1wsjvo`. Session 1, CI throughput and the makers read it here. Session 1 alone merges. A red sends a piece back to its maker, and only what stands on it waits with it.

Written 31 December 2026, 13:02 Tehran. `dev` is `73309119c`: v0.18.57 and, since then, batch 3 (#1572), step 3 of WHO (#1573) and the page tree (#1576).

## The stack, bottom first

| | In plain words | Head, tree | Read by | Second session, by use | Missing before the merge |
|---|---|---|---|---|---|
| #1577 `train/pay` | what a purchase gives is attached; a payment is settled only when somebody can grant it. Alone: money | `326b4775d`, `1b15d41e` | F2 | worker 2: holds (`98e23b7ef`) | whole run |
| #1579 `train/4` | batch 4: files and visitor numbers in libraries; crm and booking, the agent's door, the outbox pause, reads for pages, record hooks | `99ce2aaa4`, `cd23b325` | F, F2, G | the steward's 17 scenarios, files by worker 2; none for the visitor numbers, the MCP tables, the outbox pause and the hooks | whole run; the runs by use of the visitor numbers, keys and MCP, and a silent gateway, begun by three sessions |

Both are locked: only the repair of a red is added (the founder's rule of 31 December, 10:57). At most three heads wait.

## Behind it, each a head on the one before

1. **The dashboard's first pages from documents**, all switches off: `claude/screens-2`, joined by cell-spec on `99ce2aaa4`; it becomes `train/screens`. The third and last head that may wait.
2. **The pages, one line of commits:** `claude/pages-line`: karb-pages, theme, `pages.look`, the dashboard's shell, onboarding. Then brand (`1f9089898`); with it the server hands the built-in brand to the packs (k1), and its row leaves `brand_only.rs`.
3. Batch 5, joined by steward worker 1; `by-use` with `--config` (`96a56affc`).
- **With the switch of a full run on GitHub:** #1548 (each piece its own file for the release note), and with it the owners' lines in `.github/CODEOWNERS` and a call of `scripts/test-by-use`.

## For who joins or starts now

- Start from the top of the stack, `99ce2aaa4`. The heads `0c8c9a382`, `9a652c89f`, `18e67e47d`, `7ccaedb03`, `0053dc994` and `dc3658613` are dead as commits: each has a raised number without its reason in its history. Their content is in the stack.
- `scripts/boundary-rises` on your own branch before you name a head: exit 0. It cost four heads on 31 December.
- After a join also `cargo clippy --workspace --all-targets` and `scripts/test-ci-features`: a test file that needs a feature no step of `ci.yml` gives runs nowhere, and the check is red. Batch 4 had both.
- `scripts/join-current` after a join and before a push.
- "Take the commits, not the branch" is said of `claude/upbeat-rubin-1wsjvo` only: its program files are not kept.
- New lines for an owner go into `docs/releases/v0.18.58.md`; v0.18.57's note is closed.

## Always, for the makers

- A piece that adds or moves a command, a named read or a view brings the recorded lists with it: `KARB_UPDATE_MAP=1 cargo test -p karb-modules --test system_map`, `NAMED_READS` in `debt_guard.rs`, the list in `crates/server/tests/views.rs`.
- Bring a commit with `dev`'s tip inside, exit codes and counts, and the reader's yes in the answers' page.
- Write your piece's lines for the release note in your hand-over; 13 puts them into the version's one file until #1548 is in `dev`. After that each piece has a file of its own.
- A piece touches no `scripts/check-*`, `scripts/ci*` or `.github/` (CODEOWNERS too): such a head cannot be merged by the gate (`scripts/ci-gate.sh`).
- A commit that raises a counted number has its `Raises:` line in the same commit. Without it `boundary` is red for every branch that has the commit in its history, and it cannot be put right later.
- A run by hand names the commit of the first results of its tree, not the head.
