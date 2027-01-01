# The text for the request: one odd row stops no round, and the nightly clean-up goes on

For `claude/sweep-one-head`. By m2. To be opened by whoever joins it, once dev has batches 9 and 10. **It deletes people's data, so it goes out only with a release the founder has said yes to.**

## What changes

- **Timed jobs:** one odd row is left out, named by its id in the log and counted, and the others go on: the follow-up cards (`proactive.scan`), the task rules (`work.rules`), the hourly booking pass. Kernel: `CommandError::row_fault` says whether an error is one row's.
- **The nightly clean-up** asks each type by itself and goes on. The same for the engine's old runs. A row somebody writes, or that breaks, while it is at work is asked about again in the write that would delete it.
- **Files:** an old upload finished while the clean-up is at work is whole or gone, never half. k1's step that makes a file ready only once is in it.

## What it deletes that stays today

| | Today | With this |
|---|---|---|
| A sound site | | **not one row more.** Two programs on the same 109,000 rows, three times in turn: the same 53,517 gone, the same events |
| A site with one unreadable row in the wrong place (a conversation, a chat run of the assistant) | the clean-up ends there every night; everything after it stays longer than its time | what was due all along goes, **perhaps much at once in the first night** |
| The unreadable row itself | stays | stays, and is named in the log each night |
| A row somebody makes live while the clean-up is at work | is deleted all the same | stays |

Not in it, each on a branch of its own because it deletes otherwise: the booking whose day nobody can read (`claude/booking-retention-day`), the unreadable contact after 24 months (`claude/contact-retention-unreadable`).

**There is no way back for what is deleted: a backup before the upgrade.** The older program runs on the same file; nothing stored changes its shape. One rare thing: an upload the clean-up held at the moment the program died is taken up an hour later by this program; an older one drops its mark after 30 days and leaves the bytes.

## What was tried

- Planted faults, most of them deleting too much: each red in a test.
- m1, second session: 411 rows made live in time and 229 uploads finished in time were lost before, none now.
- Old uploads finished by two calls each, one clean-up and three at once: 3,000, none half.
- The time of a clean-up of 109,000 rows: 46 to 47 s before the question was asked again, 45 to 48 after.
- F2 has read the deleting (`docs/answers-f2.md`: 7b08e2351 with e2e593517, 0b0183bd9). **Not yet read by F2:** a row that breaks in that moment is left out alone (67f1e6426), and only an upload held for an hour is given back (f3b2e3d2f).
- On train/18 32abb9821: the touched tests of files, engine, appointments, fleet, work, leads, crm, core and the server, the leads build's addresses, roles and kernel_invariants, clippy. Red only: `LINES_IN_A_CIRCLE`, `FILES_WRITES_IN_STORE`, the files service's queries (`Raises:` in the merge commit). The server whole is the machines' to run.

## For whoever joins

Two counts are red by declaration (`Raises:` in the commits): `LINES_IN_A_CIRCLE`, `FILES_WRITES_IN_STORE`. `scripts/boundary-rises` is 0. The page: `docs/operations/2026-12-31-timed-jobs.md`. Since dev: `proactive.scan` asks booking by name, so a booking whose message can't be made comes with an empty `body` and is left out alone; `fleet.demo_check` is new and only half follows the rule (said on the page).

## Before the release: count what would go

On the server, with the new version's program and the site's own config, as the user the site runs as:

```bash
karb retention-count --config /etc/karb/<site>.toml
```

It copies the database into a folder of its own, `.retention-count-<run>` in the site's data folder, closed to other users (removed at the end; if the count is killed, the next start of the site removes it), runs the clean-up on the copy and prints, for each kind, how many would go. The site's database is only read, nothing is sent, and files are not looked at (this change deletes no more files than today). It needs free room the size of the database, and refuses to run as another user than the owner of the database file. On a site whose clean-up ran yesterday the numbers are about a day's worth; large numbers are what had stood still, and are what the founder's go for the version names.
