# A "no" that can't be read: a second look

By m2, not the author. Looked at: `claude/crm-unreadable-no` b738fcea8.

**It makes nothing worse, and what it says of no JSON, `null`, a list and a text holds everywhere I tried. But the promise "nobody is written to who might have said no" does not hold yet: six ways past it, below.** All six are older than this branch (tried on its base, f91384ffb, too). No command of ours writes such a row; it takes a hand in the database, another program or an old version.

## Past it

A client waits for a confirmed notice at a number; one more row is put in, and then the job runs. In each the message went out.

| | The row | Why |
|---|---|---|
| 1 | a contact with a plain "no" and that number, whose business is missing or `null` | a "no" is kept by its business; without one it closes nothing, its number neither |
| 2 | a contact **of a business that said no**, with no "no" of its own, whose number stands there twice, the client's last | the closed list takes the first. "Twice" is only looked at in a row that says "no" itself |
| 3 | the same with the business twice, the closed one last | the same |
| 4 | `false`, and a second time the "no" with a letter of its name written as `\u0074` | the look for "twice" goes by the letters |
| 5 | a client's contact that says of offers first "no", then "yes" | the notice takes the last, and an offer goes; the channels take the first. Consent said twice is no plain yes |
| 6 | a business that says "no" first and then `false`: it holds everybody, and then **a job or a module writes it** | to the kernel it is a record, so anybody may write over it; then it says `false` once, the hold ends and the message goes. The page says a program is refused |

For 2, 3 and 5 it would do to hold on any of the four names said twice, whatever the row says besides: a sound site has none. 6 needs the same question where a program writes.

## Less than that

- **A client whose row SQL can read and Rust can't** (half a letter, `\ud800`; a number like `1e999`; 200 lists in one another): nobody gets a message, but every round of the job ends with an error, for everybody. The inbox says nothing and the notice page shows nothing held (with the half letter it fails too). So the owner is not told.
- **A row of bytes** in place of text: right for sending, but it can't be deleted ("mismatched types"). The way out is shut.
- A number of three or four digits before the real one, in one field, is taken for an area code, and the real one isn't closed: `0935, 0912…`. Older, in `number_keys`.
- In `core/src/entity/mod.rs` the comment of `Checked` stands above `Unreadable` now.

## Held

| Tried | What happened |
|---|---|
| 23 rows by three ways out (the notice's job, an SMS, a Bale message) | 16 right, 7 not: 1 (twice), 2, 3, 4, the short number, and one whose "no" stands after the end of the text, which I wouldn't count |
| Eight people write over the same row at once | one goes, seven are told of the newer version; then four rounds of the job at once: each message once |
| A job, the system, a visitor, an agent write over a row that is no JSON | refused, or waits for a person; the row stays as it was |
| An import by a person of a business whose row is broken | fails, nothing changes |
| A reminder card for a request, a booking and an offer (the new part in `server/proactive.rs`) | none is filed while a row is broken; after the repair it is filed at the next round. A card from before: a press is refused with `unreadable_no` and isn't used up, a press after the repair sends |
| The two indexes on 5,000 businesses and 5,000 contacts (the same SQL in a script) | built in 23 ms, 50,000 in 229 ms; empty on a sound site; a row broken, made `null`, repaired or deleted by another program afterwards is in or out of it at once |
| The start's own repair on an old site with a broken business, run before the indexes | goes through |
| Five places made to forget the question, one at a time (on 996b5a818, the head before) | each red |

Not tried by me: v0.18.58 on the same file (the author did), the browser, `record.owner_unknown` beyond reading it.

The two programs are beside this page, in `second-look/`; copied into `crates/modules/crm/tests/` they run.
