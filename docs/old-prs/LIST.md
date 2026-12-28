# The old pull requests: one list

**Final, 28 December, 07:49 Tehran.** 71 were open when the list began; every one has its verdict here. 4 are the founder's (#813 to #816). Compared with `train/v0.18.37` `a76d408cc` by a trial merge, not a build. Since then six are merged and eight closed: 57 of the 71 are open.

**Closed on 28 December at 07:37 Tehran (8):** #892, #917, #1003, #855, #893, #1368, #1408, #1402. All eight branches are still on the server (checked by 13 after the closing). **Finished with v0.18.37 (6):** #1407, #1409, #1410, #1411, #1416 and #1418 are merged, `dev` `302c6c80e`. **Can close now, the founder's word (1):** #1006.
**Later, each with its condition (5):** #797 and #1024 once their replacement is in `dev`; #819 once its table is copied to #826; #984 once #978's check is rescued without its table; #1001 once its two texts are written again with #972. Asked separately, one by one: #956, #801, #561, #1177.

**Closing means: the request is closed, the branch stays.** Source of each verdict: `docs/old-prs/{channels,files,home,shop,sign-in,documents,kernel,messages-and-looks}.md` on the areas' branches. *Checked by 13* means I looked in the code or the history, not only in that text.

## 1. Finished (6), closed (8), can close now (1), later (5), and #561 by itself

### Finished: merged with v0.18.37 (6)

Checked by 13: joining them changes no file.

| Number | In plain words | Lives on in | Loses if closed |
|---|---|---|---|
| #1407 | five library updates for the program | v0.18.37 | nothing |
| #1409 | six library updates for the dashboard | v0.18.37 | the newer Playwright, 1.66.1, held back on purpose, is on `claude/playwright-1-66-1` `b3e0ee1d`, so nothing is lost |
| #1410 | a test: a paid period lasts as long as was paid for | v0.18.37 | nothing |
| #1411 | a form in a preview sends nothing | v0.18.37 | nothing |
| #1416 | a buyer in Portugal can order | v0.18.37 | nothing |
| #1418 | the version itself | closes by its own merge | nothing |

### Replaced by something else (6)

| Number | In plain words | Reason | Lives on in | Loses if closed |
|---|---|---|---|---|
| #892 (closed) | a site's content is read back from its saved home | #1177 contains all of it (checked by 13) | #1177 | nothing |
| #1024 | sample data made by the old program | the there-and-back rehearsal makes it itself | `scripts/there-and-back` with money in the wallet, on `claude/old-prs-home`: **not in `dev` yet** | **one check:** a module switched off before the update is still off after it. there-and-back switches one off only after the update, and at the first start of the new program it lists changed tables without judging them (read by 13, not run). One check added there, and nothing is lost |
| #797 | a new setup link for a site's owner | the new branch does it without a database change | `claude/setup-link-for-dev`: **not in `dev` yet** | after a link is used no row says so; the new branch reads it from the password, the phone and the event log |
| #917 (closed) | sample home pages for five trades | all five have newer ones | the packs in `dev` | the older wording of those pages |
| #819 | plan for saving a site as text | `karb home export` is built | `dev`. **First** copy its table of eight missing things to #826 | nothing, once its table of what the export still lacks is copied to #826 |
| #1003 (closed) | one carrier for #933, #797, #956, #972, #978 and #895 | five of its pieces have a request of their own; it adds a database column that #797's successor avoids | #933, #956, #972, #978, `claude/setup-link-for-dev`. #895 is closed; its visibility change is already in the train (checked by 13) | nothing: every piece has its own branch. Only the hand-made joining of #797 with #933 and one test repair are its own (checked by 13) |

### Not now (5)

| Number | In plain words | Reason | Lives on in | Loses if closed |
|---|---|---|---|---|
| #855 (closed) | rules for foreign messengers | no messenger uses them; needed before any second chat messenger is switched on | its branch | 568 lines nobody uses, kept on the branch. Whoever switches on a second chat messenger must know this list, or messages fall over from one network to another |
| #893 (closed) | messages from foreign channels, told to the owner in Telegram | until the first foreign customer | its branch | about 3,500 lines (Telegram, Instagram, WhatsApp bridge), kept on the branch; they age and will need joining anew |
| #1368 (closed) | the Instagram sign-in renews itself | the same; a second Instagram adapter beside #893's | its branch | about 2,300 lines, kept on the branch; the same |
| #1408 (closed) | a newer PDF library | the library that reads the text does not accept it | nothing to keep; the weekly update offers it again | nothing |
| #1402 (closed) | trial: a lighter build for the tests | finished, the answer is no: slower (one run each) | the numbers, in `documents.md` | nothing, the numbers are written down |

### From the messages (3)

| Number | In plain words | Reason | Lives on in | Loses if closed |
|---|---|---|---|---|
| #1006 | outreach notes "stopped on purpose" instead of "failed" | it cannot happen: no outreach message can be stopped (checked by 13: nothing in the modules, the server or the engine asks for the check) | its branch | nothing today; it comes back the day outreach gets a check |
| #984 | clears old rows of a table for reminders | the table will not come | #978's check | nothing, **once** #978 is rescued without the table |
| #1001 | the page says "stopped", not "failed" | written again with #972, in Portuguese too | #972's new branch | the two texts, **until** they are written again |

### Asked by itself (1)

| Number | In plain words | Reason | Lives on in | Loses if closed |
|---|---|---|---|---|
| #561 | a guard for agents | in conflict, half overtaken by FD-63 (steward and a second opinion) | its branch | the split of the check into web and Rust, and one line about Svelte: both worth taking again, small and new |

## 2. Merge now (12)

Going into v0.18.39, joined by CI throughput: the eight documents (steward's worker 2), #1083 without #956 (export), #933 (provision-fixes), #1419. #956 waits for the founder's word.

| Number | In plain words | Before it goes in |
|---|---|---|
| #956 | a light picture is kept as uploaded | `core-change`; tested on `claude/old-prs-files`; the founder: one exception to "the original is never served" |
| #1083 | the document reader locks itself in | tested on `claude/old-prs-files`; two new libraries |
| #933 | at most two password checks at once | conflict in `auth.rs`; joined by provision-fixes |
| #1419 | the six numbers of a module that stands alone | two sentences by modular |
| #829, #1358, #1380 | documents: what a plan holds, facts on foreign providers, country profiles | each says "nothing here is built", no longer true: correct first |
| #830, #844 | seven sketches as data | say the score is of 22 December |
| #840, #912 | notes on layout and interface | mark what is built |
| #902 | the channel hub abroad | nothing |

#1082 (guide to the first month of charges): one commit is taken, ready 29th 12:00; the request then closes as replaced. It would be number 18 above.

### After one repair: #1413, which checks a change needs

Second run by 13, joined with `a76d408cc`: its own test passes. Of nine planted faults five turn it red. Four stay green: the lock file (another rule still answers "everything"), a build script, `include_str!`, and a dashboard change that no longer asks for the server's build and the site's browser test. The last is worth a case.
**A real fault, which its test does not have:** when a file is deleted, the tests that read it from another crate are not named. Deleting `field-codes.json` leaves out `field_messages`, which reads exactly that file; changing the file names it. Reason: it looks for readers of files that exist at HEAD only. Repair: look in the base too, one test case. Owner: contract-crate, behind the one door and the theme reader. Nothing calls the tool yet, and it says itself that it never replaces the whole check.

## 3. Rewrite on the pattern (4)

| Number | In plain words | Why |
|---|---|---|
| #801 | send the setup link again from the demo page | 15 of 17 files conflict; stores a new state the old program does not know: **the founder is asked first** |
| #883 | the sales desk's stage filter as the kit's own control | conflict; second opinion through session 5 |
| #986 | a footer with address, hours, groups of links | as a settings group of the server; the founder chooses by picture first. The most useful look for an ordinary business |
| #924, its second half | a switch that hides the blog's dates and summaries | as written, an older program could no longer read the site's name and logo; as a settings group of the server it can. Its three small repairs are rescued, see below |

## 4. Waits (20)

| Number | In plain words | Waits for |
|---|---|---|
| #1009 with #1002 | payment for a module's own record | "claim on a resource" and "change of shape" |
| #828 with #791, #851 | the envelope, and the two decisions said to belong to it | "who" and "change of shape" (it adds three tables). #851: both rows were true as said on 22 December and are overtaken since; it becomes a candidate for closing only if the founder says so |
| #846 | visitors, staff, organisation | the primitive "who" |
| #842 | automation | the primitive "command", then the founder |
| #1330 | address, phone and hours kept in one place | "change of shape" (it moves stored data) |
| #774 | enquiries from abroad | first foreign customer; new module or `leads` |
| #1177 | a new site built from its saved home | the founder's word |
| #1293 with #841 | the writer: ask for a draft of a post | the founder; advice: after the first customer |
| #1296 | a screen for who is told of new requests | the founder; advice: later |
| #785, #786, #789, #793, #794 | plans for the assistant | nobody asks now; put in marked "proposal" or left open |
| #1020 | a home on GitHub | the choice about the Cell (#813 to #816) |
| #1412 | outreach to dental clinics | the founder's own |

The primitives named here for #846, #842 and #1330 are my reading, not the area's word; F may place them elsewhere.

## 5. Rescued, after work (8)

| Number | In plain words | What is taken |
|---|---|---|
| #972 with #987 | a module may stop its own message right before it goes | all, joined by hand; F reads the names first |
| #978 | a reminder is checked before it goes, so a cancelled booking gets none | the check, without its table |
| #1007 | a box takes a shadow | all, after a join; if chosen by picture |
| #1013 | a small label or number on a card | all, after a join; if chosen by picture |
| #876 | a site always light or always dark | the tolerant read at once; the mode as a settings group, if chosen |
| #950 | a line joins the blocks of a row | the line alone; if chosen |
| #1008 | a heading in the site's blend | the heading, not the swatches; if chosen |

**Three small repairs from #924 are worth doing before the looks.** v0.18.37 shows the blog's dates to every visitor, and two of the three are faults a visitor can see today (read in `dev` by 13, not run):

- **The day before.** The dashboard stores a post's time in UTC and fills in the present hour (`datetime.ts`, `DateTime.svelte`); the page takes the first ten characters (`render.rs`, `day_in` and `jalali_filter`). A post dated between midnight and 03:30 in Tehran shows the day before.
- **A lost first line.** `themes/default/post.html` drops the whole first line when it only contains the summary mark; the list looks at its beginning.
- A post without a date, brought in by a pack, gets the day of the import. No pack of ours has such a post.

They store nothing new.

Sum: 21 + 12 + 1 (#1413) + 1 (#1082) + 4 + 20 + 8 + 4 (#813 to #816) = 71.
