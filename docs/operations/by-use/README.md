# Scenarios for a comparison by use

One batch, one comparison: the same scenarios run on dev (old) and on the whole head (new), and every answer, row, event and message is compared. Made-up data only, fixed seeds, nothing leaves the machine. Kept by the steward; each area's makers add theirs.

| File | Module | Asks | State |
|---|---|---|---|
| `crm-deals.rs.txt` | crm | activities, demo links, a deal won, rows spoiled by hand | ready |
| `crm-prospects.rs.txt` | crm | filing and importing found businesses, the first message, the referral ask | ready |
| `booking.rs.txt` | appointments | book, hold as a visitor, the low-slots alert going out, the counts and names the server asks for | ready |
| `crm-notices.rs.txt` | crm | notices, reminders, demo links, deletions of deals and marked drafts, the rows left; 24 sites, 30 s | ready |
| `booking-lists.rs.txt` | appointments | the day view, the lists of coming and past bookings, for the owner and an agent; one broken place | ready |
| `booking-pass.rs.txt` | appointments | the hourly pass over 30 hours; says itself who was reminded twice or missed | ready |
| `booking-words.rs.txt` | appointments | the words of every message and cancel link, Persian and Portuguese | ready |
| `booking-hours.rs.txt` | appointments | the working hours read, checked and set | ready |
| `booking-pages.py` | two whole programs | the public pages, the brief, onboarding, tasks and cards over HTTP; its use stands at its top | ready |
| `booking-hours-pass.rs.txt` | appointments | the hourly pass over 72 hours; 120 changes between passes; broken rows; 7,000 bookings; 40 s | ready (m1) |
| `booking-holds.rs.txt` | appointments | one key twice, two holds of a mobile, lapsed holds, eight at once, cancel links, approving, 16 fields spoiled, three random walks; 3 min | ready (m1) |
| `booking-grid.rs.txt` | appointments | seven or eight writes at the same moment for one time, a shared room, a move, a swap, under the hourly pass, at the end of a hold; writes that break after their cells are in; odd rooms and zones; checks the grid itself; 55 s | ready (m1) |
| `crm-side-tables.rs.txt` | crm | notices sent, fed and stopped, reminders, drafts and deals deleted, a "no" between them; every side table whole; 10 s | ready (m1) |
| `crm-reads.rs.txt` | crm | the first message, a reply logged, the settings, "not suitable", the waiting drafts; fields and whole rows spoiled; 20 s | ready (m1) |
| `crm-approve.rs.txt` | crm | check and approve of messages with every refusal, marking sent, making drafts, offers; rows gone, of a wrong kind or not JSON; 45 s | ready (m1) |
| `booking-evening.rs.txt` | booking | the evening's pass while bookings are made, moved, cancelled, deleted and reminded by their own job; two passes at once; a pass dropped anywhere, a pass the database breaks at the nth: nobody told twice, nobody forgotten. What depends on who came first goes to `OUT.note` |
| `retention.rs.txt` | all | the daily sweep: a start in 48 spellings, the edge of the day and the zone, rules that read two tables beside an odd row, a sweep dropped and begun again, eight people writing meanwhile, a row that turns odd meanwhile. Goes into `crates/modules/all/tests/`, with `--features channels`; the answers go to the file in `OUT` |
| `retention-files.rs.txt` | files | old uploads finished by many calls while one sweep or three are at work: whole or gone, and nobody told otherwise |
| `crm-generic.rs.txt` | crm | drafts, deals, businesses, contacts and the outreach settings forged, edited, moved and deleted through the generic commands; every refusal of the guard; every side table whole; 5 s. For the move of the hooks | ready (m1) |
| `crm-old-drafts.rs.txt` | crm | drafts made before the guard, the copy and the pin existed, their deal there, gone or never named; after the start-up text each is edited, moved, decided and deleted through the generic commands |
| `crm-history.rs.txt` | crm | a deal moved by every command that moves one or chooses its step, by a person and by the clock, forged ones between them; the stage history in its order, the stage last seen, the chosen step |
| `crm-old-site.py OLD NEW FOLDER` | crm | whole programs: one site made by OLD, used by NEW, OLD, NEW, OLD, NEW; each edits, and may not change, what the other made: follow-ups, decided drafts, chosen steps |
| `crm-offers.rs.txt` | crm | every command of an offer, by a person, an agent, a visitor and the clock, at random and through one whole life; every refusal by its name (the last part of the file lists which came up); its deal and its business edited, lost, saying no, deleted; nine kinds of rows an old version or a hand may have left |
| `crm-offers-page.py OLD NEW FOLDER` | crm | whole programs: what a client gets at an offer's address, word for word, in 20 situations, with the offer's rows and its log |
| `crm-reply-key.py OLD NEW FOLDER` | crm | whole programs: the reply's key follows its data; presses, counts and deletions as before, by OLD, NEW, OLD, NEW, NEW, OLD |
| `crm-unreadable.py KARB FOLDER` | crm | the whole program: a business nobody can read holds every notice; the job, the inbox, the deletion, and the rest go |
| shop, channels | shop, channels | orders, claims, stock; what is sent | from steward worker 1 |
| content | content | the plan: `../2026-12-31-content-plan-compare/` is another form, over HTTP | to be brought here |

## How a file runs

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

`scripts/by-use` (steward worker 2) takes these steps over when it is there.

## What makes a result count

1. A target of its own for each side, and the files touched before the build. On 31 December seven comparisons were void: one shared target, or old sources with old file times, and cargo gave the same program twice.
2. Both SHA-256 on the page, and they differ.
3. One planted fault in the new side, and the comparison shows it.
4. The page says what was NOT asked, and how often the interesting cases came: a case that came 0 times was not compared.
5. A difference is named, even when it is only the words of an error.

## Rules for a new file

One line at the top: what it asks. `OUT` names the file it writes, one line for each answer, `== site N` before each site. Its clock is its own, in whole seconds (`run_at`): `compare.py` masks only times with thousandths. A command that isn't there on the old side belongs in a file of its own.

## Known differences, only in the words of an internal error

`booking-lists` and `booking-hours`, dev `f47975323` against `claude/appt-reads-2` `b2466c49f`: a place that is not JSON is an error in both; the old one says `malformed JSON` or `EOF while parsing`, the new one `<id>: its data is not JSON`. A visitor or an owner sees neither.
