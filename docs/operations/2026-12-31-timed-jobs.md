# Timed jobs and one bad row

F's law of 31 December, point 2: a row that can't be written doesn't stop the others, takes nobody's place, is counted and named in the log; the database's own error stops the round; when all are bad the job has failed. The guard is `crates/core/tests/timed_jobs.rs`: all 18 timed jobs, each with a line. A new one without a line is red.

| Kind | Jobs |
|---|---|
| one work (4) | `appointments.low_slots`, `brief.send`, `inbox.notice`, `mcp.api_sweep` |
| row by row, with its test (8) | `appointments.due`, `crm.pulse`, `outbox.send`, `outbox.delivery`, `proactive.scan`, `crm.notice.feed`, `work.rules`, `proposal.sweep` |
| **owes (6)** | below |

They were read in the source, not tried; there were ten. Of the four tried since, two did not have the fault (`crm.notice.feed`, `proposal.sweep`). So try first: the test that shows it, then the repair. Nobody's change made them so; they were built before the law.

| Job | What one bad row does today | What a person would notice |
|---|---|---|
| `payment.reconcile` | each payment by itself, oldest first, but the first error ends the round | later payments that were left open aren't settled or closed |
| `wallet.hold.sweep` | the same with held money; each hold also has a job of its own | later holds stay held when their own job was used up |
| `shop.order_retention` | one write for a batch; a claim that can't be read is an error by name | old orders keep the buyers' data longer than set |
| `charges.retention` | one write for up to 500 tenants | the same for tenants |
| `entitlement.expire` | one write for all alerts and all modules | no alert, no switching off, that day |
| `subscription.scan` | one write for all events | I see no way a single event can fail; the form is against the law all the same |

Each is repaired by the owner of its module (5, 31 December):

| Job | Owner, as far as I can see |
|---|---|
| `shop.order_retention` | `steward` worker 1 (shop) |
| `charges.retention` | `accounts` |
| `payment.reconcile`, `wallet.hold.sweep` | open; money, goes alone |
| `entitlement.expire` | open; `contract-crate` has Members and plans |
| `subscription.scan` | open |

My order for repair: the two with money, then the two retentions, then the rest. `OWES` in the test may only fall. For whose error it is: `CommandError::row_fault()`.

Not in the list, because they are no `JobDecl`: the kernel's retention sweep, the engine's tick, the health probe and the storage sweep, which have loops of their own in `server/src`. Not looked at.

## Repaired

**`proactive.scan`.** Tried on the code of the day: a waiting booking whose service has no readable name, and a request whose number stands on another request that can't be read, each ended the scan with an error. The other bookings, the offers and the requests got no card, every ten minutes again. Now each row is by itself: a bad one is named by its id in the log and counted as `skipped` in the answer, the others get their cards. Each of the three rules is counted by itself: when not one row of a rule could be used, the other rules are done and the job has failed. Five tests, all red before. A booking whose start is no moment, and a request that is no JSON, were passed over in silence; they are counted now. The scan holds no long write, before or after; with 601 waiting bookings 0.8 to 1.0 s, before and after.

**`work.rules`.** Tried on the code of the day: one request whose data can't be read ended the round every ten minutes. Nobody else's request got its task, no answered one closed its own, and the rule for tomorrow's bookings, which has nothing to do with requests, never had its turn. A task whose kind, title or day is of a wrong kind did the same once its request was answered. Now each is left out, named by its id in the log and counted as `skipped`; when not one row of a rule could be used, the other rule is done and the job has failed. `leads.new_since` says of a request that it is `unreadable`, where it failed for all of them. Three tests: two were red before; the third holds that the database's own error stops the round, which it did before too. Not measured: the writes are the same, one for each task.

**`proposal.sweep`: no fault, my reading was wrong here too.** Fifteen kinds of odd proposal before a sound one (text that is no JSON, bytes that are no text, empty names, an effect key that belongs to another, dates that are none): both expire and lose their text, each time. No code was changed; the fifteen are a test. A column that can't be read at all is the database's own error, and stops the round by F's word. The most it takes at once, 500, is one write of 0.1 s.

**`crm.notice.feed`: I was wrong about it.** I had put it on the list by reading, because it writes a batch of 20 in one write. Tried: the first receiver's rows spoiled in ten ways between the confirmation and the job (its business gone, no record or a list, its name, phone, chat, "no" or stage of a wrong kind, its deal no record). The second receiver gets the message every time, once, also after another round; the first gets it by its next number or is left out with the reason. No code was changed; the ten are a test now.

What stops this job on purpose: a contact or a business that is no JSON. Then nobody can say who has said no, so no notice goes out at all. That was decided with a test on 31 December (`while_a_contact_cannot_be_read_a_notice_is_refused`), and F's law and that decision meet here: for F, if the law should win. The database's own error takes back all 20 of the write; they wait and go in the next round, nobody twice, because the mark and the message are in one write.

Its time, for whoever wants to shorten it: 20 receivers take 0.1 s with 500 businesses and 0.24 s with 5,000, all of it in one write, 76 ms of that to find out who said no, which it asks twice. One write for each receiver would ask it twenty times and add an event for each, so I left it.
