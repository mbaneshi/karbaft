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
