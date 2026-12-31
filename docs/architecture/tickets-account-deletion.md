# A customer's tickets when their account goes

**Decided by the founder, 31 December 2026** (passed on by session 5): a
customer deletes their account, their tickets go with it.

Built in the module, with no kernel line: it follows `end_user.erased` and
`end_user.purged` (`m.on`) and deletes that account's tickets. Replies and the
link to a picture are in the ticket and go with it. Each deletion is in the log
as `ticket.deleted`, with no text and no name.

A ticket staff typed for somebody who phoned has no customer id: no account
reaches it, and it stays under the owner's own deletion and the retention time.

The picture file itself stays in the site's media library; deleting the ticket
removes only the link. A customer cannot attach a picture today.

## Not kept yet

| What | How it stands |
|---|---|
| The program stops after the account is gone | caught up at the next start (tested) |
| **The module is switched off at that moment** | **lost: the ticket stays** (tested) |
| A build without the module at that moment | lost too: the subscription's place in the log is dropped (read in the code, not tried) |
| Five failed tries in a row | given up (read in the code, not tried) |
| The account export lists the tickets | **no**: the export is the server's, and a module has no way to add to it |

## For F, in three lines

`m.on` cannot promise it: a switched-off module's job ends `skipped` and is
never tried again, and switching the module on brings nothing back.
The module cannot repair it alone: it cannot ask which accounts still exist.
The export needs a way for a module to add to it. Both are the kernel's or the
server's, so how is F's question.

Not switched on anywhere. The first real use is another question to the founder.

## Names and lines for F's `CUSTOMER` (read on `train/b2`, nothing written)

| Name | Where | Does |
|---|---|---|
| `enum Customer { GoesWith { field, gives } }` | `entity`, in the sdk | the one form |
| `Entity::CUSTOMER: Option<Customer>` (none) | `entity` | the declaration; kept on `EntityDef::customer` |
| start refuses | `entity`, `registry` | `field` or a `gives` name not in the schema; `gives` empty; `field` among the intake fields; the type is `x-ref`ed by another type or has `HELD_BY` |
| `Registry::customer_entities()` | `registry` | every module's, switched on or not |
| `entity::customer::erase_in(tx, ctx, defs, subject)` | new file | each row through `delete_in` |
| `entity::customer::export_in(tx, defs, subject)` | new file | only `gives`, and the two times |
| `end_user::erase`, `export`, `sweep` | take `defs` | same transaction; the daily pass removes rows whose account is gone, and leaves a dormant account that still has a row |

`goes_with` for child records is not on `train/b2`, so any reference refuses.

**Lines: about 90** (counted by hand, not written). F guessed 50 to 70; the rest
is the refusals, the export and the two rules of the daily pass.

One thing to decide: the daily pass deletes a row whose customer id matches no
account, so a wrong id written by the owner's edit would be deleted too.
Session 5's answer, for F to confirm: only the address sets the customer's id,
nobody types it. Today the owner's edit can still write it.

In the module: the declaration replaces `forget.rs` and both `m.on`, in the same
change.
