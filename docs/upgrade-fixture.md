# Upgrade fixture database (H0-15)

Upgrading a real customer database is forbidden without a migration fixture
test (baseline section 11). The fixture is a small SQL seed of fake rows, not a
binary: `crates/core/tests/fixtures/upgrade_seed.sql`. It holds rows in every
table (users with a fake hash, pages, posts, settings, a valid event-log hash
chain, outbox, wallet ledger, analytics) and a first line
`-- schema_version: N`, the last migration it was made at.

`crates/core/tests/upgrade_fixture.rs` builds a database with only the
migrations up to `N`, loads the seed, runs every later migration, then checks
`PRAGMA integrity_check`, foreign keys, the event-log chain (the same check as
`ground audit verify`) and row counts. It also fails if any table that existed
at version `N` has no seed rows. CI runs it with `cargo test --workspace`.

## When to refresh

A seed at an old version is still a valid test: it proves every migration since
then applies. Refresh it when a release adds migrations, so the next release
upgrades from the newest shape:

1. Add a row for any new table to `ROWS` in `upgrade_fixture.rs` (fake data
   only: no real names, numbers, addresses or hashes).
2. Regenerate against the current schema:
   `cargo test -p ground-core --test upgrade_fixture -- --ignored regenerate`.
   This rewrites the seed, including the new `schema_version` and a fresh hash
   chain.
3. Update the expected counts in the test (`EVENTS` and the `count(...)` lines)
   if you changed the data, and run `cargo test -p ground-core`.
4. Commit the seed with the migration's PR or the release PR.

Never hand-edit event rows in the seed: the chain would break. Regenerate.

## First customer

The first customer's release gets its own fixture, built the same way from a
scrubbed copy of that site's real schema shape (no real data in the repo), and
kept next to this one.

## Reserved table names (H0-16)

`crates/core/src/reserved.rs` lists the prefixes no migration may create a
table under: `visit_`, `pageview_`, `sqlite_`, `_sqlx` and the module
namespaces of ADR 0022 (`faq_`, `leads_`, ...). The kernel's own tables under
those prefixes (`pageview_daily`, `visit_session`, `visit_daily_*`) are listed
in the same file. `tests/reserved_tables.rs` fails with a message naming the
migration and table. Add a module's `<module>_` prefix to the list when the
module is added.

## Known gap (AI observability, chat link)

The new tables from migrations 0019 and 0020 are in the `ROWS` list, but the
committed seed is still at schema 13. Refreshing it needs rows in `ROWS` for
the 17 tables added by migrations 0014 to 0018 as well. That gap predates
0019 and 0020 and is tracked as a follow-up.
