# Scenarios for a comparison by use

One batch, one comparison: the same scenarios run on dev (old) and on the whole head (new), and every answer, row, event and message is compared. Made-up data only, fixed seeds, nothing leaves the machine. Kept by the steward; each area's makers add theirs.

| File | Module | Asks | State |
|---|---|---|---|
| `crm-deals.rs.txt` | crm | activities, demo links, a deal won, rows spoiled by hand | ready |
| `crm-prospects.rs.txt` | crm | filing and importing found businesses, the first message, the referral ask | ready |
| `booking.rs.txt` | appointments | book, hold as a visitor, bookings written straight onto the grid, the low-slots alert going out, the counts and names the server asks for | ready |
| `crm-notices.rs.txt` | crm | notices, reminders, demo links, deletions of deals and marked drafts, the rows left; 24 sites, 30 s | ready |
| `crm-inbox.rs.txt` | crm | which message a reply answers, the outreach settings, the text for a tag, "not suitable" with several waiting, the draft inbox; rows spoiled; 20 sites, 40 s. Sites 15 to 20 have ids in no order: see `../2026-12-31-crm-inbox-by-use.md` | ready |
| `booking-lists.rs.txt` | appointments | the day view, the lists of coming and past bookings, for the owner and an agent; one broken place | ready |
| `booking-pass.rs.txt` | appointments | the hourly pass over 30 hours; says itself who was reminded twice or missed | ready |
| `booking-words.rs.txt` | appointments | the words of every message and cancel link, Persian and Portuguese | ready |
| `booking-hours.rs.txt` | appointments | the working hours read, checked and set | ready |
| `booking-slots.rs.txt` | appointments | the free times a visitor sees, holds and staff bookings on them, 3 to 80 doctors, fields missing; prints times (run it with `--release` for those) | ready |
| `booking-pages.py` | two whole programs | the public pages, the brief, onboarding, tasks and cards over HTTP; its use stands at its top | ready |
| `studio-pages.py` | two whole programs | the studio: previews with their tags, exports, no room, rights, the module off; pictures byte by byte; 6 minutes in a debug build; build the two with `scripts/by-use` | ready |
| `odd-row.py` | one whole program | three bookings for tomorrow, the middle one can't be saved any more: who is reminded, by the pass and by the bookings' own jobs; 2.5 minutes | ready |
| `booking-old-site.py` | three whole programs | a site made by an old program, started and used by the new one, taken back: no row changed by a start, the same cells and jobs, the grid right; its use stands at its top; 30 s | ready |
| `booking-hours-pass.rs.txt` | appointments | the hourly pass over 72 hours; 120 changes between passes; broken rows; 7,000 bookings; 40 s | ready (m1) |
| `booking-holds.rs.txt` | appointments | one key twice, two holds of a mobile, lapsed holds, eight at once, cancel links, approving, 16 fields spoiled, three random walks; 3 min. From `claude/crm-booking-5` on, line 100 reads `self.s.read_as("appointments").await` | ready (m1) |
| `booking-grid.rs.txt` | appointments | seven or eight writes at the same moment for one time, a shared room, a move, a swap, under the hourly pass, at the end of a hold; writes that break after their cells are in; odd rooms and zones; checks the grid itself; 55 s | ready (m1) |
| `crm-side-tables.rs.txt` | crm | notices sent, fed and stopped, reminders, drafts and deals deleted, a "no" between them; every side table whole; 10 s | ready (m1) |
| `crm-reads.rs.txt` | crm | the first message, a reply logged, the settings, "not suitable", the waiting drafts; fields and whole rows spoiled; 20 s | ready (m1) |
| `shop.rs.txt` | shop | orders, claims, notes, the number counter, stock, purchase requests, over-long values | ready (worker 1) |
| `channels.rs.txt` | channels | sending and answering by SMS and Bale, every refusal, read and unread | ready (worker 1) |
| `crm-approve.rs.txt` | crm | check and approve of messages with every refusal, marking sent, making drafts, offers; rows gone, of a wrong kind or not JSON; 45 s | ready (m1) |
| `booking-evening.rs.txt` | booking | the evening's pass while bookings are made, moved, cancelled, deleted and reminded by their own job; two passes at once; a pass dropped anywhere, a pass the database breaks at the nth: nobody told twice, nobody forgotten. What depends on who came first goes to `OUT.note` |
| `crm-generic.rs.txt` | crm | drafts, deals, businesses, contacts and the outreach settings forged, edited, moved and deleted through the generic commands; every refusal of the guard; every side table whole; 5 s. For the move of the hooks | ready (m1) |
| `crm-old-drafts.rs.txt` | crm | drafts made before the guard, the copy and the pin existed, their deal there, gone or never named; after the start-up text each is edited, moved, decided and deleted through the generic commands |
| `crm-history.rs.txt` | crm | a deal moved by every command that moves one or chooses its step, by a person and by the clock, forged ones between them; the stage history in its order, the stage last seen, the chosen step |
| `crm-old-site.py OLD NEW FOLDER` | crm | whole programs: one site made by OLD, used by NEW, OLD, NEW, OLD, NEW; each edits, and may not change, what the other made: follow-ups, decided drafts, chosen steps |
<<<<<<< HEAD
=======
| `crm-offers.rs.txt` | crm | every command of an offer, by a person, an agent, a visitor and the clock, at random and through one whole life; every refusal by its name (the last part of the file lists which came up); its deal and its business edited, lost, saying no, deleted; nine kinds of rows an old version or a hand may have left |
| `crm-offers-page.py OLD NEW FOLDER` | crm | whole programs: what a client gets at an offer's address, word for word, in 20 situations, with the offer's rows and its log |
| shop, channels | shop, channels | orders, claims, stock; what is sent | from steward worker 1 |
>>>>>>> refs/x/byuse1
| content | content | the plan: `../2026-12-31-content-plan-compare/` is another form, over HTTP | to be brought here |

## All of them at once

```bash
docs/operations/by-use/run-scenarios <old commit> <new commit> <an empty folder>
```

It builds both sides apart, prints both SHA-256 of every scenario, stops when they are the same, and says how many lines differ. It leaves with 1 as soon as one line differs: that is a question to read, not a failure. A name at the end runs that one alone; `--keep` leaves the two checkouts as they are, for a planted fault. `scripts/by-use` (steward worker 2) is its brother for two whole programs over HTTP: `booking-pages.py` runs under it.

## How a file runs by itself

It is a test of its module: copy it to `crates/modules/<module>/tests/by_use_tmp.rs` in BOTH checkouts, then in each:

```bash
git ls-files -z crates Cargo.lock Cargo.toml | xargs -0 touch -c
```

```bash
CARGO_TARGET_DIR=<a folder of this side alone> OUT=<absolute path>/old.txt cargo test -p karb-module-crm --locked --test by_use_tmp
```

```bash
sha256sum <the program named in the line "Running tests/by_use_tmp.rs">
```

```bash
python3 docs/operations/by-use/compare.py old.txt new.txt 9
```

## What makes a result count

1. A target of its own for each side, and the files touched before the build. On 31 December seven comparisons were void: one shared target, or old sources with old file times, and cargo gave the same program twice.
2. Both SHA-256 on the page, and they differ.
3. One planted fault in the new side, and the comparison shows it.
4. The page says what was NOT asked, and how often the interesting cases came: a case that came 0 times was not compared.
5. A difference is named, even when it is only the words of an error.

## Rules for a new file

One line at the top: what it asks. `OUT` names the file it writes, one line for each answer, `== site N` before each site. Its clock is its own, in whole seconds (`run_at`): `compare.py` masks only times with thousandths. A command that isn't there on the old side belongs in a file of its own.

## Which planted faults were seen

In `e9b875bdc`, one at a time, against the sound program of the same commit (m2, 31 December):

| Scenario | Fault | Lines that differ |
|---|---|---|
| `booking-lists` | the coming list shows holds too | 14 of 798 |
| `booking-lists` | the day view isn't ordered by time | 74 |
| `booking-words` | a message gives the time in the site's zone, not the place's | 116 of 890 |
| `booking-hours` | "how many lie outside" counts in the site's zone | 61 of 135 |
| `booking-slots` | the notice before a booking is ignored | **0 at first**; 786 of 1,732 now |
| `booking-slots` | the time kept free after a booking is ignored | **0 at first**; 816 now |
| `booking-pass` | a reminder isn't noted as sent | it fails by itself: 41 of 45 reminded twice |
| `booking-pass` | a reminder goes on any day | it fails by itself: 52 not due |

| `booking` | the day's count takes bookings of a provider who is gone | 83 of 12,710 |
| `booking` | "still to confirm" leaves out those waiting for approval | 56 |
| `booking` | a mobile's earlier hold stays when it holds again | 91 |
| `booking` | the low-slots alert looks at 7 days whatever is set | 34 |
| `booking` | the alert's day is taken in UTC | seen; the number of lines moves |
| `booking` | **`slot.taken` of the grid is ignored: two bookings at one time** | seen; the number of lines moves |
| `booking-holds` | the same | **0 of 9,458** |
| `booking` | a lapsed hold counts toward a mobile's limit | 0, and rightly: every hold of that mobile is ended just before the count |

The grid's own refusal can't be reached by the booking commands one after the other: they ask `is_free` first. So `booking` now also writes bookings straight, by `booking.create` and `booking.update` (it came to `slot.taken` 6 times), and prints the grid that is left. A change of the booking's hook needs `booking` beside `booking-holds`.

`booking-slots` was blind to both: no service had time kept free, and no asked day was near. It asks today now, and the services differ in both. A comparison made with the older file says nothing of these two.

## Known differences, only in the words of an internal error

`booking-lists` and `booking-hours`, dev `f47975323` against `claude/appt-reads-2` `b2466c49f`: a place that is not JSON is an error in both; the old one says `malformed JSON` or `EOF while parsing`, the new one `<id>: its data is not JSON`. A visitor or an owner sees neither.

`crm-inbox`, batch 5 against batch 6: a deal whose stored data is JSON `null` is an internal error where it was "not found" or "a required field is missing"; refused in both. `booking-grid`: three lines in a database broken on purpose, on the page of batch 6.

## Times

Old and new take turns, and the one that begins changes each round; at least six rounds; the medians of the rounds are given, not one mean. On 31 December a cancel looked 0.5 ms slower only because the old program had always run first.
