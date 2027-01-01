# Before the set of the "no" goes onto a real site

For v0.18.62 (`claude/no-set`: the "no" closes number and chat, takes back what waits, and crm's direct writes). The founder's word, 1 January 2027: two read-only counts come first. **Each of these is asked of the founder by itself, for each site: the counts, and the install.** The yes to the four tests is neither.

## 1. The two counts

`docs/operations/no-install-counts.sql`, on the site's database, before the install, with the program as it runs:

```bash
sqlite3 -readonly SITE_DATABASE < docs/operations/no-install-counts.sql
```

It writes nothing and prints four lines of numbers: no name, number or text of anybody.

| Line | Counts | If it isn't 0 |
|---|---|---|
| 1, business and contact | records nobody can go by: no JSON, no record, or one of the five names said twice | **don't install yet.** One such record stops every message to clients. A person puts it right or deletes it first |
| 2, business and contact | a "no" that is anything but true, false, 1, 0 and null | each of these closes now, without a word. Look at them one by one, above all those in brackets ("false", "0", "no"): an old import may have meant that the person may be written to. Put right what was meant as no objection, then install |

Both 0: the two rules cost nothing today (F).

**What the first count doesn't see:** a record the database reads and the program doesn't (half a letter, a number too large). Such a one holds only while a message waits for that very client, and is shown then. And it asks only businesses and contacts: in any other type, a record with two different values for one field can't be changed by a program any more, until a person saves it in its form.

## 2. What changes for people

- While a record can't be read, no message to clients leaves: notices, drafts, single messages, a request's follow-up, **and a booking approved with word to the patient** (`approve_and_tell` goes through crm). A booking's reminder and the sign-in code don't go that way and arrive.
- The owner sees it in the inbox and on the page of the client message, and writes the record anew or deletes it there. **Writing anew ends the broken text for good**; it stands only in the backup. The number it had closed is open again unless it is written again; the form says so.
- What waits in the queue for that person is taken back, and "send again" asks first: [no-withdraws-queued.md](no-withdraws-queued.md).
- Fewer messages go out than before: an odd "no" counts, a contact's own number counts without a business, and the Bale chat closes with the number.

## 3. The install

Backup first. The first start makes two small indexes, empty on a sound site. There and back with v0.18.58 on one file was tried on made-up data (283 checks, 26af769be and the heads above it); never on a real site.

After it: the two counts again (the same numbers), the page of the client message opens, and nothing stands in the inbox that says a record can't be read.

## Tried

The counts on made-up rows of every kind (7 unreadable and 7 odd ones, all found, the sound ones not), on empty tables and on a file the program had made: as expected. By Python's SQLite 3.55; the `sqlite3` command itself isn't in the cloud machine, so the line above was not run as it stands.
