# The offers as a record: the plan

For F, then the founder. By m1, 31 December 2026, on `claude/crm-writes-left`. **On paper. No code before the founder's yes: this changes what is stored.** Read in the code; nothing here was tried.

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
| `token` | `token` | the secret part of the address; unique; never in the log |
| `page` | `page` | the frozen text the client reads, as it was at "ready" |
| `valid_until`, `ready_at`, `ready_by`, `sent_at`, `sent_by`, `interested_at`, `tasked_at` | the same | |
| `opened_at`, `nudged_at` | `crm_offer_seen` | two moments of the same offer; the side table goes |

Every field is filled by crm's own seven commands. The generic create, update and delete are refused by the hook, by `hook.command()`, as for the drafts.

**Seen on the way:** a removed draft's number is given again today when it was the last one, so two offers can stand under one number in the log. With the field the next number is one more than any ever given. A small gain, no repair needed.

## How the old rows come over, and the way back

The rule (`STORED_SHAPES.md`): a site may go back to an older program, which knows only the old table. So it takes **two releases**, as the step's copy does.

| | Release 1 | Release 2 |
|---|---|---|
| Who is believed | the record | the record |
| The old table | written beside it, in the same write, by **one** function: put this offer there, or take it away | not touched any more, not deleted |
| At a start | what the old table holds and the record doesn't, or holds otherwise, is taken over: an older program was here in between | the same, once more, for a site that skips release 1; then never |
| Way back | whole: the old program finds everything | to release 1 whole; to an older one what was done since is missing there |
| Direct writes of crm | 27 -> 13: the 16 go, the one function has 2 | 11 |

The taking over is the one dangerous step. It runs in one transaction, compares by number, and changes nothing where both agree: a second start does nothing. A row that can't be read stops nobody: it stays in the old table, is named in the log, and its address must
go on opening. That last half is a question below.

## What has to be there first

| | From | State |
|---|---|---|
| 1. **A record that goes with its parent.** Today a deal with an offer can be deleted and takes it along. As a reference, the offer would refuse the deletion | kernel; F named it (`GOES_WITH`) | not in the code |
| 2. Who reads the token. The offer commands ask for a person who may read deals. A record opens a second door, `/v1/entities/crm_offer`, for whoever has `crm_offer:read`, and it answers with the whole record. An agent sees only fields marked `x-agent`: none would be | crm: the permission stands in no colleague's list, and a test says so | possible today. F's word whether that is enough, or the token stays in a side table that goes with the offer |
| 3. A random secret from the program. Today the database makes the token | kernel, small | I found none in the surface modules use |
| 4. **The press as a command** of the page, not a record that is made and removed. F has decided it; a public page can only run `<type>.intake` | kernel | not there. Can come later: the press then keeps its 3 writes |
| 5. `row` and `add_row` with a number as key | | not needed for this |

Without 1 I would not begin.

## How it would be watched

1. **First the scenarios, on today's code:** every offer command, by every kind of actor, over the states draft, ready, sent, opened, pressed, expired, withdrawn; a deal and a business deleted with offers. There is none yet: `crm-notices` and `crm-history` only pass by.
2. Old against new, line by line: the answers, the pages word for word, the log.
3. There and back on one file, whole programs: offers of the old one opened, sent and withdrawn by the new one, and the other way round, three times.
4. Planted: the token in the log; the old table not written; a number given twice; an old row taken over twice; a generic update let through.

## The order

1. F: 1, 2 and 3 above, and whether the offer's own events (`crm_offer.ready` and five more) stay beside the record's. I would keep the names and let the record's write carry them, so that there is one event per write.
2. The founder: the three questions below.
3. The scenarios. They need nobody and are of use whatever is decided.
4. Release 1. Release 2 after it has run on karbaft.ir.

## For the founder

1. **May the offers be stored in the new form?** Nothing changes on the screen. My advice: yes, after the kernel can let an offer go with its deal, not before.
2. **For one release every offer is written twice,** so that going back loses nothing. My advice: yes.
3. **An old offer that can't be read:** its address closes and you are told, or the old way of reading stays for one more release? My advice: the second. A client may be holding that link.
