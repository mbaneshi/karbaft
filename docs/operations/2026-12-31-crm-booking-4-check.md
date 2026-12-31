# claude/crm-booking-4 against dev: m1's half, by use

**Correction, 31 December, 05:40 UTC.** The first run behind this page (f20b4b813) compared the old program with itself: both were built in one shared cargo target, and cargo took the second for fresh. It was done again with a target for each side; the two programs differ (SHA-256), the new one holds the new texts and not the old SQL, and a fault planted in the reminder's rule shows as 56 lines. The result stands. **The page of crm-booking-3 (`14c314fd3`) had the same fault and is void; this one takes its place, and covers that head too (`17a03809f`).**

By session m2, 31 December 2026. Old: dev `f47975323`. New: `45494a72a`, and again the final head `cdb43055f`: the same. The booking part of this head is m2's own; m1 looks at it.

**The test programs, SHA-256.** Old, dev `f47975323`: `fd9326a76a7f31ddb358c55923f2aa8a1ea57aa22493f33ebf376ec8048a365b`. New:

| Head | SHA-256 | Lines | Differ |
|---|---|---|---|
| crm-booking-3 `17a03809f`, batch 2 | `89f145d19fd2fbf66af7eab2648e99616e0ca2a1843ba873e225aad0316e68d4` | 16,094 | 0 |
| crm-booking-4 `45494a72a` | begins `cda2ab4cb9470f9b` | 16,094 | 0 |
| crm-booking-4 final `cdb43055f` | begins `75a25b0364b1616a` | 16,094 | 0 |
| the final head with a planted fault (a meeting no longer counts as an answer) | | 16,094 | **56 lines of the diff** |

The program is `docs/operations/by-use/crm-notices.rs.txt` on `claude/by-use-m2`.

**How:** as in the check of crm-booking-3: the same commands on both, on 24 invented sites with fixed seeds, fields left out or null, odd rows. This time the module's own tables were read at the end as well. **16,094 lines, all the same**; masked is only the test owner's random id.

| What m1 changed | What was asked | The same in both |
|---|---|---|
| a notice's receivers | confirm; the same key again; the same key with other words or the other kind (refused); keys with a space, a line break, Persian, empty, too long; nobody confirmed; every client named twice; seven steps of sending, one in quiet hours; stop before sending, stop in the middle, stop twice, stop an unknown one | answers, 811 rows in `crm_notice_to` with state, reason and receiver, 447 messages (359 SMS, 88 Bale) |
| the time of an offer's reminder | 1,443 offers, each asked twice | 80 sent, none twice; every opening and its reminder's time |
| the demo link | 2,064 openings: every tag, a repeat within ten minutes, one without recording, one after two hours, unknown and malformed tags, addresses that are none | 844 opened, 1,220 not found; the activities noted |
| a deal's stages | 600 deletions of deals | 241 deleted, 359 refused; what is left of the stages seen, the changes, the offers and the openings |
| the pin of a marked draft | 288 deletions of drafts | 211 deleted; 77 refused, a decided or marked one, and nothing of theirs is gone |
| all | the log | the same number of each event |

- **A new site:** `sqlite_master` of a site with crm alone is the same, text by text.
- **A broken business:** both answer an error or a refusal and send nothing.
- By reading: a key with a space or a line break is accepted as before, because the declaration calls it a program's text of 64 bytes, not an id.

**Not seen:** the server's own calls of `nudge_target`, first contact and the draft inbox (crm set 2), finding a business (set 1), times. The whole 22 parts were not run.
