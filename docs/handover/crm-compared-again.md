# crm's comparisons, old against new, done again

31 December 2026, by m1.

**The four comparisons I reported for crm-1, crm-3, crm-4 and crm-writes-1 were void: the new program was compared with itself.** The old
sources were unpacked over the new ones with their commit's file times, so cargo found nothing to build (0.2 s, no "Compiling").
The commit messages that say "compared ... the same" are to be read with this page.

**Done again, each commit in a folder and target of its own: the same, nothing differs. One thing is slower than I said (below).**

| Old | New | Lines | Differ |
|---|---|---|---|
| train/b2 `d9f7a3ec9` | crm-1 `4d66fe931` | 928 + 2,911 + 3,283 | 0 |
| crm-1 | crm-3 `cda23767f` | the same three | 0 |
| crm-3 | crm-4 `bc2f6d1d3` | the same three | 0 |
| crm-booking-3 `aaa6d9914` | crm-writes-1 `a7b9cf345` | the same three | 0 |
| crm-booking-3 `aaa6d9914` | crm-writes-1 `a7b9cf345` | **52,345, a new scenario for the writes** | 0 |

The programs differ, by SHA-256 (first twelve):

| | prospect | pulse | notice | writes |
|---|---|---|---|---|
| train/b2 | 6590d9861bd6 | 31cec75196f3 | 3814c0d9a4f7 | |
| crm-1 | 280fea3f6b0b | d66236c25bc7 | 5377d1ba3147 | |
| crm-3 | 07bd7823f184 | 1edfaa2ca862 | 59dd8d283edc | |
| crm-4 | 9b37143233ea | 58625b3714fd | 3b88185db3a9 | |
| crm-booking-3 | 3f0929e28636 | 545154d84259 | 831cb3989b29 | 5e7e47f8197a |
| crm-writes-1 | 1a40f20db330 | 769b6407bde6 | a595f5fc1bfe | e7e394fd2421 |

**Do the scenarios see a fault?** One was put in on purpose for each. Seen: a wrong stage in `prospect` (18 lines), a wrong pause in the
pulse (38). Not seen: a notice that can't be stopped, because `notice` never stops one. So the old scenario said little about
crm-writes-1, and `writes` was made: 3 sites, 260 random steps each, every side table read whole every fourth step. It sees that fault, a
reminder noted on every offer, and a deleted deal that leaves its stage behind.

**New tests on the old code** (said before, by the same void way): crm-4's on train/b2 268 passed, crm-writes-1's on crm-booking-3 273
passed, none failed.

## Speed, measured again

Release, train/b2 against crm-writes-1, the whole command, median of 21, two runs, at 5,000 deals:

| Command | Before | After |
|---|---|---|
| `crm.prospect.file`, a known business | 112 / 113 ms | 89 / 93 ms |
| `crm.prospect.file`, an unknown one | 45 / 46 | 38 / 40 |
| `crm.referral.ask` | 0.46 / 0.48 | 0.40 / 0.56 |
| **`crm.notice.clients`** | **174 / 179** | **208 / 210** |

`notice.clients` (crm-4) is slower by about a sixth, with 500 paying clients; with 100 of 1,000 deals 35 -> 41 ms. It asks each client's
row and contacts one by one, as before, and each such question costs 0.01 to 0.03 ms more by `Find`. By the founder's line a measurably
slower read goes back to SQL; but the same function runs inside the write that sends, where `src/sql` may not stand. That needs a
word from F: keep it, or SQL for the page and `Find` in the write.
