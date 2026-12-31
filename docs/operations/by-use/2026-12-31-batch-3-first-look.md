# Batch 3 by use, a first look: dev against train/3

By the steward, 31 December 2026, 07:03 UTC, with `run-scenarios`. Old: dev `8072a7405`. New: `train/3` `517e2ecf4`. **Not the last head of batch 3:** it is run again on that one.

**Verdict: nothing is wrong. Eleven of fourteen scenarios are the same to the last line; the three others differ only in what is known or in rows the database refuses to store.**

| Scenario | Lines | Differ | SHA-256 old (first 16) | new |
|---|---|---|---|---|
| `booking-holds` | 9,458 | 0 | `b380fb82bfcfb789` | `aca1c7c598c63986` |
| `booking-hours-pass` | 118,927 | 1,110 | `a28b58f5d2121253` | `9734ce2a56b8aeb7` |
| `booking-hours` | 135 | 0 | `2dc2de081a0a71b7` | `e04fe53b648e65ba` |
| `booking-lists` | 798 | 0 | `4391d6b0c5f723ad` | `2e51a14a505be73c` |
| `booking-pass` | 7,813 | 0 | `1d98e1687e44bb29` | `a8f177377213eeb8` |
| `booking-words` | 890 | 0 | `da413e58d72e8181` | `a03037c310f75f8c` |
| `booking` | 10,128 | 0 | `1b227ddd636bda35` | `05ad289f6dce7a0b` |
| `channels` | 16,555 | 614 | `22f1215f5572b411` | `9aaf32703079d235` |
| `crm-deals` | 10,102 | 0 | `ede69f40d110fc42` | `e176682a65670264` |
| `crm-notices` | 16,094 | 0 | `aee45012f9f14b9f` | `9c5607382602e08e` |
| `crm-prospects` | 12,441 | 0 | `6ca94757198cc224` | `8890c4c895095d3e` |
| `crm-reads` | 7,276 | 375 | `f4688c2136211d2f` | `84be86f2ed2cec10` |
| `crm-side-tables` | 52,346 | 0 | `3826ef7064b35793` | `3f3ff79fe80e3c65` |
| `shop` | 10,111 | 0 | `c5c46cb0db888d94` | `20f4d785f1c74a0d` |

**The three that differ**

1. **`booking-hours-pass`: which pass sends a reminder.** 120 bookings are changed while a pass runs. The new pass reads first and checks each booking again inside its write, so a reminder can come one pass later. Both sides send 915 in all. Known since the third piece.
2. **`channels`: one new field, `contacts_on`,** in a conversation's answer; without it 0 (steward worker 1).
3. **`crm-reads`: an error in place of a refusal, only with a spoiled activity.** The scenario first drops the database's own index, which would refuse such a row. "Was this business contacted?" is now asked before "rejected" and "do not contact" are said, so a broken activity stops the answer earlier. No message goes out in either. For later, in crm's next piece: ask it only when the earlier refusals are through; it also saves the question.

**No fault was planted in this run.** Each scenario was shown one by its maker, but `booking-hours-pass`, `crm-reads` and `crm-deals` were not; the first two show by their real differences that they see one.

**Not asked:** the public pages of two whole programs (`booking-pages.py`), a customer signed in, the page builder, knowledge, content. The run took 13 minutes, building included.
