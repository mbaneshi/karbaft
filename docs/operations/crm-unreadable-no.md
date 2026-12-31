# A "no" that can't be read

By m1, 31 December 2026, on `claude/crm-unreadable-no`. F's answer of 14:48 UTC (`claude/f-answers`), made.

**The rule:** one bad row holds nobody else up, except a row whose work it is to say no. There "I don't know" is a "no". A message held back can go later; one that went out can't come back.

| F's condition | What happens now |
|---|---|
| (b) There is a way out | A person deletes the row on the notice page, after a question; the next round of the job sends. **It was not possible before:** the kernel's delete failed on a text that is no JSON. Now it goes, its event says nothing of what it held, and what names it still guards it |
| (a) The owner knows | On the notice page: how many messages wait, since when, why, and the row by its kind, day and id. No name is guessed. In the inbox one item, not one a round. The job says `held` and does not fail; choosing, previewing and confirming refuse with `unreadable_no`; stopping still works |
| (c) An odd "no" is a "no" | Only a missing one, `null`, `false` and `0` let a message through. Anything else closes that one business: in the closed list, for a draft, for the channels. Consent to offers stays the other way round: only `true` |

## What to know

- **A contact** that is no JSON can't exist on a running site: the index on its business refuses it, and a start fails on one. **A business** can. Both are looked at, both can be deleted.
- A business with a deal can only be deleted after its deals: the kernel says so, and the page shows it.
- The other doors that ask the closed list (an offer, a first contact, a single message) still answer such a site with an internal error, as before. They send nothing.
- The inbox's sentence is Persian in every language, as the other sentences a module writes; the page is in three.

## For whoever joins this with `claude/timed-jobs-2`

`crates/modules/crm/tests/notice_feed.rs`, in the list of `an_odd_receiver_takes_nobody_elses_message`: the line **"its no is a word"** turns from `true` to `false`: it is left out, the other receiver still gets its message.
"its business is no record" (`null`) and "its business is a list" (`[]`) stay `true` for now. If F says that no object is unreadable too, they become "everybody waits".

## Tried

- `crm/tests/unreadable_no.rs`: everybody waits and goes on after the deletion; a contact; fifteen values of a "no" on a business and on a contact; seven values of a consent. On the code before, three of the four are red.
- `core/tests/entity.rs`: such a row is deleted, with the right version only.
- The whole program: a business broken by hand, two messages waiting; the job came by, nothing went, the inbox said it once; deleted in a browser on the page, both went.
- Two older tests ask the new rule: `closed.rs` (the word "true" was no yes) and `pulse.rs` (an odd "no" was an unreadable row; the unreadable row is made by an odd name now).
