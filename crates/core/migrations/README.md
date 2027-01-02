# The kernel's tables

One file makes them all: `20270102060000_tables.sql`. Until the lock (step 13 of [`docs/foundation/PROGRESS.md`](../../../docs/foundation/PROGRESS.md)) it is **open**: a new or changed table is written into it, in the shape it should have. There is no second file and no `ALTER TABLE`.

A program opens no database made from another text of this file, so a site is made from nothing again after each change. `tests/one_file_of_tables.rs` holds both.

## Changing it

1. Write the table where its subject stands, with a line that says what a row is.
2. A new table: reserve its name in `crates/core/src/module/mod.rs`, and give it its line in `docs/architecture/TABLES.md`.
3. Make the pictures of a new site again (`scripts/fresh-site`, kept in `docs/foundation/`): the pull request then shows exactly what changed.

## From the lock on

The file never changes again, not even a comment: every site has stored its checksum and refuses to start if it differs. A change is then a new file, `<UTC time, YYYYMMDDHHMMSS>_<name>.sql` (`sqlx migrate add <name>` writes that form), with its checksum in `frozen/<file>.sql.sha256`. `tests/frozen_migrations.rs` holds that rule; its half for this folder stands aside until then and is filled from the locked file.
