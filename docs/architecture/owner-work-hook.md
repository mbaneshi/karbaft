# What waits for the owner: the hook on one page

For F, before the founder is asked. All in `crates/core/src/owner_work.rs`; `core::sdk` exports the three types.

**The builder method.** `ModuleBuilder::waiting(|db| Waits::counts(MyWork { db }))`: since F's reading, one door for what waits for a person, the inbox's decisions (`Waits::decisions`) and these counts (`Waits::counts`), the two answer types kept apart. The registry keeps the counts (`ModuleRegistry::owner_work()`), asked whether the module is on or not.

**The three types.**
- `trait OwnerWork { async fn waiting(&self, day) -> Vec<Waiting>; async fn first_missing(&self) -> Setup }`. Both are read-only and both have a default (nothing waits; `Setup::Ready`).
- `struct Waiting { count, late, oldest, noun, short, late_word, optional, href, read }`: one line of the owner's morning brief. Numbers, and keys of the module's own words (`ModuleBuilder::wording`). No visitor's name or text can reach the brief, which leaves the site by SMS or Bale.
- `enum Setup { Ready, Step(path), NotOnPanel(key) }`: what the module lacks before its public pages open. `Step` names the dashboard screen; `NotOnPanel` names the module's sentence, and a sale is refused with it.

**One real use: work** (`crates/modules/work/src/owner.rs`). Open tasks due today and late ones are counted in one read of the module's own table and returned as one `Waiting { count, late, noun: "work.owner.today", short: "work.owner.tasks", late_word: "work.owner.late", optional: true, href: "admin/e/work_task", read: "work_task:read" }`. The module registers `owner::WORDS` beside it (fa, en). The brief (`server/src/brief.rs`, `Line::of`) writes `۳ کار امروز، ۲ عقب‌افتاده` and shows the line only to someone holding `work_task:read`. One more use, `licenses`, answers `Setup::NotOnPanel("licenses.not_loaded")` until its list is loaded, so the licences can't be sold before they can be filled.

**What the server no longer does.** It names no module to build the brief or the setup list, and keeps no module's sentence. Five modules use the hook: leads, shop, work, booking, licenses (and journeys).

**What it costs.** Three sdk names and one way to register (`debt_guard`: 93 → 96 and 16 → 17), and 90 kernel lines.

## One door with the inbox? (F's question)

**What each carries today.** `InboxSource` (`core/src/inbox_item.rs`, one user: crm's drafts) lists *decisions* one by one: a summary a person reads, approve and reject calls, filtered by who asks, and a bare `count()`. `OwnerWork` gives *counts of work that needs no decision*: per day, late ones, the module's word keys, the right needed to see the line, and, apart from that, `first_missing`, which is not waiting work at all.

**Could a module say both through one of them?** Through `InboxSource`: no, not without growing it. `count()` has no day, no "late", no words and no right, so the brief could say "3" but not "3 tasks today, 2 late" to the right person. Through `OwnerWork`: only by adding items with calls to it.

**What would be lost by one type.** The brief leaves the site by SMS and Bale. `Waiting` can hold only numbers and `&'static str` keys, so no visitor's name or text can reach an SMS, by construction. An inbox item holds a free summary (a draft's recipient, a customer's words). One type for both would make that a rule someone must remember, not a shape the compiler keeps.

**What is cheap to join now, before a seventh module.** The door, not the types. One builder method could register both: `m.waiting(|db| ...)` returning `{ decisions: Option<InboxSource>, counts: Option<OwnerWork> }`. That makes 17 → 16 ways to register again, and the 7 call sites (crm once, six modules once) change in one commit. `first_missing` (`Setup`) should leave this door for F's "what a program declares": it says what a module lacks before it opens, not what waits for a person.

**Advice.** One door, two answer types; `Setup` declared separately. Cheapest now. After more modules use either, each joins its own way.

**Built** (F's reading, 28 December): `ModuleBuilder::waiting` and `Waits` replace `inbox_with` and `owner_work`; 17 → 16 ways to register, one more sdk name (`Waits`). `Setup` still answers through `OwnerWork` until what a program declares has a place for it.
