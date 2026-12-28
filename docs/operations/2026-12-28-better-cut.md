# A better cut for four machines (2026-12-28)

Measured on tree 08924f46, one cold and one warm run each. **Share 4 has not arrived**, so there is
no joined verdict and its numbers below are guesses.

| Share | Cold | Warm | I had calculated |
|---|---|---|---|
| 1 | 833 s | 552 s | 840 / 600 s |
| 2 | 963 s | 628 s | 720 / 510 s |
| 3 | **1,239 s** | **849 s** | 780 / 690 s |
| 4 | missing | missing | 780 / 510 s |

## Where the calculation was wrong

I counted one first build per machine. Share 3 has five different sets of features, and each needs
libraries of its own: cold, `module-list` took 202 s (43 warm) and `cad` 198 s (88 warm).

## Why mcp takes 237 s, warm or cold

Not the tests: they run 109 s. The rest is building. It is a build of the whole workspace, and every
part before it in share 3 builds single crates with other features, so nothing fits. On one machine:

| Before mcp ran | Our crates compiled for it | Build |
|---|---|---|
| the main tests, files not touched again (tree 5cf153af) | 3 | 38 s |
| files touched again before the part (tree 08924f46) | 38 | 79 s |

mac-check touches every file at the start of a run, so a warm share 3 compiles them again too. That is
the reading from my logs; share 3 did not hand in its build log. The remedy is to put mcp behind the main tests.

## The new cut (calculated)

| Machine | Parts | Warm | Cold |
|---|---|---|---|
| A | tests-e-o, tests-p-z, mcp | 630 s | 860 s |
| B | tests-a-d, tests-unit, tests-doc, without-leads, module-list, cad-module | 550 s | 870 s |
| C | binary, release, all four clippy builds, browser-site | 630 s | 850 s |
| D | web, fmt, cad, all-features, browser-dashboard | 630 s | 780 s |

All 21 parts, none twice. Slowest: about **10.5 min warm** (849 s, 14 min, today) and **14.5 min cold**
(1,239 s, 21 min, today). C is the least certain, because it holds most of the missing share 4.
All four are now close together, so a further gain needs more machines or smaller pieces, not another cut.

scripts/check-share still has the old cut: it stays as it is until share 4 is in or given up.
