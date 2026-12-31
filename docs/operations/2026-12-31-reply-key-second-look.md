# The reply's key follows its data: a second look

By m2, not the author. What was looked at: `claude/crm-reply-key` 8298be7e7, as it stands in `claude/batch-9` f91384ffb. **Yes.** Nothing to change.

| Tried | What happened |
|---|---|
| 22 rows of an earlier version, 17 of them odd: no JSON, an empty text, `null`, a list, a number, bytes; without a number, or with one that is null, a list, an object, a fraction; a page that is a number or a list | the start goes through; the five whose data names the offer get their key, also where the offer is gone; the 17 stay as they were |
| The server built up twice at once on one database (in one program, not two), with 20,000 replies to put right | both starts go through, no key is wrong after |
| Four starts at once, 25 times each, while 40 offers are pressed three times each | 120 of 120 presses go through, each offer counts three, 3,000 old keys are put right once, no start fails, and a reader beside them (1,280 looks) never sees a key that doesn't follow its data |
| The start broken off at one row by an error of the database | no row is changed; the next start does all |
| The same statement on a table of 600,000 rows, its program killed after 50 to 700 ms (a script with the same SQL, not the server) | no row is changed, the file is sound, the next start does all |
| How long, release build | 5,000 replies: 9 ms the first time, 5 ms at every later start; 50,000: 116 and 56 ms. There is one reply for each offer, so a real site has far fewer |

An odd row keeps its old key for good, because nothing in it says what the key should be. No command writes such a row; whoever finds one deletes it.

The crm's tests whole and the server's `offer` passed on f91384ffb. My tests of this look aren't kept: the author's hold the same rules.
