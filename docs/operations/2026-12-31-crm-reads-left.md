# The raw reads still in crm

By session m1, 31 December 2026, on `claude/crm-booking-4` `45494a72a`. Outside `src/sql` there were 55 raw reads; six are gone here, 49 are left. The writes have their own page (`direct-writes.md`, branch `steward`).

## Gone now

Release build, the whole command as a person waits for it, median of 21, two runs each, at 5,000 deals, drafts and activities:

| Read | Way | Before | Now |
|---|---|---|---|
| `outreach.rs` which message a reply answers (`log_reply`) | `Find` | 2.5 / 2.9 ms | 2.7 / 3.5 ms |
| `outreach.rs` the settings row to change (`settings_set`) | `Find` | 1.6 / 1.5 | 1.6 / 2.0 |
| `first_contact.rs` the text for a tag (`asset`, four callers) | `Find` | 27.6 / 25.4 | 28.1 / 27.9 |
| `outreach.rs` a business's waiting messages (`withdraw_waiting`) | `Find`, by its deals | 12.3 / 14.2 | **3.5 / 4.6** |
| `inbox.rs` the waiting drafts, and their count (2) | `src/sql/drafts_waiting.rs` | 15.1 / 16.6 | 14.9 / 15.5 |

The first two cost at most about half a millisecond more and the third one or two, about as much as two runs of one version differ by.

Compared with `45494a72a` on made-up data: 7,275 lines of answers, rows and events, also with fields missing, of a wrong kind and rows that are not JSON. The same, but for the wording of an internal error (41 answers).

Order: of two messages sent at the same instant the one with the later id counts, not the one written later. A business's messages are withdrawn deal by deal, not in the table's order.

## Left: records of this module (21)

| Read | Way | Why, or what it waits for |
|---|---|---|
| `outreach.rs` one row by id (`fetch`) | `Find`: `rows::record` exists | goes with its last caller; `evaluate`, `rules` and `finding_refusal` take a connection |
| `outreach.rs` a usable text (`usable_asset`) | `Find` | easy; its caller `rules` takes a connection |
| `prospect.rs` the newest look (`latest_finding`) | `Find`; equal times then go by the later id | its callers `finding_refusal` and `offer.rs` take a connection |
| `lib.rs` the settings (`stored_settings`) | `Find` | called with a connection all over the module, in `direct.rs` for other modules too |
| `outreach.rs` decided messages (`count_decided`) | not `src/sql` | a join and optional conditions, inside the write that approves: it must see what that write sees. By several `Find` and a sum in Rust: to be measured |
| `outreach.rs` queued drafts and what became of them (`settled`) | waits | joins the kernel's `outbox`: a kernel read of what became of a message |
| `notice.rs` who got a notice (the page) | waits | the same `outbox` |
| `said_no.rs` who said no (`closed`) | stays | measured on `claude/crm-closed-1`: slower where somebody said no, and other modules ask it in their own write. F's word |
| `direct.rs` a contact by phone, by Bale id, its fields, its business (4) | `Find` | public: other modules hand in a connection. First these calls take `Records`, or become a named read |
| `pulse.rs` eight reads of deals, drafts and activities | stays | measured on `claude/crm-3`, all together: 241 -> 459 ms at 5,000 deals. Into `src/sql` only once the pulse reads first and then writes |
| `offer.rs` the offer of a reply | waits | joins `crm_offer`, which is no record yet |

## Left: tables that are no records (28)

| Table | Reads | Waits for |
|---|---|---|
| `crm_offer`, `crm_offer_seen` | `offer.rs` 7, `nudge.rs` 3 | F: the first becomes a record; the second has a number as key |
| `crm_payment` | `payments.rs` 3 | F: it becomes a record |
| `crm_next_step` | `assess.rs` 3 | a record, or F's word: it holds a person's words |
| `crm_stage_since`, `crm_stage_change`, `crm_stage_seen` | `history.rs` 3 | the first two: `src/sql`, once declared; the third is read in a hook |
| `crm_outreach_seal`, `_draft_guard`, `_followup_opportunity`, `_direct` | `guard.rs` 3, `outreach.rs` 1 | read in hooks and inside the write: a side table's rows, once hooks can have them |
| `crm_notice`, `crm_notice_to`, `crm_notice_price` | `notice.rs` 5 | the first holds a person's words; the second is declared, but one of its two reads joins the first; the third has a number as key |

**The order I would take:** `rules` and `evaluate` on a `Tx` or `Read` (then `usable_asset`, `latest_finding` and most of `fetch` fall together); `stored_settings`; `history.rs` into `src/sql`; then the public calls of `direct.rs` with their callers.

## Gone since, on `claude/crm-reads-3` (from `claude/crm-booking-7` `8fa3e9fe6`)

Two raw reads: a usable text (`usable_asset`) and the newest look (`latest_finding`). `outreach.rs` one row by id (`fetch`) has its last caller in `offer.rs`, `deal`, which takes a connection for `may_offer`. What refuses a message is decided by `judge` over the facts alone, without a database; the limits are counted after it.

`crm.notice.clients` went the other way (`claude/crm-notice-fast`): by `Records` it was slower, so its three queries are SQL on the connection again.

For later, from m2: a deal stored as a number or a list makes `crm.outreach.log_reply` panic, before and after (`opp["next_follow_up"] = ...` on what is no object). The same holds for a business stored as a list in `crm.next_step.set`. No command stores such a row.

**What crm-reads-3 costs.** Its commit says two to four in a hundred; measured longer, that was mostly the machine. Each read alone, 5,000 deals, median of 401, the same with 1 and with 200 texts:

| Read | SQL | `Find` |
|---|---|---|
| a contact, a deal, a business, a draft by id | 0.044 ms each | 0.075 |
| the usable text by its tag | 0.043 | 0.077 |
| the newest look | 0.069 | 0.082 |

No read stands out: a check asks at most seven of these, so about 0.2 ms of 84. The whole commands, two programs in turn, four runs of 101 each, means:

| Command | `8fa3e9fe6` | crm-reads-3 |
|---|---|---|
| `crm.contact.closed`, whose code did not change | 78.1 ms | 78.4 |
| check | 83.6 | 84.4 |
| check, refused | 77.9 | 78.1 |
| approve | 87.3 | 88.5 |
| approve, refused | 80.8 | 81.3 |
| first contact, refused early | 76.9 | 77.3 |
| first contact, no step chosen | 76.9 | 78.3 |

One program's own runs differ by two to seven ms.

The server's tests that name crm, on `a1a7cd7ab`: all passed but `boundary_ratchet`, for fallen numbers alone (`outreach.rs` 6 -> 5, `prospect.rs` 1 -> 0).

**Measured once more, in turn** (8 rounds of 101, the first program changing each round), because an order can hide a difference. The medians, and in how many rounds the new one was slower: check 87.4 -> 89.7 ms (7 of 8), approve 92.2 -> 93.0 (6 of 8), approve refused 85.2 -> 86.0 (5 of 8); check refused, first contact and the unchanged `crm.contact.closed`: no difference. So a check and an approval that go through cost 1 to 2 ms more, and the single reads above explain only 0.2 of it.
