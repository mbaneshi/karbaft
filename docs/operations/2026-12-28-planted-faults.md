# Planted faults: which one turns each new check red

For session 5. Written by session accounts, 28 December, on karb-ctl of claude/cut-proof-rollback 71287e50e.
Each fault was planted in a copy of the script and the suite run against it.

## scripts/there-and-back (kept as tests: scripts/test-there-and-back)

| check | planted fault |
|---|---|
| 5: a currency line is refused before anything stops | the config check taken out |
| 6: karb-ctl rollback succeeds | rollback ending in an error |
| 6: the old program runs and serves | the old program never put back |
| 6: the page made after the update answers | the new page dropped |
| 6: the owner signs in | the password spoiled |
| 6: every record list and settings group reads | a list that no longer reads |
| 6: no row is gone or changed | a row deleted; a row changed |
| 6: audit verify | the event log altered |

Steps 5's other two lines (upgrade again succeeds; serves with the line taken out) are setup and have none.

## deploy/test-cut.sh

| what it fails on | planted fault |
|---|---|
| the site stays down after the boot | the boot does not finish a swap |
| exec runs over a half-done swap | exec runs over a half-done swap |
| what was set aside lacks records | the old wal is not kept |
| restored database, wrong files | files are not swapped |
| keep: does not end on the old program with every record | the plain rollback takes the backup |
| keep: cannot be run again | the plain rollback marked used before it happens (red at the uncut run) |
| the backup unit starts over a half-done swap | its assert removed |
| the site unit starts over a half-done swap | its assert removed (karb-ctl refuses first) |

## deploy/test-ctl.sh

94 of 111 new checks were turned red.

| check | planted fault |
|---|---|
| ... and nothing changed | any proof file is accepted |
| ... still with both | the plain way restores the backup |
| a proof naming other programs is refused | any proof file is accepted |
| and back | any proof file is accepted |
| back from it | a newer migration is ignored |
| back: on v0.2.0 | the plain way never takes effect |
| back: says what the old version will not show | unread notes are not said |
| back: what was written since the update is there | the plain way restores the backup |
| config ${how:-rollback}: names the line | the config check is taken out |
| config ${how:-rollback}: not stopped | the config check is taken out |
| config ${how:-rollback}: program and database as they were | the config check is taken out |
| config ${how:-rollback}: refused | the config check is taken out |
| config: a failed deploy does not go back | deploy does not smoke |
| config: and back by hand | the config check is taken out |
| config: closed, and says why | the config check is taken out |
| config: still the new program | the config check is taken out |
| config: with the line out it goes back | the config check is taken out |
| damaged: its wal and shm are kept beside it | wal and shm are dropped, not kept |
| deploy that fails its smoke, no proof | deploy does not smoke |
| deploy that fails its smoke, with a proof | deploy does not smoke |
| deploy, $t written: fails | deploy does not smoke |
| deploy, a message's row changed: closed | the outbox is not compared |
| deploy, a row changed in place, no event: closed | row numbers only, not contents |
| deploy, after it: back | the comparison always says same |
| deploy, after the change: back | row numbers only, not contents |
| deploy, after the message: back | the outbox is not compared |
| deploy, an event written: closed for a person | the comparison always says same |
| deploy, an event written: fails | deploy does not smoke |
| deploy, an event written: still the new program, its event kept | the comparison always says same |
| deploy, an unknown table written: closed, and names it | the comparison always says same |
| deploy, closed: and back by hand | the comparison always says same |
| deploy, nothing written: back and open | release proofs are not installed |
| deploy, nothing written: fails | deploy does not smoke |
| deploy, nothing written: not suspended | the comparison always says written |
| deploy, nothing written: says so | the comparison always says written |
| failed commit: nothing is pending | a failed restore leaves its pieces |
| failed commit: started | a failed restore does not start the site again |
| failed database move: and nothing is pending | a failed move is ignored |
| failed database move: says stopped | a failed move is ignored |
| failed database move: there is still a database | the old database is moved, not linked |
| failed move $part: another restore waits for this one | a pending swap blocks nothing |
| half set: named but unknown flag | an unknown restore flag is taken |
| half set: restore is refused | a set without files is restored |
| half set: says what is missing, nothing changed | a set without files is restored |
| it says what is newer than the backup | the loss is not listed |
| keep: restore of a rotated set is refused | a set without files is restored |
| killed after it passed: ... and the writes are still there | the plain way restores the backup |
| leftovers: a newer one and other names stay | every partial is cleared |
| leftovers: the older unfinished copies are gone | partials are never cleared |
| newer migration with a valid proof: refused | a newer migration is ignored |
| newer migration: no proof is promised to help | the refusal always promises a proof |
| newer migration: not stopped | a newer migration is ignored |
| newer migration: says which | a newer migration is ignored |
| no proof, unreadable log: not taken for unwritten | unreadable counts as same |
| no proof: a person's rollback changes nothing | the plain way restores the backup |
| no proof: and says so | the refusal says nothing but no |
| no proof: nor did it | unreadable counts as same |
| no proof: says the site is closed and why | unreadable counts as same |
| no proof: the database is as the new program left it | unreadable counts as same |
| no proof: the site is off | unreadable counts as same |
| over the backup: back on v0.2.0 | --with-backup is ignored |
| over the backup: the database from before | no proof is needed |
| over the backup: the newer one kept aside | the old database is not kept |
| refusal: first that nothing changed and the site runs | the refusal says nothing but no |
| refusal: refused | the plain way restores the backup |
| refusal: the backup last, and its cost | the refusal says nothing but no |
| refusal: the named way works | the plain way never takes effect |
| refusal: then how to get the proof | the refusal says nothing but no |
| release proof: installed where rollback looks | release proofs are not installed |
| release proof: one for another program is not installed | a proof for another program is installed |
| release proof: rollback takes it | release proofs are not installed |
| rollback over the backup, named | unreadable counts as same |
| rollback with a proof | --with-backup is ignored |
| since: an older set whose archive rotated away still counts | a rotated set ends the checked-since date |
| there again: and it can go back again | the plain way never takes effect |
| there again: both orders are there | the plain way restores the backup |
| upgrade, not ready, nothing written: fails | --with-backup is ignored |
| upgrade, not ready, written: fails | upgrade never goes back |
| upgrade, nothing written: rolled back | upgrade never goes back |
| upgrade, nothing written: the old program, ready | release proofs are not installed |
| upgrade, written: and that command goes back | upgrade goes back with no comparison |
| upgrade, written: closed for a person | upgrade goes back with no comparison |
| upgrade, written: resume opens it | upgrade never goes back |
| upgrade, written: says what to run | upgrade goes back with no comparison |
| upgrade, written: stopped, on the new program | upgrade goes back with no comparison |
| upgrade, written: the data stays | upgrade goes back with no comparison |
| upgrade, written: then the old program | upgrade closes but records nothing to return to |
| whole: ... database only | status does not say the newest is db only |
| whole: a half set is not checked | a set without files counts as checked |
| whole: and the newest | status calls the newest whole the newest |
| whole: status names the last whole one | newest whole means newest |
| with a proof: back on v0.2.0, ready | upgrade closes but records nothing to return to |
| with a proof: what the new one wrote stays | upgrade closes but records nothing to return to |
| failed commit: nothing replaced, site started | a failed restore goes on as if it replaced |

## Not counted: 17 checks no fault turned red

They set the next check up (an upgrade, a resume, a backup) or only say that a command ran.

- config: resume
- deploy, after it: resume
- deploy, after the change: resume
- deploy, after the message: resume
- deploy, closed: resume
- leftovers: a backup
- release proof: upgrade
- there again
- upgrade to t050
- upgrade to t050 again
- upgrade to t050 before the pair tests
- upgrade to t050 for the refusal
- upgrade to t050 once more
- upgrade to t050, newer migration
- whole: a backup
- whole: status
- whole: status says it in words
