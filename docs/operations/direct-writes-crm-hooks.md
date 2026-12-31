# crm's hooks without a connection: what each needs

For F, accounts and steward. By m1, 31 December 2026. crm as in `claude/crm-reads-4` `993c4e445`, the kernel as in `claude/hook-side` `8fc68a3b0` with `claude/hook-add-rows` `13d826120`. **Read, not tried:** no code was written. No table's shape changes here; two columns would hold a digest where they hold a sentence today, and that is asked below.

## Where it stands (31 December, 14:10 UTC, `claude/crm-hooks-5` on `claude/hook-three` `62da60d84`)

| | |
|---|---|
| The settings' hook | **whole** |
| The draft's hook | **whole**: 7 direct writes gone. An update that comes without `before()` is refused (F's wish) |
| The deal's created and updated | **whole**: the stage history by `append`, `set_row` and `add_row`, 2 direct writes gone, and 1 on `claude/crm-writes-left`. 37 -> 27 |
| The deal's deleted | keeps the connection until the offers are records |
| `crm_next_step` | compared by `before()` and by the names of the three commands that choose; **still written** for one more version. Then `PROGRAM_FIELDS` takes over |
| `crm_outreach_direct` | looked at, stays until step 7: next section |
| The contact's "no" | waits for F's half page on `hook.set` |
| The business, an offer's press | wait for the offers to be a record |

**By use**, `62da60d84` against `3e9bec3d1`, a folder and a target each. The seal and the copy of the marked reasons are left out: they differ on purpose.

| Scenario | Lines | Differ | Old program | New program |
|---|---|---|---|---|
| `crm-history` (new: every command that moves a deal or chooses its step) | 31,945 | 0 | `53dad5e9d296` | `c6a24b11f9d1` |
| `crm-generic` | 49,005 | 0 | `4a732d24e43e` | `d9596ec1ff67` |
| `crm-side-tables` | 52,978 | 0 | `4120ac7170c0` | `ce71e4c99215` |
| `crm-approve` | 27,850 | 0 | `d9f43b7b5839` | `44257c21818e` |
| `crm-prospects` | 12,441 | 0 | `555548d0c415` | `1c3bb0bf881b` |

Planted faults, all seen: the guard's row gone before the refusal reads it; the generic update in the list; a changed reason; a moved draft; a pin left behind;
a command missing in each of the two lists; a wrong `from`; every write noted as a move; the last stage not written; the deal's reason left free.

**There and back on one file,** whole programs, v0.18.58 (`9e149a2cc060`) and this (`d44057de06f0`), in turn: old, new, old, new, old, new. 283 checks, all ok
(`docs/operations/by-use/crm-old-site.py` on `claude/by-use-m1`). Whichever program made it: a follow-up's text is edited, its reason, deal, state and life are kept; a decided draft stays
decided; a deal whose step was chosen is edited and moved, its step kept, the move noted once. No start changes a row.

**Times**, 5,000 deals and drafts, old and new in turn, the first one changing each round, 8 rounds; milliseconds, medians (`5daebce69968`, `7a224395ced7`). `before()` is asked in the edit of a draft
through the form and in every edit of a deal, not in an approval or for the settings:

| | Old | New | Difference per round | Slower in |
|---|---|---|---|---|
| form: create | 1.34 | 1.35 | +0.02 | 4 of 8 |
| form: edit | 1.24 | 1.17 | -0.09 | 2 of 8 |
| form: delete | 1.21 | 1.19 | -0.05 | 2 of 8 |
| reject | 1.46 | 1.25 | -0.19 | 0 of 8 |
| erase | 1.96 | 1.74 | -0.16 | 0 of 8 |
| settings | 1.47 | 1.25 | -0.21 | 0 of 8 |
| deal: edit | 1.26 | 1.26 | +0.00 | 4 of 8 |
| deal: move | 1.22 | 1.23 | +0.00 | 4 of 8 |
| deal: step | 1.44 | 1.39 | -0.06 | 1 of 8 |
| approve | 92.36 | 92.54 | -0.62 | 3 of 8 |

**Two things behave otherwise, both wanted.** A deal whose step and copy had come apart could not be saved at all; it can be now, its step unchanged. A draft's old copy of its reason goes with
the draft at once.

## Batch 8 against batches 6 and 7: the four scenarios that differ

`ac23fa5b2` (old) against `bdd89cdfa` (new), with the scenarios as they stand on the branch `steward`. **No difference needs a repair.** Two show the copy that is no longer written; two come from rows the scenario
writes by SQL and no program of ours leaves. Both of those were run once more with the same rows completed the way the program completes them: **0 differ**.

| Scenario | What differs | The stored state | Can a program have left it? | Which side is right |
|---|---|---|---|---|
| `crm-generic`, 52,469 against 52,397 lines | only `crm_outreach_followup`; without that table and the seal 0 of 49,005 | the copy of a marked draft's reason. The scenario writes it by SQL; a reject then changes the reason and the old program changes the copy too | yes, every version before | both. The new one writes the copy no more and doesn't read it; the version before fills it again when it starts, and corrects it |
| `crm-side-tables`, 120 lines | the same table; without it 0 of 52,978 | the same | the same | the same |
| `crm-notices`, 50 deletions now refused, 33 now go | the draft's guard row is there; **the copy and the pin don't agree**: drafts 1 and 2 have a pin and no copy, draft 7 a copy and no pin, and the record itself carries no marker at all | "is it a follow-up?" when a draft is deleted: the old hook asks the copy, the new one the pin | **no.** Every write of a marked draft makes both, and every start fills both from the record | neither: the rows contradict the record. With the marker in the record and the program's own start-up text run: 16,322 lines, 0 differ, 100 deletions go and 188 are refused in both |
| `crm-reads`, 149 `log_reply` | the scenario sets `next_step` on all deals by SQL, without the row in `crm_next_step` | a deal whose step and copy have come apart | **no** command does: the step and the copy are written in one transaction, and the hook refused every other way | **the new one.** The old program refused every edit of such a deal with an internal error; the new one saves it and keeps its step. F named this and agreed. With the copy beside the step: 7,540 lines, 0 differ, 807 replies noted |

Programs: old `f321b7628939` `2e62850ff1c0` `c9c7081f3eaa` `1e52292e6214`, new `e7381b5459ba` `6077819c9c0e` `961ca0a31b8c` `b1c4334604d8`; completed: notices `143b27fd389a` / `b455c168b308`, reads `ac29887712a8` / `675119796e4e`.

**A draft without its guard row** is not among the differences: both programs take it as decided and neither edits nor deletes it through the form. On a site it can't stay so: each start gives every draft
its row, worked out from the record (state, `decided_at`, `outbox_id`). A decided draft from before the guard gets "decided", and a person sees what they saw before. In v0.18.35 (the
customers' sites), 36, 40, 50, 55 and 58 the guard, the copy and the pin stand together with their start-up text, and the step with its copy. The one marked draft that gets no pin names no deal; the type demands one.
Not looked at: a real site.

**An old site, asked by itself** (`crm-old-drafts`, `358e9df48c05` against `e780ed53da75`): 72 drafts from before the guard, the copy and the pin: three marked reasons and three plain ones; the deal there, gone, or never named;
undecided, without a state, rejected, sent. Then the start-up text, and each is edited, given another reason, moved, decided, deleted, rejected and erased.

- The deal is there, or **was gone when the pins were filled: the same in both**. The pin is taken from the draft's own field, so a deal that is gone gets one too.
- Marked, undecided and naming **no deal at all**: 6 of the 72. The old program refuses to delete, reject or erase it, so it stays for ever; the new one lets a person delete it. The type demands a deal, so no command
  can have stored one. It counts for no deal, so nobody gets one message more by its going. I would leave it.

## The 27 that are left (`claude/crm-writes-left`, on `claude/batch-8` `bdd89cdfa`)

**1 January, on `claude/no-closes-chat` cb3f318f3: still 27, counted again.** The set of the "no" added no direct write. Two of them, an offer first opened and the price of an SMS, are done by worker 1
(`ff8ba3e1c`, in `claude/kernel-can` and `train/11`), so 25 once both are in. Of those 25 nothing can go without somebody: 13 wait for the offers as a record (the founder), 3 for the press with them, 4 for one release, 1 for `hook.set`,
1 for `tx.run`, 3 for a stored shape (a notice's text, payments).

The commit here, by use against cb3f318f3: `crm-history` 31,945 lines, 0 differ (`14657efb4936`, `9e973b50143d`); `crm-side-tables` 54,177, 0 differ (`878638e8bc01`, `584f0f9334bb`). The planted fault was seen on the
same code on `batch-8`; not planted again.

Counted in the source, start-up texts apart. It was 37; the draft took 7, the stage history 3.

| How many | What | Where | What it needs |
|---|---|---|---|
| **4** | the copy of the step: choose, claim, release, forget | `assess.rs` | **one version of waiting** (F): the version before asks it. Then the copy goes. What a deal's claim to a rejection says (`rejected_business`) still needs a place: a declared table with the flag alone, or a field the program fills |
| **1** | the contact's "no" on the business | `said_no.rs` | **`hook.set`** (F's second door), not built yet |
| **2** | an offer first opened; the price of an SMS | `nudge.rs`, `notice.rs` | **one line in the kernel:** both tables have a number as key, and `add_row` takes a text and refuses it |
| **1** | the count of messages beside the drafts | `direct.rs` | **`tx.run`**: it stands in the writes of booking, channels and leads too |
| **3** | the press's own rows: count, keep, remove | `offer.rs` | **a page that runs a command.** A public page can only run `<type>.intake`, which makes a record first. F: the press is a command, not a record |
| **8** | the offer: save (2), ready, close the one before, withdraw or remove (2), sent, tasked | `offer.rs` | **the offers become a record: a stored shape, the founder's** |
| **5** | with them: first interest at a press; offers and openings gone with their deal (2) and with their business (2) | `offer.rs`, `nudge.rs` | the same |
| **1** | a notice's text | `notice.rs` | **a stored shape:** a person's words, so a record |
| **2** | a payment, and its taking back | `payments.rs` | **a stored shape**, and money: last |

### What can go now

**Without anybody: one, and it is done.** The stage changes of a deleted deal go through the kernel, in `deleted` beside `on_deleted`. The trait says a type writes one of the two; until the offers are
records the deal has both. For F's yes; if no, that commit is left out and nothing else changes.

**With one line of the kernel: two.** `add_row` and `row` give the key as a text; where the declared key is `Column::Number` they would read it as a number. Both tables are ready:
`crm_offer_seen` is declared already and `crm_notice_price` is two numbers. It is `accounts`' file, so I ask and don't write it.

**Everything else waits for a door or for the founder.** Of the 27, 13 hang on one thing, the offers as a record, and 3 more on the press, which belongs to them. That is the piece worth planning.

### My proposal, in this order

1. F's yes to the commit here; the number as key from `accounts`; then I move the two. An hour.
2. While `hook.set` is built: **the plan for the offers as a record**, on paper, for F and then the founder: which fields, what becomes of the number an offer has today (it stands in the log and in the
   presses), the address and its token (never in the log), how the old table is carried over and how the version before still reads it. No code before the founder's yes.
3. `hook.set`: the contact's "no", with its three conditions below.
4. After the next release: the step's copy.

### `crm_outreach_direct` and `append`: not before step 7

One `INSERT`, in `direct::queue`: a row for each message sent beside the drafts, which the daily cap counts. The table fits: declared with `counted("id")`,
`decided_at` a moment and `source` a program's word, a site starts, and `append` from a write of crm's goes through.

**But most of its writes are not crm's.** `queue` is reached from four modules' transactions:

| Whose write | By |
|---|---|
| crm | a notice (`notice.rs`), a reminder (`nudge.rs`) |
| channels | sending, and answering (`send_sms`, `send_bale`, `send_answer`) |
| leads | the follow-up (`send_sms`) |
| booking | approving (`send_sms`) |

Tried: `append` from channels' own transaction answers "crm_outreach_direct is not a declared table of this module". That is the rule working. The message
and its count must stand in one write, so the count can't move to a write of crm's afterwards: two sends could then both pass at one below the cap.

Moving only crm's own two would leave the `INSERT` where it is and put a second writer of the same count beside it. No line of SQL would fall. So it stays, with this reason, and
goes with `check_sms`, `send_sms`, `send_bale` and `send_answer` when another module can run a command of crm's inside its own write (F's `tx.run`).
Then it is four lines.

## What F decided (08:57 UTC, `claude/f-answers`), and where it changes this page

Where the text below says something else, this holds.

- **No digest.** `hook.before()` gives an update the record as it was. "Is the sentence still the same?" needs no copy.
- **It covers both places, old rows too.** The draft's reason and the deal's step and reason both stand in the record itself, and `before()` comes in today's form of the type: a deal stored without a next step reads as "none" and empty, which is what a form sends back. One thing gets looser, rightly: today a deal whose row in `crm_next_step` disagrees with the deal refuses every edit; then it can be edited.
- **`crm_next_step` waits one version.** This version compares with `before()` and still writes the copy, or the version before would refuse a deal whose step was chosen since. The order starts with the settings.
- **`crm_outreach_followup` is no longer written;** the version before fills it again when it starts.
- **`hook.command()`** by each command's `NAME`, one list beside the rule, and a test through every command. The seal's table stays, unused.
- **`append`** comes on `Tx` and on the hook. **The contact's "no"** gets `hook.set(type, id, fields)`, which checks only those fields; until then it stays one named write.
- After a deletion the draft's hook asks two rows: the guard (decided?) and the pin (marked?). So **the pin too is `kept_for_ever`**, not `goes_with`.

**Is there a marked draft without a pin? No, by every way I could find.** The two tables came in one commit (`a02cff029`, 19 December), and every reject since then kept the marker. The start-up text fills missing pins at each start. Run on 260 made-up old drafts (13 reasons, 5 forms of the deal, 4 states), twice: 100 marked, the same 100 the hook would call marked. The only ones without a pin name no deal at all, and the type demands one, so no command can have stored them. Not looked at: a real site.

**The answer as I gave it: no hook of crm goes whole today.** A hook without a connection can't keep one line of SQL, so each waits for its last line.

| Hook | Its last obstacle | Direct writes it holds |
|---|---|---|
| outreach settings | A | 0 of its own; it takes the seal |
| **outreach draft: first of the big ones** | A, and word 1 | 7, two of them (the seal) shared with the settings |
| contact | B | 1 |
| deal | the offers, C, and word 2 | 6 |
| business | the offers, and word 2 | 3 |
| an offer's press | the offers, and B's half page | 4 |
| activity | has no hook | 0 |

## What is asked

**From the kernel (F)**

| | One sentence | Frees |
|---|---|---|
| **A** | `hook.command()`: the name of the command this write belongs to. `create_in`, `update_in`, `delete_in` and `remove` have it in hand already, for the log | the seal: 2 writes, a table, and the settings' hook whole |
| **B** | F's half page on silent writes: a hook writes **another** record of its module, with an event | the contact's "no" |
| **C** | `append(table, values)`, which F has named already for `charges_reminder`, also on the hook | the stage changes |

**A word on two columns (F; the founder, if it counts as a stored shape)**

1. `crm_outreach_followup.reason` holds the SHA-256 of the sentence, not the sentence.
2. `crm_next_step.reason` the same.

Both are copies: the sentence itself stands on the draft and on the deal. The hooks only ask whether it is still the same, and a digest answers that. A side table takes no person's words, so while the sentences are there neither table can be declared, and a hook without a connection can't even read them. As `Hash` both can. The columns, their type and their names stay.

- crm has no digest function today; booking has its own (`confirm.rs`, with the crate `sha2`).
- **Old rows need no conversion:** the comparison takes the digest or the sentence itself; the next write of the row leaves the digest.
- The start-up text that fills `crm_outreach_followup` writes the sentence again at every start (`DO UPDATE`). It must become `DO NOTHING`.
- **Going back to the version before:** for the drafts nothing happens, its start-up text puts the sentences back. For the deals it goes one way: that version compares the column with the sentence and would refuse to edit a deal whose step was chosen since.

## The draft, line by line

Three hooks: created, updated, deleted. They keep a decided message from being forged, edited or removed through the generic commands.

| Today | With the hook's calls | |
|---|---|---|
| `INSERT` and `DELETE` on `crm_outreach_seal`, `COUNT` after | no table: the write is let through when `hook.command()` is one of the commands that decide | **A** |
| read `crm_outreach_draft_guard` | `row(guard, id)` | there |
| `INSERT … ON CONFLICT DO UPDATE` on it | `row`, then `add_row` or `set_row`; anything but `true` is an error | there |
| read the stored `reason` and compare | `row(followup, id)`: its presence says the draft is marked, its digest whether the reason is the same | word 1 |
| `INSERT … ON CONFLICT DO UPDATE` on `crm_outreach_followup` | `add_row` or `set_row` with the digest | word 1 |
| read the pinned deal; `INSERT … DO NOTHING` | `row(pin, id)`; `add_row`, where `false` is right: a pin never moves | there |
| deleted: two reads, two refusals, two `DELETE` | the same with `row` and `drop_rows` | there, see below |

**The seal.** The table has no key, so it can't be declared, and giving it one is a change of shape. It says only: this write comes from one of ours. All of crm's own writes of a draft are sealed, in three places. The commands: `crm.outreach.draft`, `approve`, `reject`, `mark_sent`, `erase`, `reconcile`; `crm.pulse.run`, `crm.referral.ask`, `crm.next_step.set`, `crm.prospect.file`, `crm.import`. Settings: `crm.outreach.settings_set`.

- What gets weaker: a seal opens one write, a name opens every write of that command. So the names stand in one list, beside the rule, and a test goes through every command that writes a draft.
- `SealGuard::done` goes with it: nothing is left behind that could stay unused.

**What the refusal reads when a draft is deleted.** Rows that go with their record are gone before `deleted` runs; the refusal would then find nothing and could not tell a decided draft from an open one. So these two tables are **not** declared with `goes_with`. They are `kept_for_ever`, "until its draft goes: the hook must read it first to refuse", and the hook drops them itself. `crm_offer_seen` stands declared like that today. The kernel need not change; the reason only says the opposite of the call's name, as m2 found for booking. (The other way, side rows dropped after the hook, would be nicer to read and touches every module.) The pin is not read there and keeps its `goes_with`.

**Planted faults:** the two tables with `goes_with`: a decided draft can be deleted. A command missing from the list: approving fails. The generic update in the list: a decided draft can be edited.

## The deal, line by line

| Today | With the hook's calls | |
|---|---|---|
| **created, updated** | | |
| `hold`: read step and reason, compare with the record | `row(next_step, id)`: the step as it is, the reason by its digest; no row means none was chosen | word 2 |
| read `crm_stage_seen` | `row(seen, id)` | there |
| `INSERT` on `crm_stage_change`, whose number the database counts | `append(changes, …)`; nobody reads the number, only the order | **C** |
| `INSERT … ON CONFLICT DO UPDATE` on `crm_stage_seen` | `add_row` or `set_row` | there |
| **deleted** | | |
| `DELETE` on `crm_next_step` | `goes_with` the deal: no line in the hook | word 2 |
| `DELETE` on `crm_stage_change` by deal | `drop_rows`, by a column that is not the key | C's declaration |
| `DELETE` on `crm_offer_seen` and `crm_offer` by deal | none: the offers hold a person's words and are no record | **the change of shape** |

`crm_stage_change` can't be written by `add_row`: that takes a text as key, and here the database gives a number.

## The business

| Today | With the hook's calls | |
|---|---|---|
| updated: `UPDATE crm_next_step SET rejected_business = 0 WHERE business_id = ?` | `set_rows(next_step, eq business_id, …)`; none is normal: most businesses have no such deal | word 2 |
| deleted: `DELETE` on `crm_offer_seen` and `crm_offer` by business | none | **the change of shape** |

Once the offers are a record that goes with its deal, both deletions leave the hooks of the deal and the business.

## The contact: a "no" is written on the business

`said_no::keep` sets `do_not_contact` and adds a line to the notes on **another** record, with SQL: the version goes up, no event is written, and nobody's name is put on it. F's answer for the other silent writes, "a field the program fills, in the same write", does not fit: it is not the same record. For the half page, what an ordinary `update` from the hook would change:

1. **A "no" must never fail.** The SQL touches two fields and asks nothing else. `update` checks the whole business; one stored before a rule was tightened would refuse, and the contact's "no" would be rolled back with it. This decides the form. Either only the changed fields are checked, or what refuses is written on the business another way.
2. The business's own hook runs inside the contact's. Today it only releases a claim; it does not call the contact, so there is no circle.
3. An event `crm_business.updated` appears, its subscribers wake, and the business is marked as changed by whoever saved the contact. All three are right, and new.
4. No business, or one that has said no already: nothing is written, as now.

## An offer's press

Three silent writes on its own type and one on the offer: count the press on the first row, turn this row into the kept one, or remove it. A record's hook that removes the record it was called for has no form yet. It belongs to F's half page and to the offers; I would not touch it before.

## All 37, where they go

| Statements | What | Needs |
|---|---|---|
| 3 | `crm_next_step`: choose, claim, forget. On a `Tx`, or by `goes_with`: no hook moves | word 2 alone |
| 7 | the seal 2, the guard 2, the follow-up 2, the pin 1 | A, word 1 |
| 1 | the contact's "no" | B |
| 4 | release (business), stage seen 1, stage change 2 | their hooks go whole only after the offers; the changes also need C |
| 13 | the offers 11, and the openings that go with them 2 | the change of shape |
| 3 | the press's own rows | F's half page |
| 2 | first opening of an offer, a notice's price | a number as key in `add_row` |
| 1 | the count of messages sent beside the drafts (`crm_outreach_direct`) | C, and step 7: it runs in other modules' writes |
| 1 | the notice: a person's words | the change of shape |
| 2 | payments: money, and a reference a person typed | the change of shape |

None is asked as an exception for good.

## The order I would take

1. **`crm_next_step` declared**, with word 2: three writes, no hook and nothing from the kernel. The hooks still read it on their connection.
2. **The settings' hook**, with A: the smallest whole hook; it shows A on a real case. The seal's own two writes fall with step 3.
3. **The draft's hook**, with A and word 1: seven writes and the seal's table out of use. The first big hook to go whole.
4. **The contact**, with B.
5. The offers become a record; then the business and the deal, with C; the press last.

After 1 to 4, 26 of the 37 are left, and none of them waits for a hook alone.

**Watched by** `crm-side-tables` (every side table whole), `crm-approve` (every refusal), `crm-notices`, and the new `crm-generic` (`claude/by-use-m1`): the same records through the **generic** commands. It brings up all nine refusals of these hooks and sees six planted faults on today's code.

