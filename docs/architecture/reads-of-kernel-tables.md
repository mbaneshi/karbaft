# Ten reads of the kernel's own tables, in the modules

31 December 2026, on `train/b2` (`d9f7a3ec9`). G counted them (`claude/g-answers`, `a2083f4ac`); all ten were read in the code and found again by search. A module may read its
own tables with SQL; these go to tables of the kernel, so each needs a door. **Two have one that gives the same answer. Eight do not.**

| # | Where | Table, and what for | Door today | State |
|---|---|---|---|---|
| 1 | `appointments/block.rs`, `base_lang` | `settings`: the site's language, when a page's query names none | `sdk::base_lang_in` | **moved** |
| 2 | `channels/send.rs`, `crm_on` | `site_modules`: is the crm on | a named read: nobody to ask is `None` | **moved**, on `claude/channels-asks`, where the ask is |
| 3 | `crm/notice.rs`, `crm.notice.result` | `outbox`: waiting, sent or failed, for each recipient | `outbox::progress`, nearly (A) | waits |
| 4 | `crm/outreach.rs`, `settled` | `outbox`: which drafts were sent or failed | the same (A) | waits |
| 5 | `content/lib.rs`, `stored_posts` | `site_post`: a post's text, version, is it published | none (B) | waits |
| 6 | `content/plan.rs`, `items` | `site_post`: the same, for a week's plan | none (B) | waits |
| 7 | `content/lib.rs`, `RecordSite` | `event_log`: what a post was before and after one change | none (C) | waits |
| 8 | `fleet/lib.rs`, `on_updated` | `event_log`: what the request was before this change | none (C) | waits |
| 9 | `channels/send.rs`, `author` | `proposal`: which approved proposal this run carries out | none; `read.proposed` tells what still waits (D) | waits |
| 10 | `fleet/demo.rs`, `provision_zone` | `settings`: the zone of our own demo sites | none; the group is the server's (E) | waits |

## In three lines, for the closed list

- **Moved, 2:** the language over `base_lang_in` (this branch), "is the crm on" over the named read (`claude/channels-asks`).
- **No door, 8:** `outbox` 2, `site_post` 2, `event_log` 2, `proposal` 1, `settings` 1.
- **New doors for them: five, A to E below.** None is begun.

## Is this r1's door 11?

Door 11 (`docs/handover/kernel-closing-list-2.md` on `claude/row-kernel-list`) is `read.ask("kernel.outbox", ..)`: the kernel answers named reads about its
own tables. It fits what the shell asks there, counts and yes/no. **Of these eight it fits none well:**

| Rows | Why not door 11 |
|---|---|
| 3, 4 `outbox` | They ask about a list of ids; a named read is narrowed by plain values, so it would be one ask for each message. Row 4 asks again inside its write, and a write cannot ask (`Tx::ask` is not there). `outbox::progress` takes a list and a write already: door A |
| 5, 6 `site_post` | A named read, yes, but of the module `site`, not of the kernel: door B |
| 7, 8 `event_log` | They need the values before and after, which may be about a person. A read of the log for any module that asks would let them out; the hook and the subscription know them already: door C |
| 9 `proposal` | Asked inside a write, about the run itself: door D |
| 10 `settings` | The module's own settings, no other's: door E |

## What is missing, the smallest first

Each is a kernel line, so each is F's to say. Nothing of it is begun.

**A. `Progress` says whether a provider took the message** (3 and 4; a few lines). `Stage::Unknown` stands for two things: a provider took it and never
reported, and no provider answered, so it was given up on. The crm counts the first as sent and the second as failed. Moved to `progress` as it is, one
of the two would change: a draft that failed would be marked sent, or one that was sent marked failed and written to again.

**B. The site's posts as a named read of the kernel's `site` module** (5 and 6). It is a module like the others, so `named_read` works for it without a
new mechanism: id, version, published, title, body. F refused a named read with the kernel as owner for `proposal`; whether that holds for `site` too is
the question. The alternative is that posts become a module's.

**C. A hook that knows the values before** (8), as `RecordHook::before`: the kernel has them in hand when it calls the hook, so nothing is read again. 7 is
another question, asked later and of another module's record: its best answer is that the subscription hands over the change it tells of.

**D. The proposal a run carries out** (9): `Ctx` knows only the effect key. For most the id is in the key itself (`proposal:<id>`); the read is for the engine's own keys.

**E. A module's own settings** (10): `read.settings::<G>()` of `docs/leaves/module-settings.md`, once the group `control_room` is `fleet`'s.
