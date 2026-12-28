# The old pull requests: one list

**Draft, 28 December, 07:45 Tehran. Final at 18:00.** 71 are open. 48 have a written verdict from their area, 2 are read here (#1003, #1418), 17 wait for their area, 4 are the founder's (#813 to #816). Compared with `train/v0.18.37` `a76d408cc` by a trial merge, not a build. Nothing is closed.

**The one question for the founder:** close these 17, every branch stays? #1407, #1409, #1410, #1411, #1416 and #1418 when v0.18.37 is merged; #797 and #1024 only after their replacement is in `dev`; #819 after its table is copied to #826. Asked separately, one by one: #956, #801, #561, #1177.

**Closing means: the request is closed, the branch stays.** Source of each verdict: `docs/old-prs/{channels,files,home,shop,sign-in,documents}.md` on the areas' branches. *Checked by 13* means I looked in the code or the history, not only in that text.

## 1. Candidates for closing (17)

### Already in v0.18.37: close when it is merged (6)

Checked by 13: joining them changes no file.

| Number | In plain words | Lives on in | Loses if closed |
|---|---|---|---|
| #1407 | five library updates for the program | v0.18.37 | nothing |
| #1409 | six library updates for the dashboard | v0.18.37 | the newer Playwright, 1.66.1, held back on purpose. `shop.md` says it moves on `claude/playwright-1-66-1`; that branch is not on the server |
| #1410 | a test: a paid period lasts as long as was paid for | v0.18.37 | nothing |
| #1411 | a form in a preview sends nothing | v0.18.37 | nothing |
| #1416 | a buyer in Portugal can order | v0.18.37 | nothing |
| #1418 | the version itself | closes by its own merge | nothing |

### Replaced by something else (6)

| Number | In plain words | Reason | Lives on in | Loses if closed |
|---|---|---|---|---|
| #892 | a site's content is read back from its saved home | #1177 contains all of it (checked by 13) | #1177 | nothing |
| #1024 | sample data made by the old program | the there-and-back rehearsal makes it itself | `scripts/there-and-back` with money in the wallet, on `claude/old-prs-home`: **not in `dev` yet** | **one check:** a module switched off before the update is still off after it. there-and-back switches one off only after the update, and at the first start of the new program it lists changed tables without judging them (read by 13, not run). One check added there, and nothing is lost |
| #797 | a new setup link for a site's owner | the new branch does it without a database change | `claude/setup-link-for-dev`: **not in `dev` yet** | after a link is used no row says so; the new branch reads it from the password, the phone and the event log |
| #917 | sample home pages for five trades | all five have newer ones | the packs in `dev` | the older wording of those pages |
| #819 | plan for saving a site as text | `karb home export` is built | `dev`. **First** copy its table of eight missing things to #826 | nothing, once its table of what the export still lacks is copied to #826 |
| #1003 | one carrier for #933, #797, #956, #972, #978 and #895 | five of its pieces have a request of their own; it adds a database column that #797's successor avoids | #933, #956, #972, #978, `claude/setup-link-for-dev`. #895 is closed; its visibility change is already in the train (checked by 13) | nothing: every piece has its own branch. Only the hand-made joining of #797 with #933 and one test repair are its own (checked by 13) |

### Not now (5)

| Number | In plain words | Reason | Lives on in | Loses if closed |
|---|---|---|---|---|
| #855 | rules for foreign messengers | no messenger uses them; needed before any second chat messenger is switched on | its branch | 568 lines nobody uses, kept on the branch. Whoever switches on a second chat messenger must know this list, or messages fall over from one network to another |
| #893 | messages from foreign channels, told to the owner in Telegram | until the first foreign customer | its branch | about 3,500 lines (Telegram, Instagram, WhatsApp bridge), kept on the branch; they age and will need joining anew |
| #1368 | the Instagram sign-in renews itself | the same; a second Instagram adapter beside #893's | its branch | about 2,300 lines, kept on the branch; the same |
| #1408 | a newer PDF library | the library that reads the text does not accept it | nothing to keep; the weekly update offers it again | nothing |
| #1402 | trial: a lighter build for the tests | finished, the answer is no: slower (one run each) | the numbers, in `documents.md` | nothing, the numbers are written down |

## 2. Merge now (12)

| Number | In plain words | Before it goes in |
|---|---|---|
| #956 | a light picture is kept as uploaded | `core-change`; tested on `claude/old-prs-files`; the founder: one exception to "the original is never served" |
| #1083 | the document reader locks itself in | tested on `claude/old-prs-files`; two new libraries |
| #933 | at most two password checks at once | conflict in `auth.rs`; joined by provision-fixes |
| #1413 | which checks a change needs | nothing calls it yet |
| #829, #1358, #1380 | documents: what a plan holds, facts on foreign providers, country profiles | each says "nothing here is built", no longer true: correct first |
| #830, #844 | seven sketches as data | say the score is of 22 December |
| #840, #912 | notes on layout and interface | mark what is built |
| #902 | the channel hub abroad | nothing |

#1082 (guide to the first month of charges): one commit is taken, ready 29th 12:00; the request then closes as replaced. It would be number 18 above.

## 3. Rewrite on the pattern (2)

| Number | In plain words | Why |
|---|---|---|
| #801 | send the setup link again from the demo page | 15 of 17 files conflict; stores a new state the old program does not know: **the founder is asked first** |
| #561 | a guard for agents | half overtaken by FD-63; if still wanted, small and new: **the founder is asked first** |

## 4. Waits (20)

| Number | In plain words | Waits for |
|---|---|---|
| #1009 with #1002 | payment for a module's own record | session 3's verdict, F |
| #828 with #791, #851 | the envelope, and the two decisions said to belong to it | session 3's verdict; the founder: were FD-61 and FD-62 said? |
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

## 5. No verdict yet (15 here, and #828 and #1009 above)

| Area | Owner | Numbers |
|---|---|---|
| messages and reminders | ent-org | #972 #978 #984 #987 #1001 #1006. #978 is contained in #984, and #972 in all of #978, #984 and #987 |
| looks and blocks | ent-org | #876 #883 #950 #986 #1007 #1008 #1013 |
| kernel | session 3 | #1419 (and #828, #1009, #851 above) |
| the half of #924 | ent-org | its first commit is in v0.18.37, **the second is not**: a setting that hides dates and summaries, off on existing sites, and "no invented date" for an undated sample post. In v0.18.37 every blog shows them and nothing turns it off. All sample posts in our packs have a date, so none is invented there |

Sum: 17 + 12 + 1 (#1082) + 2 + 20 + 15 + 4 (#813 to #816) = 71.
