# How long the 22 parts take, and what would shorten a version most (2026-12-28)

**Not a split. The same tests take about three times as long on Mbaneshi karbaft's machine as on the others. With that put right and one part moved, a version's shared check
goes from about 22 to about 17 minutes, with the same 22 parts.** CI throughput. Read from the published `check-results` only; nothing was run.

Seconds. Median of the green runs of 28 December. "Shared" is one and the same tree (v0.18.41, 274453288) on the machine that has the part, beside the reviewer on that tree.

| Part | Mine | Reviewer | of it building | of it running | Shared, same tree |
|---|---|---|---|---|---|
| web | 89 | 90 | - | 110 | 83 (mine) |
| fmt | 3 | 3 | - | 3 | 3 (mine) |
| boundary | 3 | 3 | - | 3 | 3 (Mbaneshi) |
| binary | 71 | 274 | 282 | 1 | 68 (mine) |
| tests-unit | 35 | 82 | 77 | 3 | 53 (Mbaneshi) |
| tests-doc | 7 | 76 | 71 | 7 | 10 (Mbaneshi) |
| tests-a-d | 189 | 208 | 107 | 109 | **491 (Mbaneshi)** |
| tests-e-o | 207 | 312 | 97 | 199 | **603 (Mbaneshi)** |
| tests-p-z | 177 | 273 | 99 | 163 | 308 (shop) |
| without-leads | 247 | 301 | 162 | 132 | 275 (shop) |
| module-list | 53 | 71 | 71 | 0 | 42 (shop) |
| release | 199 | 260 | 115 | 145 | 254 (shop) |
| cad | 74 | 77 | 69 | 6 | 92 (shop) |
| cad-module | 24 | 26 | 26 | 0 | 27 (shop) |
| mcp | 146 | 227 | 76 | 140 | 201 (shop) |
| all-features | 50 | 90 | 74 | 15 | 60 (shop) |
| clippy | 71 | 130 | 132 | 1 | 67 (mine) |
| clippy-mcp | 25 | 96 | 97 | 1 | 24 (mine) |
| clippy-without-leads | 43 | 58 | 57 | 0 | 40 (mine) |
| clippy-cad | 25 | 66 | 63 | 1 | 23 (mine) |
| browser-site | 190 | 294 | - | 297 | 181 (mine) |
| browser-dashboard | 379 | 390 | - | 388 | 378 (mine) |
| **sum** | 2307 | 3407 | 1675 | 1724 | 3286 |

Mine for the parts that others have in the fixed split come from my two or three runs of the early morning, on slightly older trees. browser-site runs beside clippy, so the
sum is longer than the clock. About half of the work is building. The reviewer's whole run takes 51 to 54 minutes.

## What decides the time of a version today

The last version (v0.18.42, d4f68cc5a), from the common start:

| Machine | Minutes |
|---|---|
| shop | 22.7, the last to finish |
| Mbaneshi karbaft | 21.0 |
| mine | 17.3 (three runs after each other) |

**The tests on Mbaneshi karbaft's machine.** Same tree, both with 3 programs at once, and building takes about as long:

| | Mbaneshi | Reviewer |
|---|---|---|
| tests-a-d, the tests alone | 370 s | 109 s |
| tests-e-o, the tests alone | 540 s | 198 s |
| tests-p-z, the tests alone (one run, older tree) | 433 s | 162 to 173 s |

The same in all its runs of the day, 336 to 381 and 508 to 600 s. **Likely cause, not proved:** the tests keep their sites in memory only when `/dev/shm` has more than 3 GB
free, otherwise on the disk (`scripts/ci-test`, `scratch()`), and most of them write databases. The published logs don't say which one was used.

## The proposal

1. **Mbaneshi karbaft looks once:** `df -h /dev/shm`. Under 3 GB free, that is the cause, and more memory there or a bigger `/dev/shm` cures it. Otherwise it goes on looking.
   No script, test or limit changes.
2. **Then `without-leads` moves from shop to Mbaneshi karbaft.**

| Machine | Today | After (estimate) |
|---|---|---|
| shop | 22.7 | 17.3 |
| Mbaneshi karbaft | 21.0 | about 14 (548 s for its own five, about 300 for without-leads) |
| mine | 17.3 | 17.3 |

If the machine can't be put right: it builds as fast as the others, so it should have the parts that mostly build (the four clippy, cad, cad-module, module-list, all-features),
and `tests-e-o` goes to mine.

**What I would not do now:** split `browser-dashboard`, the longest single part (about 380 s). It sets the time only when a version is to go under about 8 minutes, and that needs
a fourth and fifth machine first. The work is about 50 minutes on one machine; on three it can't go much below 15.

Seen in passing: the reviewer builds all 407 crates anew each time (`binary` 274 s against 71 s here), about five minutes a run together with clippy. For a reviewer that may
well be meant.
