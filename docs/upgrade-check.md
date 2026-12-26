# The upgrade check

`scripts/upgrade-check OLD NEW` answers one question before a customer site is asked to move: *if this site is on OLD, what happens when it is moved to NEW, and can it go back?* OLD and NEW are paths to `karb` programs (for example built from two release tags). The script builds and downloads nothing.

It works in a throwaway folder, with made-up data, through the programs' own command line and web doors, so one script reaches back to old releases (it uses only what v0.14 already had: `migrate`, `user add`, `pack apply`, `serve`, `backup`, `audit verify`, the `/v1` API and the public forms).

## What it does
1. **OLD makes a site:** migrate, an owner, a pack (with its demo data when OLD has `--demo`), a page changed by hand, three form entries, and, when OLD has a shop, a catalogue and three orders. A step OLD cannot do is printed as `SKIP` with the reason (a booking is not seeded yet).
2. **NEW takes the folder over:** it starts, the owner signs in, no table lost rows, the public pages answer 200 with the same visible text (`--keep-text-diffs` prints a difference as `INFO` instead of failing, for releases that changed the theme), a page change and a form entry work, the event-log chain verifies, integrity is ok, a second start works.
3. **The bare way back:** OLD on the upgraded folder. When NEW added migrations, OLD must refuse; when it added none, OLD must start.
4. **The rollback:** the backup OLD made before the upgrade, started with OLD: the owner signs in, the pages answer, every table has the rows it had.

## Reading the result
`PASS`, `FAIL`, `SKIP` and `INFO` per line, then a total and the folder kept for inspection. Exit code 0 when nothing failed (skips are listed at the end), 1 when something failed, 2 for a wrong call. A `SKIP` is never a pass: read the list.

`--pack=NAME` chooses the pack (default `professional`).
