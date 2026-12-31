# Kernel migrations

A migration that has been released never changes, not even a comment: every site has stored its checksum and refuses to start if the file differs. Test `frozen_migrations` holds that rule.

## Adding one

1. Name it `<UTC time, YYYYMMDDHHMMSS>_<name>.sql`, for example `20261222153000_subscription.sql`. `sqlx migrate add <name>` writes that form. A time cannot collide with another lane's, so nobody reserves a number.
2. Record its checksum in its own file, from this folder:
   `shasum -a 256 <file>.sql > frozen/<file>.sql.sha256`
3. If it creates a kernel table, reserve the table's name in `crates/core/src/module/mod.rs`.

`FROZEN.sha256` lists the migrations from before 2026-12-22, with their four-digit names. It is closed: do not add to it.
