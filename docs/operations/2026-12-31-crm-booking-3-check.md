# claude/crm-booking-3 against train/b2: who gets a message

**VOID.** This run compared the old program with itself (one shared cargo target). `docs/operations/2026-12-31-crm-booking-4-check.md` on `claude/crm-booking-4-check` takes its place, with programs checked to differ.

By session m2, 31 December 2026: a second look, by use, at m1's crm set 4 (notices and the offer's reminder). Old: train/b2 `f34ba46ea`. New: `aaa6d9914`. m2 wrote the booking part of this head, so this page says nothing about that part.

**How:** the same program of commands ran on both, on 24 invented sites with fixed seeds: 40 businesses each, up to 3 contacts and 1 or 2 deals a business, offers, activities and drafts. Any field of any row was sometimes left out or null; some deals were JSON but no record (`7`, `[]`, `null`), some named a business that is gone. Every answer, every message with its receiver and text, and the notes on the deals were written down: **5,584 lines, all the same.**

| What was asked | What it gave, the same in both |
|---|---|
| clients for a service notice, 364 | 252 by SMS, 76 by Bale, 22 closed by a no, 14 without a way |
| clients for an offer notice, 364 | 104 by SMS, 35 by Bale, 182 without consent, 22 closed by a no, 21 without a way |
| preview and confirm, also with fewer confirmed than listed | the same receivers, texts, parts and reasons |
| sending in five steps, one in quiet hours, some sites with a cap of 7 a day | the same messages |
| after confirming, before sending: three contacts say no, two change their Bale, two deals are lost | the same ones left out |
| the offer's reminder, 1,458 offers | 86 sent; not sent: 1,300 stale, 19 with a draft waiting, 16 without a mobile, 16 past the day's cap, 20 without an opt-out line, 1 closed by a no |
| the same reminder a second time | none twice |
| all messages | 266 SMS, 78 Bale |

**A row that is not JSON:** the database refuses such a contact, deal, activity or draft. A business can be stored so: both kinds of client list, and every reminder that reaches it, answer the same in both, an error or a refusal, and nothing is sent.

By reading: `nudge_target` on a `Read` and `target_in_write` on a `Tx` come from one macro, so both hold the same steps.

**Not seen by use:** `nudge_target` as the server calls it (the brief's card, the proactive scan) and the reminder's preview; its twin inside the write was. No times were measured here. crm sets 1 to 3 were not looked at.
