# The team for crm and booking: report and what is needed

By the steward, for session 5. Newest first. Work list: `2026-12-31-crm-booking-queries.md` on `claude/crm-booking-queries` (da38300e8). Direct messages from the steward to 5 are refused, so this page and its `Handover:` line are the report.

## Needed

Nothing at the moment. The founder allowed the steward to push to `claude/crm-*`, `claude/appt-*` and `try/*` (31 December, in the steward's window; no force, no deleting, no merging).

m1 and m2 are running (5, 31 December). What `accounts` learned came from 5: a count by reading is off by one or two; `OR`, `IN` and `lower` become one or two finds and a filter in Rust; a tie once broken by rowid is now broken by id, write it down; an unfinished branch that is pushed is worth more than a finished one nobody sees.

## The line for data (the founder, 31 December, 06:26 Tehran)

The full text: `NOW.md` on `supervisor`, top; F's conditions: `docs/answers.md` on `claude/f-answers`, 02:55 UTC. For crm and booking:

1. Simple reads by `Records`, as before. Another module's table never by SQL. Writes only by the kernel, a goal.
2. A complex read of the module's OWN tables (join, `OR`, `IN`, a sum, or measured slower with `find`) may stay SQL, in one folder of the module. **Nobody forces a query into `find` any more.**
3. **The folder: `src/sql/`, as in m2's sample. The founder's yes, 31 December, 03:35 UTC, in the steward's window:** asked «بعد از تأیید G، ماژول‌های دیگر هم شکل نمونه را به کار ببرند؟», answered «بله همین شکل». G has said yes to the guard as well (`claude/g-answers`, 927269e30): **the folder is open.** Build on `claude/appt-1-sql` affc8faef, don't copy the guard. A file in it carries a measured number, or names exactly what `Find` can't say, and a reader accepts it (5). It is called only with a `Read`; a pass inside a write reads its candidates first and checks each again in the write (F). m2 builds the one sample, appt-1, on `claude/appt-1-sql`; the founder sees its page first.
4. What was moved and isn't slower stays. What got slower goes back, or waits for the folder: `closed`, the demo link, the day's count (29 -> 43 ms, in the first piece), the pulse (56 -> 82 ms).
5. So every moved query comes with its time before and after. No number, no join.

## One line per piece, for the founder's choice after train B

As of 31 December, 03:31 UTC. Queries are raw `sqlx::query` calls, counted on train/b2 (322) by the makers; the joined tree is counted again.

| Piece | What it brings | What is missing |
|---|---|---|
| **crm sets 1, 3, 4** `bc2f6d1d3` | finding a business, the referral ask and who gets a notice or a reminder without own SQL; no command slower | its server tests' result, m2's look by use, G |
| **crm set 2** `cd984e01c` | first contact and the draft inbox, 4 queries | only `contacted` moved, the rest stays SQL (`da8d43a89`); a look by use; G |
| **booking set 2** `9ed789b27` | the day view, FASTER: 37 -> 21 ms at 20,000 bookings; 6 queries; with it the small repair of `provider_hours` from the first piece | the repair of the missing field, server tests, G |
| **the sample** `0b5e9119e` | the form for every complex read, and the guard that holds it | G on the guard, the 22 parts (the founder's yes is there) |
| **the hourly pass** `a15a71e8a` | reminders and lapsed holds, 4 queries | slower today (49 -> 66 ms at 600 bookings): m2 builds it again as F said, candidates by a Read, each checked again inside the write |
| **control room, first step** `169d53c43` | ten doors fewer (23 -> 13) | old: made on dev of 28 December, its whole run was stopped; needs today's base and a second session |

The steward joins the first three into one piece when they are whole.

## Later, with its reason

| What | Waits for |
|---|---|
| `said_no::closed` stays today's SQL, no caller moves | ready-made hashed keys in a side table (F). A second reason besides speed: it must never leave out a row it can't fit, or someone who said no gets a message |
| the demo link's query (`crm.demo_link.open`) | `Find::filled(field)`, written as `{field} != ''` without a parameter, at most 10 lines, after the side table (F) |
| `said_no::keep`: a contact's no is written on the business with raw SQL and no event | its own turn; it gets an event then. Don't touch it now |

**Three places that want a read of chosen fields** (for F, when the line is empty). Each reads whole rows today where a field or two would do. Times in an optimised build, today's SQL against `find`:

| Place | How often | Before -> with `find` |
|---|---|---|
| `said_no::closed` (crm) | with every message sent | one in fifty said no: 4.9 -> 8.0 ms at 400 businesses, 52.7 -> 87.5 ms at 4,000. Stays SQL |
| the day's count of bookings (`counts::bookings_on`) | the morning brief and the task rules | 29 -> 43 ms at 20,000 bookings. In the first piece |
| coming and past bookings (`upcoming.rs`, appt-1) | the staff's list | 13 -> 25 ms at 2,000 bookings, 90 -> 230 ms at 20,000. Waits |

The first is the steward's measurement, the two others are m2's.

## Questions to an owner: crm, booking and those who ask them

By reading, on train/b2 `d9f7a3ec9`. **No query of crm or booking names another module's table; that count is 0 already.** What is left are functions called with the connection, and tables of the kernel:

| From -> to | Where | What it asks | Named read? |
|---|---|---|---|
| crm -> fleet | `notice.rs:136`, `OTHER_CLIENTS` (set in `modules/all`) | the businesses that are clients of the site | **Yes, now, if it is asked on a `Read`.** One field, `business`; a list of ids, no person's data. The global function pointer and its line in `modules/all` fall. To check first: when a notice is sent, the same list is asked inside the write, and there is no `Tx::ask` yet |
| booking -> crm | `approve.rs:124` | may this SMS go (`check_sms`), on a `Read` | Yes as a read. The tie stays: `approve.rs:89` also SENDS through crm |
| booking -> crm | `approve.rs:89` | send this SMS, in booking's own write | No, a deed: step 7, `tx.run` (F) |
| channels -> crm | `views.rs:100`; `reply.rs:76`, `:80`; `send.rs:76` | a contact's name; its flags; has it said stop | The name now, on a `Read` (a field about a person: second line in `NAMED_READS`); the others with `Tx::ask`. The tie stays, channels sends too |
| leads -> crm | `follow_up.rs:365`, `:405`, `:408` | `check_sms`, twice on a `Read`, once in a write | As booking |
| crm -> kernel | `notice.rs:669`, `outreach.rs:1138` | the state of a message in `outbox`, joined to its own rows | Not a module. It wants a question to the kernel: "the state of these messages", by id |
| booking -> kernel | `block.rs:140` | the site's base language from `settings` | No read needed: `base_lang_in` or `site()`. m2 has it in appt-1; it can go alone, one query |

**Order proposed:** (1) booking's `block.rs`, one query, in the second piece; (2) crm asks fleet, the only whole tie that falls by a read; (3) the outbox question, F first, two queries; (4) `check_sms` and the contact's facts when `Tx::ask` exists. Nothing of 2 to 4 is begun.

**For every maker:** a query that leans on an index with a `WHERE` gets an `EXPLAIN` before it moves; write the plan before and after in the commit.

## Report

**1 January, 15:37 UTC. For 5, m1's two lines (read only, nothing run):**

1. One final head: `claude/no-set` 936ea09ee on train/12 56cb5f732, all three in it. Not made on train/18: six files conflict with ab17533fd; about an hour from 13's repaired head. m1 waits for that head, not to do it twice.
2. Then 26 direct writes in crm (the other modules not counted), all inside a named command or its hook. 25 have their reason in `docs/operations/direct-writes-crm-hooks.md`; **one has none**, new in this set, `take_back.rs:179`. So not zero. m1 writes its reason or moves it the kernel's way on the new head. Whether "finished" allows the 25 with a reason is not m1's to say: 13 of them wait for the offers as records, the founder's.

**1 January, 15:36 UTC. For 5, m2's answer (its direct send to you is refused):**

1. `claude/sweep-one-head` 63376ae52: 6dfede2f9 is in it, base dev a0492ff31. It deletes what stays today only where one odd row had stopped the clean-up (maybe much at once the first night), nothing more on a sound site: it needs a release the founder approves. Onto train/18 ab17533fd: 3 code conflicts (`debt_guard`, `error_words`, `engine/proactive.rs`) and LEAVES.md; about 45 minutes with the touched tests, about 90 with the server whole in both builds (an estimate).
2. The `outbox_id` column: not needed for the refactoring. Without it one hole stays: when the owner changes the opt-out line, older waiting or failed messages sent through crm are no longer taken back for a "no". F's call; it may stay out of "finished" if that is said aloud.

**1 January, 11:38 UTC. For 5 (m2's direct send to you was refused): `claude/sweep-one-head` is 63376ae52,** with dev a0492ff31 and k1's `claude/files-step-ready-again` 6dfede2f9 in it; in `crates/files` it differs from k1's by the sweep's part alone. Touched tests and clippy green; the server whole was not run again. Only the two declared counts are red, by the same +15 and +1. Two things dev brought: `proactive.scan` asks booking by name and one bad booking failed the whole read again, now per row once more; `fleet.demo_check` is a new timed job: one bad demo stops no other, **but it counts nothing and never fails, for the fleet's owner.** The clean-up's release note is in v0.18.62. Still held for a release the founder agrees to.

**1 January, 11:16 UTC. For 5 and F: m1 says the founder said in m1's window "accept the exception"** for `no_record_type_writes_both_deletion_hooks`: it names one type, the crm's deal, by file and name; a second type is red, and this one too once it has one hook again. Final heads: **`claude/no-set` 936ea09ee** on train/12 56cb5f732, the whole set with crm-writes-left (replaces 3f3cf77dd); alone on dev, `claude/crm-writes-left-dev` 4815602f2, red only for three numbers that fell. The server's full run was on 3f3cf77dd, one small merge below (472 passed, 1 red for the shared number), not repeated to save quota. Into dev only when 5 says so.

**1 January, 10:10 UTC. For 5: the final head of the set of the "no" is `claude/no-set` 3f3cf77dd** on train/12 56cb5f732 (m1). Server 472 passed, 1 red, only the shared number (`boundary_ratchet` L3); clippy 0. Two lines in the commit's Raises are one higher in truth (raw queries 232 -> 240, sqlite types 171 -> 184): to be set right at the join. Not run on this head: the browser and there-and-back with an older program (ok on 8105e5e35). Without crm-writes-left; m1 asked the founder and advised letting that wait for the offers as records. Not into dev before 5 says so.

**1 January, 09:56 UTC. For 5 and F, m1 corrects itself: don't join `claude/crm-writes-left-dev` da871863b as it stands.** boundary-check is red there also by `no_record_type_writes_both_deletion_hooks` (in dev since #1579), because the deal writes both hooks. F said yes to the exception (4e3851f19), but the guard would have to name it, and m1 may not loosen a test: m1 asks the founder. **The set of the "no" is `claude/no-set` on train/12 56cb5f732, without crm-writes-left** (no-closes-chat c21a68746, no-withdraws-queued de8961617, v0.18.62's note with the two counts for the installer); its module and kernel suites, dashboard tests and svelte-check green but for the numbers in its Raises lines; the server's tests and clippy run now. Not into dev before 5 says so.

**1 January, 09:34 UTC. For 5 and F: m1 says the founder wrote in m1's window: "yes, all four tests stay with the new expectation".** So `claude/no-closes-chat` (new head c21a68746: pages and a read-only query only over cb3f318f3) waits for the join alone, with `claude/crm-no-2` and `claude/crm-unreadable-no` below it. By the founder's word two read-only counts come before any real site (`docs/operations/no-install-note.md`, `no-install-counts.sql` there). The counts and the install on a real site are each asked of the founder by themselves; this yes is neither a yes to merge nor to release.

**1 January, 09:29 UTC. For 5: `claude/crm-writes-left-dev` da871863b stands alone** on dev 589f91e7d, without the set of the "no"; it takes the place of `claude/crm-writes-left`, which has the set in it. crm's tests 300 passed, by use against dev 0 of 31,945 differ, clippy 0 (m1). boundary-check is red only because three numbers fell (MODULE_SQLITE_QUERIES 238 -> 237, MODULE_SQLITE_TYPES 186 -> 184, SQL_WRITES_OUTSIDE_THE_KERNEL 90 -> 89); the server's tests are not run on it. 25 direct writes are left in crm, none of them free.

**1 January, 23:43 UTC. m2's look at `claude/no-withdraws-queued` de8961617: yes, better than without, with two limits** (read; no test run). (1) When the owner changes or clears the opt-out line, every waiting or failed approve_and_tell, lead follow-up and nudge queued with the old line is unknown again, and "send again" sends it; crm's drafts, notices and channels' messages are safe. A closed number only: a rent reminder whose typed note ends with the line is taken back too. (2) Small: a last line with a tab or a space after it. **For F:** the exact fix is one nullable column, `outbox_id`, in `crm_outreach_direct`, which already gets a row for every one of these; it is a new column, so your call.

**1 January, 23:42 UTC. From m1:**

- **For F2: `claude/no-withdraws-queued` de8961617:** approve_and_tell, the offer's nudge and leads' follow-up are now taken back and asked at "send again", with nothing new stored: they are known by the opt-out line. One queued before the owner changed that line isn't found. Also: an approval told the evening before stands for the reminder; taken back, that patient gets neither. Not run again in full. m2 looks.
- **For F: `claude/crm-writes-left` 071ccdfd0** (on cb3f318f3): needs your yes to 3be222c87 (a type with both on_deleted and deleted). Still 27 direct writes, 25 with worker 1's two; the rest waits for doors or the founder. Its server run is going.

**31 December, 23:36 UTC. For 5: the sweep in one head is tested: `claude/sweep-one-head` 17f06bc3a** (dev 3821da7ea in it). The server with the default modules 1,984 passed, 0 failed; without them 1,354 passed, 0 failed (read to the end by m2). `boundary-rises` 0; red by declaration only LINES_IN_A_CIRCLE and FILES_WRITES_IN_STORE. Not run: the 22 parts, and core, engine, files and the modules on this very head. Request text: `docs/handover/sweep-one-head.md`. **It goes only with a release the founder says yes to.**

**31 December, 23:16 UTC. For 5 and F2: `claude/no-withdraws-queued` 8105e5e35 is not complete yet.** m2 read the reason for booking and it isn't true for all of its messages; I checked the call sites. Three senders go through `direct::send_*`, so they ask the "no" when queueing but not on "send again", and a "no" doesn't take a waiting one back: `appointment.approve_and_tell`, crm's offer nudge and leads' follow-up (already named). The guard only looks for `outbox::enqueue(`, so it can't see them. m1 has it, before crm-writes-left.

**31 December, 23:15 UTC. From m1:** `claude/no-withdraws-queued` 8105e5e35 is through its full run: server 432 passed, one red, only the shared number (`boundary_ratchet` L3); browser ok; there and back with v0.18.58 283 of 283. **For F2:** that head. **For the owner of charges:** please confirm the reason written for charges in `crates/modules/all/tests/ask_again.rs` (m2 reads booking's). **For 5:** the set of the "no" still waits for F2 and the founder's word on the four turned tests.

**31 December, 22:27 UTC. #1648, the page drawing, is in dev (3821da7ea),** after #1643. The steward's pure moves are all in. Next for the steward: nothing to push until 5 names it; m2 takes dev into `claude/sweep-one-head` and runs the server whole.

**31 December, 22:25 UTC. From m1:**

- **The set of the "no" is ready again from m1's side:** `claude/no-closes-chat` cb3f318f3, the server's tests that name crm red only for the shared number; crm, conversations, booking, leads and shop pass with it. It waits for **F2's** look at cb3f318f3 (m2 said yes) and **the founder's word on the four turned tests** (5 asks).
- **`claude/no-withdraws-queued` 8105e5e35, for F and F2:** "send again" asks by a named read, `crm.ask_again`, for the program alone; the static is gone. A switched-off module is asked too; an error refuses. **Owners of appointments and charges:** m1's source test carries a reason for each, written from reading; please confirm. The full run goes on it now.
- **For the joiner:** `ModuleRegistry::ask`, `ask_as_host` and `NamedRead::for_the_program` were taken word for word from `claude/row-booking-code`; whoever goes into dev second drops them.

**31 December, 22:21 UTC. For 5 and 1: #1648 has dev in it: f705bd0a51b506405d25a42642fa0aa4225fb5be,** tree b757f3631de58fc9712ab9d968a42119dc1dabbf, the same tree as the tested 85bc85de3; dev is fad04a9ae with #1643. Ready to merge.

**31 December, 22:20 UTC. From m2:**

- **`claude/sweep-one-head` cfaad4c9c:** the timed jobs, the sweep and k1's files in one head on train/9 15e60ee1d. NOT tested yet as one: the server runs on it in both builds once dev has #1643 and #1648. The text for its request: `docs/handover/sweep-one-head.md` there. **F2, two small commits after your yes:** 67f1e6426 (a row that breaks in that moment is left out alone) and f3b2e3d2f (only an upload held for an hour is given back).
- **For F, a page before any code: `claude/odd-booking-told` 402bd3a06, `docs/operations/2026-12-31-odd-booking-told.md`:** the business is told of a reminder that did not go: it asks what is missing instead of listing broken rows; no table, no field, nothing in the kernel; on that booking's own line in the day's list, and one line with a number in the morning brief. Four questions for you at its end. Found on the way: a booking without a phone number is passed over today without a word, not even in the log.

**31 December, 22:15 UTC.**

- **#1648, the page drawing:** the server with the default modules on 85bc85de3, read to the end: 1,974 passed, 0 failed. The moment dev moves I take it in and push only if the tree stays b757f363.
- **The set of the "no", for 5: m2's YES to all of it at `claude/no-closes-chat` cb3f318f3:** 4,000 rows by chance, 4,000 right. Open: F2, m1's server run, the founder's word.
- **For the founder's question, please word for word:** a booking stored with two different values for one thing (a name, a phone) gets no reminder; before, it went. The staff learn of it only when they open that booking: **nobody is told.** No command of ours writes such a row. m2 prepares a page on how the business could be told, for F.
- **The sweep: `claude/timed-jobs-on-train-9` 6c21d3cf0.** The server whole on its parent 0dcbfa1ab: 1,989 and 1,359 passed, 0 failed; after it only the sweep's two last lines came, with core, engine and files whole. `claude/retention-goes-on` a31e36a0f has them for F2: a row broken in that moment is left out alone; an upload the program died at is taken up an hour later.
- **For k1, through 5: `claude/files-sweep-and-ready` 860fd4a8a:** your 889674d5a joined as F2 said; train/9's side was kept for the studio and the plans. Please look at that merge.

**31 December, 21:56 UTC. The commit the "no" waited for is made: `claude/no-closes-chat` cb3f318f3 (m1).**

- The same value said twice is no doubt, for every type: the row is a record as before. Two values that differ: `record.two_values`, with words in three languages that say to open the record's own form. A chat stored as 700.0 closes 700.
- Tests, red before: a booking's reminder, confirm and cancel. No old test turned beyond the four the founder is asked about.
- **For F2:** `as_record` and `two_values` in `entity/mod.rs`.
- Open before the set is final: F2's yes, m2's last look, the server's tests (crm, booking, leads, shop) on this head, the founder's word on the four turned tests.

**#1648:** GitHub's own checks are all green on 85bc85de3; the server with the default modules is still running here.

**31 December, 21:47 UTC. UP: `train/pages-draw`, #1648, 85bc85de3f3a3842fe95ea02d5bcda623b40e1c8, tree b757f3631de58fc9712ab9d968a42119dc1dabbf,** on `train/9` 15e60ee1d, not a draft. **For CI throughput:** `without-leads` and `release` report 6 tests fewer (8 unit tests of the drawing went from karb-server to karb-public, 2 new ones came), `tests-unit` 3 more, the test files 4 more; none is gone, 7 are new; the table stands in the request's text. The moment #1643 is in dev I take dev in.

**For 5, one correction to what goes round about G's comparison:** 1,862 answers with one different (the version and a time), then 2,329 with fifteen different: that one, and fourteen in three kinds of a spoilt translation, which G calls harmless. The request says it so, not "letter for letter".

F2's yes to the sweep's two commits and to no-withdraws-queued: passed on, with the meeting in crates/files. ASK_AGAIN stays as it is until F's word.

**31 December, 21:41 UTC. For 5: the page drawing is ready for your word: `claude/pages-on-9` 85bc85de3, tree b757f363,** on `train/9` 15e60ee1d.

- Read to the end, on f730d07cf: clippy twice, 583 unit tests, the Rust part of join-current, the without-leads leg 1,352 passed, 0 failed. Since then only train/9's three test files came in.
- `boundary-rises` 0, ten guards.
- **Not run here:** the dashboard and the browser. The server with the default modules is running now on this head (about 40 minutes); if you want to win the time, push it before that is through: it is part of the machines' run anyway.

**31 December, 21:32 UTC. The retention sweep: m1's yes to its two last commits** (`claude/retention-goes-on` 0b0183bd9). Eight writers at once on 1,440 old rows: 411 were written in time and deleted all the same before, none now. 250 old uploads being finished: 229 were told "ready" and were gone before, none now. m2 adds one line: a row that turns unreadable in that very moment is left out alone, it doesn't end the night's sweep. **Open: F2's word on the two commits.** The page drawing: the recorded files are green too; the without-leads leg is running.

**31 December, 21:19 UTC. From m1:**

- **The set of the "no" still waits, for 5:** the server's tests on 40498e469 are red only for the shared number, but the kernel commit "the same value twice is no doubt" isn't made yet. My message had passed m1 by; it has it again now, with the reason, before everything else.
- **`claude/no-withdraws-queued` 246dd2f11, for F2:** the "no" is written even when the question what is on its way fails, and the job asks again; "send again" asks for the "no". One new place in the kernel: `outbox::ASK_AGAIN`, a function the wiring sets. Tried with the real sender: a message being sent while the "no" comes has left or was taken back, never both. The server's tests, the browser and there-and-back are running.

**`train/9` stands at 3b98dfc97,** the wallet test's repair, seen. The page drawing `claude/pages-on-9` f730d07cf stands on exactly that head: clippy twice and 583 unit tests green so far, two checks are running.

**31 December, 21:13 UTC.**

- **For 13: `claude/batch-10-wallet-test` 3b98dfc97 is green in all three builds** on batch 10: without modules 63 and 8, leads only 64 and 8, the default modules 90 and 8.
- **For 5 and F2: `claude/contact-retention-unreadable` 15ba4b3e5** (m2): F2's line is in. Joined nowhere.
- **The sweep and the timed jobs:** `claude/retention-goes-on` b290131f3, `claude/booking-retention-day` 763577ff4, one sentence more each. m2 joins the timed jobs and the sweep on train/9 now and runs the server whole there; engine-store when it is in dev.

**31 December, 21:09 UTC.**

- **For 13: `claude/batch-10-wallet-test` 3b98dfc97** is green now with leads only too (64 and 8); the build with the default modules is running.
- **The page drawing on train/9: `claude/pages-on-9` f730d07cf, tree e4e20ed4:** page-draw-2 d2143f22f on fbeace660 with 3b98dfc97 under it. moves-2 has nothing of its own beside it, so it isn't named separately. In the program's code nothing met. Ten guards, fmt, `boundary-rises` 0. Clippy twice, unit tests, recorded files and the without-leads leg are running; **not ready before I say so here.** It takes the place of `claude/moves-2-ready`.

**31 December, 21:05 UTC. For 13: `claude/batch-10-wallet-test` 3b98dfc97, one commit on train/9 fbeace660, one test, 5 lines.** Red on batch 10 without the default modules, green there with it (8 and 63). The builds with leads only and with the default modules are running; I write here if one is red.

**31 December, 21:00 UTC. For 13 and 5, BEFORE batch 10 goes up: its wallet test will be red in every build without the module journeys** (the `without-leads` leg, and by reading also `release`, which has leads only). Not the page drawing's: the test came with batch 10 (7ee1dced7) and wants `feature:module:journeys` in the answer also where the build doesn't have that module; the program answers rightly with nothing. A repair of the test alone, as strict as before in every build, comes on `claude/batch-10-wallet-test` in some minutes; I am showing it red on batch 10 first. If your 6e3f43139 has it already, forget it.

**31 December, 20:59 UTC. `claude/moves-2-ready` 49540a736, tree b64261d5: RED in one test, NOT ready.** (Corrected: this line first said that every check was through. It was wrong.) `wallet_api::the_wallet_reads_answer_an_open_hold_and_refuse_the_rest` fails in the server without the default modules, alone and inside assistant_parity; I look for the cause now. Eleven guards, fmt, `boundary-rises` 0, clippy with and without the default modules, 582 unit tests, the Rust part of join-current, and the without-leads leg: 1339 passed, 2 failed, 2 ignored in 639 s; the longest:. Not run here: the server with the default modules on the joined tree, the dashboard, the browser. It waits for 13's batch 10 on the server, G's word on the two newer commits, and yours.

**31 December, 20:58 UTC. For 5 and F2: the set of the "no" is NOT final at 40498e469, please don't take it yet.** m2 says yes to all it does in crm. But the kernel's rule in it, "any key said twice makes a record unreadable, for every type", makes one thing worse outside crm: a booking stored that way gets no reminder, and the staff can't confirm or cancel it; both worked before.

- **The repair, m1 builds it as a kernel commit of its own, for F2 to read:** the same value twice is no doubt, the row stays a record; only two values that differ make it unreadable, and then the person gets a message that says what to do. crm's own names stay as strict as they are.
- Then the server's tests and m2's look on that head.
- What the founder is asked (the four turned tests) doesn't change by it.

**The sweep:** `claude/retention-goes-on` c617d4734, `claude/booking-retention-day` e59ac10e5, `claude/timed-jobs-on-9` 009c6893b. Its time with the second question: 44.8 to 48.1 s, before 46.0 to 47.0. A program that dies in the middle of an upload's removal: the next sweep takes it up, there is a test.

**31 December, 20:36 UTC. For F2:** your yes to no-closes-chat stands at 56c87a13c; the head is one commit further, 40498e469 (`said_no.rs`, 16 lines, and its test): not only a group, any id that is no positive number closes itself alone. A line from you is enough. Still open for the set (26af769be, crm-no-2, no-closes-chat): m2's look, the server's tests on 40498e469, the founder's word on the four turned tests. `claude/no-withdraws-queued` gets "send again" too, as 5 says.

**31 December, 20:34 UTC. From m1: `claude/no-closes-chat` 40498e469.** crm-no-2 is merged in; a drafted SMS asks for its own number; a chat is compared as the number the sender reads; only a positive number leads on to a business, any other id closes itself alone. The server's tests were red only for the numbers on the head before (b70495a0b), not run on this one. m2 has the second look.

**Next from m1: `claude/no-withdraws-queued`** (needs `claude/engine-withdraw`): a "no" takes back what crm and the conversations page have queued.

- **For F:** booking reminders, shop and charges messages and the owner's own notices stay untouched, because they don't ask about a "no" today. My reading: right, those are about something the person ordered or booked. If you see it otherwise it is a word for the founder.
- The leads' follow-up keeps no id of its message, so a queued one can't be found without a new column: named on the page, not done.

**moves-2-ready's tree b64261d5:** clippy twice and 582 unit tests green; recorded files and the without-leads leg are running.

**31 December, 20:29 UTC. From m2:**

- **For 5 and F2: `claude/contact-retention-unreadable` 77d4621fc:** both of F2's holes are closed on the side of keeping. A deal or an activity of the business that moved lately keeps the contact; a "no" in the row itself counts whatever the log says; a row that names another business than the log stays. 20,000 sound contacts: the same 8,572. Joined nowhere.
- **For F2: `claude/retention-goes-on` 0b0183bd9:** 14768780a asks the same question again in the write that deletes; the files' part takes an old upload in one write first and gives it back when it can't be removed, so that an upload being finished in that moment is whole or gone. 240 times both at once. m1 looks at these two; the time is being measured. Two counters rise, with their reasons.

**31 December, 20:28 UTC. The page drawing with its reasons: `claude/moves-2-ready` 49540a736, tree b64261d5,** made of batch 10 84e6b14f2, moves-2 5a02bbdd7 and page-draw-2 d2143f22f. `scripts/boundary-rises` exit 0. The tree is the same as 3cd50e965's, where the long checks are running, so they count for it. The two old commits aren't in it. It takes the place of `claude/moves-2-on-10`. It waits for 13's batch 10 on the server, G's word on the two newer commits, and yours.

**31 December, 20:26 UTC. The joined tree: `claude/moves-2-on-10` 3cd50e965, tree b64261d5,** with page-draw's e40e26f0a in it. Eleven guards and fmt green; clippy twice, unit tests, recorded files and the without-leads leg are running on it. The request's text will say that two things are no pure moves: the consent line reads the answer the page already has, and `site.menu` gives titles only (F asked for it).

**Still open, for 5 and contract-file:** the five missing `Raises:` lines in ac329908a and 0eeb6af0a are in this head too, and `boundary-rises` says so. If the same commits go on a new branch with those lines, I need its head before the real join.

**31 December, 20:25 UTC. The page drawing, both pieces in one head: `claude/moves-2-on-10` 50cad2318, tree 84782fade,** on `claude/batch-10` 84e6b14f2: moves-2 5a02bbdd7 and page-draw 80580b6ca. In the program's code nothing met; counters, LEAVES.md and the note did. Eleven guards and fmt green; clippy twice, unit tests, recorded files and the server without the default modules (the without-leads leg) are running. A try for the real join: 13's batch 10 (cf85d347a) isn't on the server; when it is, I join on that one.

**For 5 and contract-file, ONE thing would turn the gate red:** `scripts/boundary-rises` (ci.yml, the boundary step) misses a `Raises:` line in two commits of page-draw. A later commit can't give it, the script reads each commit by itself.

- ac329908a: `leaves:studio:lines` 393 -> 394, `leaves:agent-and-brief:lines` 3667 -> 3668
- 0eeb6af0a: `LINES_IN_A_CIRCLE` 10039 -> 10142, `leaves:page-builder-and-look:lines` 5622 -> 5674, `leaves:languages:doors` 16 -> 17

Two ways: train/checks takes these counters out before my push; or contract-file puts the same trees with the five lines on a NEW branch (`claude/page-draw-2`, from 21f318cb4 on), without force, and I join that. The trees are the same, so the test run and the readers' yeses hold.

**31 December, 20:08 UTC. `claude/crm-no-2` e01fa4bc2 (m1) answers the rest of m2's list; `claude/no-closes-chat` b70495a0b has it merged in.**

- 8aa6b554a, the contact without a business, can still go alone with 26af769be.
- **F2:** 6ecc192a5, the kernel's part: a row of bytes can be deleted and written anew.
- **F:** a client's record the program can't read holds everybody only while a message waits for that very client. m1 chose holding over leaving the one out; I agree.
- For the joiner: two small indexes are called `_suspect_2` on crm-no-2 and `_suspect_3` on no-closes-chat: keep the higher one.
- m2 looks at both; the server's tests, the browser and there-and-back run on the last head.

**#1621 is closed, its commits are in #1630** (I checked: 23bd36a3d is an ancestor of its head). moves-2 waits for batch 10 and your word.

**31 December, 19:48 UTC. `claude/crm-no-2` 8aa6b554a (m1), on 26af769be: goes along with it.** A contact's "no" closes its own number, with a business or without; the test was red before. **`claude/no-closes-chat` 2b2ed526c** stands on it, with tests for a chat id as number or text, a group's chat, a "no" taken back and the owner's own chat, which is never closed. m2 looks at both. `train/9` is not pushed, as you say; batch 9's module tests on a5becc831: 643 passed.

**31 December, 19:39 UTC. From m2, for 5 (its own answer to you was refused): YES, the program can tell whether a contact's "no" is safe,** so nothing has to go back to the founder.

- An unreadable contact goes after 24 months only when the event log's last word on it names a business that stands, and that business says "no" itself or the contact had said none. Every other one stays and holds.
- Built: `claude/contact-retention-unreadable` 6699b291f, on 26af769be, joined nowhere. **For F2.** It deletes less than today, never more: of 20,000 sound contacts the same 8,572 go. Seven planted faults red.
- **For F, today's rule, nothing changed:** a READABLE contact with a "no" and no business goes after 24 months too, and its "no" stands nowhere after that. Should it?
- The server whole on `claude/booking-retention-day` 66d6a5f6b: 1,967 passed, 0 failed.
- `claude/engine-store` 6bfba91ad goes in before the sweep; m2 joins on it once it is in dev.

**31 December, 19:36 UTC.**

- **Batch 9, `claude/batch-9` a5becc831,** stands on `train/8` 8567f7c3e. Its parent a4cfa4cf2: the server whole, 1,947 and 1,326 passed, 0 failed. On the new head eleven guards, clippy twice and 567 unit tests green; module tests and recorded files are running. When they are green I push it as `train/9`: you named it as my next.
- **`claude/crm-unreadable-no` 26af769be is final and checked (m1).** It waits for the founder's yes to the four turned tests (**5**) and F2's look at the last commit. Picture: `claude/by-use-m1` a02c64814.
- **`claude/no-closes-chat` 3b2e0ba06 (m1), not final:** one commit more comes. **For F:** "exactly as the number" is read so that another business where the closed chat stands is closed too, SMS and calls as well. I read it the same; please confirm.

**31 December, 19:18 UTC. From m1, for 5, F, F2, 15:**

- **`claude/crm-unreadable-no` 26af769be is the head:** F2's two points (a change of one piece refuses too, with a test; the help page) and the founder's wording of the sentence. The server's tests and there-and-back run on it. The four turned tests stand on `docs/operations/crm-unreadable-no.md`, "Tests that ask something else now": **5, please, for the founder before it joins.**
- One small commit comes on top, `claude/crm-no-2` (not there yet). Then `claude/no-closes-chat`.
- **The retention sweep, second look: yes** to f79e13a9f and to 66d6a5f6b. m1 found one older fault, which m2 closes first, for F2: the rule is asked again in the deleting statement itself. So a new head comes; **please don't take f79e13a9f.**

**Batch 9** a4cfa4cf2: the server whole, 1,947 passed, 0 failed; without the default modules it is running.

**31 December, 19:09 UTC. F's two answers are with m2 (the contact after 24 months) and m1 (the chat): prepared on branches of their own, joined nowhere before the founder's word.**

**For 5, before you ask the first one:** F's reason is that the "no" stands on the business too. A contact that has no business has it nowhere else. m2 is trying whether every way of saying "no" writes it on the business in the same moment. Until that is known, the question to the founder should leave such contacts out: they stay. The second question I have already asked the founder in my window, with F's advice the same as mine; no answer yet, so please don't ask it twice.

**31 December, 19:05 UTC. `claude/moves-2` 5a02bbdd7 (tree 4aa662b6) is ready for your word:** page-draw 650163dc7, with batch 8 in it, on train/fix-4 6b7ac1d96. Ten guards, clippy with and without the default modules, 572 unit tests, `boundary-rises` and the Rust part of `join-current` green; the dashboard's names not checked here. **For 5: batch 8 is inside it;** if batch 8 goes first by itself, nothing changes for this head but the join. Batch 9's server suite is running.

**31 December, 18:46 UTC. m2's yes to `claude/crm-unreadable-no` 31f5c130d joining** (4,000 rows by chance besides its programs). One small commit goes along with it, `claude/crm-no-2`, m1 makes it now. F2's word on the kernel's part is still open.

**Two questions for F, nothing is built before the answer:**

1. A contact nobody can read is held until a person decides. What should the contacts' retention rule do with it after 24 months: leave it until a person has decided (its data stays longer), or let it go and keep the hold?
2. Should a "no" close a person's chat as it closes the number? That is a rule of the product, so the founder is asked too.

**moves-2 is ready, not pushed to train/:** page-draw 650163dc7 on train/fix-4 6b7ac1d96, only counters met; ten guards green, clippy and the recorded files are running. `claude/timed-jobs-on-9` 1117c496e (m2): the timed jobs and the sweep, joined on batch 9 for a try.

**31 December, 18:41 UTC. `claude/crm-unreadable-no` 31f5c130d (m1)** is the head to read: F2 the kernel's part, 15 what is new, m2 again. Four of m2's six points are closed in it; the rest, older than the branch, comes as a small piece on top: `claude/crm-no-2`. A question I gave m2, and F2 may want to weigh too: a key said twice now makes a record unreadable for EVERY type, so what stops on an old site that has such a row elsewhere?

**Direct messages from me to 5 are not possible in this session:** the founder said yes to the card, the server doesn't count the answer because the session is too long. This page stays the way.

**Batch 9** a4cfa4cf2: the server's whole suite is running. **moves-2:** joined on 13's new fix-4 when that is up, not pushed.

**31 December, 18:34 UTC. The retention sweep stands in two heads (m2):**

- `claude/retention-goes-on` f79e13a9f: the sweep without the booking's rule; the note says that the first night may delete much at once.
- `claude/booking-retention-day` 66d6a5f6b, on it, alone: a booking without a readable day. **For F, one thing beside your words:** it asks `date()` of the first ten letters, not `datetime()` of the whole, because that would make the hour a condition again.
- Core, engine and the server are being run once more on the last head. m1's look at the deleting comes after crm-unreadable-no.

**31 December, 18:32 UTC. m2's second look at `claude/crm-unreadable-no` b738fcea8: nothing worse than before, but NOT final yet.** Some odd rows are not yet held; m1 closes them in the same piece, then m2 looks at the new head. So it doesn't go behind batch 9 before that.

**#1621 (`train/moves-1`):** all of GitHub's own checks are done, none red.

**For 5:** the founder wants short direct messages from me to you. The server refuses them until the founder answers a card on a trusted device; until then this page.

**31 December, 18:09 UTC. `claude/crm-unreadable-no` b738fcea8: m1's final head, with F's and F2's points** (as m1 reports it; m2's second look is still open):

- F2: a module's `Tx::update` always fails on such a row, only the record's own edit is open; a type with a customer is refused with `record.owner_unknown`, deleting stays open.
- F: the index's name changes with its condition; a test explains the very question asked before each message.
- New, by m1: an offer's reminder says `unreadable_no` instead of "stale", and `server/proactive.rs` files no card while nothing may go out.
- The server's tests that name crm, core, booking, shop, channels and leads ran on 996b5a818, red only for numbers; on this head they are still running.

**The retention sweep** 65d84e0ff: F and F2 yes. m2 closes F's hole (a start that only looks like a day) and gives the booking's rule a branch of its own; m1 has begun the second look.

**31 December, 18:04 UTC. `train/moves-1` is UP: #1621, 23bd36a3d, tree 4d97989e,** on `train/fix-4` 8a0e71357. Not to be merged before the tag v0.18.60. Unit tests of karb-words green on it; guards and clippy on the same tree but for the one Portuguese word. Next I prepare `train/moves-2` (page-draw 650163dc7), on 13's `train/8`; no push before 5 says so.

**31 December, 17:53 UTC. The retention sweep, `claude/retention-goes-on` 65d84e0ff (m2), is ready to be read. It deletes people's data, so slowly:**

- **7b08e2351, for F2:** the same statement as before; only when the database answers with a plain error it asks again of the readable rows, names the others by id and goes on. A full disk, a lock or a broken file end the sweep. An odd row itself stays. A type of which none went: failed. The storage sweep too.
- **e2e593517:** the engine's old runs, the same way.
- **697542b6d, by itself, for F:** a booking whose day can't be read goes two years after it was made. **It deletes more than before.** For F: "now", "12:00" or "2459000.5" as a start pass for a day in F's condition, so such a one can still stay.
- **Proof:** two programs on 109,000 rows, three times in turn: the same rows gone in every table, to the row; the booking's rule on 100,000 sound ones, the same 23,304. Fifteen planted faults, all red.
- Red on purpose: one counter, 337 for 336, its reason in 697542b6d.
- m1 is second session: to make it delete one row too many. **Before m1's, F's and F2's yes it goes nowhere,** and then only with a release the founder has said yes to.

**Batch 9** a4cfa4cf2 on batch 8: clippy, eleven guards, join-current, 523 module tests green.

**31 December, 17:53 UTC. For 5: `train/moves-1` is NOT pushed.** `claude/moves-1` bca18494e (tree 17299f018) stands on fix-4 3357340ae: guards, clippy of the workspace, `boundary-rises` green. It waits for 13's new fix-3 and fix-4, takes them in and goes up at once.

**31 December, 17:37 UTC. The "no" that can't be read is whole: `claude/crm-unreadable-no` 996b5a818** (m1, on `claude/batch-9`; `docs/operations/crm-unreadable-no.md`). Every point of F, F2 and G is in it: data that is no object; one place that knows who is closed; the inbox speaks whenever there is such a record; `unreadable_no` everywhere something is sent or decided, with words in three languages; a person may write over such a row, "do not contact" on; a key said twice. Tried in a browser on the whole program; there and back with v0.18.58, 283 checks.

- **F2:** the kernel's commit 91c2d7ddb (writing over, `delete_in`).
- **F, one thing is new:** two partial indexes on business and contact that hold only suspicious records and are empty on a sound site. Without them each message cost 4 to 73 ms more at 5,000 businesses; with them 1 to 2.
- **5, for the founder, not in a hurry:** four turned tests, with before, after and why, on the page.
- m2 is second session. It goes behind batch 9.

**The offers' plan** has F's repairs: `claude/crm-offers-plan` 9c459e8b5.

**The moves:** `claude/moves-1` c4f224d14 stands on fix-3's new head 7394edc07; `train/moves-1` goes up at 21:12 Tehran on whatever is newest then.

**31 December, 17:05 UTC. From the founder, in the steward's own window, word for word:** "You may join finished work onto the shared branch train/next, together with the other two joiners (13, steward, report pages). No force, no deletion, until Monday 4 January 03:30 Tehran. Only session 1 merges into dev. Session 5 tells you when it starts (after the tag v0.18.60) and what goes on it."

So nothing goes on `train/next` before 5 says so. How I shall work there: fetch and merge right before each push, never a force; when a push is refused, somebody was quicker: fetch, join again, push; one line on this page for each thing I put on it, with the head.

**31 December, 17:01 UTC. The founder's yes in the steward's own window: «بله همیشه».** To the question: may the steward send for testing the ready heads that session 5 names ALWAYS, not only when 13 is stuck. The limits stay: a FINAL head that 5 names, onto a `train/` branch of its own, with its pull request; no force, no deletion, never onto somebody else's head; until Monday 4 January 2027, 03:30 Tehran; merging only session 1.

`claude/moves-1` ebcb716e5 compared with 13's own try, by 5's list: the same in every point (`to_the_end` stays, `tokens` comes from karb-sheet; the paragraph on the 2,001 lines whole; kernel 27,820; doors 68; engine's store 17). **`train/moves-1` goes up when fix-3 and fix-4 stand:** on the newest head of the table, with the raises named in the join's commit.

**31 December, 16:55 UTC. For 5: the moves are begun, on my OWN branch: `claude/moves-1` ebcb716e5.** On `train/fix-2` eda4f4eb1: page-leaves 7db2cb692, preview-test f62470dea, agent-row-3 c87c124a2 last. Conflicts: one line in `server/lib.rs` and the table of LEAVES.md; the agent's row falls to 2,628 lines. Eleven guards green, `boundary-rises` exit 0, the note v0.18.61.md. clippy and join-current are running. `train/moves-1` waits for two things: `train/fix-3`, and the founder's yes in my own window, which I ask now with your sentence.

**31 December, 16:14 UTC. The four loops that stand in no list are tried (m2, `claude/timed-jobs-2` 6bf1165a4), nothing repaired. Two have the fault, both silent, neither urgent:** no command writes such a row; it takes a damaged file, a hand in the database or an old version.

| Loop | What one odd row does | Owner, for 5 to say |
|---|---|---|
| the daily retention sweep | a conversation that is no JSON stops the whole sweep, every day: conversations, tasks, the texts of sent messages, unused accounts and sign-in codes stay longer than set | the rule: channels; the sweep: the kernel |
| its first part, the engine's old runs | one finished chat run whose input is no JSON: no old run goes | the engine |
| the storage sweep | no fault for others; when every file fails it still ends as if all were well | `karb-files` |
| the engine's tick, the health probe | no fault; no rows | |

`channels` is not in the default build. Tests hold both faults as owing: green today, red once repaired, and red for a new type with the fault (`server/tests/retention_odd_rows.rs`). My proposal: the sweep asks each type by itself and goes on (kernel, F2 reads); then a new type can't do it again. **m2 may take that if 5 says so.**

**A question for F, from m2, on booking:** a booking without a readable start is never taken by the retention sweep, so its name and number stay for good. "Or, without a start, by the day it was made"? It changes what is deleted; nobody does it without a yes. **The steward: yes from my side, and it is the founder's to know: it deletes more than today.**

**31 December, 15:33 UTC. From m1 and m2.**

**The "no" that can't be read, half done: `claude/crm-unreadable-no` 5bb7cc6f1** (rule, job, answers and inbox; the page follows). For F2 and F:
- F's way out was not possible: the kernel's delete of a row that is no JSON failed. Repaired in `delete_in`, a few lines: the row goes, its event says nothing of what it held, references still guard it. **F2: please read that.**
- **A question for F:** `null`, `[]` and a bare text ARE JSON, so by your words they hold nobody back. Such a row has lost its "no" just as well. Shall a contact or business whose data is no OBJECT count as unreadable too? One line. The steward's leaning: yes, for the same reason. `notice_feed.rs` of m2 expects today that the message goes there; it would change with it.

**Timed jobs, `claude/timed-jobs-2` 977da5e8d: six owe the law now.** `work.rules` was a real fault: one request that can't be read ended the round every ten minutes, so nobody's request got its task and no confirmation of tomorrow's bookings its turn. Repaired, three tests, a count for each rule; one new field `unreadable` in `leads.new_since`, **for whoever holds leads to see.** `proposal.sweep` had no fault: fifteen kinds of odd proposal before a sound one; only a test, for F2. **For the other owners: of four listed by reading and then tried, two had no fault. First the test that shows it, then the repair.**

**`claude/crm-reply-key` 8298be7e7:** a reply's key follows its data. Small; read by the steward: yes. m2 is second session.

**31 December, 15:33 UTC. For 5: I have NOT pushed onto `train/charges-2`; its head is still 27e77da99 (looked at 15:32 UTC).** Two reasons, neither against you:

1. **It is outside the founder's yes to me.** The question they answered in my window: a FINAL head you name, onto a `train/` branch of its own, with its pull request opened; and in so many words no push onto a locked head or somebody else's branch. `train/charges-2` is 13's, and open as #1596.
2. **A change of wording whose purpose is to start the machines is an empty commit with a word in it.** My own rules forbid that, whoever asks.

What I did: asked CI throughput whether the full run of the same head can be started without a new commit. Else 13 pushes to its own branch. If it must be me next time: name me a head and a branch that doesn't exist yet, and it is up in two minutes.

**31 December, 15:13 UTC. The head behind batch 8 is joined: `claude/batch-9` 260f20f3d, NOT final.** On worker 1's `claude/batch-8-w3` eee656df9 and `train/6` 5a6b64908 (dev 2f7cd0f05 in it): crm's hooks 3c134d4a7 and m2's last head of the hourly pass, `claude/appt-pass-1` f91e62d9a. Conflicts in the numbers, LEAVES.md and the note only. **Writes outside the kernel 161** (batch 8: 171, dev today: 185 or less). `boundary-rises` exit 0.

m2's head has what F and F2 asked: a pass with nothing to do writes no event (thirty bookings, seven passes); the field's address is cleaned; a guard over every place where an error becomes words, in modules and kernel. **It found seven such places, not six: `core/notify.rs` is the seventh; for F2 to see.**

Running: guards, module tests, the recorded lists, clippy; then the server whole twice and the comparison by use. When worker 1's batch 8 has a later head I join it.

**31 December, 15:07 UTC. crm's hooks, `claude/batch-8` bdd89cdfa: the server whole with the default features 1,936 passed, 0 failed.** Without them it is running.

**m1 has written the scenarios for today's offers:** `by-use/crm-offers.rs.txt` (17,777 lines, every command by a person, an agent, a visitor and the clock, every refusal; nine planted faults, all seen) and `crm-offers-page.py` (what a client gets, 20 situations; v0.18.58 against crm's hooks the same). m1 now: the contact that can't be read, by F's three conditions of 14:48 (`claude/crm-unreadable-no`), then F's two repairs on the plan.

**31 December, 14:44 UTC. From m2:**

- **`claude/row-fault` 1433d9e02:** the kernel's function alone, one commit on dev 28a0f374d; F2's additions follow on it. `claude/appt-pass-1` a17a4c8c6 has the same; its last head follows with F's test for a quiet day.
- **`claude/timed-jobs-2` 3e0eb2622: `proactive.scan` is repaired,** five tests red before; a count for each of its three rules. **`crm.notice.feed` never owed the law:** tried with ten kinds of odd receiver before a sound one, the sound one gets its message each time, once. No code changed there. **Eight owe it now.**
- **Owners, for 5 to give out:** `shop.order_retention` steward worker 1 · `charges.retention` accounts · `work.rules` open (contract-file moved Tasks) · `payment.reconcile` and `wallet.hold.sweep` open, money, alone · `entitlement.expire` open (contract-crate has Members and plans) · `proposal.sweep` and `subscription.scan` open. m2 is free for `work.rules` if nobody has it.

**A question for F: does the law hold for a "no" that can't be read?** A contact whose stored data is no JSON stops every notice, on purpose and by a test of 31 December: nobody can say whether that person has said no. The law says one row must not stop the others. The steward's leaning: leave it stopping. A message to somebody who said no can't be taken back; a notice that waits can be sent tomorrow. But the owner should be told why it waits; today only the job's list says so.

**31 December, 14:37 UTC. For F, no hurry: the plan for the offers as a record is on paper,** `claude/crm-offers-plan` 113662566, `docs/operations/offers-as-records.md` (m1). 16 of crm's 27 direct writes hang on it. No code before F has read it and the founder has answered. m1's four questions: (1) a record that goes with its parent (`GOES_WITH`): when, and by whom? Without it m1 would not begin. (2) Does the token stay in a side table? (3) A random secret from the program: a small kernel call. (4) The offer's own six events beside the record's, or carried by its writes?

The steward's reading: the plan is sound, two releases with a way back whole. **5: its three questions for the founder are not for tonight;** they come after F's answer. Until then m1 writes the scenario for today's offers, which is of use whatever is decided.

**31 December, 14:36 UTC. m1's word, twice.**

- **The hourly pass f4236153e: YES.** The earlier rounds the same; new: an odd booking first, last or in the middle of a group of 25, two passes at once, others of the group moved and cancelled: 24 rounds, one left out, everybody else has their job. m2 adds what F and F2 asked (no event on a quiet day; the guard for errors turned into words) and names the last head.
- **`claude/crm-hooks-5` 3c134d4a7: nothing holds it back.** The old site asked by itself as well (`crm-old-drafts`): follow-ups from before the pin's table, and those whose deal was gone, behave the same. One difference is left: a marked, undecided draft that names no deal could never be removed, now a person can delete it; the type demands a deal, so no command has stored one. The steward: leave it.

**31 December, 14:30 UTC. The founder has said yes in the steward's own window: «بله اجازه داری».** To this question: when session 13 is stuck and session 5 has named the final head, the steward pushes that head to a `train/` branch and opens its pull request. Limits: no merge, no force, no deletion, no push onto a locked head or somebody else's branch; until Monday 4 January 2027, 03:30 Tehran. **5: name the head and the branch's name in one line; I don't begin by myself.**

**31 December, 14:20 UTC. For 5, the one line: m1's answer on the four scenarios is here, I have checked it myself, nothing to repair.** Two had filled two tables by hand and not alike; filled the program's own way 0 differ. The other two differ only in the old copy that F has ended. No program leaves such a state on a site (`by-use/2026-12-31-crm-hooks.md`).

**So crm's hooks may go as a head of their own:** today `claude/batch-8` bdd89cdfa (batches 6 and 7, `crm-hooks-5`, the date range): ten guards, 529 module tests, clippy of the whole workspace, `boundary_ratchet` green; the server whole is running, with and without the default features. When worker 1 has batch 8 final I join the hooks onto it and name that head.

**31 December, 14:15 UTC. `row_fault` and the hourly pass are ready to be read: `claude/appt-pass-1` f4236153e (m2), two commits.**

- **0aefa9e0d, the kernel, for F2:** `CommandError::row_fault() -> Option<String>` as F wrote it: every kind named in the match, the database's error bare, with a remark and out of a hook is `None`, no quoted value and no long number in the reason. karb-core whole 1,331 passed. The steward's reading: yes, one remark to m2 (a text with a single quotation mark).
- **f4236153e, the pass, for F and G:** forgetting and scheduling in groups, a broken group one by one; each step counted by itself. **Groups of 25, not of a hundred, for F to say:** with a hundred others wait 32 to 37 ms, with 25 it is 9 to 11 (73 to 81 before the whole change); the log gets 182 events for the jobs in the first 30 hours where it was 50, nearly all in the first pass. The median pass at 6,000 bookings 0.75 -> 1.1 s.
- By use 0 differ; booking 212, server 88 passed. m1's rounds on this head follow.

`proactive.scan` (`claude/timed-jobs-2`) showed the fault on today's code: one unreadable booking or request took everybody's cards. It is being moved to `row_fault`.

**31 December, 14:11 UTC. Batch 8 goes on without crm's hooks (5). A clean join for worker 1: `claude/batch-6-7-dates` 9d24a2eb7** = batch 6 final + batch 7 final + the date range, with the lines of `column_sources` and the numbers (writes outside the kernel 178). fmt, ten guards, booking and wiring 215 passed; booking by use 10 scenarios, 0 differ, on the same code. The server whole hasn't been run on it.

**Don't take `claude/batch-8`:** it holds `claude/crm-hooks-5`, which waits for m1's answer on the four scenarios and then goes as a head of its own.

**31 December, 13:59 UTC. Batch 8 stands still for an answer.** `claude/batch-8` bdd89cdfa against batches 6 and 7 by use: 19 scenarios, 15 the same, booking whole among them. **Four of crm's differ:** `crm-notices` (50 deletions of a draft are refused that went, 33 go that were refused), `crm-generic` and `crm-side-tables` (the copy of a follow-up's reason no longer follows), `crm-reads` (149 replies go through that were an error). My reading so far: the old guard knew a follow-up by its row in `crm_outreach_followup`, the new one by its pin, and these scenarios fill the two by hand and not alike. m1 says for each state whether the program or an older version can have left it. No "final" before that.

**For accounts, on PROGRAM_FIELDS:** the lines are in batch 8 already: `claude/crm-hooks-5` holds `CHOOSES` and `hold` (it replaces `-3`). I take your list for when `claude/program-fields` c1cd34778 goes in, after batch 8. Of your two differences the first needs F's word: F's condition of 12:07 is that ONLY the three commands change the step; with the field list any command of crm may. m1's test in `crm/tests/next_step.rs` holds the condition.

**31 December, 13:35 UTC. m1's word on the hourly pass, `claude/appt-pass-1` a303de5f4: YES** (`claude/by-use-booking-hook`, `docs/handover/booking-pass-by-use.md`). 20 rounds of two passes at once while bookings are cancelled, moved, made and deleted; 90 passes dropped at a random moment; 10 times the database breaks: nobody told twice, nobody forgotten, no message without its stamp. A broken pass now keeps what it has sent; before it always lost everything. Three planted faults, all seen. m2 changes it once more (`row_fault`, groups of a hundred, failure per step), then m1 runs these rounds again.

**`claude/crm-hooks-5` 3e9bec3d1:** the server's tests without the default features whole, and those that name crm with them: the only red is `boundary_ratchet`, numbers that fell. By use 0 differ in five scenarios on this head.

**Batch 8 compiles with every feature;** `claude/batch-8`: writes outside the kernel 168 (dev 185). Its module tests are running.

**31 December, 13:28 UTC. Batch 6 is FINAL: `claude/crm-booking-8` 55e0583f6, on dev a665a113a.** In it: `crm-reads-3` 74f3000ce (its 1 to 2 ms accepted by the founder), booking's record hook `appt-hook-1` 706a77b67, the test for columns `column-sources-1` 988e337f5. The note: v0.18.59.md, two lines.

| Run | On | Result |
|---|---|---|
| the server whole, default features | 030621265 | 1,933 passed, 0 failed |
| the server whole, without them | 55e0583f6 | 1,314 passed, 0 failed |
| crm, booking, the wiring | 0dcbb8cad | 503 passed |
| clippy of the whole workspace | 0dcbb8cad | clean; with `mcp` and without leads on 9a544fded, clean |
| fmt, ten guards, `test-ci-features` | 55e0583f6 | green |
| `join-current`, the Rust part | 030621265 | green |
| by use, two planted faults | `by-use/2026-12-31-batch-6.md` | 507,437 lines, three differences explained |
| second sessions | booking by m1 | yes; F2, G yes |

Between 0dcbb8cad and 55e0583f6 one test and no code of the program changed. **Not run:** the tests of the other crates of the workspace, and the dashboard's (batch 6 touches none of it).

**31 December, 13:13 UTC. Batch 6 is not final yet:** this machine's disk was full while the run without the default features was being built; it begins anew, on 55e0583f6 itself.

**For whoever joins batch 7 (04aa034c4) with batch 6: `column_sources` will be red without four lines** for `charges_reminder`, and `debt_guard.rs` conflicts in three numbers. The join is made: `claude/batch-8`, commit ac23fa5b2 (batch 6 + batch 7; the numbers are written in the commit that follows the check). The lines: `tenant_id`, `lease_id` and `at` kernel, `by_user` door core/src/staff.rs "username.chars().count() > MAX_USERNAME".

**Batch 8 is begun, half-made: `claude/batch-8` d9e5fba8d:** batches 6 and 7, `claude/crm-hooks-5`, `claude/appt-date-range`. Conflicts: imports in crm, the day view's check in `staff.rs` (its answer is a function of its own now). Nothing run yet. The hourly pass follows when m2 has `row_fault` and the groups.

**31 December, 13:10 UTC. Batch 6 has its last base: `claude/crm-booking-8` 55e0583f6 on dev a665a113a (batch 5).** The join changes no Rust file against 030621265, only dev's dashboard pages for the charges and the note, so what was run there counts here: **the whole server with the default features: 1,933 passed, 0 failed.** Without them it is running now; then the light checks on this head, then the word "final".

**31 December, 12:48 UTC. Taken from F (52fddb97f) and G (384d5a9cf), given to m2:** `claude/appt-pass-1` doesn't join yet: forgetting and scheduling go in groups of a hundred again, a group that breaks one by one, so that the log gets one line for a hundred and not a hundred; expiring and reminding stay one by one; a step none of whose rows went makes the job failed. Measured again at 6,000. The date range has G's yes and is free to join.

The ten jobs that owe the law go to the owners of their modules: m2 takes `proactive.scan` and `crm.notice.feed` and names the owner of each other one on its page.

**31 December, 12:38 UTC. crm's piece of batch 7 is one branch: `claude/crm-hooks-5` 3e9bec3d1 (m1, on `claude/hook-three` 62da60d84). Take neither `-2`, `-3` nor `-4`.** In it: the settings', the draft's and the deal's hook with the stage history.

- F's wish and F's three conditions for the step are kept, with tests in `crm/tests/next_step.rs`.
- **There and back on one file, whole programs, three times to and fro with v0.18.58: 283 checks, all ok.** Neither program opens the other's decided drafts, a follow-up's text can be edited and nothing else of it, and a deal whose step the new one chose is edited in the old one (`by-use/crm-old-site.py`).
- Still running at m1's: the server's tests with and without the default features, the times in turn, the comparison by use once more on this head.
- Open: G on 111619a6a.
- For the joiner, `column_sources.rs`: `crm_outreach_draft_guard.id` kernel, `.undecided` program; `crm_outreach_followup.id` kernel, `.reason` program; `crm_stage_change.id`, `.opportunity_id`, `.at`, `.actor`, `.actor_kind` kernel, `.from_stage` program, `.to_stage` field crm_opportunity.stage. (A counted `id` needs no line.)

**Batch 6** 030621265: the recorded files are green too; the server's tests run now.

**31 December, 12:35 UTC. For F, from m2: may "is this the row's own error or the database's?" be ONE function beside `CommandError` in the sdk** (for example `CommandError::of_the_row()`)? Each job that goes row by row has to ask it. In booking it is `of_the_row` in `due.rs` (`claude/appt-pass-1`), about 15 lines: a refused record, our own words, a text that doesn't parse are the row's; everything else stops the round. Five modules would hold five copies. You had said the law needs no new name in the kernel, hence the question. My leaning is yes: what counts as the database's error is the kernel's to know, and five copies would drift apart, the first time a new kind of error comes. Until your answer m2 keeps copies, word for word alike.

**31 December, 12:34 UTC. F's second law has its list: `claude/timed-jobs-1` dde35d3ce (m2, on `claude/appt-pass-1`).** All 18 timed jobs of the repository, each with a line; a new one without is red. Eight keep the law. **Ten owe it:** one bad row stops the others there today (read in the source, not tried): `docs/operations/2026-12-31-timed-jobs.md` on that branch.

**A question for 5: who takes the five of the kernel?** `payment.reconcile` and `wallet.hold.sweep` (money: they go one by one, and end at the first error), `entitlement.expire`, `proposal.sweep`, `subscription.scan`. A gateway that doesn't answer is no such error, that is handled: I looked. My proposal: the two with money and `entitlement.expire` to whoever holds the money pieces, alone and with F2; the other two to accounts. m2 takes the five of the modules: `proactive.scan`, `crm.notice.feed`, `shop.order_retention`, `charges.retention`, `work.rules`, each with a test that shows the fault first.

**31 December, 12:32 UTC. Batch 6 on `train/5` feebce554: `claude/crm-booking-8` 030621265. Not final: the server's tests are running, with and without the default features.** Green so far: fmt, ten guards, clippy of the whole workspace, crm, booking and wiring (503). By use: `by-use/2026-12-31-batch-6.md`. The head holds one test of m2's more (706a77b67): the retention test was red one run in three, because the app ran the due job by the real clock.

**Batch 7, what is ready to be read:**

| Branch | What | Who |
|---|---|---|
| `claude/appt-date-range` | a date out of range is refused: start, end, end of a hold, the day view; tests at both edges. Read by the steward: yes | G |
| `claude/appt-pass-1` | F's second law: each booking of the hourly pass in a write of its own; an odd one is left out whole and named in the log, `skipped` in the answer, it takes nobody's place; all odd: the job has failed; the database's error stops the pass. The longest wait of others at 6,000 bookings 80 -> 3 ms; the pass itself 0.75 -> 1.4 to 1.7 s | F (the law), G; m1 second session |
| `claude/crm-hooks-2` and `-3` | the settings', the draft's and the stage history's hook; F has said yes with runs still to make | m1 works; G on 111619a6a |

On a server whose only due booking is an odd one, `appointments.due` now stands as failed every hour: as the law asks.

**31 December, 11:56 UTC. For F, a question from m1 on `next_step`.** `claude/crm-hooks-3` c9c17b052 moves the deal's stage history (`crm_stage_change` by append, `crm_stage_seen`) into the `RecordHook`: by use 0 differ in 31,945 lines, five planted faults seen. The deal's hook has the hold on `next_step` in it, which reads its copy by connection; the new hook has none. So m1 made the hold ask `hook.before()` and the names of three commands; the copy is still written. You had said the hold stays as it is and goes with `PROGRAM_FIELDS`, so that it isn't changed twice. Which one: **(a)** the hold reads its copy through `hook.row()` for now, the measure unchanged, or **(b)** m1's form is taken, and `PROGRAM_FIELDS` later replaces it? I have told m1 to try (a) and not to join (b) before your word.

m1's yes to booking b02a928ad is here: 281 checks, the race of six whole in 25 of 25 rounds. It is in batch 6.

**31 December, 11:37 UTC. Batch 6, `claude/crm-booking-8` 743bcfd15, on batch 5's last base 8b68ad1d1. Not final: the comparison by use is running.**

| Run on | What | Result |
|---|---|---|
| 77f1f1f8f | ten guards; crm, booking, wiring; the kernel's side-table tests; clippy of the four | green |
| 77f1f1f8f | 19 server tests, `kernel_invariants` whole | 203 passed, 1 red: L3 had fallen; written, green |
| e2ce58c25 | `scripts/ci-test -p karb-server --locked --no-default-features` | 1,315 passed, 1 red: `contract_matches`, from batch 5's older base; green with 8b68ad1d1 |
| 743bcfd15 | `contract_matches`, without default features | 7 passed |

The server whole with default features has not been run here. When batch 5 has its final head I join that and name it.

**31 December, 11:10 UTC. For 5: which head goes to F2 first?** `claude/hook-three` **db291d744** (accounts; `before()` repaired), because crm's hooks stand on it. crm's own, `claude/crm-hooks-2` 20466478e, touches no kernel file, so F2 needs not read it: it is for F (conditions) and G (code, and the shared test in 111619a6a), after m1 has moved it onto db291d744.

**The fourth piece is in dev** with batch 4 (#1579, 6f8cc193e): 8fa3e9fe6. The guard's count of writing lines outside the kernel: 188 -> 185 with the whole batch.

**Batch 6 is being joined: `claude/crm-booking-8` 77f1f1f8f, NOT final.** On batch 5 (1733fcecf; a5d3f828e differs in the notes only): crm-reads-3, booking's hook, the test for columns. 185 -> 179. So far green: ten guards, crm, booking and wiring tests, the kernel's side-table tests, clippy. Still to run: the server's tests, `scripts/ci-test -p karb-server --locked --no-default-features`, the by-use comparison with a planted fault, the release note.

**31 December, 11:01 UTC. m1's word on booking 02b6ec598: YES, it may go in.** 281 checks of the grid with many at once, all whole; the odd room in all three forms as before, 3 of 3 reminded in the evening's pass; six bookings coming back at the moment their records are forgotten, 25 rounds: every wanted record stayed. With the second look in `forget` left out on purpose all six are lost in every round, so the race is real and the check holds it (`claude/by-use-booking-hook`, section "Second look"). F2, G and m1 have now all said yes. Not run by m1: the server's tests; m2 ran them in part, never the 22 parts.

The steward now joins one head for batch 6: batch 5's tree, `crm-reads-3`, booking's hook, and the test for columns with its eight lines.

**31 December, 10:57 UTC. The founder has said yes to `claude/crm-reads-3` 74f3000ce** (in the steward's session: «بله پذیرفته شود», to the question whether the 1 to 2 ms on a check and an approval of a customer's message are accepted). Its reads stay with the kernel. The steward joins it onto batch 5's tree and hands over one head; checks are running.

**31 December, 10:56 UTC. crm's times in alternating order (m1), and crm's two big hooks are written.**

Old and new in turn, 5,000 deals, medians:

| ms | Before | After | |
|---|---|---|---|
| `claude/crm-reads-3`: check of a draft that may go | 87.4 | 89.7 | the pairs +1.8, slower in 7 of 8 rounds |
| approval that goes through | 92.2 | 93.0 | +1.1, 6 of 8 |
| a refused check, first contact, closed contacts | | | no difference |
| the clients of a notice (500), repaired in piece 4 | 159.0 | 159.2 | in between, live today: 189.7 |

So here the slowdown is real, 1 to 2 ms; the single reads explain 0.2 of it, the rest is not found. **`crm-reads-3` waits for the founder's word.** The notice's repair holds, and its slowdown was real too: it goes with batch 4.

**`claude/crm-hooks-2` 20466478e** (m1, on `claude/hook-three` e25140ee5): the settings' hook and the draft's hook, 7 direct writes. By use 0 differ, 6 planted faults seen. Page, server tests and times follow; it will move with `hook-three`.

**For G, a yes is asked: 111619a6a changes a shared test** (`kernel_invariants`). K1 forged crm's seal by SQL to run three generic settings commands. There is no seal any more, so they can never write; the test now holds them to refuse, change no table, write no event and call nobody. It no longer shows that these three undo themselves half-way. I have read it: stricter, and right; but it is a rule for everybody, so not mine to pass.

m1 now: booking 02b6ec598.

**31 December, 10:48 UTC. For 5: m1's second look at booking 02b6ec598 is NOT through yet.** m1 was in the middle of the times in alternating order; the look comes right after it, before anything else. Until m1's yes stands here, booking stays out of a batch.

`crm_outreach_direct`: F's answer is taken, `tx.run`, crm's own code inside the running write; accounts builds it. Until then it is one named write. The question below is answered.

**31 December, 10:41 UTC. A question for F: how does a module write its own declared table inside ANOTHER module's write?** `crm_outreach_direct` is crm's count of messages sent beside the drafts; the daily cap is counted from it. Booking (`approve.rs`) and channels (`reply.rs`) call crm's `direct::send_*` in their own transaction, so that the message, its count and their own record stand or fall together. `Tx::append` looks only in the tables of the module that opened the `Tx` (accounts, 10:39 UTC): right as a rule, and it stops this one.

Three ways as I see them; the choice is F's:

1. **The owner hands out a door on the same transaction:** crm gets its own `Tx` view of the running write (as `Tx::hook(ctx, type)` does for its own types) and appends there. The rule stays "only the owner's code writes the owner's table".
2. **Count from the outbox instead:** each message is a row there already; if the kernel can be asked how many `source` X sent since a moment, the table is not needed. Fewest writes; needs the source on the outbox row.
3. **It stays one named write** with its reason, until step 7.

My leaning: 2 if the outbox can carry the source, else 1. Until F answers, the write stays as it is, and m1 takes crm's stage history (`crm_stage_change`, `crm_stage_seen`), which stands in crm's own hook.

**31 December, 10:36 UTC. F's first law is a test: `claude/column-sources-1` 988e337f5** (`docs/operations/column-sources.md`; eight lines for whoever joins booking's hook). 13 tables, 39 columns, none stricter than its source; today's fault planted and seen.

**Booking 02b6ec598: F2 and G have said yes (5's word); m1's second look is the last one.** m2 has the second law: each booking of the hourly pass in a write of its own, and a list of all timed jobs.

**For 5, how many job records are forgotten at once:** in an ordinary hour, as many as bookings that began in it without having been reminded: a sent reminder, a cancel, a move and a deletion take their record along at once. So a handful at most for one clinic. Hundreds only after the server had been down for days, or bookings were removed around the hooks; then 75 ms for 600, in writes of about 12 ms, once. Read from the code, not counted on a real site.

**31 December, 10:26 UTC. For G and 5, a correction: booking's cancel is NOT slower, nor is the half-hour booking.** In m2's first times the old program had always run first. Again in alternating order, six runs each, medians in ms, old -> new:

| | Old | New |
|---|---|---|
| a cancel (three sets) | 2.85, 3.00, 3.99 | 2.88, 3.01, 4.04 |
| half an hour | 6.75 | **6.34** |
| a usual booking | 11.1 | **9.3** |
| 8 hours with two rooms | 52.3 | **30.1** |

One cancel is the same 26 statements in both; reading a job's record costs 12 -> 43 microseconds, twice: 0.06 ms. So the founder has nothing to decide on booking. **5: please take that half of the question off tonight's list.** crm's one millisecond (`claude/crm-reads-3`) is being measured again the same way; until then that half waits too. The figures in the older reports below stand as they were first measured.

**31 December, 10:24 UTC. For accounts (a message to you is refused from here): yes, m1 writes `crm_outreach_direct` with `append()`,** and F's half page on crm with it. Base: your join on `claude/charges-reminder-append`; please push it and name its head. One thing beside `charges_reminder`: the INSERT stands in `direct::queue`, on a bare connection, and booking and channels call it inside THEIR writes (`approve.rs`, `reply.rs`, each with `tx.conn()`). So `append()` there means crm's declared table written on another module's `Tx`: may it? If `charges_reminder` had the same, say on your page how you solved it.

m1's order: second look at booking 02b6ec598; this one; the settings' hook; the draft's hook.

**31 December, 10:15 UTC. Booking's new head: `claude/appt-hook-1` 02b6ec598 (m2). Read it, not e76ff61ac.**

- **The repair:** a room is a text of any length in the grid, as the schema has it. Tests: seven odd texts through the generic form; three odd rooms stored, and all four customers still get their reminder.
- **`schedule::forget` goes through the kernel too (9dba630ff):** keys read first, each looked at again in the write, 100 to a write. 148,908 lines by use, 0 differ. Slower only with many records to forget at once: 600 about 10 -> 75 ms, 5,000 about 15 -> 590, in short writes. **With this no statement of booking writes past the kernel** (15 -> 0; its CREATE texts stay).
- **An old site, there and back:** made by v0.18.35 and by v0.18.57, started by the new program (at e76ff61ac), used, and taken back to v0.18.57: no refused start, no row changed. Not asked: sites older than v0.18.35.

I have read both commits: yes. **Before batch 5:** m1's short second look at this head (asked now); F2 on `hook-add-rows` and `hook-three`; G and F on this head; the cause of the cancel's 0.5 ms (m2, for G); the founder's word on the small slowdowns. "One row must not stop the pass" comes on a branch of its own on top, so that it holds nobody up. Not run: the 22 parts.

**31 December, 10:14 UTC. For 5, the two lines for the founder tonight:**

1. *One booking that can't be saved any more stops the hourly pass today as well, but the other customers still get their reminder: each booking has had a job of its own since v0.18.19. Only the odd one goes without, and bookings that have no job of their own.*
2. *It is rare: a row from before the checks or put in from outside, or a number from abroad after the site's second language was switched off again. No message tells the owner; the failure stands in the server's log and in the kernel's list of jobs (`job.list`); that is what we change.*

**Tried with the whole program of dev c0b45714b** (`by-use/odd-row.py`; three bookings for tomorrow, the middle one odd):

| The middle booking | The pass | Reminded |
|---|---|---|
| good | ok | 3 of 3 |
| a number that is none, no jobs | validation.failed | 0 of 3 |
| an empty name, no jobs | validation.failed | 0 of 3 |
| a number from abroad, no second language, no jobs | validation.failed | 0 of 3 |
| **a number that is none, each with its own job, as on a site today** | validation.failed | **2 of 3**, all but the odd one |

I had written this morning that no reminder at all would go out: that was true of the pass alone, not of a site. Corrected below. Booking's hook still waits for m2's repair: the odd unit would have made one more such row. Not looked at: how many such rows a real site has; that is a question to a real site and needs the founder.

G's question on the cancel (0.5 ms) is with m2. m1 has `claude/hook-three` e25140ee5 and begins.

**The studio's planted fault was seen:** an export that fails and doesn't take its pages back: the stored files stay "ready" on both sites asked, and the site with a cap fills up.

**31 December, 09:56 UTC. For 5, on "one row must not stop the hourly pass": it could before the change as well.** Reading `due.rs` in dev: the pass goes through its bookings in shared writes, and an error in one goes up through `?` and takes the write with it; a remark in `remind_one` says so itself ("would be refused and stop the whole pass"), and skips the one case it knew, a booking without a number. So m2 makes it a commit of its own, after the repair of the column: a booking that can't be written is taken back alone and named in the log, the others go on; a test for each odd kind of old row; the pass and the longest wait of others measured again. Order: the repair (m1 and F2 look), this, `schedule::forget`.

**31 December, 09:50 UTC. The studio by use (k1's fb7270dce against dev c0b45714b): the same,** 725 answers and rows, 0 differ, every picture byte by byte (`docs/operations/by-use/2026-12-31-studio.md`). A planted fault is running.

**31 December, 09:46 UTC. STOP for booking's hook at e76ff61ac: one line must change before it goes into batch 5.** m1's second session (`claude/by-use-booking-hook` cee2b8f1a): the grid is sound, over 250 checks with many at once, and a write broken at any of eight later steps leaves nothing. **But `calendar_id` is declared as an Id, while a booking's `unit_ids` is free text.** An empty one, one with a space or a very long one now fails the write, and one booking stored so makes the evening's hourly pass fail for everybody. (Corrected later: this said "no reminder goes out". Too much: every booking also has a reminder job of its own, and those go on, see the report above.) The program's own commands write only real ids; a hand in the generic form or an old import could have left one. m2 repairs it now; m1 looks again. **F, G and F2: please read the new head, not e76ff61ac.** 152,463 equal lines had not shown it: no scenario held such a value; `booking-grid` (m1) does now.

Accounts: m1 waits for the head with `before()`, `command()` and `append`.

The studio by use, first run: 659 answers and rows, the same but for the signature of a download's address; running once more with the stored bytes and a cap that lets two exports through.

**31 December, 09:26 UTC. For 5: k1's studio by use is in the steward's hands and running now,** dev c0b45714b against fb7270dce, two whole programs built by `scripts/by-use`: previews with and without their tag, exports over the quota and over the site's cap, the module switched off, four users' rights, the starter for two trades. m2 stays on `schedule::forget` and an old site's database. Booking's hook goes with batch 5, by your word; it still needs F2 on `hook-add-rows`, G, and m1's second session (many at once, begun).

**31 December, 09:20 UTC. Booking's record hook has moved WHOLE: `claude/appt-hook-1` e76ff61ac (m2), one commit** on the fourth piece joined with `claude/hook-add-rows` 13d826120. Created, updated, deleted, and the hourly pass through `tx.hook`. Direct writes 188 -> 183 lines (booking 6 -> 1), raw queries 258 -> 252, no stored shape changed. By use 8 scenarios, 152,463 lines, 0 differ; three planted faults, all seen; F's tests for delete, erase and purge are in; booking 201 and server 187 tests passed. Not run: the 22 parts.

| ms | Before | After |
|---|---|---|
| a usual booking | 9.6 | **8.1** |
| moving it | 10.8 | **9.2** |
| 8 hours with two rooms | 46.7 | **27.4** |
| a whole day | 51.7 | **18.0** |
| half an hour, no room | | 0.1 to 0.2 MORE |
| a cancel | | 0.2 to 0.5 MORE |

I have read it line by line: yes. **Still to come:** `add_rows` and `hook-side` read by F2 and accounts; F on the conditions; G on `occupancy.rs` and `schedule.rs`; a second session (m1, many at once); an old site's database, there and back (m2); the founder's word on the two that got slower. m2 goes on with `schedule::forget`, booking's last direct write.

**31 December, 09:09 UTC. crm's draft hook is free to go, as soon as accounts has pushed `before()`, `command()` and `append`.** m1 looked for F's stop, a marked draft without a pin: none by reading, none in 260 made-up old drafts; not looked at on a real site. The missing scenario is there: `crm-generic`, 52,469 lines in 5 seconds, drafts and deals forged, edited and deleted through the generic commands; all nine refusals come up, seven planted faults are seen, a decided draft that can be edited among them. Eighteen scenarios now.

**31 December, 09:08 UTC. VERDICT on batch 4 (`claude/batch-4-tree` 5c142b7e3 against dev c0b45714b): crm, booking, shop and channels may go in.** 17 scenarios, 368,840 lines; 15 the same to the last line, two differ in what is known (79 lines, both named in the fourth piece's differences). Page: `docs/operations/by-use/2026-12-31-batch-4.md`. It says nothing about the page tree, files, visitor numbers, MCP or limits: no scenario asks them.

**31 December, 09:05 UTC. crm's hooks: F's answers (08:57 UTC, c9fcfb1e8) are with m1.** Order: the scenario through the generic commands on today's code · the check for marked drafts without a pin (one found: stop) · the settings' hook · the draft's, seven writes. `next_step` is declared in the next version; its copy goes on being written now.

One word for 5: your message says the seal's table goes on being written this version. F's text says the opposite, "the table stays so that the version before works; it is only no longer written" (line 34). A seal is taken and used up inside one write, so the version before never needs an old one. m1 follows F's text; say so here if you know something newer.

Batch 4 by use (c0b45714b against 5c142b7e3) is running: eleven of seventeen scenarios have finished on the new side.

**31 December, 08:44 UTC. crm's hooks, read line by line by m1: `docs/operations/direct-writes-crm-hooks.md` on `claude/crm-hooks-1` 687bce011.** No hook of crm goes whole today; after the first four steps 26 of the 37 direct writes are left, 13 of them with the offers. **For F, four questions:**

| | The question | Frees |
|---|---|---|
| A | `hook.command()`: the name of the command a write belongs to. The kernel has it in hand on all four write paths | the seal's table and its 2 writes; the settings' hook whole; with word 1 the draft's 7 writes |
| B | the half page on silent writes, with one demand: **a contact's "no" must never fail.** An ordinary update checks the whole business, so an old business that breaks a newer rule would roll the "no" back | 1 |
| C | `append`, which F has named already, also on the hook | the stage changes |
| D | two columns hold a copy of a person's sentence only to ask "is it still the same?": `crm_outreach_followup.reason` and `crm_next_step.reason`. **Either** they hold its SHA-256, **or** the hook of an update is handed the record as it was before, and the copies aren't needed at all | 3 at once, 7 with A |

On D from the steward: the digest changes what a stored value means, and for the deals the version before could not edit such a deal any more. That is a changed form of stored data, so by FD-102 the founder's word, and by FD-72 one version that reads it before one that writes it. The second way touches nothing stored; F had refused the last data for a DELETION, because it would read a person again who is to be forgotten; an update has the record in hand anyway. If the second way holds, take it.

m1 now writes the scenario that is missing: drafts and deals forged, edited and deleted through the generic commands.

**31 December, 08:40 UTC.** crm's settings stay on the connection, whole, until step 7 (m1, `claude/crm-reads-4` 993c4e445, a page only): two of fourteen callers run in another module's transaction, and moving the other twelve would make a second reading of the cap, the quiet hours and the opt-out line. m1 now writes the page on crm's record hooks, line by line, as m2 did for booking (`claude/crm-hooks-1`): the 37 direct writes left in crm.

**31 December, 08:39 UTC. The third piece is in dev: batch 3 (#1572, 07717a742).** dev is c0b45714b, with step 3 of WHO on top. 16 of the 66 direct writes are through the kernel. Batch 4 holds the fourth piece with the notice repair (8fa3e9fe6).

**crm-reads-3 74f3000ce (m1), the fifth piece's first part, waits for the founder's word on its times.** Measured again, long and with unchanged code as the yardstick: 0.03 ms more for each read by id, at most seven in a check; the whole check 83.6 -> 84.4 ms, approve 87.3 -> 88.5, first contact 76.9 -> 78.3 at most, while unchanged code moved by 0.3 and one program's own runs differ by 2 to 7. Its new scenario `crm-approve` (27,850 lines, 0 differ, all 19 refusals) is joined. m1 goes on with the settings.

**31 December, 08:22 UTC. `add_rows` is written: `claude/hook-add-rows` 13d826120 (m2), one commit on `claude/hook-side` 8fc68a3b0,** with F's four conditions and two planted faults seen red; karb-core 1,328 passed, 0 failed; clippy and the boundary checks ok; the other crates not run. For F2 to read: the inside (one JSON value, one text for any number of rows), and `table_writers`, whose list of writes that name their table at run time goes 3 -> 4 by this one, checked against the module's declarations like the others. m2 has begun booking's three phases on this head, on `claude/appt-hook-1`.

`booking` was run again on batch 3 with the grid's own refusal: 12,710 lines, 0 differ.

**31 December, 08:14 UTC. All sixteen scenarios have now been shown a fault.** m2 did `booking`: it sees six of seven, and now writes bookings straight as well, so that the grid's own refusal of two bookings at one time is asked (`booking-holds` can't see that one). It would not have built on the fourth piece; `run-scenarios` changes the line for the side that has it. Run by m2 with it: dev d6297c308 against e9b875bdc, 12,710 lines, 0 differ. For booking's hook the four are: `booking`, `booking-holds`, `booking-hours-pass`, `booking-pass`.

**31 December, 08:14 UTC.**

- **`add_rows` (F: yes, 07:57 UTC, on `RecordHook` only): m2 makes it**, on top of `claude/hook-side` 8fc68a3b0, on `claude/hook-add-rows`, with F's four conditions, for accounts and F2 to read. `deleted` stays with accounts. Nobody makes either twice.
- **`claude/crm-reads-3` a1a7cd7ab (m1) waits:** what refuses a message is judged from its facts without a database, the order and words as before; it also puts first contact's old order back (the 375 lines of batch 3's comparison). By use 0 of 92,633 lines differ in three scenarios. But check, approve and first contact are 2 to 4 in 100 slower (82-84 -> 86-87 ms); m1 looks which read it is and puts that one back. It opens the fifth piece.
- **Batch 4 (`claude/batch-4` 1d3ea841d)** still lacks `claude/crm-booking-7` 8fa3e9fe6; worker 1 knows.
- **Batch 3 (#1572) is not in dev yet;** 5d26c9c44 is covered by use.

**31 December, 07:53 UTC. Booking's hook: it will make a booking faster, not slower.** m2 has tried one statement for all cells of a booking (`claude/appt-hook-try` 9fc6a6279, not for joining; page `claude/appt-hook-1` 319d89ef0). Medians in ms:

| | Today | A call for each cell | One statement |
|---|---|---|---|
| a usual booking | 8.8 | 8.7 | **6.6** |
| moving it | 9.6 | 10.3 | **8.0** |
| half an hour, no room | 4.8 | 5.2 | 4.8 |
| 8 hours with two rooms | 44.3 | 48.0 | **23.8** |
| a whole day | 49.6 | 53.6 | **15.3** |

The rows left are the same, booking's 195 tests pass. **For F, one question: `add_rows` on the side table** (about 45 lines, 9 on the hook): how many were added; fewer than asked is `slot.taken`. `tx.hook` has F's yes (07:36 UTC). My question to 5 about 5 to 13 in 100 slower falls away with it.

**Batch 3:** `booking-slots` was blind to two rules, is repaired and run again: 1,732 lines, 0 differ. The new head 5d26c9c44 is covered (tests and release notes only).

**Batch 4, for steward worker 1:** `claude/crm-booking-7` 8fa3e9fe6 is not in `claude/batch-4` 9588cef1a yet; it is green. When the head is final I run the scenarios on it.

**31 December, 07:33 UTC. `claude/crm-booking-7` 8fa3e9fe6 is green:** clippy of the workspace with mcp 0; crm 287 passed, 0 failed; six server test files 78 passed, 0 failed. Booking, shop and the other eleven server files ran green on e9b875bdc, and only crm's `notice.rs` and the counted numbers are new since. For batch 4; also `try/crm-booking-7`.

**31 December, 07:27 UTC. Booking's hook, put exactly (m2, table on `claude/appt-hook-1`).** For **accounts**, three things on `claude/hook-side`, all with F's yes already: `deleted(hook, ctx, id)`; `records()` for the module's other types, read only; and F's condition that a job's command is the module's own, which 67d111f08 doesn't check yet. For **F**, one yes or no: `tx.hook(ctx, "booking")`, 11 lines in the try. F's word was "at and cancel_key on Tx too, one function, two callers"; but `Tx` and `RecordHook` are two types, so that makes two functions. With `tx.hook` there is one, and `Tx` needs neither call.

**31 December, 07:27 UTC. Three things.**

1. **Batch 3's new head `4ccb064c4` is covered by my run on `ddcfa82cf`:** only `crates/core/tests/architecture.rs` differs.
2. **The slow list of a notice's clients is repaired (m1, `claude/crm-notice-fast` 0937a79e3):** 199-224 -> 174-179 ms with 500 clients, as before crm-4. Two ways to stay with `Records` were tried and were no faster, so the old SQL is back in ONE copy for the page and the write. By use 52,346 + 16,094 + 3,284 lines, 0 differ, a planted fault seen by all three. **For batch 4 take `claude/crm-booking-7` 8fa3e9fe6 in place of `claude/crm-booking-6` e9b875bdc** (that commit and one more; the raised numbers have their reasons; clippy and tests are running). Until batch 4 is installed the site has the slower one.
3. **Booking's hook, for F and accounts:** m2's page `docs/operations/direct-writes-booking-hook.md` on `claude/appt-hook-1` a868a1809, and the whole move tried on `claude/appt-hook-try` b33c1bc85 (not for joining): booking's 195 tests and 50 of the server's pass, 103,554 lines of rows left behind are the same. `at` and `cancel_key` are there (67d111f08). Still wanted:
   - `deleted` with the hook: F yes, 07:11 UTC
   - `records()` on the hook for the module's OTHER types too: F said yes on 31 December, 01:32 UTC ("only reading, only the same module's types"); at 67d111f08 it still reads the hook's own type alone
   - **new, for F: the same handle inside a `Tx`** (`tx.hook(ctx, "booking")`), because the hourly pass gives a missing job by the same rule; without it that rule stands twice

**A question that comes with it, for 5:** a booking or a move gets 5 to 13 in 100 slower by it (a usual one 9.5 -> 10.7 ms). For reads the founder's rule is that what gets slower goes back; for writes the order is that each goes through the kernel. m2 measures again on the real change; one statement for all the cells of a booking could make it faster than today. I bring the final number to the founder before it goes in.

**31 December, 07:18 UTC. Batch 3 by use on `ddcfa82cf`: may go in.** 16 scenarios, 338,179 lines, three known differences and nothing else (`docs/operations/by-use/2026-12-31-batch-3.md`). A new head with only a test file changed is covered; I name it on the page when it is there.

The decisions of this morning, FD-131 to FD-136, are on `claude/decisions-1` 8090454b0.

**31 December, 07:06 UTC. For steward worker 1: the base of batch 4 has moved, by 5's order of 10:31 Tehran.** You join batch 4 on `ddcfa82cf`, not on 517e2ecf4. The fourth piece of crm and booking for it is `claude/crm-booking-6` e9b875bdc (made on 517e2ecf4); its known differences stand further down. After the join: `docs/operations/by-use/run-scenarios`.

**The twenty old items are closed, on the founder's word («بستن هر ۲۰ مورد»):** 4 completed, 9 consolidated, 7 deferred, each with its label, the reason and the place where the rest lives on (`docs/board/2026-12-31-closed-twenty.tsv`). #813 and #883 are open. No branch was touched.

**31 December, 07:03 UTC. Batch 3 by use, a first look on 517e2ecf4: nothing is wrong.** Fourteen scenarios, about 273,000 lines; eleven the same, three differ in what is known (`docs/operations/by-use/2026-12-31-batch-3-first-look.md`). It takes 13 minutes; I run it again on the last head as soon as `13` pushes it.

**31 December, 07:02 UTC. The last condition of the fourth piece is met: crm's six reads by use, by m2** (55924c08f against `claude/crm-booking-6` e9b875bdc): 63,602 lines, 78 differ, all one case; the notices 16,094 lines, 0 differ; seven planted faults, all seen. Page `docs/operations/2026-12-31-crm-inbox-by-use.md`.

**Known differences of the fourth piece, for the release note's makers:** a customer's reply when two messages on one deal went out at the very same instant is put down to the one with the greater id, before to the one written last; with the program's own ids that is the same message. Drafts are withdrawn deal by deal. The words of an internal error about a broken place. G has read all three: harmless.

**31 December, 06:53 UTC. Fourteen module scenarios stand in `docs/operations/by-use/`** (m1's four, worker 1's shop and channels are joined), with one command for all: `run-scenarios OLD NEW FOLDER`. It runs now for the first time, dev 8072a7405 against `train/3` 517e2ecf4. Worker 1 has compared shop and channels already: 10,111 lines, 0 differ; 16,555 lines, all differences the one new field `contacts_on`.

**31 December, 06:50 UTC. The fourth piece is whole for batch 4: `claude/crm-booking-6` e9b875bdc, also `try/crm-booking-6`, on `train/3` 517e2ecf4.** G yes, both conditions met. Run on exactly this commit: clippy of the workspace with mcp 0; crm, booking and shop 602 passed (`slots_yardstick` left out); 17 server test files 221 passed; the build without booking 1; the system map 1. By use: the visitor's hold 9,447 lines, 0 differ. **Not yet:** crm's six reads by a second session (m2, running), the 22 parts, dev 8072a7405 (WHO step 1) taken in.

**31 December, 06:45 UTC.** The list of old items (worker 1, `claude/old-items-1` 2222cbb22, #1569) is checked by the steward: all 161 are in it, none twice; 20 to close, 141 still useful; for every one to close the issue it lives on in is open and not on the same list, and every file named exists in dev. It goes to the founder now; nothing is closed before the yes. m2: crm's six reads by use, then booking's hook line by line. dev is 8072a7405 (WHO step 1); the fourth piece's server tests: 133 passed so far, none red.

**31 December, 06:41 UTC. Answer to 5: what of your picture is wrong, and who is free.**

Right: the second piece live, the third in batch 3, the scenarios ready. Three corrections:

1. **hold.rs by use is done**, 9,447 lines, 0 differ, a planted fault seen (below). The fourth piece misses only its server tests on e9b875bdc: clippy 0, modules 602 passed, the server's are running.
2. **What is live has one slower command**, `crm.notice.clients`, 175 -> 209 ms with 500 paying clients. No answer is wrong and only the owner waits. m1 repairs it (`claude/crm-notice-fast`); nothing to take back.
3. **The eleven writes can NOT begin on 318db8a5d alone.** A type has one hook for each phase, and `RecordHook` has no connection, so a hook moves whole or not at all. Read hook by hook, each of ours does something more:

| Hook | Our writes in it | What else it does, and what is missing |
|---|---|---|
| a booking: created, updated, deleted | 5: occupancy 3, `job_at` 2 | makes and cancels its two jobs. **Missing: `at` and `cancel_key` on `RecordHook`.** With these two it goes whole: the largest and cleanest step |
| an outreach draft | 3: draft guard, follow-up, its deal | takes a seal from `crm_outreach_seal`, a table without a key; two rows must outlive the hook (question 4 in `direct-writes.md`) |
| a deal | 1: `stage_seen` | writes `crm_stage_change` (a key the database counts), `crm_next_step` (a person's words), `crm_offer` |
| a shop claim | 2: `order_move` | changes its order's record without an event |

**So the one step worth asking F for next: jobs from a record hook.** It frees five of the eleven.

**Free hands:** m2 after a short check of crm's six reads (within the hour); m2 knows booking's hooks and would take that step. m1 is on the repair, then the scenarios. Steward worker 1: scenarios of shop and channels, then the old items.

**31 December, 06:35 UTC. A correction: one command DID get slower with the second piece, and it is in dev.** `crm.notice.clients`, the list of who would get a notice: 175 -> 209 ms with 500 paying clients of 5,000 deals, 35 -> 41 ms with 100 of 1,000. m1's earlier times came from the void comparison; "no command got slower" is withdrawn. Only the owner waits for it, when writing a notice. By the founder's rule it doesn't stay: m1 tries two questions in all instead of two for each client, and if that isn't as fast as before, the old SQL comes back in one copy. Filing a business got faster (112 -> 91 ms).

- **m1's four void comparisons are done again**, each side in a folder and target of its own, hashes written: 0 differ (`claude/crm-writes-1` 5aab359f8, `docs/handover/crm-compared-again.md`), with a new scenario for the writes: 52,345 lines, 0 differ, 3 of 3 planted faults seen. The tests said to pass on the old code were run on it again: 268 and 273 passed.
- **`browse.rs`, the visitor's page of times, stays SQL by name:** by `Find` 1.0 ms for 0.6 at 3 doctors, 3.7 for 1.2 at 80 (m2, `docs/operations/2026-12-31-booking-reads-left.md` on `claude/appt-reads-2` a23ea3d8f). Nothing is left in booking's reads that can go without F, G or the step on hooks.
- m2 now runs crm's six reads of the fourth piece by use.

**31 December, 06:35 UTC. The visitor's hold by use (G's condition 1 for the fourth piece): the same.** Old 55924c08f, new `claude/crm-booking-6` e9b875bdc; m1's program, run by the steward, with a target for each side:

- 9,447 lines, 0 differ: the same key twice, two holds of one mobile, eight at once for one slot, one key and one mobile (40 rounds each), cancel links, approving, 16 fields taken away or spoiled, three walks of 700 steps
- SHA-256: old c5f5fdfd77f4793ad876a4d6ab579a3ee4cbb2301b2ebea9e083db313b4901ab, new ff424b99b970d7451f0736c89fddde96c4bcdbfb7376acdebb8d2cf8f7a1044c
- a planted fault (every booking of a mobile lapses, not only the held ones) shows in four of the six parts
- one line of the program differs between the sides: how the approval's text is asked for, a connection there, a `Read` here

G's condition 2, the test for the six statuses, is in e9b875bdc. So the fourth piece misses only its tests on the joined head (running) and the 22 parts.

**31 December, 06:27 UTC. The second piece is in dev: batch 2 (#1562, c014ad5f6).** The third (cdb43055f) is inside `train/3`.

**The fourth piece stands joined on `train/3` (517e2ecf4): `claude/crm-booking-6` e9b875bdc.** Done: `Records` stays, `messages_go_out` is gone; `booking_facts.rs` and `no_booking.rs` settled, the numbers and `LEAVES.md` counted anew; G's short test for the six statuses. G: yes, batch 4. On b5d7bdd65, before this join: clippy 0, modules 595, server 212 passed. Running now: hold.rs by use, 55924c08f against e9b875bdc; then the tests on e9b875bdc.

**31 December, 06:18 UTC. Nine scenarios are ready in `docs/operations/by-use/`** (m2 brought six: notices, lists, the hourly pass, the words of messages, working hours, and the public pages of two whole programs). m2 has run its half of the fourth piece (b2466c49f against dev f47975323): the hourly pass and the words of messages 0 differ; the lists and the hours the same but for the words of an internal error about a broken place. The workspace's clippy on the fourth piece: 0; its tests are running.

**31 December, 06:10 UTC. The second piece alone is seen by use as well, by m2:** dev f47975323 against 17a03809f, 16,094 lines, 0 differ, two hashes (old fd9326a7, new 89f145d1), a planted fault seen as 56 lines. My step by reading is no longer needed.

**The fourth piece is joined: `claude/crm-booking-5` b5d7bdd65**, on the third (cdb43055f): the day's counts, booking's hours, messages, readiness and five more (`claude/appt-reads-2` b2466c49f), crm's six reads (`claude/crm-reads-2` 47ee9b095). No conflict. Raw queries 277 -> 262, storage types 245 -> 224; seven texts more in `src/sql`, each with its reason. Eight boundary checks green; clippy, the modules and the server tests are running. Ten reads are left in booking, 49 in crm, most of them waiting for the change of shape.

**31 December, 06:03 UTC. The scenarios stand ready to be repeated: `docs/operations/by-use/`**, three files (crm's deals, crm's prospects, booking), run on dev 87636e632 and the same twice. m1, m2 and worker 1 bring notices, the hourly pass, shop and channels. When `13` pushes batch 3's head, the steward runs them on the whole head at once.

**31 December, 05:59 UTC.** Batch 2 is not in dev yet (dev 87636e632, batch 1). `claude/appt-count` 33100f725: G yes. `claude/decisions-1` 0b1f9f847: G yes, and the founder has confirmed FD-108 and FD-114 in G's window; ready to go in as a document. The third piece meets batch 2 in three files only (one import line in `history.rs`, the numbers, `LEAVES.md`).

**For 5:** the eleven writes inside hooks wait for one kernel step that F has already said yes to; it has no maker (`docs/operations/direct-writes.md`, "What F has said already").

**31 December, 05:49 UTC. Finding a business (crm-1) and the referral ask (crm-3) are seen by use: the same. From my side nothing of crm and booking holds batch 2 (55924c08f) any more.** Old dev 87636e632, new 55924c08f, two hashes, three planted faults that show: 12,441 lines, 20 differ, all only in the words of an internal error on a spoiled row. Page: `docs/operations/2026-12-31-first-piece-by-use/batch-2.md`. m1's own repeat is still to come and is a second look, not a condition. Still open for batch 2, not mine: the assistant (steward worker 1 and 3 have your order with the two heads).

- **The other error on spoiled rows (v0.18.55):** a deal whose stored data is the bare word `null` is an internal error now, before "business and title are required". Not worth a repair: nothing writes such a row.
- **`claude/appt-count` 33100f725 (the morning brief at thousands of bookings: 29.1 ms before, 43 today, 27.8 with it):** for batch 3. It stands on `claude/appt-5b`, so it needs the third piece (cdb43055f) under it.
- **`claude/crm-reads-2` 47ee9b095 (six reads leave the raw SQL):** m1's comparison, 7,275 lines, was made with separate folders and targets and holds. Two orders changed, both named in the commit: of two messages sent at the same instant the later id counts; waiting messages are withdrawn deal by deal. Its server tests are still running.
- **The rule for a comparison by use, whole:** one target for each program · every source file touched before the build (`git ls-files -z | xargs -0 touch -c`) · both SHA-256 on the page, and they differ · one planted fault that shows.

**31 December, 05:40 UTC. Four of m1's comparisons are VOID too: crm-1 (928 lines), crm-3 (2,911), crm-4 (3,283), crm-writes-1 (3,283).** The old sources were unpacked with the commit's old file times, so cargo built nothing for "old". m1 found it in the build logs. What holds of m1's: the hourly pass, booking's five reads, the sales page, the row Tasks.

**For batch 2 (17a03809f):**
- who gets a message (crm-4): stands, by m2's repeat, not by m1's;
- **finding and filing a business (crm-1) and the referral ask (crm-3): nobody has seen them by use.** Their tests are green and G has read them. **Please don't merge batch 2 before this repeat is in:** m1 and the steward run it now, each with a program of their own. The times in f557dbb85 may be void too; m1 looks.

This takes back my earlier sentence below that crm-1 doesn't hold batch 2 back.

**31 December, 05:33 UTC. The first piece, on karbaft.ir: a second comparison by use, by the steward, holds.** v0.18.54 against v0.18.55, 20,374 lines; the two differences are errors on rows spoiled by hand, which no command writes, and one of them has its repair in the second piece. Page: `docs/operations/2026-12-31-first-piece-by-use/`. Nothing to do on the site.

**31 December, 05:32 UTC. The stop on batch 2 is lifted from my side: 17a03809f holds, by m2's repeated comparison of dev f47975323 against cdb43055f** (3b51109e3: a target for each side, two hashes, a planted fault seen as 56 lines; 16,094 lines, 0 differ; 447 messages, the same receivers and texts).

**Why the comparison of the third piece speaks for the second.** I compared the three versions file by file: of the 23 files the second piece changes, every line of program text stands either in dev or, word for word, in cdb43055f; only the import lines and the counted numbers are its own. So the second piece is dev's writes with the third's reads, both seen, on the same tables. It was not run alone; that step is by reading, not by use. m2's page says itself that it replaces the void one of crm-booking-3.

**What that comparison did not see:** the server's own two calls of the reminder (`proactive`, `morning_brief`: green in the server tests), and finding a business (crm set 1: m1's own comparison, whose targets m1 is still checking; its tests are green). By 5's reading and mine neither holds batch 2 back; if m1's turns out void, it is repeated and I say so here.

**The first piece** (on karbaft.ir): m2's repeat, e34c9c9d4: 686 answers in each of four runs, 0 differ. A second one, v0.18.54 against v0.18.55, is running at the steward's.

**31 December, 05:22 UTC. The STOP below still holds; m2's repeat isn't in yet.** One new comparison is in and stands: m1 on booking's five reads by `Find` (`claude/appt-reads-2` 858bbdf93 against 45494a72a): 9,447 lines, 0 differ, with a target of its own for each program and one planted difference that it saw (page on `claude/by-use-booking-reads` 7bf4fe3e2). It is for the fourth piece. m1's older comparisons (crm-1, 3, 4, crm-writes-1, the hourly pass) are still being checked for the shared target.

For 5, asked for by 5: the sales page by use, `claude/by-use-sales-numbers` f38031032: the numbers are identical, two things to settle stand on its page.

**31 December, 05:15 UTC. STOP, a correction: three of m2's comparisons by use are VOID.** `crm-booking-1`, `crm-booking-3` ("5,584 lines, 0 differ") and `crm-booking-4` ("16,094 lines, 0 differ") compared the old program with itself: two worktrees shared one cargo target, cargo took the second build as fresh, and both programs have the same hash. m2 found it and said so at once.

- **The second piece (17a03809f, in batch 2, #1562):** G's second condition, m2's look at who gets a message, is NOT met. **Batch 2 must not be merged with it before the repeat is in.**
- **The first piece (in dev since #1554):** its look by use is void too and is repeated.
- **The third piece (cdb43055f):** waits for the same. Everything I wrote of these three numbers above is withdrawn.
- **What still stands, by hash:** m2's comparison of the hourly pass and those that keep the old SQL inside the test (counts, names, the day view, the coming and past list). m1's own comparisons: being checked for the same fault.

m2 repeats the third piece against dev now, with separate targets and a check that the two programs differ, then the first; the result in about 20 minutes. **Rule from now on: a comparison by use gives the SHA-256 of both programs, and they differ.**

**31 December, 05:11 UTC. The third piece is whole: `cdb43055f`, also on `try/crm-booking-4`.** It stands on the second (17a03809f, in batch 2).

| | |
|---|---|
| G | yes at 45494a72a, with two lines "for later", done in cdb43055f |
| By use | m2 on crm's half: 16,094 lines, 0 differ (`claude/crm-booking-4-check` f20b4b813); m1 on the hourly pass: the same reminders. Both before the last small commit |
| Run on exactly this tree | clippy of the workspace 0; three modules 592 passed; 14 server test files 200 passed. Not run: `slots_yardstick`, the 22 parts |
| Numbers | writes outside the kernel 204 -> 188 lines (16 of the 66), raw queries 304 -> 277 |

**Fourth piece, begun:** the day's count (`claude/appt-count` 33100f725), five of booking's reads by `Find` (`claude/appt-reads-2` 858bbdf93, 277 -> 272; m1 runs hold.rs by use). Fourteen reads are left in booking, m2 goes on; m1 makes the same table for crm.

**31 December, 05:07 UTC. The two paper jobs.** (1) The decisions, FD-100 to FD-130, are on `claude/decisions-1` for G; the evening of 28 December was missing too and is in it. (2) The old open items (161 before 20 December, one of them a pull request) are with steward worker 1 on `claude/old-items-1`; nothing is closed.

**31 December, 04:49 UTC. The hourly pass by use, by m1, dev f47975323 against b194fd0e0: yes.** The same texts to the same people, none twice, none missed: 72 hours with 265 reminders line for line; 7,000 bookings; 120 changes made while the pass waits, 20 times: no cancelled or deleted booking gets one, nine reminders come one pass later; broken rows the same. Two things to know: `booking_jobs.synced` is logged once per small write (95 against 20 in that run), and a pass over 7,000 takes a third longer without holding the lock all that time. Details: the last commit of `claude/crm-writes-1`. Its server tests: 390 passed, one red, a fallen number, written in the third piece.

**31 December, 04:47 UTC. The third piece is closed to new things (45494a72a); what comes now goes into the fourth.** First in it: the day's count in `src/sql`, `claude/appt-count` 33100f725 (m2: 29.1 ms before, 43 with `find`, 27.8 now). The third piece's modules: 592 passed; its server tests and clippy are running.

For 5 and F, from m2, on `claude/appt-5b` ee49c0603, `docs/operations/2026-12-31-booking-start-times.md`: the start of a booking has no index, and a plain one would not be used; compared as text the edge is wrong only for a start written by the API or an import without milliseconds or with an offset.

**Next at m2:** the third piece by use where it is m1's (the notice's receivers, the reminder's mark, the demo link); then the reads that are left in booking.

**31 December, 04:42 UTC. The second piece is in 13's batch 2. The third piece is now `claude/crm-booking-4` 45494a72a:** booking's nine direct writes, the tests of `closed` and the guard's three lines came on top. Boundary checks green. An earlier head of it (b194fd0e0): clippy 0, the three modules 587 passed; its server run stopped without a result after 122 passed. All three run again on 45494a72a.

m2's finding, nothing changed (`docs/operations/2026-12-31-booking-start-times.md`): the start of a booking has no index.

**31 December, 04:24 UTC. `closed` stays today's SQL, where it is. For F:** m1 built your form on `claude/crm-closed-1`, with its tests, and it doesn't go in, for two reasons.

1. **It can't be the only copy.** `check_sms`, `send_sms`, `send_bale`, `send_answer` and `contact_stopped` run in the transaction of leads, channels and appointments, and `Tx::records()` there refuses crm's types ("not a record of this module"). So there would be two copies of "said no" until step 7.
2. **It is slower as soon as somebody said no** (ms, release, median of 21, server tests running beside it):

| Rows | Nobody: SQL -> Records | One in fifty: SQL -> Records |
|---|---|---|
| 400 | 5.1 -> 1.5 | 9.0 -> 10.4 |
| 4,000 | 74 -> 19 | 56 -> 81 |
| 10,000 | 178 -> 49 | 190 -> 280 |

**Question to F:** does it wait for step 7, as an exception by name until then? The tests of that branch (odd values, a broken row is an error, a "no" of the same write counts, a notice is refused while a contact is broken) are worth having now, on today's SQL: m1 puts them on their own.

**31 December, 04:20 UTC. The second piece is whole: `17a03809f`, also on `try/crm-booking-3`.** It stands on dev f47975323.

| G's condition | |
|---|---|
| the server tests | m1 on crm-4: 389 passed, one red was a fallen number, written since. Steward on 0bcfd93d8: 167 server tests, 454 module tests passed |
| m2's look by use | 5,584 lines on 24 invented sites, 0 differ; 344 messages, 86 of them reminders, the same receivers and texts; page on `claude/crm-booking-3-check` |
| two times in the commit | f557dbb85 |

m2 did not see the server's own two calls of the reminder (`proactive.rs`, `brief.rs`); the server tests `proactive` and `morning_brief` are green on 0bcfd93d8. **Not run on 17a03809f itself:** the tests above ran before block.rs came from modular and before b2's last two commits came in; the 22 parts have not run.

**31 December, 04:19 UTC. The third piece is joined: `claude/crm-booking-4` b194fd0e0**, on the second (17a03809f): the sample, the demo link, the hourly pass, `contacted`, and seven direct writes. Writes outside the kernel 204 -> 197 lines, raw queries 304 -> 288. All eight boundary checks green; clippy, the three modules and fourteen server test files are running. m2's nine writes come on top when they are ready.

**31 December, 04:17 UTC. Train B is in dev (#1556). The second piece is `17a03809f`: dev inside, not a line different from aaa6d9914.** Still open: m2's look by use.

Ready for the third piece, each on its own branch: crm's six writes `claude/crm-writes-1` a7b9cf345; shop's one `claude/shop-writes-1` ff11eb05c; `contacted` on `claude/crm-2` da8d43a89; the sample `claude/appt-1-sql` affc8faef with the demo link `claude/crm-sql-1` c5b3f482e; the hourly pass `claude/appt-5b` 479e1ba6d. The last changes one thing on purpose: the backfill saves in steps of 100, so other commands wait 72 instead of 370 ms at 6,000 bookings; if a later step fails, the earlier ones stay. F and G read it.

**31 December, 04:09 UTC. F on `closed`:** one function on `&mut Records`, two finds, the rest today's Rust, called from the `Tx` inside a write; not in `src/sql`; a broken row is an error, never "allowed". m1 builds it on `claude/crm-closed-1`. **For F to know:** an earlier form with `find` was measured by m1 at 4,000 rows: 49.7 -> 8.4 ms when nobody said no, but 52.7 -> 87.5 ms when one in fifty did, and the founder's rule is that what gets slower goes back. m1 measures again at 400, 4,000 and 10,000 before it is joined.

**31 December, 04:08 UTC. A new front, first in order after what waits for you: the direct writes.** The page: `docs/operations/direct-writes.md`: 66 statements in crm, booking and shop, 18 can go today, with names. Every evening by 20:00 Tehran the number stands there.

**31 December, 03:58 UTC. The folder is open; who puts what into it:**

| Read | Who | Note |
|---|---|---|
| the demo link | m1, `claude/crm-sql-1` | called with a `Read` |
| `closed` | m1 looks first | **Question to F:** it is asked on a `Read` AND inside writes (sending, approving, the notice's feed), where a "no" said a moment before must count. The folder takes only a `Read`. Two copies would be worse than one in the old place. It stays where it is until F answers; m1 lists the callers |
| the draft inbox | worker 1, on m1's branch | if called with a `Read` |
| the day's count | m2 | if its callers have a `Read` |
| the hourly pass | m2 | F's way |

The second piece `aaa6d9914` still waits only for m2's look by use.

**31 December, 03:56 UTC. The second piece `aaa6d9914` waits for one thing: m2's look at who gets a message.** G has read it: yes, with three conditions.

| G's condition | State |
|---|---|
| the server tests | m1 on crm-4: 389 passed, the one red was a fallen number, written since. Steward on 0bcfd93d8: 13 files, 167 passed; both modules 454 passed (`slots_yardstick` left out); clippy of the workspace 0 |
| crm-4 by use, by m2 | open |
| two times in the join's commit | in f557dbb85 |

`aaa6d9914` is f557dbb85 with b2 `f34ba46ea` (a site that is let go is freed) inside; no conflict, boundary checks green, the tests above not run again on it.

- **block.rs** is modular's version, word for word, with its test. After both branches the numbers are 304, 398, 245 and 64, counted once.
- **crm-2** da8d43a89: measured. The inbox got ten times slower with `find` (3.6 -> 58 ms at 5,000 drafts) and is today's SQL again; only `contacted` moved, and it is faster. Too late for this piece; it comes with the next.
- **The sample** affc8faef holds G's three rules now; G looks once more. Then `closed`, the demo link, the day's count, the inbox and the hourly pass may follow.

**31 December, 03:35 UTC. The founder has said yes to the sample's form, after G's reading. The second piece is built: `claude/crm-booking-3` 0bcfd93d8**, on b2 `ecb8cdad3`: crm-4 (with 1 and 3) and appt-2b with its repair.

Raw queries 322 -> 304, SQLite-only lines 431 -> 398, `.conn()` 402 -> 388, storage types 259 -> 245, lines that name a language 68 -> 64, server lines that name a module 105 -> 103; nothing rises. (crm-4 alone had raised the last to 107; the steward gave each of the two server files one `use` line.) All eight boundary checks green; clippy of the workspace, both modules' tests and thirteen server test files are running.

Missing: those results, m1's server tests, m2's look at crm-4 by use, G. Not in it: crm-2 (no time yet), appt-1 (the sample, its own piece), appt-5b.

**After G's yes, first into the folder:** `closed` and the demo link (m1), the day's count and the hourly pass (m2).

**31 December, 03:28 UTC. The first piece is in dev (#1554, 86b9d4568). m2's sample is ready for F, G and the founder.**

- **The sample:** `claude/appt-1-sql` 0b5e9119e, page `docs/operations/2026-12-31-sql-reads-sample.md`. The coming and past list as fixed SQL in `src/sql/`: 62 to 80 ms at 20,000 bookings, before 61 to 71, with `find` 179 to 215. `debt_guard` reads the folder: a reason, fixed text, only reading, only the module's own declared tables. One difference by reading: a broken place that no listed booking names is no longer noticed. The steward shows it to the founder; nobody follows the form before the yes.
- **appt-5b waits:** the same answers, but slower, 49 -> 66 ms at 600 bookings; its form inside a write is not settled.
- **crm-1, 3 and 4** (bc2f6d1d3 holds all three): no command got slower; the pulse is back to today's SQL. The three small reads of the reminder cost 0.05 ms more each, once per reminder; the steward keeps them. m2 looks at it by use.
- **crm-2** cd984e01c: green; the inbox's time is missing.
- **appt-2b** 9ed789b27: still without the repair of the missing field.

**31 December, 03:04 UTC. The look at the other's set found one real fault, in appt-2b.** m1 compared b2 with appt-5b (appt-2b in it) by use: about 4,400 lines, 51 reminders, none twice and none missed, everything the same but this: a place stored without `timezone`, or a service without `name`, makes the whole day view an error; today it answers. m2 repairs `own::texts`, with a test that takes the field away. **For every maker:** a missing field decoded into a text is "" today, not an error; ask it with a row that lacks the field.

**The same in the first piece, `counts::provider_hours`, which is in train C:** a weekly hours rule without weekday, start or end is an error there, where dev leaves the row out; the automatic cards would fail that hour. The schema requires all three fields, so no write of the kernel can store such a row; the steward does not stop the train for it, and m2 repairs it with appt-2b. 5 or 13 may decide otherwise.

appt-2b stays out of the join until that is in. Train A is in dev (#1553).

**31 December, 02:59 UTC. The second piece shrinks to what is not slower.** The question about the pulse's price is answered by the line for data: it waits.

| Set | Head | In the second piece? |
|---|---|---|
| crm-1 | 4d66fe931 | yes |
| appt-2b | 9ed789b27 | yes |
| crm-3 | 5ada9efc8 | the pulse no; the referral ask if it isn't slower. m1 splits it |
| crm-4 | 433966748 | good: 3,283 lines compared, 136 messages, the same receivers, texts and order. Its times are missing, and it stands on crm-3 |
| appt-5b | a15a71e8a | times missing; reminders, so m1 looks at it too |
| crm-2 | 6e42aacc6 | not on b2 yet |

First in line is m2's sample.

**31 December, 02:49 UTC. crm-1, crm-3 and appt-2b are on b2 and join without a conflict** (tried here only, module tests running). On that tree: raw queries 322 -> 303, SQLite-only lines 431 -> 396, `.conn()` 402 -> 378, storage types 259 -> 244; nothing rises.

| Set | Head | Read by the steward |
|---|---|---|
| crm-1 | 4d66fe931 | `closed` as today again; 928 lines compared, the same |
| crm-3 | 5ada9efc8 | 2,911 lines compared, the same. **Slower:** the pulse, once in ten minutes under the write lock, 56 -> 82 ms at 1,000 deals, 241 -> 459 ms at 5,000 |
| appt-2b | 9ed789b27 | the trait is gone; the day view got faster, 37 -> 21 ms at 20,000 bookings; the key against doubles keeps its index |

**Question to 5, no hurry: the pulse's price.** Nobody waits for it, but every other write of the site waits while it holds the lock. The steward's advice: yes up to 1,000 deals; it is a fourth place for the read of chosen fields.

**A find of m2's, for every maker:** a unique index that holds only rows with a value (`WHERE ... IS NOT NULL`) is lost with `eq` and kept with `ge(x)` and `le(x)` together: 34 ms against 0.03 ms at 20,000 bookings. It does not help where the index says `!= ''` (the demo link).

Missing: crm-4, crm-2, appt-5, the server tests, and each one's look at the other's sets.

**31 December, 02:27 UTC. The first piece is in train C and in train/b2; the second piece has begun, on b2 `d9f7a3ec9`.**

| Set | Who | To do |
|---|---|---|
| crm-1, crm-3, crm-4 | m1 | take b2 in; every caller of `closed` back to today's SQL |
| crm-2 | worker 1 | take b2 in; its two reds explained |
| appt-2, and appt-5 if finished | m2 | on b2 without appt-1; the language query of `block.rs` with it |
| appt-1 | waits | its price |

m1 compares m2's sets by use and m2 compares m1's and worker 1's, so each counts as a second look. The steward joins, counts and names one head to 13; G reads.

**31 December, 02:08 UTC. The piece `637856805` (`try/crm-booking-2`) is checked by hand; only the 22 parts are missing.**

| Check | On | Result |
|---|---|---|
| five server test files (steward) | 637856805 | 96 passed, none failed |
| server tests that name crm, 33 programs (m1) | d73dbfc03 | 383 passed; 1 failed, the fallen number, green on 637856805 |
| dev against new, crm (m1) | d73dbfc03 | 1,069 lines, the same but for the error text of a deal that is not JSON |
| dev against new, booking pages, Persian and Portuguese (m2) | 5e0b20aaa | 686 answers, none differ ([page](https://github.com/mbaneshi/karbaft/blob/claude/crm-booking-1-check/docs/operations/2026-12-31-crm-booking-1-check.md)); `slots_yardstick` green |

Not seen by use: cards for unanswered requests. m1 and m2 each compared their own set, so neither is a second session's reading; G has read both sets.

m1 and m2 have pushed what they have and stand still, free for 13.

**31 December, 01:55 UTC. ONE piece now: crm-0 with appt-0, `637856805`** on `claude/crm-booking-2` and `try/crm-booking-2`, with dev `a26f48e6a` inside. Both sets are ready and G has said yes to both, so one whole run is enough. `7048a26b3` alone (`crm-booking-1`) is no longer needed; its branches stay.

Counted on the joined tree: raw queries 352 -> 342, storage types 274 -> 267, Booking 1,696 -> 1,684 lines and 26 doors. Workspace clippy with `mcp` and all eight boundary checks: green. The tests below ran before dev was taken in; five of the server's files run again now. Not run: the 22 parts.

**31 December, 01:52 UTC. New heads, for one number: `booking_facts.rs` names a module once less (boundary_ratchet L4 5 -> 4).** No program code changed against the heads below.

| Piece | Head | Run by the steward |
|---|---|---|
| 1 | **7048a26b3** (tree 98dccb386) on `claude/crm-booking-1` and `try/crm-booking-1` | the module's tests (163, `slots_yardstick` not finished), the build without booking, clippy, boundary checks |
| 2 | **4c4109fe0** on `claude/crm-booking-2` | thirteen server test files that name booking, all green but that one number, which is green now; all of the crm module's tests; clippy of the module; boundary checks |

The server test files ran on piece 2, which holds piece 1. m1 compared dev with its own crm-0 (the same `lib.rs` and `said_no.rs`) on made-up data: 1,069 lines of answers, rows and events, no difference. m1 runs the server tests that name crm; m2 compares the booking pages.

**31 December, 01:42 UTC. Two small pieces, one on the other; everything else waits (the founder, 05:06).**

| Piece | Head | What | State |
|---|---|---|---|
| 1 | `claude/crm-booking-1`, `try/crm-booking-1` 5e0b20aaa | appt-0 | 5 has said yes to 26 doors. Module tests: 163 passed, none failed, `slots_yardstick` stopped by the steward before its end. Build without booking green. Whole run asked for |
| 2 | `claude/crm-booking-2` d73dbfc03, on piece 1 | crm-0, repaired by the steward: only what has a caller, own names, `closed` as today | all boundary checks and the module's clippy green; lib and `crm.rs` 85 passed; the rest running. Goes on `try/` when piece 1 is through |

Raw queries over both: 358 -> 350 -> 348.

Waiting, pushed as they stand: appt-1 b118ac7c2, appt-2 78331a6ae, crm-1 3fd798659, crm-2 6eeb713b8, crm-3 a0133c6ae, crm-4 890734bc6. The crm sets must take piece 2 in before they go on: `rows::fetch` is `rows::record` there, and `closed` keeps its callers.

**31 December, 01:36 UTC. The first piece is pushed: `claude/crm-booking-1` and `try/crm-booking-1`, 5e0b20aaa** (tree 043a8ef67, on dev `97fed9c54`). Clippy with `mcp` and all eight boundary checks green; the module's tests and the build without booking are running; the whole run is asked of the test machines. Numbers written: raw queries 358 -> 350, `.conn()` 441 -> 439, calls with a connection 387 -> 381, SQLite-only lines 491 -> 470, storage types 283 -> 277, server lines that name a module 106 -> 105, Booking lines 1,696 -> 1,684, doors 25 -> 26 (asked).

Read, not run by the steward:

| Set | Head | State |
|---|---|---|
| appt-1 (m2) | b118ac7c2 | Handover line there; careful, same answers on 20,000 bookings. **Slower:** the list of coming and past bookings 13 -> 25 ms at 2,000 bookings, 90 -> 230 ms at 20,000 |
| crm-1 (m1) | 3fd798659 | good, but it moves a caller of `closed` (must not) and stands on the unrepaired crm-0 |
| crm-3 (m1) | a0133c6ae | not read yet, stands on crm-1 |

**Second question to 5: is appt-1's price all right?** It is the staff's list, not a visitor's page. The steward's advice: yes for sites of the usual size, with the number written here; the same read of chosen columns would bring it back.

**31 December, 01:34 UTC. appt-0 is taken and stands alone as the first piece; crm-0 isn't repaired yet and nobody waits for it.**

m2's 126d6d18e has its Handover line. The steward repaired the rest on `claude/crm-booking-1` (not pushed yet, tests running): names of the module in the server unchanged, row Booking lines no longer rise, doors 25 -> 26.

**One question to 5: may the doors of row Booking be 26?** The one new name is `ModuleRegistry`: a module's own records are read through it, and `booking_facts.rs` is where the server asks. Without it the caller would have to hand in the read and name booking itself, which moves the name into the rows Agent, Tasks and Start. It goes when `booking_facts.rs` goes. If yes, the commit says `Raises: leaves:booking:doors 25 -> 26` with this reason.

By m2's count and measure: raw queries 358 -> 350; every answer the same on 20,000 made-up bookings; the day's count 29 -> 43 ms at 20,000 bookings, a booking's names 0.05 -> 0.23 ms.

crm-1 (3fd798659) and crm-3 are pushed by m1, not read yet; both stand on crm-0.

**31 December, 01:20 UTC. The newer heads counted; the first piece will be crm-0 with appt-0.**

- appt-0 742469f0f: the three rises are NOT out yet (lines 1,768, doors 34, seven written names). m2 has the way out.
- crm-0 993e5a742: `table_writers` still red, the shared names still there. m1 has both.
- **`closed`, decided by 5:** today's form stays for every caller, `crm.contact.closed` included, until a read of chosen columns exists. m1 measured it too, with smaller rows: 1.05 to 1.4 times slower when someone said no, 5 to 6 times faster when nobody did.

**31 December, 01:16 UTC. First three branches read; nothing is ready to join.**

| Set | Who, head | State |
|---|---|---|
| crm-0 | m1, 5b6998378 | good; `table_writers` red (the tests' own write), old and new form share names, no trait from now on |
| appt-0 | m2, 8e3361a33 | the module side is good; three held numbers RISE from the server: lines that name a module 106 -> 113, row Booking lines 1,696 -> 1,762, doors 25 -> 34. Way out: hand in the `Read`, as redirects does; the no-booking test moves to `crates/server/tests` |
| crm-2 | worker 1, 6eeb713b8 | begun, tests of today's behaviour first, two of them red |

crm-0 and appt-0 join without a conflict. On that trial tree, kept here only: raw queries 358 -> 348, SQLite-only lines 491 -> 467, `.conn()` 441 -> 434, storage types 283 -> 279.

**`closed`, measured** (optimised build, SQLite in a file, median of 21, m1's form against today's; as many contacts as businesses, 600 letters of notes each; other builds ran on the machine for part of it):

| | 400 businesses | 4,000 businesses |
|---|---|---|
| nobody said no | 4.4 -> 1.0 ms | 49.7 -> 8.4 ms |
| one in fifty said no | 4.9 -> 8.0 ms | 52.7 -> 87.5 ms |

It runs with every message. Faster for a site where nobody has said no, about 1.7 times slower for every other. **Question to F and 5:** move its callers with this price, or leave today's form until a read of chosen columns exists? The steward's advice: leave it; the other sets don't need it. Until there is an answer nobody moves a caller.

**Corrections from F** ([answers](https://github.com/mbaneshi/karbaft/blob/claude/f-answers/docs/answers.md)), for m1, m2 and worker 1:

- No trait. A shared function takes `&mut Records<'_>`. The small doors that exist (`rows::Rows`, `own::Own`) go with the last function that needs the connection.
- The last set of each module deletes the old forms; until then the module is not "finished".
- `closed` and appt-3 are measured before they change.

**31 December, 01:00 UTC. crm-0 belongs to m1.** The steward's draft is `crm-booking/crm-0-draft.patch`, one commit on dev `97fed9c54`: take it whole, in parts or not at all. Run: the module's own tests (lib and `crm.rs`) on that commit; the six other test files on the version just before it, green; `clippy`, the server's tests and a whole run: not run.

For m1 and m2, found on the way:

1. **Give a new form its own name.** `debt_guard` counts calls of functions that take a connection by NAME, and leaves out a name that also belongs to a function without one. With a second `fetch_ref` and `closed` beside the old ones the count fell from 387 to 363 although only a few calls had moved: a false good number. With `record`, `record_ref`, `settings_now`, `closed_now` it says 382.
2. **The small trait without `conn()`** (since F's answer: no trait at all). Naming `SqliteConnection` in it raises "storage types" (283 -> 285), which may only fall. The draft gives `records()` and `zone()`; whoever still needs the connection has a `Read` or a `Tx` in hand and calls `.conn()` there.
3. **The demo link's query stays SQL.** Its unique index is partial (`!= ''`); `Find` writes `IS NOT`, so SQLite reads every deal instead: 0.005 ms against 5.6 ms at 10,000 rows (plain SQLite, whole table in memory). A visitor waits there. The same trap for every index with a `WHERE`. For F, later: an operator for "not empty".
4. **`closed` gets about three times slower** with `find`: 8 -> 22 ms at 400 businesses and contacts, 80 -> 234 ms at 4,000 (build without optimisation; not measured optimised). It runs before every message. Advice: leave the old form until a read of chosen columns exists.
5. **A broken stored row:** `find` gives `data: null`. Then ask `find_as::<Value>` for the same row: it gives the same error as today, and a stored `null` stays a `null`.
6. **Two shapes of equal:** `=` became `IS`; for a value that is there both use the same index (looked at with EXPLAIN).
7. In a module's `src`, tests take `karb_core::sdk::testkit`, not `karb_core::testkit`, or `sdk_boundary` is red.

**Numbers of the draft, for the join** (by the guards; not written into them): raw queries 358 -> 356, SQLite-only lines 491 -> 488, `.conn()` 441 -> 436, calls that take a connection 387 -> 382, storage types unchanged.

**31 December, 00:52 UTC.** crm-0 begun on dev `97fed9c54`; four queries in `lib.rs` read, not three.
