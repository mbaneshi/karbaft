# The direct writes of crm, booking and shop

For: 5 (every evening by 20:00 Tehran), m1, m2, steward worker 1, F. The goal, the founder's order as F worded it (31 December, 04:06 UTC): **no unnamed write.** Each goes through the kernel, or stands in the list of exceptions with its reason.

## 2 January, 19:30 Tehran: four numbers for the whole repository

Counted on dev `0988a658e` (#1676, tag v0.18.63; `main` points to it).

| | 1 January | 2 January |
|---|---|---|
| 1. rows of LEAVES.md still to leave, of 20 | 8 | **0** |
| 2. their lines | 8,618 | **0** |
| lines outside the kernel whose SQL writes, the files service apart | 136 | **135** |
| of these, held by the guard (`SQL_WRITES_OUTSIDE_THE_KERNEL`) | 87 | **84** |

**Read number 1 and 2 with care: the rows are closed, not emptied.** What stays was counted into the "Stays" rows: server 15,826 → **20,173**, kernel 32,281 → **33,973**.

**3. Where the 135 stand:** engine 40, modules/crm 33, hub 13, visits 10, modules/charges 8, modules/shop 7, plans 7, site 4, modules/knowledge 4, modules/content 3, modules/mcp 3, daftar 1, packs 1, server 1. **4. With a name by folder rule:** engine 40, plans 7, site 4, visits 10, and the files service's 17 apart. The rest were not split into named and unnamed tonight.

**Since yesterday:** engine 38 → 40 and files 16 → 17 (the sweep's taking of a cut-off upload, said with its reason); crm 34 → 33; server 3 → 1. **crm, booking, shop:** 34 → **33**, 0 → **0**, 7 → **7**. The set of the "no" and the sweep (`claude/sweep-one-head`) are both in dev.

**What was answered:** `F` closed the last rows (their reasons stand in LEAVES.md). **What blocks:** `outbox_id` waits for `F`; offers as records waits for the founder. Before a site is upgraded to v0.18.63, its note asks for a count of what the next clean-up will delete (`karb retention-count`).

## 1 January, 19:30 Tehran: four numbers for the whole repository

Counted on dev `9f7de4005` (#1672). Yesterday's numbers counted again the same way on `63894ae23`: 172, the same as written yesterday.

| | 31 December | 1 January |
|---|---|---|
| 1. rows of LEAVES.md still to leave, of 20 | 12 | **8** |
| 2. their lines | 29,817 | **8,618** |
| lines outside the kernel whose SQL writes, the files service apart | 172 | **136** |
| of these, what the guard still holds to 0 (`SQL_WRITES_OUTSIDE_THE_KERNEL`) | | **87** |

The rows still to leave: agent and brief 2,631, members and plans 1,473, page builder 1,244, control room 999, booking 823, languages 822, files 457, wallet's shop front 169. **A line that left its row is not a line that is gone.**

**3. Where the 136 stand:** engine 38, modules/crm 34, hub 13, visits 10, modules/charges 8, modules/shop 7, plans 7, site 4, modules/knowledge 4, modules/content 3, modules/mcp 3, server 3, daftar 1, packs 1. **4. With a name by folder rule** (a store folder of a shared program, each function saying why): engine 38, site 4, plans 7, visits 10, and the files service's 16 apart. The other lines were not split into named and unnamed again tonight.

**Gone since yesterday:** fleet 8 → 0, licenses 16 → 0, channels 3 → 0, charges 10 → 8, crm 45 → 34, engine 43 → 38, server 5 → 3. **New places: plans 7 and site 4.** These are tables that stood in the kernel and moved to folders of their own, as far as a look at their table names says; not counted as new writes.

**crm, booking and shop (by the guard):** crm 45 → **34**, booking 0 → **0**, shop 7 → **7**. The set of the "no" (`claude/no-set` 936ea09ee, with crm-writes-left) is not in dev: by m1's count it leaves 26 in crm, 25 with a reason and one without.

**What was answered today:** the founder, in m1's window (as m1 reports): the four turned tests stay with the new expectation; the guard on the two deletion hooks may name one exception, the crm's deal. **What blocks:** the set of the "no" waits for 13's repaired head; the sweep (`claude/sweep-one-head` 63376ae52) waits for a release the founder approves; `offers as records` waits for the founder; `outbox_id` waits for F.

## 31 December, 19:30 Tehran: four numbers for the whole repository

Counted on dev `63894ae23` (#1596). Lines of the source, by the guard's own function (`debt_guard.rs`); the rows and their lines from `LEAVES.md`. "Midnight" is dev `54a933235`.

| | Midnight | Now | On branches |
|---|---|---|---|
| 1. rows still to leave the server and the kernel, of 20 | 20 | **12** | |
| 2. their lines | 60,462 | **29,817** | |
| 3. + 4. lines outside the kernel whose SQL writes | 204 in the morning | **172** | batch 8: 171, batch 9: 162 |
| 3. of these without a name | | **114** | |
| 4. exceptions by name | | **58**, and 16 of the files service apart | |

**Read number 2 with care: a line that left its row is not a line that is gone.** Much of it stands in libraries now: `karb-packs` 5,593, `karb-theme` 2,968, `karb-files` 1,484, `karb-markdown` 1,115, `karb-words` 897, `karb-visits`, `karb-pages`.

**3. Without a name, by place:** engine 43 · crm 21 · hub 13 · fleet 8 · shop 6 · licenses (deriving) 6 · server 5 · charges 4 · channels 3 · mcp 3 · daftar 1 · packs 1.

**4. By name:**

| Lines | What | Why, and until when |
|---|---|---|
| 12 | `crm_offer` 11, the count of presses 1 | become a record, after the founder's yes (m1's plan) |
| 10 | `karb-visits`, its own tables, in `src/store/` | F's rule for shared programs |
| 10 | the licences' import | F: stays |
| 8 | crm's one-time statements at a start | F |
| 5 | `charges_line`, the money ledger | F |
| 4 | `knowledge_chunk` and its search index | free text and a virtual table |
| 3 | `content_publication` | becomes a record |
| 2 | `crm_payment` | becomes a record |
| 1 each | the lease's title, a contact's "no", `shop_order_counter`, `crm_outreach_direct` | F's half page (`hook.set`) for the first two; order numbers; `tx.run` |

**Added to the list today:** the files service's 16 (they stood in the kernel, where nobody counted them; none is new), `karb-visits` 10 (the same, from the server), `crm_outreach_direct` 1 (F: until `tx.run`). **None of them is a new write.** With batch 9 comes one that is: a start-up statement that puts the keys of old replies right.

**crm, booking and shop, from 66 statements this morning (43 + 15 + 8):**

| | Morning | In dev | On branches |
|---|---|---|---|
| booking | 15 | **0** | |
| crm | 43 | **37** | 27 with batch 9; 26 with `claude/crm-writes-left` |
| shop | 8 | **7**, the order counter by name among them | |

**What F answered today:** the record hook's `before`, `command`, `append` (in) · `tx.run` for a module's table inside another's write (accounts builds) · the step's hold stays beside `PROGRAM_FIELDS` · a declared column no stricter than its source (a test, in dev) · one bad row doesn't stop a timed job (a test and five repairs, batch 9 and after it).

**What blocks:** crm's offers wait for `GOES_WITH` and the founder's yes. The engine's 43 have a plan: F's rule for a run's journal (`docs/answers.md`, a21686a8a), a third kind for the engine alone; they are **by name when they stand in one folder**, each with its reason; engine-spec builds it after its three steps. Until then they count as without a name.

## The number, every evening

Write statements in the module's source, by the steward's list below; one-time statements in `SETUP` and tests apart.

| When | Module | Left | Through the kernel | Exception by name |
|---|---|---|---|---|
| start, 31 December, 04:08 UTC (train/b2 `f34ba46ea`) | crm | 43 | 0 (2 on `claude/set-rows`) | 0 |
| | booking | 15 | 0 | 0 |
| | shop | 7 | 0 | 1, the order counter |
| | **together** | **65** | **0** | **1** |

**In dev since batch 3 (#1572, 07717a742, 31 December, 08:25 UTC): 16 of the 66.** crm 6 (43 -> 37), booking 9 (15 -> 6: `appointments_hold_code` 8, `appointments_slot_alert` 1), shop 1 (7 -> 6). The guard's own count of lines: 204 -> 188. **In dev since batch 6 (#1593, 7dda0aa75, 31 December): booking's last 6 (6 -> 0).** Booking writes nothing past the kernel any more. **On a branch: crm's hooks,** `claude/batch-9`: crm 37 -> 27.

**For whoever joins `claude/set-rows` c6f469aa3: not alone.** m1 found that it declares `crm_notice_to` before the module's own DDL, so a NEW site gets the table without `CHECK (state IN (...))`. Repaired in e0b485039 on `claude/crm-writes-1`, with a test. Existing sites are not touched by it.

A statement counts as "through the kernel" only when it is in dev; what stands on a branch is in brackets.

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
- `goes_with` removes the row when the record is removed: a test for that. It does so BEFORE the record's own deletion hook runs: a hook that still reads the row can't have it (`crm_outreach_draft_guard`, `crm_outreach_followup` stay for that reason, m1).
- The declaration stands after the module's own DDL at boot; a new site's `sqlite_master` is the same before and after.
- A key that is taken: `add_row` answers `false`, SQL gave an error. Each caller keeps today's answer.
- Tests before and after with the same answers; `SQL_WRITES_OUTSIDE_THE_KERNEL` falls with the piece.

**G's form for the next ones** (31 December, `claude/g-answers`): no new event, and if `commit` asks for one, stop and ask · read the number that comes back; where one row is expected, anything else is an error · where zero rows is normal, say why · say in the commit since when the table's shape is the same · a test that is green on the code before too and looks at the neighbour's row · `kept_for_ever` only with a true reason, otherwise `goes_with`.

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

## F's order (31 December, 04:06 UTC), and what of it fits today

a) what is done on branches goes in; b) the simple side tables; c) hooks on `Tx`, a kernel step with one maker; d) tables with text become records after the change of shape.

Under b) F names six of our tables. By the code on train/b2 three of them don't fit yet, and move to c):
- `appointments_job_at`: `put` runs inside the booking's hook too, with a bare connection.
- `crm_stage_change` and `crm_stage_seen`: written in the deal's hook; only the removal of `stage_seen` falls today. `stage_change` also has a counted number as key.
- `crm_offer_seen`: the update fits; `add_row` can't give a number as key.

## What F has said already (31 December, 00:52 UTC, `docs/answers.md`)

- **Side rows inside a hook: yes**, for tables of the same module, together with its first user from crm or booking. The deletion hook gets a new form as well. `goes_with` on the tables comes first: done where it fits (`claude/crm-booking-4`). The first users are ready to name: `appointments_occupancy`, `appointments_job_at`, `crm_outreach_draft_guard`, `crm_stage_seen`, `shop_order_move`. The calls are written: `claude/hook-side` 318db8a5d (`accounts`), F2 reads. **None of our hooks can move on them alone:** each does something more, and a hook moves whole. The table stands on the team page; the next step to ask F for is `at` and `cancel_key` on `RecordHook`: booking's five.
- **Rows the database numbers itself** (`crm_stage_change`, `crm_outreach_direct`): SQL stays and is counted. So they belong in the column "exception by name" once F says so by name.
- **What holds a person's words or money:** a record, after the change of shape.

## Questions to F

1. **Side rows inside a record hook.** (F: it is step c, hooks on `Tx`; one maker, F names the form.) Six tables of three modules write there (crm, booking, shop), 11 statements: the largest group after the offers. `RecordHook` has the connection inside and hides it; may it get `add_row`, `set_rows`, `drop_rows` for tables the module declared? Three modules want it: enough consumers by KERNEL.md.
2. **A number as key** in `add_row`: `crm_offer_seen` and `crm_notice_price` (and `knowledge_chunk`).
3. **`crm_next_step.reason`** is a person's sentence, and also stands on the deal's record. Is the copy in the side table needed? Without it the table could be declared.
4. **Side rows that go after the hook.** The kernel takes them away before `on_deleted`; the hook of an outreach draft reads two of its side rows to refuse the deletion of a decided draft. May they go after the hook, or may the hook be handed what was there? It frees two removals (m1).
