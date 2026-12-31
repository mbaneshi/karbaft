# A building's money book is written in one file: by use, before and after

**Verdict (steward worker 2, 31 December 2026, 09:16 UTC): THE SAME.** New `01db9b766` (`claude/charges-book`: eight writes in four functions), old `5d26c9c44`, its parent. 154 requests to each, 861 lines written down, **0 differ**, twice. All 54 rows of `charges_line`, 12 of `charges_expense` and 6 of `charges_run` are equal, column by column with its type; only ids and times are named instead of compared, and every time has its shape.

| | Commit | SHA-256 of the program | `karb --version` |
|---|---|---|---|
| old | `5d26c9c44` | `9224a948e3e97a3990072847db06cb842ea589ec97fd111a4b025943ada9ca09` | 0.18.57-160-g5d26c9c44 |
| new | `01db9b766` | `7e22f5d4cac84eb27a1ca0c28429b1db955b87afdd14f670f58bb67e55533421` | 0.18.57-161-g01db9b766 |

**It can see a difference.** `planted.patch` turns one sign (an expense taken back is added once more): 28 lines differ, and the rule of the exact opposite fails.

**What holds on each program by itself:** no line taken back twice; what is taken back is the exact opposite; a payment lowers and a charge raises; of an erased tenant's lines no typed word is left, and no amount moved; a tenant settled and gone for two years is blanked by the daily job, one who owes is not.

## What is asked

Two buildings, nine units, seven tenants, all invented.

- **A month's run:** with a shared total that does not divide, with each unit's own share, with neither; a unit with no tenant; the same request again; the month again; ten refusals.
- **One more amount and payments:** from 1 rial up, Persian digits, words with spaces around them, the four ways to pay, the last day of a year and the first; sent twice, sent twice with another amount; twenty-one refusals, among them a card number, half a rial and a day to come.
- **Expenses:** the six kinds, up to the largest amount; eight refusals.
- **Taken back:** a charge, a payment, a month's rent and its share, an expense; each a second time, and the taking back itself: refused. **Two at the same moment, and eight:** one is written, the others are told "already reversed". One payment sent eight times at once: one row.
- **A writer (403) and nobody (401)** at each of the six.
- **A tenant erased,** again, and one who is not there; then a charge and a month's run after it.
- What the month, the unit, the expenses and the leases show; the reminder; a unit with money deleted; the six statements that the database itself refuses.

One rule of mine was wrong at first: it counted two lines that the scenario itself had written after the erasing.

## Not asked

A site whose money is not rial · a program stopped in the middle of a month's run · more than nine units · the screens.

## Again

```
scripts/by-use <old> <new> --features=charges --dashboard=none -- python3 docs/operations/by-use/charges/charges.py
```

Twelve seconds once both programs are built. It needs `docs/operations/by-use/files/files.py` beside it.
