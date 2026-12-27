# Pull the plug: the whole table (2026-12-28)

Invented data, throwaway folders, one container; no real server, no real systemd, no real power cut
(`kill -9`). Nothing repaired. `KDEV` = dev b812767b, `K35` = v0.18.35, `K20` = v0.18.20. Losses:
`FOUR-CASES.md`. Backup leftovers and twice-sent SMS: `SMS-AND-PARTIALS.md`.

## The update of a site (`scripts/cut-upgrade`)

| cut | tries | comes back | lost | what the owner finds | told |
|---|---|---|---|---|---|
| `upgrade-release`, power (script and program), every step | 101 | all | nothing | old version (92) or new (9); down until the boot | – |
| `upgrade-release`, script only | 101 | after a boot | nothing | **before the boot: down 56, closed (503) 19, open 26** | nothing restarts it or says so (no real systemd here) |
| `upgrade-release`, program only | 101 | all | nothing | old or new version | karb-ctl's own lines |
| `upgrade-release`, full disk for the backup | 8 sizes | all | nothing | old version while it does not fit, new when it does | karb-ctl |
| `rollback`, not cut | 1 | yes | **orders, bookings, pages, enquiries made since the update** | old version | not that records are gone |
| `rollback`, power / script / program, every step | 96 | all start | **power 4 and script 4: the site is EMPTY**; the other completed ones lose what came after the update | | no |

## Each moment of the first list

| moment | tries | starts again | lost | twice | half done | anyone told |
|---|---|---|---|---|---|---|
| 1. migrations, K20 -> KDEV (30 -> 40) | 60 (28 cut partway) | all | nothing | no | no (finishes at the next start) | – |
| 1. K35 -> KDEV (no migrations exist between them) | 30 | all | nothing | no | no | – |
| 2. SMS accepted, not yet recorded | 40 | all | nothing | **sent twice 23** | no | **no** |
| 3. backup being written | 40 | all | no usable backup from that run | no | partial file stays for good | `status`: only if no other backup |
| 3. `restore` cut, every command | 42 | all start | **empty database 6, files missing 2** | no | a second run finishes it (database checked) | no |
| 4. `home restore` (held draft bbcdb62b) into an empty site | 100 | site is sound (`audit verify`) | nothing (the repository is the source) | no | **7: the second run refuses "already has content"** | the refusal only, on the second run |
| 5. approved change of 40 operations | 100 | all | nothing | no | no: 69 none, 31 all | the caller gets no answer |
| 6 + 1. full disk, migrations (K20) | 16 | **12 do not start while full**; all after freeing | nothing | no | finishes later | an error in the log |
| 6 + 2. full disk as the SMS is recorded | 8 | all | nothing | **sent twice 4** | no | log line in 2 of 8 |
| 6 + 3. full disk during a backup | 10 | live site sound | earlier backups kept | no | partial file stays | exit 1, "database or disk is full" |

## During ordinary work (program killed)

| work | tries | lost | half done | visitor told yes and it is gone | saved but the visitor got no answer |
|---|---|---|---|---|---|
| order | 60 | nothing | no | 0 | 2 |
| booking | 60 | nothing | no | 0 | 1 |
| enquiry | 60 | nothing | no | 0 | 0 |
| wallet payment intent (stand-in gateway) | 100 | nothing; money credited once or not at all | a cut before the gateway answers `request` leaves the intent `created` for good (25), no money moved | 0 | – |
| outbox SMS | see moment 2 | | | | |

## Not covered
Real systemd and a real boot; a disk that loses unsynced writes (kill -9 keeps the page cache); v0.18.35 alone
for `restore`, SMS and backup; media pictures (the files here are uploads); the wallet top-up, not a
shop's online payment.

## Run
`scripts/update-costs-nothing K35 KDEV` (the four red tests).
`scripts/pull-the-plug TRIAL --new KDEV` with TRIAL = update (`--old`), message, backup, restore, changeset,
payment, leftovers, home (`--new`/`--ctl` from the draft), full-update (`--old --small DIR`, root),
full-message, full-backup (`--small DIR`, root).
`scripts/cut-upgrade upgrade|rollback|full|work --old=K35 --new=KDEV`.
