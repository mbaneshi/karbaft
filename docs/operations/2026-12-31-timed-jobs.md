# Timed jobs and one bad row

F's law of 31 December, point 2: a row that can't be written doesn't stop the others, takes nobody's place, is counted and named in the log; the database's own error stops the round; when all are bad the job has failed. The guard is `crates/core/tests/timed_jobs.rs`: all 18 timed jobs, each with a line. A new one without a line is red.

| Kind | Jobs |
|---|---|
| one work (4) | `appointments.low_slots`, `brief.send`, `inbox.notice`, `mcp.api_sweep` |
| row by row, with its test (4) | `appointments.due`, `crm.pulse`, `outbox.send`, `outbox.delivery` |
| **owes (10)** | below |

The ten were read in the source, not tried. Nobody's change made them so; they were built before the law.

| Job | What one bad row does today | What a person would notice |
|---|---|---|
| `payment.reconcile` | each payment by itself, oldest first, but the first error ends the round | later payments that were left open aren't settled or closed |
| `wallet.hold.sweep` | the same with held money; each hold also has a job of its own | later holds stay held when their own job was used up |
| `proactive.scan` | the first booking or offer that can't be read ends the round, and the rules after it | the owner gets no cards for the others, for leads neither |
| `work.rules` | the first task that can't be written ends the round | later requests get no task |
| `crm.notice.feed` | one write for a batch of receivers | the rest of a notice doesn't go out |
| `shop.order_retention` | one write for a batch; a claim that can't be read is an error by name | old orders keep the buyers' data longer than set |
| `charges.retention` | one write for up to 500 tenants | the same for tenants |
| `entitlement.expire` | one write for all alerts and all modules | no alert, no switching off, that day |
| `proposal.sweep` | one write for a batch | old proposals stay open or keep their text |
| `subscription.scan` | one write for all events | I see no way a single event can fail; the form is against the law all the same |

My order for repair: the two with money, then `proactive.scan` and `crm.notice.feed`, then the two retentions, then the rest. `OWES` in the test may only fall.

Not in the list, because they are no `JobDecl`: the kernel's retention sweep, the engine's tick, the health probe and the storage sweep, which have loops of their own in `server/src`. Not looked at.
