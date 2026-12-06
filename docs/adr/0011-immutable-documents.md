# 0011 — Immutable documents, gapless numbering · one-way (not built yet)

**Decision.** Invoices, receipts and vouchers move draft → posted → cancelled. Posted documents are never edited; they're reversed by a counter-document. Numbering is sequential and gapless per series (the Moadian system requires it), allocated at posting inside the posting transaction.
**Why.** Past data without this structure can't be retrofitted.
