# The line of pieces

Kept by session 13 on `claude/upbeat-rubin-1wsjvo`. Session 1, CI throughput and the makers read it here. Session 1 alone merges. A red sends a piece back to its maker, and only what stands on it waits with it.

Written 31 December 2026, 16:55 Tehran. `dev` is `a665a113a`: v0.18.58, the pages from documents, batch 5 (#1586) and the rent pages' repair (#1588).

## The stack, bottom first

| | In plain words | Head, tree | Read by | Second session, by use | Missing before the merge |
|---|---|---|---|---|---|
| #1590 `train/mcp` | the doors for keys are the module's own addresses. Alone: it lets callers in | `98a228669`, `af32fccb` | F, F2, the join too | worker 2: holds | whole run |
| #1591 `train/receipt` | a receipt opened again says only what is still true. Alone: money | `e4fd3f8c5`, `98398ab3` | F2 | 15: holds | whole run |
| #1592 `train/settings` | theme, layout and header settings in `karb-pages`; the product's page from a document, switched off | `08dc24a71`, `fca9b288` | G; contract-file on `studio_brand.rs` | 15, running | that run, that reading, whole run |

All are locked: only the repair of a red is added (the founder's rule of 31 December, 10:57). At most three heads wait.

## Behind it, each a head on the one before

1. **Five dashboard pages as whole pieces** (`claude/whole-pieces` `292627b38`), with `claude/view-notice` when it is final.
2. Batch 6 (`claude/crm-booking-8`), batch 7, the visit reports with their pictures; brand, built by contract-file on `08dc24a71`.
- **With the switch of a full run on GitHub:** #1548 (each piece its own file for the release note), and with it the owners' lines in `.github/CODEOWNERS` (left out of the pieces on purpose, a file under `.github` closes the gate: theme, markdown, views, `/crates/pages/  @mbaneshi`) and a call of `scripts/test-by-use`.

## For who joins or starts now

- Start from the top of the stack, `08dc24a71`. The heads `0c8c9a382`, `9a652c89f`, `18e67e47d`, `7ccaedb03`, `0053dc994` and `dc3658613` are dead as commits: each has a raised number without its reason in its history. Their content is in the stack.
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
