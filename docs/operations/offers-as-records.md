# The offers as a record: the plan

For F, then the founder. By m1, 31 December 2026, on `claude/crm-writes-left`. **On paper. No code before the founder's yes: this changes what is stored.** F has read it (31 December, 14:48 UTC): right, with four answers and two repairs; all six stand below.

## Why

An offer is what a client reads and agrees to: texts a person wrote, a price, an address with a secret in it. Today it is a table of crm's own (`crm_offer`), written by 11 direct statements, and with it stand `crm_offer_seen` (2)
and the press's rows (3). **16 of crm's 27 direct writes hang on it**, and with them the last connection in the hooks of the deal, the business and the press. As a record it gets a version, who changed it and when, one event per write, and
goes into the export and the deletion of a person like everything else.

## What a person notices

Nothing: the same screens, the same commands with the same inputs, the same addresses, the same number on an offer. An address already sent to a client must go on opening.

## The record `crm_offer`

| Field | From today's column | Remark |
|---|---|---|
| `number` | `id` | the number people, the log and the presses know. Unique. The commands go on taking it, so nothing changes outside |
| `opportunity`, `business` | the same | the deal and the business |
| `state` | `state` | `draft`, `ready`, `withdrawn` |
| `what_we_do`, `included`, `not_included`, `payment_terms`, `picture`, `price_rial`, `valid_days` | the same | what the person typed |
| (not in the record) | `token` | F: a side table of offer and token, unique, unlogged. The commands go on showing the address; an old token stays as it is |
| `page` | `page` | the frozen text the client reads, as it was at "ready" |
| `valid_until`, `ready_at`, `ready_by`, `sent_at`, `sent_by`, `interested_at`, `tasked_at` | the same | |
| `opened_at`, `nudged_at` | `crm_offer_seen` | two moments of the same offer; the side table goes |

Every field is filled by crm's own seven commands. The generic create, update and delete are refused by the hook, by `hook.command()`, as for the drafts.

**The next number comes from a counter of one row,** as `shop_order_counter` does, not from the largest record: a removed draft's number is given again today when it was the last one (seen in the scenario), so two offers can
stand under one number in the log. The counter starts at the largest number ever stored.

## How the old rows come over, and the way back

The rule (`STORED_SHAPES.md`): a site may go back to an older program, which knows only the old table. So it takes **two releases**, and a **mark** both know from the first day: "from here on only the record".

| | Release 1 | Release 2 |
|---|---|---|
| Who is believed | the record | the record |
| The old table | written beside it, in the same write, by **one** function: put this offer there, or take it away | not touched any more, not deleted |
| The mark | reads it, never sets it | **sets it** at its first start, in the write that does so for good |
| At a start, no mark | the old table is believed where the two differ: an older program was here in between | takes the old table over the same way once, then sets the mark |
| At a start, the mark is there | **the record is believed:** the old table is filled from it, and the mark goes, for from now on both are written again | nothing to do |
| Way back | to an older program whole: it finds everything | to release 1 whole. To an older one what was done since is missing there |
| Direct writes of crm | 27 -> 13: the 16 go, the one function has 2 | 11 |

Without the mark the way from 2 back to 1 would lose work: 2 no longer writes the old table, and 1 would take the stale rows for news (F's repair).

**What the mark can't do:** a program older than release 1 doesn't know it. A site that goes from 2 straight back to such a one shows stale offers there, and what is done to them there is lost on the way forward again. So release 2 comes only when no
site has to go back further than release 1, and its note says so.

The taking over is the one dangerous step. It runs in one transaction, compares by number, and changes nothing where both agree: a second start does nothing. A row that can't be read stops nobody: it stays in the old table and is named in the log.

**An offer whose stored page can't be read** answers the client with an error 500 today (seen in the scenario). When this is built it should say "not available", like a closed one, and be named to the owner. Not now.

## What has to be there first

| | From | State |
|---|---|---|
| 1. **A record that goes with its parent.** Today a deal with an offer can be deleted and takes it along. As a reference, the offer would refuse the deletion | kernel | F: yes, before this work. `GOES_WITH`, the names of the type's own reference fields, here `opportunity` and `business`: deleted in the same write with an event of its own, before the reference check; in erasing and retention too, and with the module off; a circle stops the start. A kernel builder makes it; the tickets are its second user |
| 2. The token | F | a side table, see above |
| 3. A random secret from the program | | there already: `Secret::generate` in the surface modules use. I had missed it |
| 4. **The press as a command** of the page, not a record that is made and removed. F has decided it; a public page can only run `<type>.intake` | kernel | not there. Can come later: the press then keeps its 3 writes |
| 5. The offer's six events | F | no new names: a write of the record has one event, and the command's name stands in the same row (`crm.offer.ready` ...). Whoever reads the log goes on knowing the old names for the old rows |

Without 1 I would not begin.

## How it would be watched

1. **The scenarios, on today's code: there** (`claude/by-use-m1`): `crm-offers` (every offer command, every refusal, nine kinds of old rows, 17,777 lines, nine planted faults seen) and `crm-offers-page.py` (what the client gets in 20 situations).
2. Old against new, line by line: the answers, the pages word for word, the log.
3. There and back on one file, whole programs: offers of the old one opened, sent and withdrawn by the new one, and the other way round, three times. And **1, then 2, an edit there, then 1 again: the edit stays.**
4. Planted: the token in the log; the old table not written; a number given twice; the mark not looked at; an old row taken over twice; a generic update let through.

## The order

1. The founder: the three questions below.
2. The kernel: `GOES_WITH`.
3. Release 1. Release 2 after it has run on karbaft.ir.

## For the founder

1. **May the offers be stored in the new form?** Nothing changes on the screen. My advice: yes, after the kernel can let an offer go with its deal, not before.
2. **For one release every offer is written twice,** so that going back loses nothing. My advice: yes.
3. **An old offer that can't be read:** its address closes and you are told, or the old way of reading stays for one more release? My advice: the second. A client may be holding that link.
