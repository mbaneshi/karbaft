# A "no" that can't be read

By m1, 31 December 2026, on `claude/crm-unreadable-no`, on `claude/batch-9`. F's answers of 14:48, 15:37 and 15:44 UTC (`claude/f-answers`) and F2's two repairs (`claude/f2-answers` `7c390c91d`), made.

**The rule:** one bad row holds nobody else up, except a row whose work it is to say no. There "I don't know" is a "no". A message held back can go later; one that went out can't come back.

**Unreadable** is a stored business or contact whose text is no JSON, or JSON that is no object (`null`, a list, a text, a number), or a record that says one of four things twice, whatever it says besides: the "no", whose it is, its number, the yes to offers. SQL takes the first of the two and Rust the last, so neither is believed (G, m2).
An object that lacks things is read: what is missing says nothing.

| | What happens |
|---|---|
| Nothing goes out | Notices wait, and the job says so without failing. A single message, an answer, a draft, an approval, an offer, a first contact, a follow-up: refused with `unreadable_no`, each screen with the words for it. An offer's address is closed meanwhile, as for a business that said no |
| The owner knows | The inbox says it once, for as long as there is such a record, whether a notice waits or not. The notice page: how many wait and since when, and the record by its kind, day and id. No name is guessed |
| The way out | **Write it anew:** the record's own form, "do not contact" **on**; the person turns it off. Its deals and contacts stay. The broken text is gone after it, and stands only in a backup. The record had closed its **number** too; the form says that without the number, messages to it are open again. **Delete it:** when nothing is linked to it; the question asks first whether this person had said no |
| An odd "no" is a "no" | Only a missing one, `null`, `false` and `0` let a message through. Anything else closes that one business. Consent to offers is the other way round: only `true` |

## In the kernel

Unreadable to the kernel is a text that is no JSON, no object, or an object that says **any** key twice.

1. **Deleting** a row that is no JSON failed with an internal error. It goes now; its event says nothing of what it held; what names it still guards it.
2. **Writing over** an unreadable row: a person only, whole, with its version, judged as a new record. A job, an agent, a module's own write (whoever runs its command) and a change of some fields are refused. A record that belongs to a signed-in customer is refused with `record.owner_unknown`: whose it is nobody knows; it can only be deleted. The event is `updated` with no `before`.
3. The hook gets an empty record as `before()`, never none: none is a creation. Tested on a deal: its step can't be chosen that way. So whoever writes a deal anew sends the fields only the program fills (`next_step`, `next_step_reason`) **empty or not at all**: a filled one looks changed and is refused. The step is chosen afterwards, with its own command.
4. A change of a page piece by piece (`page.change`, `page.set_block`, `page.add_block`) fails on such a page: it would write over the whole for the sake of one piece.

## What it costs

Nothing one can see: at 5,000 businesses and 5,000 contacts, old and new in turn, 4 rounds, the closed list 80.7 -> 81.5 ms, an approval 91.1 -> 92.8. **Two indexes** hold only the records to look at closer; on a sound site they are empty,
and a test asks the very question with `EXPLAIN` and sees that it goes through them. When their condition changes, their name changes too (it says so beside them). Without them each message cost 4 to 73 ms more, by five ways of asking. The first start builds them; an older program keeps them up without knowing them.

## Tests that ask something else now

Each because of F's rule. None was removed. **The founder is asked before this joins.**

| Where | Before | After | Why |
|---|---|---|---|
| `crm/tests/closed.rs`, `odd_values_are_read_and_nobody_is_left_out` | the word "true" is no "no": the business is open, its number too | it is closed, its number too | an odd "no" is a "no" |
| the same | a business `[1]` and a contact `"a text"` are passed over | with one of them nobody can be asked about: `unreadable_no`; once it is gone, as before | no object is unreadable |
| `crm/tests/pulse.rs`, `an_unreadable_business_skips_its_row` | an odd "no" is an unreadable row | an odd "no" is `dnc`; the unreadable row is made by a name that is a number, and is skipped as before | an odd "no" is a "no" |
| `core/tests/hook_three.rs`, `a_broken_old_row_reaches_the_hook_as_stored` | an update of a row that is no JSON fails, asked as a person | it fails, asked as a program | a person may write over it |

**For whoever joins this with `claude/timed-jobs-2`:** `crm/tests/notice_feed.rs`, in the list of `an_odd_receiver_takes_nobody_elses_message`: "its no is a word" turns from `true` to `false` (left out, the other gets its message);
"its business is no record" (`null`) and "its business is a list" (`[]`) hold **both** receivers now, so they leave that list.

## What to know

- A contact that is no JSON can't exist on a running site: the index on its business refuses it, and a start fails on one. `null` can.
- The list of businesses in the dashboard answers with an error while one of them is no JSON, as before. The notice page doesn't need it.
- The inbox's sentence is Persian in every language, as every sentence a module writes; the page and the refusals are in three.

## Open, and older than this (m2's second look, `claude/crm-no-second-look` 6681fb84f)

No command of ours writes such a row. In the order to take them:

1. **A row SQL can read and Rust can't** (half a letter, a number like `1e999`, lists in lists by the hundred): nobody gets a message, but every round of the job ends with an error and the owner isn't told.
2. A contact that says "no" with no business, or one that is gone, closes nothing, its own number neither.
3. A key said twice, once with a letter of its name written as `\u0074`: the look for "twice" goes by the letters. (The kernel sees it: no program writes over it.)
4. A row stored as bytes holds everybody, rightly, and can't be deleted.
5. A number of three or four digits before the real one in one field is taken for an area code.

## Tried

- `crm/tests/unreadable_no.rs`, eleven tests; `core/tests/entity.rs` and `hook_three.rs`, one each. vitest 2389 passed.
- **The whole program in a browser** (`crm-unreadable.py` on `claude/by-use-m1`): a business with nothing linked to it is deleted; a client's own record is written anew, "do not contact" left on: the other client gets the message, this one doesn't.
- There and back with v0.18.58 on one file (`crm-old-site.py`): 283 checks, all ok (`9e149a2cc060`, `1d842af1f990`).
- By use against `claude/batch-9`: `crm-generic`, `crm-offers`, `crm-reads` 0 differ; `crm-notices` only the new `held` in an answer, and `unreadable_no` where it said "internal error".

## After 24 months (m2, `claude/contact-retention-unreadable`)

A contact goes 24 months after anything about its business moved. One nobody can read has no business to ask about; until now it went by its age, and with it, unasked, the hold. The founder said yes to that on 31 December (22:39 and 22:46 in Tehran, passed on by F and 5), because the "no" is written on the business in the same moment. So the yes covers only contacts of which that is true:

1. **Is it written in the same moment?** By every write of a contact since v0.18.26, creation and change alike. The older versions with a "no" (v0.18.11 to 25) wrote it on the contact alone; the first start of a newer one carried those over, once, where the contact could be read and its business was there. Not covered: a business that was lifted by a person since, or is gone.
2. **Can the program tell, for a row it can't read?** Yes. The log holds the business and the "no" of each write of a contact, since the "no" exists, and is never shortened.

So an unreadable contact goes at 24 months only when all of this is so:

- the log's last word names a business that stands, and the row itself names none other;
- nothing of that business moved lately, no deal and no activity, as for a sound contact;
- the business says "no" itself, or nobody had said one: not the log, and not the row, which a hand may have written (F2).

Every other stays, and holds the messages, until a person has decided. **It deletes less than before.** The first form of this did not in one case, and said it did: a record that says a key twice, whose business has a live deal, would have gone (F2 found it). What goes with a contact is its own number: under another business it is open again, as after a sound contact; the founder has accepted that (F2's window, 31 December).

Sound contacts: old rule and new on 5,000 and 20,000 made-up ones, with deals, activities and the log: the same 2,179 and 8,572, in 5 and 10 ms, 23 and 42 ms. Eight histories by three kinds of broken row, old and young, and fourteen broken rows by what the log and the business say and by what moved, in `server/tests/crm_contact_retention.rs`; eight planted faults, each red. It goes out only with a release the founder has said yes to.
