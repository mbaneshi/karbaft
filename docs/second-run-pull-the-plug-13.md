# Second run of engine-spec's cases 1, 2 and 3

28 December 2026, 02:59 Tehran, session 13. Trials from `claude/pull-the-plug` e28c42543. Programs built here: `v0.18.35`, and `claude/rehearsal` 9481ddce6
(called "new"; engine-spec used `dev` b812767b8). Invented data, one container, `kill -9` in place of a power cut. Nothing repaired.

**All three repeat, on the new program and with v0.18.35 on both sides. One case is worse than written: after a crash, the newest records can be gone for good.**

`deploy/karb-ctl` is byte for byte the same in v0.18.35 and `dev`, so the customers' hosts would do this today if they have that release's script (not looked at on any host).

| Case | new | v0.18.35 |
|---|---|---|
| 1. cut `rollback`, site comes back empty, owner cannot sign in | power 4 of 30 cuts, script only 4 of 30, program only 0 of 34 | power 4 of 33 (other two kinds not run) |
| 2. cut `restore`, site comes back empty | 6 of 38 | 6 of 38 |
| 3. cut `restore`, no `storage/` folder | seen after step 20 and before step 21 | the same, and again where the swap fell on steps 18 and 19 |

"v0.18.35" in case 1 means that program before and after, the second time under the name v0.19.0.

## What was only suspected

| Question | Answer |
|---|---|
| Case 1: is everything in `karb.db.before-STAMP`? | Yes, when the program had stopped cleanly: 2 of 2 orders, 2 of 2 bookings, 7 of 7 pages, 4 of 4 enquiries, `quick_check` ok. **No, after a crash:** see below |
| Case 1: does a second `rollback` bring it back? | It exits 0 and the owner signs in, with the database of before the update. What came after the update is missing from the site, as in case 4 |
| Case 1: does renaming the file back work? | Yes, everything is there. Its `-wal.before-STAMP`, where there is one, must go back with it. Done with the site stopped and the empty `karb.db*` removed |
| Case 3: does a second `restore` put the files back? | Yes, at every cut tried: database and file are the backup's |

Not answered: a boot through `karb-recover@` in cases 2 and 3, and what a visitor sees for a missing picture.

## New: records lost for good

If the program has crashed before the operator rolls back, its newest records are only in `karb.db-wal`. `put_database` moves `karb.db` first. A cut right after that leaves the
`-wal` file without its database; the next start makes an empty `karb.db`, and the old `-wal` is gone. Neither `karb.db.before-STAMP` nor any other file in the folder then has those records.

- Seen in 6 of 6 tries at that one step (3 per program): the order, booking, page and enquiry made since the last checkpoint were in no database left, also after renaming back.
- One step later (after the `-wal` is moved too) nothing is lost for good: 1 try, new program.
- `restore` uses the same `put_database`. Not run with a crash.
- Somebody rolls back mostly because the new program misbehaves, so a crash first is not far-fetched. The cut has to fall between two renames, so it stays rare.

## For whoever repairs it (`accounts`)

A test that only asks "is `karb.db` there after the start" would miss this. Suggested red test: kill the program with records in `-wal`, cut after step 6, start, and ask for every record.
Two ways that would close it, the choice is yours: write the `-wal` into the database before anything is moved, or have the start refuse while `karb.db` is missing and a `karb.db.before-*` stands beside it.
Moving `-wal` first is not enough: a cut then starts the old database without its newest records.

## How to run it

From a checkout of e28c42543 with the three scripts of `docs/measurements/pull-the-plug-second-run/` copied into `scripts/`:

- case 1: `scripts/cut-upgrade rollback --old=K35 --new=KNEW --mode=power` (also `script`, `program`), about 70 to 130 s each
- ways back: `scripts/cut-recover rollback --old=K35 --new=KNEW --mode=power --at=6:after --recover=1`; add `--crash` for the lost records
- cases 2 and 3: `scripts/pull-recover restore --new KNEW`, then `scripts/pull-tail restore --new KNEW`

A trap in the author's trials: they count the steps in one run and cut in others, and the number changes with whether `-wal` and `-shm` exist. My 38 cuts of `restore` stopped at
step 19 and never reached the file swap; `pull-tail` cuts steps 18 to 23 for that reason. Raw output: `raw-logs.tgz` in the same folder.
