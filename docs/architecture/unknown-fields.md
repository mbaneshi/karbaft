# An older version keeps the fields it does not know: a design

For: F. A design only: no code, no migration, nothing stored changes. Read on `dev` `2f7cd0f05`; nothing was run.
F answered at 14:53 UTC, 31 December (`claude/f-answers` `0984b6d2b`): yes, with five repairs, which are in below.
It belongs beside the change-of-shape design (`claude/change-of-shape`); the founder has said yes to the aim.

## Today

- A save validates the input, then rebuilds the row from the typed record (`EntityDef::validate`, `canonical`). A key
  the type does not have is gone after the next save.
- Reading gives the stored JSON as it is.
- So a new optional field lasts across a way back only if the old version already knew it (`STORED_SHAPES.md`, rule 3,
  by hand). "A new optional field is not a change" holds only with that.

## The rule

On every write of an existing record, or settings group, the kernel keeps each **top-level** key of the **stored row** that this version's
type does not have and does not list as retired.

1. **Known** is what the type's schema lists under `properties`, plus the `old` and `new` keys of an open change.
2. **From the stored row only, never from input.** An unknown key that comes in is not stored. A new record has none.
3. **Taken off first, put back last.** The kernel takes unknown keys off the stored row before anything reads it
   (merge of a partial change, hooks, checks, the module's code) and adds them to the data as the last step of the
   write, after validation. So a type that denies unknown fields still saves, and module code does not see them
   through the kernel's doors (a module's own SQL does).
4. **A version restored** from history gets the unknown keys the row holds now, not those of the old version.
5. **A deleted record** takes them with it. Nothing of them is kept elsewhere.
6. **A field is retired one version late.** In version N it leaves the type and nothing else: it is kept like an
   unknown key, so a way back to N-1 finds it. In N+1 its name goes into `const RETIRED: &[&str]`, and it is dropped
   at the next save. A name in the list and in the schema stops the start: a retired name is never used again. A test
   reads the field list of the version before and fails a build where a field is gone and its name stands nowhere.

## Settings

A settings group is not a record and has its own write (`settings/mod.rs`). The same rule stands there. An unknown
value does not go into the group's history: with the history keeping values only for `AUDIT_VALUES` (#603) this comes
by itself, so the settings part is built after it.

## A stored version of a record

It holds the whole text, unknown keys too, and keeps it: dropping them would leave the version incomplete. Every
reading and comparing of a version goes through the door that gives known keys only.

## A computed field

A field computed from others is stale after a way back and forth: the old version changes the price and keeps the
total it does not know. The kernel cannot tell. The guide for writing a field says: do not store a computed value, or
compute it again on reading.

## Writes that pass beside the door

`json_set` in modules keeps unknown keys. Three places write the whole of `data`: the shop's `order.rs` (the order and
the payment claim) and the CRM's `offer.rs` (the reply). Each follows the making of the record, so nothing is lost
today. A guard names the three and fails a fourth.

## Personal data

An older version cannot know whether an unknown key is personal. So it treats every unknown value as if it were.

| Door | Name | Value |
| --- | --- | --- |
| Event log | may | never: old and new values are written only for `AUDIT_VALUES`, which cannot name an unknown key |
| Log lines and errors | may | never: no message carries the row |
| Dashboard, API, agent, public page, search | no | no: they give known keys only |
| Export of the site | yes | yes: it is the owner's data, carried as stored |
| Erase, retention | | gone with the row, and with the stored versions of it |

The fourth line is a change to reading: today every door gives the stored JSON. The door of the change-of-shape design
(`its point 6`) is the place for it: one read that gives known keys, and export the only reader past it.

## Limits

- Top level only. A new key inside a list item or a nested object is still dropped: a change there renames the list,
  or waits one release as today.
- So the writer's rule: a new field stands at the first level, or is a page's block with its own way. A record's
  field gets no serde alias: the old name would be kept beside the new one.
- Erasing keeps no unknown key: a write that empties personal fields and leaves the row drops them.
- A new value of a closed set is not a key: the old version cannot read it. Rule 3 of `STORED_SHAPES.md` stays for it.
- It helps a way back only to releases that have this rule. It does nothing for v0.18.35 until sites have moved past.
- Side tables are outside: their columns are next.

## Writes that empty and leave the row

Every write found that empties what is about a person, and how it treats a key it does not know.

| Write | Treatment |
| --- | --- |
| `charges.tenant.erase`, `charges.retention`: the tenant | `forget` |
| `shop_order.retention`: the order, and its payment claims | `forget` |
| `<type>.erase`, `<type>.delete`, the daily retention sweep (bookings, leads, contacts, channels and the rest) | deletes the row |
| `crm.outreach.erase`; an end user's account and records | deletes the row |
| `charges.tenant.erase`: the money lines | neither: fixed columns, no record |
| outbox texts and numbers, inbound bodies, proposals, engine step output | neither: a fixed column is emptied whole |
| engine chat run: its input, when the run ends | neither: not a record; rebuilt from the keys the program reads, the text empty |
| unlinking the owner's Bale chat | neither: a settings row; the one field is emptied |
| on create, the shop's order and claim and the CRM's offer reply | neither: the row is the one just made |

A test fails a `*.erase` or `*.retention` command whose own block calls `update`. It does not see the functions the
block calls.

## Tables: say when a site's table is not the expected one

A pull request of its own, after the rule.

A module's tables are made with `CREATE TABLE IF NOT EXISTS`, so a changed text never reaches a site that has the
table. A declared side table is already compared at start (`SideTable::agrees`) and refuses the start, as today; a
table given as SQL text is not compared (`Setup::Sql`), and that is most of them.

No new declaration. The kernel runs every setup, after its own migrations, into an empty database in memory, and
compares the site's tables with it by what SQLite says of both (`pragma_table_info`, the indexes), not by their text.
Once for each new build, not at every start; its time and RAM are measured.

| Found | Said |
| --- | --- |
| a declared column, key or unique index is missing or differs | the table and the column, by name |
| a column the setup does not have that may stay empty | a warning: a newer version's |
| such a column that every row must fill | the table and the column: an old version cannot write there |

It says and goes on: in the log, in the owner's health view and in the answer of an upgrade. Nothing is altered. No
value of a row is read or logged.

## Tests

1. A row holds an unknown key; each write door saves it (command, API, partial change, agent, pack, restore of a
   version): the key and its value are byte for byte.
2. The same key sent in by each door is not stored.
3. The value, a marked text, is in no event, no log line and no answer of any read; it is in the export; after erase it
   is nowhere in the database.
4. A retired key is gone after one save; a retired name in the schema stops the start.
5. `scripts/there-and-back`: the new program writes a new field, the old one saves the record, the new one reads it.
6. A table made from an older setup text: the start names the column.

## Order

The rule alone first, before any new field. It joins `dev` after the tag of v0.18.59.
