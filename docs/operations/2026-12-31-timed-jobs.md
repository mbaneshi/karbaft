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

## The four loops that are no `JobDecl`

They have loops of their own in `server/src`, so the guard doesn't see them. Tried on 31 December; what was wrong is repaired since (below the table).

| Loop | Goes through rows | One odd row, before the repair | What a person would notice | Owner, as far as I can see |
|---|---|---|---|---|
| **The daily retention sweep** (`core/src/retention.rs`) | yes, every type with a rule, then the kernel's own tables | **one fault.** A conversation (`channels_thread`) whose data is no JSON stops the whole sweep, every day. What comes after it is kept longer than set: conversations, their messages, tasks, the texts of sent messages, accounts nobody used for long, sign-in codes | nothing: one line in the server's log each day | the rule is in `modules/channels`: open. The sweep: the kernel, `accounts` |
| **Its first part, the engine's old runs** (`engine/src/retention.rs`) | yes, 90 days | **the same fault.** One finished chat run whose input is no JSON, and no old run goes, for anybody. The kernel's part goes on | the same | the engine: open |
| The engine's tick, every minute | yes | no fault. Eight kinds of odd run before a sound one: the sound one is done in the same tick. A run whose approval can't be looked up is counted, the others go on (there was a test) | an odd run ends as failed or is tried again when its lease is over | the engine: open |
| The health probe, every 30 seconds | no, one write | one work | the site says of itself that it isn't ready | – |
| The storage sweep, every hour | yes, each file by itself | no fault. Four kinds of odd key, of an expired and of an unfinished file: the sound ones go | an odd file stays; when all fail the sweep still ends as if all were well, which the law doesn't want | `karb-files`: open |

How likely: no command writes a row that is no JSON. It takes a damaged file, a hand in the database or an old version. In 7 of the 11 types with a rule such a row can't even be written, because an index reads the data.

**A booking whose day nobody can read** was never taken, because its rule goes by the start: a name and a number stayed for good. Now it goes two years after the day it was made. **This deletes more than before**, so it is alone on `claude/booking-retention-day`. The founder's word, 31 December, 16:17 UTC, in F's window: "yes, it goes" (`docs/answers.md`, 40fe0c90b); it goes out only with a release the founder has said yes to. The day is the date the text begins with, whatever hour follows (F, 18:06). A booking with such a day goes by its start alone, however long ago it was made: on 100,000 made-up sound bookings, in six ways of writing a time, the old and the new rule take the same 23,294, in 49 to 55 and 83 ms. Six planted faults are each red. Fifteen kinds without a readable day, each made 731 and 729 days ago, and eight with one are in `server/tests/appointments_retention.rs`.

**The repair (`claude/retention-goes-on`).**

- The kernel's sweep asks each type its rule as before, with the same statement. Only when SQLite answers with its plain error (number 1, a statement that met what it can't work with) it asks again, of the rows that are JSON alone, and names the others by id in the log. So a sound database never meets the new way. The channels' rule needs nothing.
- An unreadable row stays: nobody can say that its time has come. It keeps nobody else back. A person deletes it.
- A row whose module won't let it go (an error in our own words) stays whole, named; the others go. That is `row_fault`. A full disk, a lock or a broken file still ends the sweep.
- A type of which something was due and nothing went stands in `Report::failed`, and the log warns with its name, each day until somebody repairs the row.
- The engine's old runs: the same, inside the one statement. An unreadable chat run stays, counted as `unreadable`, because nobody can say whether it had a document.
- **The first night on a site that had such a row may delete much at once:** all that the stopped sweep had kept too long. Nothing goes that its type's rule didn't name before.
- For later (F2): `failed` where a person sees it, on the site's status, not only in the log.
- **A row somebody writes while the sweep is at work** went all the same, because the sweep asks once and then deletes by id. m1 found it (`docs/handover/retention-by-use.md` on `claude/by-use-booking-hook`); it is older than this. Now the same question is asked again in the write that deletes, of that row, whatever its type. One that can't be read any more when its turn comes is left out alone (m1). The engine's runs never had it: they are asked and deleted in one write. In the files an expired file can't become live again, its day is set once; but an old upload could be finished in that moment, and its bytes went, or stayed without a file. The sweep takes such an upload for itself first, in one write, and gives it back when it can't remove the bytes; who finishes it comes before that, or is told that it is gone. 240 times both at once: each time whole or gone, and the person was told the right one. One the program died at is known by its mark and taken by the sweep an hour later. An older program would leave it, and drop its mark after 30 days: then its bytes stay without a row. That takes a stop in those milliseconds and an older version for 30 days after. Asking again costs nothing one can see: the 109,000 rows above, three times in turn, before 46.0 to 47.0 s, after 44.8 to 48.1, and the same rows gone.
- One word on "keeps nobody else back": the contacts' rule and the conversations' look at a second table. An unreadable row **there** still holds that one type back (it is named). With the indexes a site has, such a row can't be written there.
- The storage sweep: of the expired files, or of the unfinished uploads, none went: the rest is done and the sweep has failed. So a store that can't be reached is a warning now.

It deletes people's data, so:

| Looked at | Result |
|---|---|
| Two programs, before and after, on the same 109,000 rows (11 types and the engine's runs, ages 0 to 1,600 days, with links between them), three times in turn | the same rows left in every table, the same 53,517 and 5,812 gone, the same 56,219 events in the same order (two sweeps) |
| The same with one unreadable conversation and one unreadable run | the same rows gone; the two odd ones stay |
| The time of the first sweep, before the repair and after | before 49.8, 50.0, 54.3 s; after 46.9, 54.4, 51.9 s; with the odd rows 55.2 s. The next sweep 2.3 to 2.8 s in each |
| The same with the rule asked again in each deleting write (0b0183bd9), against the repair without it (f79e13a9f), later that day | without 47.0, 46.0, 46.1 s; with 46.6, 48.1, 44.8 s. The next sweep 2.2 to 2.4 s in each; the same rows, 53,517 gone |
| The engine's part | before 82 to 91 ms, after 93 to 114 ms |
| Eight planted faults, seven of them deleting too much (unreadable rows too, without the rule, without the age, the whole type, the document not asked) and one that goes on after the database's error | each is red in a test. One wasn't at first: the test was made sharper |

Tests: `core/tests/retention.rs` (four), `engine/tests/record_retention.rs` `an_unreadable_run_keeps_only_itself`, `files/tests/storage.rs` (two), `engine/tests/workflow.rs` `an_odd_run_holds_no_other_back`, and `server/tests/retention_odd_rows.rs`: every type with a rule and five kinds of odd row, so a new type with the fault is red.

Not looked at: the other loops of the server (the audit check, the visit counts, the phone alarm, the link poller, the fleet's poller and demo check).

## Repaired

**`proactive.scan`.** Tried on the code of the day: a waiting booking whose service has no readable name, and a request whose number stands on another request that can't be read, each ended the scan with an error. The other bookings, the offers and the requests got no card, every ten minutes again. Now each row is by itself: a bad one is named by its id in the log and counted as `skipped` in the answer, the others get their cards. Each of the three rules is counted by itself: when not one row of a rule could be used, the other rules are done and the job has failed. Five tests, all red before. A booking whose start is no moment, and a request that is no JSON, were passed over in silence; they are counted now. The scan holds no long write, before or after; with 601 waiting bookings 0.8 to 1.0 s, before and after.

**`work.rules`.** Tried on the code of the day: one request whose data can't be read ended the round every ten minutes. Nobody else's request got its task, no answered one closed its own, and the rule for tomorrow's bookings, which has nothing to do with requests, never had its turn. A task whose kind, title or day is of a wrong kind did the same once its request was answered. Now each is left out, named by its id in the log and counted as `skipped`; when not one row of a rule could be used, the other rule is done and the job has failed. `leads.new_since` says of a request that it is `unreadable`, where it failed for all of them. Three tests: two were red before; the third holds that the database's own error stops the round, which it did before too. Not measured: the writes are the same, one for each task.

**`proposal.sweep`: no fault, my reading was wrong here too.** Fifteen kinds of odd proposal before a sound one (text that is no JSON, bytes that are no text, empty names, an effect key that belongs to another, dates that are none): both expire and lose their text, each time. No code was changed; the fifteen are a test. A column that can't be read at all is the database's own error, and stops the round by F's word. The most it takes at once, 500, is one write of 0.1 s.

**`crm.notice.feed`: I was wrong about it.** I had put it on the list by reading, because it writes a batch of 20 in one write. Tried: the first receiver's rows spoiled in ten ways between the confirmation and the job (its business gone, no record or a list, its name, phone, chat, "no" or stage of a wrong kind, its deal no record). The second receiver gets the message every time, once, also after another round; the first gets it by its next number or is left out with the reason. No code was changed; the ten are a test now.

What stops this job on purpose: a contact or a business that is no JSON. Then nobody can say who has said no, so no notice goes out at all. That was decided with a test on 31 December (`while_a_contact_cannot_be_read_a_notice_is_refused`), and F's law and that decision meet here: for F, if the law should win. The database's own error takes back all 20 of the write; they wait and go in the next round, nobody twice, because the mark and the message are in one write.

Its time, for whoever wants to shorten it: 20 receivers take 0.1 s with 500 businesses and 0.24 s with 5,000, all of it in one write, 76 ms of that to find out who said no, which it asks twice. One write for each receiver would ask it twenty times and add an event for each, so I left it.
