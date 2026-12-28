# What waits for the owner: the hook on one page

For F, before the founder is asked. All in `crates/core/src/owner_work.rs`; `core::sdk` exports the five names.

**Two questions, two doors.** `m.waiting(|db| Waits::counts(MyWork { db }))` is what waits for a person: the inbox's decisions (`Waits::decisions`) and these counts, kept apart. `m.readiness(|db| MyWork { db })` is what the module still lacks, which decides whether its public pages open; nobody is waiting. The registry keeps both (`waiting_counts()`, `readiness()`), asked whether the module is on or not.

**The types.**
- `trait WaitingCounts { async fn counts(&self, day) -> Vec<WaitingCount> }`. Reads only.
- `struct WaitingCount { count, late, oldest, noun, short, late_word, optional, href, read }`: one line of the owner's morning brief. Numbers, and keys of the module's own words (`ModuleBuilder::wording`). No visitor's name or text can reach the brief, which leaves the site by SMS or Bale.
- `trait Readiness { async fn missing(&self) -> Missing }`, `enum Missing { Nothing, Step(path), NotOnPanel(key) }`. `Step` names the dashboard screen; `NotOnPanel` names the module's sentence, and a sale is refused with it.

**Checked.** A `read` right that no command asks for and that reads no declared record stops the server's start and names the module (the server asks after its last command is registered, each module once; a count that cannot be read only warns). That the dashboard has every `href` and `Step` screen is a server test (`waiting_hrefs.rs`), since the kernel cannot know the dashboard.

**One real use: work** (`crates/modules/work/src/owner.rs`). Open tasks due today and late ones are counted in one read of the module's own table and returned as one `WaitingCount { count, late, noun: "work.owner.today", short: "work.owner.tasks", late_word: "work.owner.late", optional: true, href: "admin/e/work_task", read: "work_task:read" }`. The module registers `owner::WORDS` beside it (fa, en). The brief (`server/src/brief.rs`, `Line::of`) writes `۳ کار امروز، ۲ عقب‌افتاده` and shows the line only to someone holding `work_task:read`. One more use, `licenses`, answers `Missing::NotOnPanel("licenses.not_loaded")` until its list is loaded, so the licences can't be sold before they can be filled.

**What the server no longer does.** It names no module to build the brief or the setup list, and keeps no module's sentence. Five modules use the hook: leads, shop, work, booking, licenses (and journeys).

**What it costs.** Five sdk names and two ways to register.

## One door with the inbox? (F's question)

**What each carries today.** `InboxSource` (`core/src/inbox_item.rs`, one user: crm's drafts) lists *decisions* one by one: a summary a person reads, approve and reject calls, filtered by who asks, and a bare `count()`. `OwnerWork` gives *counts of work that needs no decision*: per day, late ones, the module's word keys, the right needed to see the line, and, apart from that, `first_missing`, which is not waiting work at all.

**Could a module say both through one of them?** Through `InboxSource`: no, not without growing it. `count()` has no day, no "late", no words and no right, so the brief could say "3" but not "3 tasks today, 2 late" to the right person. Through `OwnerWork`: only by adding items with calls to it.

**What would be lost by one type.** The brief leaves the site by SMS and Bale. `Waiting` can hold only numbers and `&'static str` keys, so no visitor's name or text can reach an SMS, by construction. An inbox item holds a free summary (a draft's recipient, a customer's words). One type for both would make that a rule someone must remember, not a shape the compiler keeps.

**What is cheap to join now, before a seventh module.** The door, not the types. One builder method could register both: `m.waiting(|db| ...)` returning `{ decisions: Option<InboxSource>, counts: Option<OwnerWork> }`. That makes 17 → 16 ways to register again, and the 7 call sites (crm once, six modules once) change in one commit. `first_missing` (`Setup`) should leave this door for F's "what a program declares": it says what a module lacks before it opens, not what waits for a person.

**Advice.** One door, two answer types; `Setup` declared separately. Cheapest now. After more modules use either, each joins its own way.

**Built** (F's reading, 28 December): `ModuleBuilder::waiting` and `Waits` replace `inbox_with` and `owner_work`, and what a module lacks left that door for `ModuleBuilder::readiness`: 17 ways to register, `Waits` and `Readiness` one sdk name each more. The sections above on one door were written before the split, with the names of then.

## Where the contract stands, and the sentence for the founder

F's ruling (28 December), for later cases too: the contract stays in the kernel, the consumer leaves. The contract is the types and traits a module implements and the list they are registered in (`core/owner_work.rs`, `core/inbox_item.rs`, part 9 of the kernel). Whatever gathers, sorts, counts and shows them is the consumer and leaves with "Notices and inbox". A query, a sort or a word in those two files would make it consumer.

Asked together with the door, `KERNEL.md` untouched until the yes: part 9 is "what a module declares about itself: what it can do, what waits, what it lacks".

## Two things checked (28 December)

**`inbox_item` is a public module of the core** (the server takes the contract types from it); no name of `core::sdk` changes. A module may not reach it past the SDK: with `use karb_core::inbox_item::InboxSource;` planted in `modules/leads`, `scripts/boundary-check` is red (`sdk_boundary` names the line); on the clean tree all seven checks are green.

## Every guarded number, against v0.18.44

| Number | Before | With the door | What it is |
|---|---|---|---|
| `SDK_NAMES` | 93 | 98 | `Waits`, `WaitingCount`, `WaitingCounts`, `Readiness`, `Missing` |
| `WAYS_TO_REGISTER` | 16 | 17 | `ModuleBuilder::readiness` |
| Kernel lines in the claims | – | +293 | `owner-work-hook.txt` 264, `booking-own-words.txt` 24, `module-words-listed.txt` 5 |
| `LINES_IN_A_CIRCLE` | 17,942 | 17,989 | +47, all in `module.rs` (below) |
| `MODULE_RAW_QUERIES` | 375 | 378 | moved, not new: server and modules together 545 before and after |
| `MODULE_SQLITE_ONLY_QUERIES` | 493 | 497 | moved, not new: together 595 before and after |
| `MODULE_SQLITE_TYPES` | 304 | 306 | moved: together 459 → 451 |
| `SERVER_TO_MODULE_LINES` | 142 | 127 | the server names modules less |
| `LANGUAGE_LINES_OUTSIDE_THE_KERNEL` | 69 | 68 | |
| `CLOSED_LANGUAGE_LINES` | 45 | 42 | |
| Map, "Stays: kernel" lines | 21,373 | 21,666 | `owner_work.rs` 195, `inbox_item.rs` 43 (from "Notices and inbox"), `module.rs` 47, `command.rs` 6, `lib.rs` 1, `sdk.rs` 1 |
| Map, doors of every row | | no rise | "Agent and brief" 110 → 109 |

The "together" counts are the guard's patterns over the source of `crates/server` and `crates/modules/*`, comment lines left out; none of the moved reads had a twin already in its module.

**The circle's 47 lines** are the two builder methods, the fields they fill, the loop that reads them and the three methods of the registry that hand the answers out. They stay in `module.rs` because they are methods of its types: in another file they would import `module` while `module` imports them. The list itself, its once-only rule, the start check and the rights filter stand in `owner_work.rs`, outside the circle.

F's ruling: the start check is contract. A consumer is what gathers, sorts or words something for an owner or a visitor; a check that refuses a wrong registration at start is not one. It reads what each module declares (`WaitingCounts::rights`) and counts nothing; a line that names a right its module did not declare is left out alone, with an error in the log that names the module.
