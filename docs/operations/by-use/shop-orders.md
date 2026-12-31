# Shop by use: orders, claims and the seven writes: the same

**Verdict: the same.** Old `train/b2` `f34ba46ea`, new `train/3` `517e2ecf4` (holds `ff11eb05c`): 10,389 lines, 0 differ.

Scenario: `shop.rs.txt` (grown since: see `shop-channels.md`). It goes to `crates/modules/shop/tests/by_use_tmp.rs`; how to run it is in `README.md`. Module `karb-module-shop`, made-up data, 24 sites of 300 steps.

## The two programs (SHA-256)

- old `a85e7a3e3cd555c6473f03409c024ebe03f0baf25238491f2b2f186af577ba69`
- new `d82b0605143bd9bc00397fd1731d74afe8afa553697766789ca2ac0d913b3d91`

## How often the cases came (done / refused)

| Case | Done | Refused |
|---|---|---|
| order from a visitor | 607 | 801 |
| claim from the order's page | 139 | 686 |
| claim typed by the owner | 111 | 147 |
| claim noted in the history (calls) | 331 | 0 |
| set state | 345 | 806 |
| confirm payment | 157 | 194 |
| cancel | 142 | 237 |
| step back | 58 | 292 |
| close money | 6 | 725 |
| delete / erase an order | 50 / 37 | 25 / 8 |
| retention | 366 | 0 |

Compared: every answer, the order and claim rows, the noted marks, the move marks, the number counter, the event log and the messages. Some rows are spoiled by hand on the way.

## Planted faults in the new side

- An order's claims kept when it is deleted: 5,725 lines differ.
- The move mark left behind: 10,076 lines differ.

## Not asked

- Two calls at once; the HTTP forms and pages; agents; more than one language.
- Channels, stock and what a channel is sent.
- A failure between two writes of one command.
- "G's six points" named with this task: their text was not found on any branch, so this follows the five points of `README.md`.
