# The line of pieces

Kept by session 13 on `claude/upbeat-rubin-1wsjvo`. Session 1, CI throughput and the makers read it here. Session 1 alone merges, and alone takes `dev` into a waiting head. Every head lies on the one above it, so they merge in this order; a red sends back only what stands below it.

Written 31 December 2026, 05:10 Tehran. `dev` is `97fed9c54` (#1542).

| Place | Piece | Request | Head | Tree | Read by | Second session | Missing |
|---|---|---|---|---|---|---|---|
| 1 | tests that went red by chance; `karb status` counts failed jobs | #1544 | `4999b8819` | `8751b6ee` | 13; 3 | not needed | whole run |
| 2 | seo without SQL, sources page, status | #1545 | `71aa1e178` | `814845cd` | F, G, 3 | not needed | merges after 1 |
| 3 | a version's note may be a folder | #1548 | `2ddbbd0a1` | `6882ff9a` | G | not needed | whole run |
| 4 | public pages of modules as addresses | opens when the small check is green | `8ef0f898b` | `813b9722` | F, G | 15, by use, at `0d6cec6c8` | small check, whole run |
| 5 | `module.rs` in two files; five redirects tests | - | `20c11b427` | - | F, F2; 13 the tests | not needed: moves and tests only | small check, whole run |
| 6 | Portugal's phone rule from its file | - | `754513520` | `e6d2dce5` | 3 | not needed | small check, whole run, the image build (`deploy/Dockerfile` changed) |
| 7 | side tables with several keys | - | on 6 | - | F | **not named yet** | second session, small check, whole run |

## Waiting, no place yet

| Piece | Where | Missing |
|---|---|---|
| the stamp's triggers in one write | `4760f72f9`, #1540 | on this line `crates/core/src` is 31 lines over its budget (44,882 of 44,851): a smaller change or a claim that F accepts. Second session: steward worker 3 |
| aliases, work, fleet and channels without SQL | accounts | one head |
| limits | #1547 | its conditions from F |

## For the makers

- Bring a commit with `dev`'s tip inside, exit codes and counts, and the reader's yes in the answers' page.
- Your piece's lines for the release note go into a file of their own, `docs/releases/v0.18.55/<piece>.md`: one or both of the two headings, a list under each, no title (`docs/releases/README.md`, from #1548 on). Nobody edits `v0.18.55.md` any more.
- A run by hand names the commit of the first results of its tree, not the head.
