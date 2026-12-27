# Four cases where the owner loses something (first write-up, 2026-12-27)

As found, nothing repaired. Invented data, throwaway folders, one container; no real server.
`karb-ctl` is `deploy/karb-ctl` of this branch (the same as `dev` b812767b). Binaries: `K35` = tag v0.18.35,
`KDEV` = `dev` b812767b, both `cargo build -p karb-server --bin karb`, default features.
"Release v0.19.0" in the upgrade/rollback trials is `KDEV` behind a wrapper that only answers `--version`.
Stand-ins: `systemctl`, `systemd-run`; a "power cut" is `kill -9` of the script and the program, then a start.
No case is withheld.

## 1. A cut `karb-ctl rollback` brings the site back empty

- **Trial and moment:** `cut-upgrade rollback`; cut after `mv data/karb.db data/karb.db.before-STAMP`, and at
  the following steps up to the `mv data/karb.db.tmp data/karb.db` that puts the old database in
  (steps 6 after, 7, 8).
- **Seen:** the site starts, is ready and answers visitors, with 0 of 2 orders, 0 of 2 bookings, 0 of 7 pages,
  0 of 3 posts, 0 of 4 enquiries. The owner cannot sign in. `audit verify` passes. The folder holds
  `karb.db.before-STAMP` and `karb.db.tmp`.
- **Is the operator told:** no. The last line is "rolling back ... with <backup>"; nothing after the next start.
- **How often:** 8 of 96 cuts (16 steps, before and after, three kinds of cut): power 4 of 32, script only
  4 of 32, program only 0 of 32.
- **Version:** v0.18.35 -> dev. The program that started on the missing database was dev. v0.18.35 alone: not run.
- **Show it:** `scripts/cut-upgrade rollback --old=K35 --new=KDEV --mode=power --at=6:after --expect-nothing-lost`
  (run again for this write-up: it shows it, exit 1).
- **Known:** `put_database` renames the live database away before the new one takes its name; the program opens
  with `create_if_missing` (`crates/core/src/db.rs`); `rollback` writes no job file, so
  `upgrade-recover --pre-start` has nothing to act on.
- **Suspected, not checked:** the records are all in `karb.db.before-STAMP` (the file was not opened); running
  `rollback` again, or renaming the file back, recovers; anything written to the empty site meanwhile is then
  set aside in turn.

## 2. A cut `karb-ctl restore` brings the site back empty

- **Trial and moment:** `pull-the-plug restore`; cut between `mv karb.db karb.db.before-STAMP` (after step 15)
  and `mv karb.db.tmp karb.db` (before step 18).
- **Seen:** the program starts on a new, empty database: 0 of 1 users.
- **Is the operator told:** no.
- **How often:** 6 of 42 cuts (21 commands, before and after).
- **Version:** dev only. v0.18.35: not run.
- **Show it:** `scripts/pull-the-plug restore --new KDEV` (all 42 cuts, about 4 min; rows with
  `"users_after_start": 0`).
- **Known:** same order of renames as case 1. Running the same `restore` again exits 0 and the database is the
  backup's, at all 42 cuts.
- **Suspected, not checked:** a real boot does the same (the trial starts the program itself, without
  `karb-recover@`).

## 3. A cut `karb-ctl restore` leaves the site without its files

- **Trial and moment:** `pull-the-plug restore`; cut after `mv storage storage.before-STAMP` (after step 20)
  or before `mv .restore-files.X/storage storage` (before step 21).
- **Seen:** the database is the backup's; there is no `storage/` folder, so the one file in it is not there.
  The program starts. The old folder is at `storage.before-STAMP`.
- **Is the operator told:** no.
- **How often:** 2 of 42 cuts.
- **Version:** dev only. v0.18.35: not run.
- **Show it:** `scripts/pull-the-plug restore --new KDEV` (rows with `"files": null`).
- **Known:** the same second run of `restore` exits 0.
- **Suspected, not checked:** that the second run puts the files back (the trial records only the database
  after it); what a visitor sees for a missing picture.

## 4. `karb-ctl rollback` drops what came after the update, cut or not

- **Trial and moment:** `cut-upgrade rollback`, no cut needed: upgrade, one more order, booking, page and
  enquiry, then `rollback`.
- **Seen:** 1 of 2 orders, 1 of 2 bookings, 1 of 7 pages, 1 of 4 enquiries gone from the site.
- **Is the operator told:** that the database goes back and where the previous one is kept; not that records
  made since the update are gone, nor how many.
- **How often:** 1 of 1 uncut run; also every cut after which the rollback was completed.
- **Version:** v0.18.35 -> dev.
- **Show it:** the command of case 1 (its first row, `none - (not cut)`).
- **Known:** FD-72 rule 2 already says this is not true yet. `scripts/there-and-back` lists the same loss.
- **Suspected:** nothing.

## Not among the four (nothing lost; found in the same trials, dev only)

An SMS goes out twice after a cut around the provider's answer (23 of 40, nobody told); a killed backup leaves
its partial file, and no later backup removes it (60 files, 3.7 GB after 40 kills).
