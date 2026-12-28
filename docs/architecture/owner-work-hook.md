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

**The kernel's row rises by 241 lines** against v0.18.44:

| File | Lines | What |
|---|---|---|
| `core/owner_work.rs` | 100 | contract: types and traits |
| `core/inbox_item.rs` | 43 | contract: types and trait, moved from "Notices and inbox" |
| `core/module.rs` | 90 | 36 registration (builder methods, fields, collecting), 14 the two lists handed out, 40 the start check |
| `core/command.rs` | 6 | the start check's `asks()` |
| `core/lib.rs`, `core/sdk.rs` | 2 | one line each |

F's ruling: the start check is contract too. A consumer is what gathers, sorts or words something for an owner or a visitor; a check that refuses a wrong registration at start is not one.
