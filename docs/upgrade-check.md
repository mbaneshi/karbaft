# The upgrade check

`scripts/upgrade-check OLD NEW` answers one question before a customer site is asked to move: *if this site is on OLD, what happens when it is moved to NEW, and can it go back?* OLD and NEW are paths to `karb` programs (for example built from two release tags). The script builds and downloads nothing.

It works in a throwaway folder, with made-up data, through the programs' own command line and web doors, so one script reaches back to old releases (it uses only what v0.14 already had: `migrate`, `user add`, `pack apply`, `serve`, `backup`, `audit verify`, the `/v1` API and the public forms).

## What it does
1. **OLD makes a site:** migrate, an owner, a pack (with its demo data when OLD has `--demo`), a page changed by hand, three form entries, and, when OLD has a shop, a catalogue and three orders (an OLD without `shop_delivery_method.create` goes on without a delivery method; a pack that already made the shop's settings row has it updated, not created). A step OLD cannot do is printed as `SKIP` with the reason. A booking is made through the public booking page when the pack has one (a clinic pack with a doctor, a service and hours; the site must not ask for an SMS code).
2. **NEW takes the folder over:** it starts, the owner signs in, no table lost rows, the public pages answer 200 with the same visible text (`--keep-text-diffs` prints a difference as `INFO` instead of failing, for releases that changed the theme), a page change and a form entry work, the event-log chain verifies, integrity is ok, a second start works.
3. **The bare way back:** OLD on the upgraded folder. When NEW added migrations, OLD must refuse; when it added none, OLD must start.
4. **The rollback:** the backup OLD made before the upgrade, started with OLD: the owner signs in, the pages answer, every table has the rows it had.

## Reading the result
`PASS`, `FAIL`, `SKIP` and `INFO` per line, then a total and the folder kept for inspection. Exit code 0 when nothing failed (skips are listed at the end), 1 when something failed, 2 for a wrong call. A `SKIP` is never a pass: read the list.

`--pack=NAME|DIR` chooses the pack (default `professional`). A program without a `packs` folder beside it knows only built-in names that were compiled in (`professional`); pass a directory, for example the OLD tag's own `packs/dental`, to use another.

`--need=page,forms,shop,booking,demo` names the steps the customer's site really uses. A named step that is skipped counts as a FAIL, so a run that could not exercise what matters cannot end green.

## What "the customer's rows are untouched" means
Right after NEW's first start, before the script changes anything, every row of every table that existed in OLD's backup is compared with the same row in the upgraded folder, by primary key (or rowid), column by column for the columns OLD had. A missing or changed row is a FAIL that names the table and how many rows, never a value. A short allow-list of tables that change by themselves at a start lets changes through and prints what it let through. It names **exact tables**, never patterns (a pattern such as "session" or "rate" would one day also hide a customer's own table: a class session, a patient visit, a rate). Each name says whether rows may also go away: yes for sign-in sessions and open visits, which expire; no for the daily visit counts, `job_state` and `heartbeat`, which may only change. Two more are let through on purpose: `engine_schema_version` (the engine's own schema moves between releases) and exactly one row of `site_modules`, `fleet` going from on to off with only `reason` and `updated_at` also changing (the program switches fleet off at start on a site without `[control_room]`); the rest of that table is compared strictly. A table that cannot be compared is a FAIL, not a note. Virtual tables (the search index, `knowledge_chunk_fts`) are left out by name and printed: some SQLite builds cannot open them, and their content is in the ordinary tables beside them, which are compared. New columns, new rows and new tables are expected and not counted.
