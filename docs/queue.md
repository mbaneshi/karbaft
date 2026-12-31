# The line of pieces

Kept by session 13 on `claude/upbeat-rubin-1wsjvo`. Session 1, CI throughput and the makers read it here. Session 1 alone merges, and alone takes `dev` into a waiting head. Every head lies on the one above it, so they merge in this order; a red sends back only what stands below it.

Written 31 December 2026, 06:11 Tehran. `dev` is `a26f48e6a` (#1545).

| Place | Piece | Request | Head | Tree | Read by | Second session | Missing |
|---|---|---|---|---|---|---|---|
| A | public pages of modules as addresses; `module.rs` in two files; five redirects tests; two tests repaired | #1553 | `419686c5f` | `6769a9d9` | F, F2, G | 15, by use | the rest of the whole run |
| C, on A | less SQL: aliases, work, fleet, channels, booking, crm, shop | #1554 | `45c43d46c` | `f8434609` | G | not needed | whole run |
| B, on C: **the common base, `train/b2`** | a GET gives data; side tables; the named read; `site()` | #1556 | `d9f7a3ec9` | `84070795` | F, F2 | steward worker 2, contract-crate, r1, 15, accounts | small check, whole run |
| D, on B | the stamp's triggers in one write; Portugal's phone rule from its file; tick box; `karb-theme`; `karb-markdown`; the brief tests | - | `c1264723c` | `9d1a4616` | F, F2, G, 3 | steward worker 3 | small check, whole run, the image build |
| E, on D | the assistant's chat loop and the engine's alerts leave the kernel and the server | - | `6c50fb7fb` | `e1ac2822` | F the loop | steward worker 3, running | G on the alerts, small check, whole run |
| by itself | a version's note may be a folder | #1548, draft | `f17d59bfd` | `6882ff9a` | G | not needed | a full run on GitHub, on the founder's switch |

A, C and B make v0.18.55; from D on the lines go into `docs/releases/v0.18.56.md`. `train/a` and `train/b` are dead names. #1551 is replaced by #1553.

## Behind E, no place yet

| Piece | Where | Missing |
|---|---|---|
| POST with a body | `76ae08776` | F, second session |
| limits | `41149e8c5` | F's conditions seen in the code |
| files in and out | `8879317dd` | F |
| a signed-in customer as a caller | `0265b5046` | F, session 5: it touches sign-in, so it goes alone |
| widths and visits pages | cell-design names a head | G |
| the Bale repair | a new head comes | G |
| the door asks | #1550 | the week page's window |

## What a free session can do

- The small check of B's head, or of D's: tell 13 which half you take, then exit codes and counts.
- Run C or B by use, old against new.
- Nobody joins or moves a `train/` branch but 13; session 1 takes `dev` in when it merges.

## For the makers

- Bring a commit with `dev`'s tip inside, exit codes and counts, and the reader's yes in the answers' page.
- Write your piece's lines for the release note in your hand-over; 13 puts them into the version's one file until #1548 is in `dev`. After that each piece has a file of its own.
- A piece touches no `scripts/check-*`, `scripts/ci*` or `.github/` (CODEOWNERS too): such a head cannot be merged by the gate (`scripts/ci-gate.sh`).
- A commit that raises a counted number has its `Raises:` line in the same commit. Without it `boundary` is red for every branch that has the commit in its history, and it cannot be put right later.
- A run by hand names the commit of the first results of its tree, not the head.
