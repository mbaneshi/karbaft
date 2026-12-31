# The direct writes of crm, booking and shop

For: 5 (every evening by 20:00 Tehran), m1, m2, steward worker 1, F. The goal is the founder's: 0 writes outside the kernel.

## The number, every evening

Write statements in the module's source, by the steward's list below; one-time statements in `SETUP` and tests apart.

| When | crm | booking | shop | Together | In dev |
|---|---|---|---|---|---|
| start, 31 December, 04:08 UTC (train/b2 `f34ba46ea`) | 43 | 15 | 8 | **66** | |

`SETUP` of crm holds 8 more. 5 counts 108 for all modules.

## What can go today, without a new form

| # | Who | Table | Statements | How |
|---|---|---|---|---|
| 1 | m2 | `appointments_hold_code` | **8**: confirm.rs 150, 212, 268 · due.rs 180 · hold.rs 250, 456 · release.rs 50 · model.rs 672 | side table with `goes_with` the booking (the kernel then removes the row with the record: model.rs falls); `drop_rows`, `set_row`, for 456 `add_row` then `set_row` |
| 2 | m2 | `appointments_slot_alert` | **1**: due.rs 451 | `add_row`, key a `Day` |
| 3 | m1 | `crm_notice_to` | **3**: notice.rs 570, 617 (done by F2 on `claude/set-rows` c6f469aa3) and 467 | `add_row`; a `false` must stay the error it is today |
| 4 | m1 | `crm_outreach_draft_guard`, `crm_outreach_followup`, `crm_outreach_followup_opportunity`, `crm_stage_seen` | **4** removals: guard.rs 291, 292, 293 · history.rs 94 | declared with `goes_with` their record; the writes in the hooks stay. `followup.reason` only if the program names it, not a person |
| 5 | m1 | `crm_offer_seen` | **1**: nudge.rs 266 | `set_rows` |
| 6 | worker 1 | `shop_claim_noted` | **1**: order_commands.rs 632 | `add_row` answers whether it was the first, as today |

**18 of 66.** Rows 1 and 2 are the first piece (9 statements), rows 3 to 6 the second (9, on `claude/set-rows`).

## Rules for a piece

- One commit for each table; the schema unchanged: the module's own DDL stays first and the declaration comes after it, as F2 did for `crm_notice_to`.
- Before declaring, look at what real rows hold: `Id` takes no spaces and at most 100 bytes, `Hash` 128, `Moment` only RFC 3339. A value that is written today and would be refused tomorrow is a change of behaviour: say it, don't pass over it.
- `goes_with` removes the row when the record is removed: a test for that.
- A key that is taken: `add_row` answers `false`, SQL gave an error. Each caller keeps today's answer.
- Tests before and after with the same answers; `SQL_WRITES_OUTSIDE_THE_KERNEL` falls with the piece.

## What waits, and for what

| Statements | Table | Waits for |
|---|---|---|
| 11 | `crm_offer` | by name outside (F): becomes a record |
| 2 | `crm_payment` | the same |
| 4 | the count of presses, the offer's reply, a contact's "no" (offer.rs 140, 154, 171; said_no.rs 146) | F's half page on silent writes; the reply is removed inside a hook |
| 11 | `crm_outreach_draft_guard`, `_followup`, `_followup_opportunity`, `crm_stage_seen` (the writes), `appointments_occupancy` (3), `appointments_job_at` 2, `shop_order_move` (2) | **side rows inside a record hook** |
| 4 | `crm_offer_seen` (add; two removals in hooks), `crm_notice_price` | a side table with a NUMBER as key: `add_row` takes only a text key |
| 5 | `crm_next_step` (4), `crm_notice` | they hold a person's words: a record, or F's word |
| 5 | `crm_outreach_seal` (2), `crm_outreach_direct`, `crm_stage_change` (2) | no key, or a key the database counts up |
| 1 | `appointments_job_at`, the clean-up | a removal that asks a second table |
| 5 | shop: `save` (2), the order counter, removal of claims by order, the claim's order (order.rs 436, 437, 647, 695, 969) | silent writes and hooks; the counter stays by name |

## Questions to F

1. **Side rows inside a record hook.** Six tables of three modules write there (crm, booking, shop), 11 statements: the largest group after the offers. `RecordHook` has the connection inside and hides it; may it get `add_row`, `set_rows`, `drop_rows` for tables the module declared? Three modules want it: enough consumers by KERNEL.md.
2. **A number as key** in `add_row`: `crm_offer_seen` and `crm_notice_price` (and `knowledge_chunk`).
3. **`crm_next_step.reason`** is a person's sentence, and also stands on the deal's record. Is the copy in the side table needed? Without it the table could be declared.
