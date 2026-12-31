# The line of pieces

Kept by session 13 on `claude/upbeat-rubin-1wsjvo`. Session 1, CI throughput and the makers read it here. Session 1 alone merges, and alone takes `dev` into a waiting head. Every head lies on the one above it, so they merge in this order; a red sends back only what stands below it.

Written 31 December 2026, 07:24 Tehran. `dev` is `86b9d4568`: A (#1553) and C (#1554) are in. **Nothing enters `dev` before B; after B the founder picks the first three.**

## On the machines

| Piece | Request | Head | Tree | Read by | Second session | Missing |
|---|---|---|---|---|---|---|
| **B**: a module can give data to a page; side tables; one module asks another by name; the facts of the site in one read | #1556, `train/b2` | `f34ba46ea` | `6ee35c93` | F, F2 | worker 2, contract-crate, r1, 15, accounts; the memory repair: 15, running | whole run on this one commit, 15's word |

B's head changed at 07:30: since the named read every start of a site stayed in memory (once for each start, not for each request). Repaired, with a test. A red or killed `kernel_invariants` on the trees `84070795` or `ef06521e` is that, not chance.

## Waiting for the choice

"Stands on" is what must be in `dev` before it. Everything stands on B.

| Piece | In plain words | Head | Stands on | Read by | Second session | Missing |
|---|---|---|---|---|---|---|
| **D**, five small ones, joined | a tick box in the page editor no longer jumps away; a faster first start after an upgrade; Portugal's phone rule from its file; colours and Markdown in libraries of their own | `69621b8cd` | B | F, F2, G, 3 | worker 3 (first start) | whole run, the image build |
| **E**, joined on D | the assistant leaves the kernel and the server; nothing to see | `74ca87ed0` | B; D only because it was joined there, it can be put on B alone | F (the loop) | worker 3 | worker 3's word, G on the alerts, whole run |
| the other methods | a module's address takes data: POST, PUT, DELETE. Many pieces wait for it | `6ca9b6ebb` | B | F2 | 15 (POST: holds), worker 2 (PUT, DELETE), running | worker 2's word, join, small check, whole run |
| files | an address gives and takes a file | `519d148b8` | B, the other methods | F2 | not named | second session, join |
| settings of a module | a module declares and reads its own settings | `eb2f075e9` | B | F2 | not named | second session, join |
| waiting proposals | a module sees which of its records wait for a decision | `da5a0d3e7` | B | F2 | 15: holds | join |
| a signed-in customer | a customer can call an address, reading only. Goes alone: it touches sign-in | `15ebcf76b` | B | F, F2 | worker 2: green | join, whole run |
| limits | one counter for too many calls, and the shop's three forms on it | `41149e8c5` | B | F2 | not named | the shop's forms, they land together |
| tasks ask by name | the task rules ask leads and booking by name | `913d1fe8d` | B | F2 | not named | goes with the row Tasks |
| widths and visits | the dashboard's cards and visit pages use wide screens. The founder said yes | `df1dda6cd` | B | - | not needed | G, join |
| the grey look | the dashboard's new look. Goes alone | `5bea9a388` | B | - | not needed | the founder on the pictures, G |
| ask before sending | a post is sent only after the owner has seen to whom and when | `adf241f61` (#1550) with the window `eb6003c05` | B | F2, the door | not named | a smaller window; meets widths in `debt_guard.rs` |
| Bale without an answer | a message that may have arrived is not sent twice | `66391b438` | nothing | G | not named | join |
| a note may be a folder | each piece writes its own file for the release note | `f17d59bfd` (#1548, draft) | nothing | G | not needed | a full run on GitHub, on the founder's switch. With it: the lines of `.github/CODEOWNERS` for `/crates/theme/` and `/crates/markdown/` |

A, C and B are v0.18.55; what comes after writes into `docs/releases/v0.18.56.md`. Dead names: `train/a`, `train/b`, `claude/module-settings`.

The small check of D and E ran on E's head before the memory repair came in: all green but `kernel_invariants`, killed for memory.

## What a free session can do

- Second session by use, on the piece's own head: files, settings of a module, limits, Bale.
- Nothing on `train/`: the machines belong to B until it is in.
- Nobody joins or moves a `train/` branch but 13; session 1 takes `dev` in when it merges.

## For the makers

- Bring a commit with `dev`'s tip inside, exit codes and counts, and the reader's yes in the answers' page.
- Write your piece's lines for the release note in your hand-over; 13 puts them into the version's one file until #1548 is in `dev`. After that each piece has a file of its own.
- A piece touches no `scripts/check-*`, `scripts/ci*` or `.github/` (CODEOWNERS too): such a head cannot be merged by the gate (`scripts/ci-gate.sh`).
- A commit that raises a counted number has its `Raises:` line in the same commit. Without it `boundary` is red for every branch that has the commit in its history, and it cannot be put right later.
- A run by hand names the commit of the first results of its tree, not the head.
