# The daily sweep: a second look by use

By m1, not the author. Yes or no at the head of each.

- **`claude/retention-goes-on` f79e13a9f: yes.** It takes what its rules name and nothing else that I could make it take. One thing is older than it and worth a line of code (below).
- **`claude/booking-retention-day` 66d6a5f6b: yes.** Its first form (697542b6d) I would have refused: it deleted seven spellings of a day in 2028 as "no day". Three of those the booking form itself lets in. The form of now deletes none of them.

Six questions on a made-up site with crm, booking and channels, the clock standing still; the scenario is `docs/operations/by-use/retention.rs.txt` (the files: `retention-files.rs.txt`) on `claude/by-use-m1`. Four programs were built and run: dev 182c72021 (`c410577b3beb`), 65d84e0ff with the first booking rule (`d1212dc93474`), f79e13a9f (`cb976805de65`), 66d6a5f6b (`4e68ebcb2f1a`). The indexes that read the data were dropped first, so that every odd row could stand.

## One too many

| Tried | dev | the sweep | the booking rule, first form | now |
|---|---|---|---|---|
| A booking made four years ago, its start in 2028, in 48 spellings; right is what the program's own reader of dates says | keeps all it can read | the same | **deletes** `…t10:00:00z`, a 60th second (three ways), zones past ±15 hours (three ways) | keeps all it can read |
| A start that only looks like one ("now", "12:00", "2461000", "0") | some stay for good | the same | "now" and day numbers stay for good | goes two years after it was made |
| Two years to the millisecond, by start and by day of making | stays at the exact moment and after, goes before | the same | the same | the same |
| Contacts, deals, conversations and messages, live ones beside old ones, an odd row in each table in turn, old and new | none | none | none | none |
| The sweep dropped 36 times, after 0.5 to 37 ms, then run whole | the odd row fails it | the same rows left as after one whole sweep, each gone row with one event, none twice | the same | the same |
| The clock set back 400 days, then on by a year | nothing more; what is due then | the same | the same | the same |
| **A person writes a row while the sweep is at work** | **deleted all the same** | **the same** | **the same** | **the same** |

**The last line is older than these branches.** The sweep asks once for all that is due and then deletes by id, without asking again. A row somebody made live in between goes too: in six rounds every such row went, none was kept. A contact somebody writes to again after two years, or a conversation a customer answers after its 180 days, is lost if it happens in that moment. On most nights that is a second or two. On the first night after a stopped sweep m2 measured about fifty seconds for 53,000 rows, so that is when it matters most. The repair: `remove` for the sweep deletes `WHERE id = ? AND created_at < cutoff AND (rule)`, in its own write. It need not hold this branch up.

## One too few

- Behind an odd row, dev leaves sound old rows of every type that comes after it. Both branches take them.
- **A rule that reads two tables** (contacts look at deals and their notes, conversations at messages): an odd row in the *other* table, younger than the cutoff, and nothing of that type goes, though the types after it do. It is named in the log. The page says an unreadable row "keeps nobody else back"; for these two rules it does. With the indexes a site has, such a row can't be written there: only `crm_business`, `crm_offer_reply` and `channels_thread` can hold one that is no JSON. So a word on the page is enough.
- A start with a zone of its own is compared as text: up to 11 hours early (`-11:00`), 3.5 late (`+03:30`), after two years. As before.

## The scenario itself

Two faults were planted, one at a time: unreadable rows make the sweep forget the rule (`a8bc042f6e1a`), and the age isn't asked (`e0eeff9ff879`). Both were seen.

**Not asked:** the kernel's own tables after the types (sign-in codes, sent texts, accounts), the engine's runs, the storage sweep, speed. m2's page has those. An old program after the new one was not run: neither branch adds a migration or changes what is stored.

## The third look: people at work while the sweep is

**`claude/retention-goes-on` 0b0183bd9 (14768780a the rows, 0b0183bd9 the files): yes.** Both were tried against f79e13a9f, the head before them.

| Scene | Before | Now |
|---|---|---|
| Eight people write 1,440 old rows (a contact, a booking moved, a message on an old conversation) while the sweep is at work; six rounds, every other one with an odd row in each table | **411 written in time and deleted all the same** | **none** (1,252 written and kept, 188 came too late and were cleanly gone) |
| Rows nobody wrote | all gone | all gone, none left behind, each with one event |
| 250 old uploads finished by two calls each while one sweep is at work | **229 told "ready" and the file gone** | **none wrong**: 231 whole, 19 gone and nobody told otherwise |
| The same with three sweeps at once | 216 wrong | none wrong |

Programs: rows `be273cb77cbc` and `a900f0d708b5`, files `4f453bf3a8c7` and `992257247047`.

**One thing got worse, and it is a line.** A row that turns unreadable *between* the question and its deletion now ends the whole sweep: the question asked again fails with SQLite's plain error, and that counts as the database's own. A site can hold such a conversation (`channels_thread`). What comes after it waits until the next day, when the row is left out by name as it should be. Before, the sweep went on, but deleted the odd row too, so that was no better. The repair: in the loop of `sweep`, an error that `is_the_rules` is one row left out. It loses nothing, so it needn't hold the branch up.

**By reading only:** two sweeps at once could still take a file from somebody. The second gives back what the first is just deleting (`TAKEN` doesn't know whose it is), a person finishes it in that moment, and the first deletes the bytes. I did not see it in 25 rounds. The server has one loop for it, so it takes two programs on one database.
