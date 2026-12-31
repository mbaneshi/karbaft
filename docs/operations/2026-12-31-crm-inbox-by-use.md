# crm's reads in the fourth piece, by use

Second session (m2); m1 wrote them. Old: `55924c08f`. New: `claude/crm-booking-6` `e9b875bdc`. Each side in a target of its own, files touched before the build. Made-up data, fixed seeds, nothing sent.

| Program | Old, SHA-256 | New, SHA-256 | Lines | Differ |
|---|---|---|---|---|
| `crm-inbox` | `de99d0a20fe56f715b0fbc27b6f9386b61e28fc8d32a96ce0782e750c11ea438` | `00e0c5b8520d7c366af09d1744f429489c99bdcb04f143ca2caa377b78fde6a8` | 63,602 | **78, all one case** |
| `crm-notices` | `c155b0fc19fd7850f724db2cc9eb8ae03317ec09322500a6f6458d9cbc68adfc` | `431683fed189d85a4804766f86987c101daa475f57491e2bad1a0db3c8cee4c5` | 16,094 | 0 |

## The one difference: two messages at one instant

A reply is put down to the last message sent. When two were sent at the same instant, the old code took the one **written** last (`rowid`), the new one takes the one with the **greater id**. All 78 lines are a reply's message tag, or its event, in the sites whose ids don't follow the order of writing.

- Ids made by the program follow the order of writing (UUID version 7, counted up within one process). In the 14 sites with ids in order, and in 120 replies on records made by the commands themselves, the answers are the same.
- It can differ only for two messages on one deal, sent at the same thousandth of a second, whose ids came from elsewhere. Then the reply names the other of the two messages. Nothing is sent and nobody is contacted because of it.

My view: harmless, but it is a change, so it belongs in the piece's list of known differences.

## How often each case came

| Asked | Came |
|---|---|
| replies logged | 534, and 120 on real ids; 101 pairs of messages at one instant |
| settings changed | 44 done, 29 refused; 353 more beside a spoiled row |
| first message | 129 texts, 241 "no text", 438 refused for another reason; 97 recorded as sent |
| "not suitable" and other steps | 146 "not suitable" done; of all 312 steps tried, 72 took back several waiting messages, 29 one |
| inbox | 21,804 items, for three readers and four limits, and the count |
| rows spoiled (`{}`, a number, `null`, a list, not JSON) | settings, texts, drafts, activities, one at a time |

The database itself refuses text that is not JSON in every one of these tables, so that case can't come.

## Faults planted in the new side, one at a time

| Fault | Lines that differ from the sound new side |
|---|---|
| the reply answers the oldest message | 1,412 |
| a retired text is used | seen |
| "not suitable" leaves approved messages waiting | seen |
| the settings are written with a wrong version | seen |
| the inbox leaves out drafts without a state | seen |
| `crm-notices`: stopping a notice stops nobody, but answers as before | seen, in the first site 67 lines |
| `crm-notices`: stopping is answered and not saved | seen |

"Seen": the number of lines moves, so a count line by line says nothing.

## Not asked, or only noted

- **The words of an internal error** are not compared. In a first run they were: with several broken drafts on one business, "not suitable" is an error on both sides, but names another draft's fault, because the drafts are read in another order. A text stored as a number is an error on both sides, in other words.
- **On both sides:** a deal stored as a number or a list makes `crm.outreach.log_reply` panic (`cannot access key "next_follow_up"`). No command can write such a row. Not from this piece.
- The named read `crm.contact`, which `channels` now asks, and booking's part of the piece are not in this check. Speed was not measured.
