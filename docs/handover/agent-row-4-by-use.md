# The morning's cards asked by named reads, by use (31 December 2026)

Old program beside new, made-up data, a stand-in SMS gateway on the same machine (no real provider). **All 26 steps gave the same result.**

| | Commit | Target folder | SHA-256 of `karb` |
|---|---|---|---|
| old | `eee4bf586` | `tgt-en-new` | `6395b77b38e73d2d374f29687d2f54c153bfd79376c5c807c692e6c153e2390e` |
| new | `3803cbdd5` | `tgt-ar` | `25044c3cdfee6d9649cf4e39388aa6982ac9a18faf90427ae01200ac79cd071a` |

Debug builds, default features. Compared after each step: the answer; the proposals, the scan's cases, the outbox, bookings, offers and deals, without times, hashes and booking codes, ids renumbered; at the end, the schema.

| Pressed | Result, the same on both |
|---|---|
| A booking waits, rules off; before the card hour | No card. |
| Appointments off, then on | No card, then one; a second scan adds none. |
| Card approved, then pressed again either way | One SMS; `approval.decided`. |
| Booking approved elsewhere, then the card pressed | `stale`; nothing sent. |
| Already approved; for the day after | No card. |
| Card dismissed | Does not come back. |
| Two scans at once; one card approved twice at once | The same; the card is approved once. |
| Offer not opened; opened today | No card. |
| Opened days ago, outside working hours; CRM off; then on and open | No card, no card, one. |
| Reminder approved, then again | One SMS; `approval.decided`. |
| They answered, then the card pressed | `stale`; nothing sent. |
| They said no; the day's limit reached; room again | No card, no card, one. |
| A reminder for it already drafted elsewhere | The same. |
| Old program on the file the new one wrote | Scans, approves a waiting card; `karb audit verify` passes (132 events). |

Set directly in the database: the booking's waiting state, the age of the offer's opening, the working hours' change, the other draft.

Not pressed: the request (lead) card, which this change does not move; the inbox page in a browser.
