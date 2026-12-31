# Stored shapes: what a way back can read

The founder chose (a) for the block styles `span`, `span_rows` and `stay`: one release reads them and writes none, and a later one writes them. They are written now. The rest of this file is proposed, not decided.

## The rule

1. A stored shape (a key, a value of a closed set, a bound, a record type, a config key) is a contract with one owner: the kernel, or the module that declares it.
2. The measure is the oldest release a site may go back to, not the newest tag. Today that is v0.18.35. It moves when sites move.
3. A release writes only what that release reads. "Reads" means reads it, and keeps it when the row is saved again. So a new shape is read one release before anything writes it: nothing writes it by hand, from a pack, through the API or through the assistant.
4. With (a) in force a migration is not a way out. An older program refuses a database with a migration it does not know, so the only way back is the copy made before the upgrade, and everything done since that copy is lost. A release that must carry one needs the founder's word and a line in the release note, and moves the measure.
5. The other direction has no migration escape: data already stored is always read, or a migration rewrites it.

**Every key opened after v0.18.54:** a site on an older release goes first to a release that reads the key and does not write it, and only from there to one that writes it, so the way back is always to a release that reads.

`crates/server/tests/names_list.rs` compares the shapes; its head says what it cannot see. It fails on any migration file the release does not carry, and no line lifts that. A config file is outside the database: an older program refuses a key it does not know before it opens it.

## `span`, `span_rows`, `stay`: written

v0.18.36 to v0.18.54 read them and write none. The releases after write them: the one switch,
`WRITES_PLACE_KEYS` in `crates/core/src/stored_shapes.rs`, is on.

**Once a page is saved with one of these keys, v0.18.35 does not fully read it, and there is no way back behind
v0.18.36 except the copy made before the upgrade (tried against v0.18.53).** The one repair: `karb pages unstyle --key span --key span_rows
--key stay` removes the keys from pages and names the saved pieces that hold them.

A release that reads them (v0.18.36 to v0.18.54) draws them and keeps them when a page is saved again, and refuses
to add or change one. A proposal or changeset still waiting that adds one is refused there and writes nothing.

`tests/shapes.txt` is still v0.18.35's, with the three listed. `tests/only_read.rs` tries every door in both states
of the switch. `scripts/there-and-back` runs against v0.18.35 and writes none of the three; with
`--tag=v0.18.53` it writes them and holds that release to drawing, saving and keeping them.

## v0.18.35 to the reading release, run (recorded then; not run again here)

`scripts/there-and-back` (v0.18.35 against this branch, 11 of its 11 packs, localhost, invented data).

| The old program started directly on the upgraded folder | Result |
|---|---|
| Same pages, status and words | pass, 11 of 11 |
| New block styles drawn as the new program drew them, no row holds one | pass, 11 of 11 |
| The new program's waiting changeset can be approved | pass, 11 of 11 |
| The page where the styles were tried can be saved again | pass, 11 of 11 |
| It refuses and writes nothing, or reads everything the new program wrote | pass, 11 of 11 |

What was changed after the upgrade was still there: every record and settings group reads on the old program as the new one served it, and bookings and orders made after the upgrade too. The assistant was not run there (no model).

The fifth passes because a site made before the `currency` settings row gets none: it runs on rial, and a config that asks another currency is reported in the log at each start (ADR 0609). A new database still gets its row, so this holds for upgraded sites, not for sites made by the new program.

## Config keys

`currency`, `dashboard_languages`, `[stripe]`, `[ifthenpay]`: v0.18.35 refuses to start on a config that names one (each tried).

1. An upgrade never writes one of them into an existing site's file. `deploy/karb-provision` writes `dashboard_languages` for a new site when the program knows it, and `currency` for a site that does not count in rial (read, not run).
2. Whoever adds one by hand to an upgraded site has left v0.18.35 behind.
3. The way back must say so before it stops the site: name the line, change nothing.

Point 3 is not built. Run with a `currency` line in the file, `karb-ctl rollback` stops the site, puts the old database and program in place, and leaves the site down, saying only that it is not ready. To bring it up, take the line out of the config and start the unit again. Step 5 of `scripts/there-and-back` shows it.

## Other differences the test lists

`crates/server/tests/shapes_allowed.txt` marks them: `+` only read (a shop order's `currency` field), `~` can be written and is not read by v0.18.35: the four config keys (above), and the channels module's records and commands. Those are allowed for one reason only, that the module is in no customer's build of the next release; `names_list.rs` fails when a default or deployed build would hold it. `backup_mark` is the same table and code in both.
