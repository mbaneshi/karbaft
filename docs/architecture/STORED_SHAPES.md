# Stored shapes: what a way back can read

The founder chose (a) for the block styles `span`, `span_rows` and `stay`: the next release reads them and writes none. The rest of this file is proposed, not decided.

## The rule

1. A stored shape (a key, a value of a closed set, a bound, a record type, a config key) is a contract with one owner: the kernel, or the module that declares it.
2. The measure is the oldest release a site may go back to, not the newest tag. Today that is v0.18.35. It moves when sites move.
3. A release writes only what that release reads. "Reads" means reads it, and keeps it when the row is saved again. So a new shape is read one release before anything writes it: nothing writes it by hand, from a pack, through the API or through the assistant.
4. With (a) in force a migration is not a way out. An older program refuses a database with a migration it does not know, so the only way back is the copy made before the upgrade, and everything done since that copy is lost. A release that must carry one needs the founder's word and a line in the release note, and moves the measure.
5. The other direction has no migration escape: data already stored is always read, or a migration rewrites it.

`crates/server/tests/names_list.rs` compares the shapes; its head says what it cannot see. It fails on any migration file the release does not carry, and no line lifts that. A config file is outside the database: an older program refuses a key it does not know before it opens it.

## `span`, `span_rows`, `stay`: read, not written

The one switch is `WRITES_PLACE_KEYS` in `crates/core/src/stored_shapes.rs`. It is off.

Saving again: a page or a saved piece keeps each key it already holds, on the same block id with the same value, and may remove it. Adding one, changing its value, or putting it on a block with another id is refused with `style.not_yet`. A new version of a saved piece may carry what earlier versions of that piece hold.

Refused at: every write of a page or a saved piece (commands, the editor's save, dry runs, changesets, restoring a version, a module's write), and a pack when it is loaded, before anything is written. Connected tools and API keys have no door that writes a page. `crates/server/tests/only_read.rs` tries these.

Still possible: a row written by hand in SQL, and everything a build made before this one already stored. Such a row is drawn, and v0.18.35 does not fully read it: `karb pages unstyle --key span --key span_rows --key stay` removes the keys from pages and names the saved pieces that hold them.

### What a person and the assistant lose for one release

| Lost | Instead |
|---|---|
| Editor: the «جای بلوک» fold with «چند ستون», «چند ردیف», «ماندن در دید», on every block | A block that holds one shows a note and a button that removes it |
| Editor: putting a stored setting on another block or page (a copy of the block), taking a saved piece that holds one apart (detach), saving such blocks as a new piece | Remove the setting first |
| Editor: restoring a version that holds one the page no longer has | Restore is refused |
| Assistant: making a block span columns or rows, or stay in view (the `style` step, and blocks added with one) | A two-column grid with unequal widths (`tracks`) is unchanged |
| Assistant: the instructions and the grid block's description no longer teach the three keys; the `page.change` tool no longer lists them | It is told to leave stored ones as they are |
| Packs and demo sites: a pack that holds one is refused | No shipped pack holds one |

### Turning writing on, in the release after

1. `WRITES_PLACE_KEYS = true`: the editor's fold, the tool schema, the instructions, the grid description and the save gate follow it. One line.
2. Make `tests/shapes.txt` at the reading release and empty `shapes_allowed.txt`. The `style` step of `page.change` then shows as added lines: the reading release does not list the keys there and does read them.
3. Remove `only_read.rs` (its refusals fail by design) and remake `crates/core/tests/fixtures/schemas.json` and `crates/server/tests/fixtures/golden/layout_catalogue.json` (`UPDATE_GOLDEN=1`). `web/dashboard/e2e-site/place.spec.ts` stores its pages in the database by hand and can go back to the API.

The step back is then to the reading release, not to v0.18.35: a site passes through it.

## The look: read, not written

`shadow`, `sequence`, `connector`, `text_fill`, the `hover` steps `grow`, `underline` and `bar`, and the `badge` block. The switch is `WRITES_LOOK` in the same file. It is off, and works as the one above: kept and removable on the same block, never added, changed or copied, with the same code `style.not_yet`. The editor offers no control and no badge; a stored badge is edited in place. The assistant is told to leave them as they are. `lift` and `glow` are written as before. `only_read.rs` tries these; a test of what they do calls `write_look_in_tests`.

To turn writing on, in the release after: `WRITES_LOOK = true`, remove the refusal test and the test switch, and refresh the fixtures and `shapes.txt` as above.

### A form's own list of fields

A `form` block of the `compact` variant may hold `fields`: name, phone, message and the button in the page's order, each on a row of its own or sharing one. It came with the look and follows the same switch, `WRITES_LOOK` (`LOOK_PROPS` in the same file): a stored list is drawn, kept when the page is saved again on the same block with the same value, and removable; adding or changing one is refused with `style.not_yet`. The editor's form, the command schemas and the assistant's instructions do not name it (`served`); what is stored is still checked against the whole schema.

What an older program does with it: v0.18.40 and every release before this one do not know the key. The form's props then fail their schema, so the public page leaves that whole form out (logged as "block props invalid; skipped") and the page cannot be saved until the key is removed. That is why nothing writes it in the release that first reads it.

The three rules of a list (the name and the phone are in it, nothing is listed twice, only the `compact` variant lists) are not in this release: nothing can write a list, so nothing would reach them, and they are kernel lines. A list put into a row by hand is drawn as it stands; the server still asks for the name, the phone and the consent, whatever the page lists.

An empty list, `"fields": []`, is never stored, in this release or any later one: the program before this one leaves out a block that holds the key, so an empty list would cost a page its whole form on the way back and gives nothing here. The save gate refuses it with `form.fields_empty` ("leave the list out for the usual form, or name its fields") at every way in. A row that already holds one is drawn as the form without a list, is kept when the page is saved again and can lose the key.

To turn writing on, with the look: the same one line, and those three rules with their test and their three messages (they are in `95e52e43a`). Then put the sentence about `fields` back into the `compact` variant's description in `crates/modules/blocks/src/lib.rs`, take `a_form_s_field_list_is_only_read` out of `only_read.rs`, and refresh `crates/core/tests/fixtures/schemas.json` and `crates/server/tests/fixtures/golden/catalogue.json`.

## v0.18.35 to this branch, run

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
