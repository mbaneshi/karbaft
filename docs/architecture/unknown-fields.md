# An older version keeps the fields it does not know: a design

For: F. A design only: no code, no migration, nothing stored changes. Read on `dev` `2f7cd0f05`; nothing was run.
It belongs beside the change-of-shape design (`claude/change-of-shape`); the founder has said yes to the aim.

## Today

- A save validates the input, then rebuilds the row from the typed record (`EntityDef::validate`, `canonical`). A key
  the type does not have is gone after the next save.
- Reading gives the stored JSON as it is.
- So a new optional field lasts across a way back only if the old version already knew it (`STORED_SHAPES.md`, rule 3,
  by hand). "A new optional field is not a change" holds only with that.

## The rule

On every write of an existing record the kernel keeps each **top-level** key of the **stored row** that this version's
type does not have and does not list as retired.

1. **Known** is what the type's schema lists under `properties`, plus the `old` and `new` keys of an open change.
2. **From the stored row only, never from input.** An unknown key that comes in is not stored. A new record has none.
3. **Taken off first, put back last.** The kernel takes unknown keys off the stored row before anything reads it
   (merge of a partial change, hooks, checks, the module's code) and adds them to the data as the last step of the
   write, after validation. So a type that denies unknown fields still saves, and no module code sees them.
4. **A version restored** from history gets the unknown keys the row holds now, not those of the old version.
5. **A deleted record** takes them with it. Nothing of them is kept elsewhere.
6. **Retired fields** stand in a list on the type, `const RETIRED: &[&str]`. A retired key is dropped at the next save,
   as today. A name in the list and in the schema stops the start: a retired name is never used again.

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
- A new value of a closed set is not a key: the old version cannot read it. Rule 3 of `STORED_SHAPES.md` stays for it.
- It helps a way back only to releases that have this rule. It does nothing for v0.18.35 until sites have moved past.
- Side tables are outside: their columns are next.

## Tables: say at start when a site's table is not the expected one

A module's tables are made with `CREATE TABLE IF NOT EXISTS`, so a changed text never reaches a site that has the
table. A declared side table is already compared at start (`SideTable::agrees`); a table given as SQL text is not
(`Setup::Sql`), and that is most of them.

Proposed: no new declaration. At start the kernel runs every setup into an empty database in memory, and compares the
site's tables with it by what SQLite says of both (`pragma_table_info`, the indexes), not by their text.

| Found | Said at start |
| --- | --- |
| a declared column, key or unique index is missing or differs | the table and the column, by name |
| a column the setup does not have that may stay empty | a warning: a newer version's |
| such a column that every row must fill | the table and the column: an old version cannot write there |

Nothing is altered. No value of a row is read or logged.

## Tests

1. A row holds an unknown key; each write door saves it (command, API, partial change, agent, pack, restore of a
   version): the key and its value are byte for byte.
2. The same key sent in by each door is not stored.
3. The value, a marked text, is in no event, no log line and no answer of any read; it is in the export; after erase it
   is nowhere in the database.
4. A retired key is gone after one save; a retired name in the schema stops the start.
5. `scripts/there-and-back`: the new program writes a new field, the old one saves the record, the new one reads it.
6. A table made from an older setup text: the start names the column.

## For F to decide

1. A difference of a table: say and go on (proposed, as 5 asked: "says so"), or refuse the start as a declared side
   table does today? Two behaviours for one fault is the cost of going on.
2. Is keeping the rule for every record right, or only for types that ask? Proposed: every record; a type that asks
   would be forgotten.
