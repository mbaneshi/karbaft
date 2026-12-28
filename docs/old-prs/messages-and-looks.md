# Old pull requests: messages and looks

**Heads, reachable from this branch (2026-12-28):**

- Corrected documents, #829 (feature gate) and #902 (channel hub): `1071958a840544f651809cd48edc98f826583881`
- Blog repairs from #924 (blog dates), on dev 302c6c80e, for v0.18.39: `243ff57a4488be3968d1cff9ebe4030b0af84bd1`. Also pushed as `claude/twins-texts`, a name the user gave. No golden file changed. The code is only in `600743c831f20352ead0522685fd4dd4f03241b9` (tests) and that commit (repair): this branch holds their history, not their files, so do not build from it. Before and after, from two running servers with invented posts: `blog-days.png`.
- Reminder withdrawal: no head. It does not hold when the server itself is off past midnight; see `reminder-withdraw.md`.

By steward worker 2, 2026-12-28, for session 5. Compared with `train/v0.18.37` `a76d408cc`: code read, each head merged on trial. **Nothing was built or run, and nothing was closed, merged or commented.** All thirteen are open drafts and all thirteen conflict.

**Sum:** close 3 (#984, #1001, #1006) · rescue a part 4 (#978, #876, #950, #1008) · rescue as it is, after a join 4 (#972 with #987 inside it, #1007, #1013) · rewrite 2 (#986, and #924's setting; its three small repairs are rescued).

The six looks also wait for the founder's choice by picture; the verdict says what to do **if the look is chosen**. If it is not, close it.

## Messages and reminders

One chain: #972 is the base, #978, #987, #1001 and #1006 each stand on it, and #984 stands on #978. The conflicts of #972 are therefore in all six; the column names only what each adds.

| Pull request | In the code already? | Conflicts | New key, migration, lasting name | Verdict | Lost if closed |
|---|---|---|---|---|---|
| **#972** a module has the last word on its queued message right before it is sent: send, later, or stop with a reason | No. The queue asks nobody: `crates/core/src/outbox.rs:79` (`run_due`) | 7 files. The heavy one is `outbox.rs` (7 places): the train has since added delivery reports there | No migration. **Not quite "stores nothing":** the message id gets the module's name in front (`appointments:…`), and a stop is the text `stopped: ` in `last_error`. New sdk names: `Delivery`, `DeliveryCheck`, `enqueue_checked`; a new way to register, `delivery_check_with` | **Rescue as it is**, joined by hand, with #987 inside it. `F` reads the names first | The only way to stop a message that is no longer true. See "Why it matters" |
| **#987** the server refuses to start if a module declares two such checks | No, there is no check to count | None of its own | Nothing | **Rescue as it is, inside #972** (three lines and a test) | A second check would be ignored in silence |
| **#978** the day-before reminder is checked before it goes: booking still stands, still the day before | No. It is checked when queued (`crates/modules/appointments/src/due.rs:209`), not when sent | 4 more files, all in booking | A new table, `appointments_queued`, made at start, no migration file | **Rescue a part:** the check, **without the table**. The booking now keeps its message's id (`due.rs:246`, `messages.rs:238`), and a move makes a new booking and cancels the old one (`staff.rs:371`), so status and day are enough | The repair itself: reminders for cancelled or moved bookings, and "tomorrow" sent on the day itself |
| **#984** clears that table after 30 days | No, the table does not exist | As #978 | Nothing beyond the table | **Close.** Without the table there is nothing to clear. If the table stays after all, this goes with it | Nothing |
| **#1001** the page of failed messages says "stopped", not "failed", when it holds only stops | No, there are no stops | 2 more files, both wording | Nothing stored; two texts, without Portuguese | **Close, and write the two texts again with #972** (they need Portuguese now) | A title that speaks of failure where nothing failed |
| **#1006** outreach notes "stopped on purpose" instead of "failed" | No | None of its own | One more sdk name, `STOPPED` | **Close.** It cannot happen: only a message queued with `enqueue_checked` can be stopped, and no outreach message is, on this branch or in the train | Nothing today. It comes back the day outreach gets a check |

**Why it matters.** A reminder can wait long after it was queued. If the SMS service is down it is tried again for about seven hours (`outbox.rs:37`), so one queued at 18:00 can go out after midnight and say "tomorrow" on the day itself. If the service refuses the site's key, it waits without an end (`outbox.rs:148`). A booking cancelled meanwhile still gets its reminder.

**Smallest whole piece:** #972 + #987 + the check of #978 + the two texts of #1001. One branch, one reading by `F`.

One detail for whoever builds it: the check gets the message's id and must find the booking by `reminder.outbox_id`. That is a search through the bookings unless it gets an index.

## Looks

A new style key or value is a stored shape: by `docs/architecture/STORED_SHAPES.md` one release reads it and only the next one writes it. All four style pieces (#950, #1007, #1008, #1013) must pass the switch that `span` and `stay` use (`crates/core/src/stored_shapes.rs:22`); none of them does yet.

| Pull request | In the code already? | Conflicts | New key, migration, lasting name | Verdict if chosen | Lost if closed |
|---|---|---|---|---|---|
| **#876** a site may be always light or always dark | No. The visitor's choice always counts (`themes/default/base.html:7`, `:314`) | 7 files, one of them a picture | New key `theme.mode`. A version without it **cannot read the theme at all** and shows default colours | **Rescue a part.** (1) The tolerant read: already taken out as `local/theme-tolerant-read`, joins the train cleanly, stores nothing, worth having without the look. (2) The mode, written as a settings group of the server, like the header that stays (`crates/server/src/header_ui.rs:14`): no kernel line, and an older version just ignores it. Start from `claude/theme-mode-on-dev`, which has one repair more | An owner whose logo or photos suit one mode only cannot say so |
| **#950** a line, plain or dashed, joins the blocks of a row or grid | No | 10 files; `node.rs` 6 places | Style keys `connector` **and `sequence`** | **Rescue a part: the connector alone**, as a standing line. `sequence` comes from #897 (opening sequence), closed without a merge, and the drawing-on-scroll needs it | Steps that visibly belong together. The block `steps` (`crates/modules/blocks/src/layout.rs:254`) covers numbered steps already |
| **#986** a footer with address, hours, groups of links and social pages | No. Two layouts, one flat row of links (`themes/default/blocks/footer.html`) | 3 files, light | New settings group `footer`; an older version ignores it. +259 kernel lines | **Rewrite** as a settings group of the server. First step: such a group can say which of its texts are translated; today the kernel names them by hand (`crates/core/src/translation.rs:97`). Take the template, the tests and the three repairs on `feat/ui-footer-groups-fixes` | The most useful of the six for an ordinary business: address, phone and hours on every page |
| **#1007** a box takes a shadow; three more pointer effects | No. Shadows come only from a look (`themes/default/looks.html`) | 5 files, the lightest of the style pieces | Style key `shadow`; values `grow`, `underline`, `bar` of `hover` | **Rescue as it is**, after a join and the read-first switch. +12 kernel lines, and it brings its own way back | A card cannot be lifted off the page unless the whole site changes its look |
| **#1008** a heading filled with the site's blend; and a block of colour swatches | No | 11 files | Style key `text_fill`; block type `palettes` | **Rescue a part: the heading.** The swatches are a second, separate thing (a visitor repaints the page for themselves); take them only if the founder asks. Checked in Chrome only | A strong heading in the site's colours. It stays plain where it would not be readable |
| **#1013** a small label, a number in a circle, or a sticker | No | 11 files | Block type `badge`; `surface` allowed on a leaf | **Rescue as it is**, after a join. Its own list names tests that were not run, and one failure in `karb-agent` nobody has looked at | "Free", "new", a number on a card: today only as a line of text (`paragraph`, variant `marker`) |

My order, by use for a small business against cost: #986, #1007, #1013, #876, the heading of #1008, #950.

## The second half of #924 (dates and summaries in the blog)

The first half is in the train (`007cc168`): `themes/default/blog.html:6`, `themes/default/post.html:8`. The second commit holds four things:

| Piece | In the code already? | Verdict |
|---|---|---|
| A setting that hides dates and summaries, `site.blog_details` | No, they always show | **Rewrite.** As written it adds a key to the group `site`, which refuses unknown keys (`crates/core/src/settings/site.rs:10`): an older version could then not read the site's name, tagline and logo either. A settings group of the server avoids that and takes no kernel line. Without the setting, an owner who wants no dates has no way to say so |
| The day is the site's own day | No. The first ten characters of the UTC time are used (`crates/server/src/render.rs:280`, `:313`) | **Rescue.** A date stored in UTC (an import stores it so) between midnight and 03:30 Tehran time shows the day before |
| Only a first line that **begins** with the excerpt mark is left out of the article | No. A first line that merely contains it is dropped whole (`themes/default/post.html:7`), while the list looks at the beginning (`crates/server/src/posts_source.rs:68`) | **Rescue.** Small |
| A post without a date stays undated when a pack brings it in | No, it gets the day of the import (`crates/server/src/pack.rs:1690`) | **Rescue**, after a look at what sorts by date |

Conflicts: 6 files, mostly with its own first half, so writing the three small repairs anew is quicker than a merge. They store nothing new. **Verdict: rescue the three repairs, rewrite the setting.**
