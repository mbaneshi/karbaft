# A customer's tickets when their account goes (for F and the founder)

**Before the first ticket is stored for a customer.** Stored personal data.

**Today.** Deleting an account (`erase_account`) removes the customer's files,
sessions, sign-in code and account, and logs `end_user.erased`. It does not know
a module's records. So a ticket would stay, with its subject, text, replies and
`subject_id`, until its own retention ends. The purge of dormant accounts takes
the same road. The account export does not list tickets either.

The page a customer sees says the account and the sign-ins are erased; it does
not promise that what they wrote goes.

| Choice | What the customer gets | Cost |
|---|---|---|
| **A. The tickets go with the account** (advised) | what "erase my account" sounds like | a record type says which field holds the customer; `erase` deletes those rows in the same transaction, each logged. About 30 kernel lines, a guess |
| B. The tickets stay, the link to the customer is cut | the business keeps its history | the text can still name the person, so this is not erasure |
| C. As today | nothing changes until retention | the page must say so, plainly |

**A may need no new kernel lines (F2, 31 December).** `end_user.erased` and
`end_user.purged` are already in the history with the customer's id, and a
module can follow them with `m.on` and delete that customer's tickets itself.
It would happen shortly after the account goes, not in the same transaction.
Not tried yet.

With A, the export should list the customer's tickets too (same declaration).

A ticket staff typed for somebody who phoned has no `subject_id`: no account
reaches it; the owner's erase and retention do.

**To decide:** A, B or C; and whether a business may have to keep a ticket
longer for a legal reason (not known to me).
