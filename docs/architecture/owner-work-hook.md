# What waits for the owner: the hook on one page

For F, before the founder is asked. All in `crates/core/src/owner_work.rs`; `core::sdk` exports the three types.

**The builder method.** `ModuleBuilder::owner_work(|db| MyWork { db })`. The module hands the kernel one value that answers two questions; the registry keeps the list (`ModuleRegistry::owner_work()`), asked whether the module is on or not.

**The three types.**
- `trait OwnerWork { async fn waiting(&self, day) -> Vec<Waiting>; async fn first_missing(&self) -> Setup }`. Both are read-only and both have a default (nothing waits; `Setup::Ready`).
- `struct Waiting { count, late, oldest, noun, short, late_word, optional, href, read }`: one line of the owner's morning brief. Numbers, and keys of the module's own words (`ModuleBuilder::wording`). No visitor's name or text can reach the brief, which leaves the site by SMS or Bale.
- `enum Setup { Ready, Step(path), NotOnPanel(key) }`: what the module lacks before its public pages open. `Step` names the dashboard screen; `NotOnPanel` names the module's sentence, and a sale is refused with it.

**One real use: work** (`crates/modules/work/src/owner.rs`). Open tasks due today and late ones are counted in one read of the module's own table and returned as one `Waiting { count, late, noun: "work.owner.today", short: "work.owner.tasks", late_word: "work.owner.late", optional: true, href: "admin/e/work_task", read: "work_task:read" }`. The module registers `owner::WORDS` beside it (fa, en). The brief (`server/src/brief.rs`, `Line::of`) writes `۳ کار امروز، ۲ عقب‌افتاده` and shows the line only to someone holding `work_task:read`. One more use, `licenses`, answers `Setup::NotOnPanel("licenses.not_loaded")` until its list is loaded, so the licences can't be sold before they can be filled.

**What the server no longer does.** It names no module to build the brief or the setup list, and keeps no module's sentence. Five modules use the hook: leads, shop, work, booking, licenses (and journeys).

**What it costs.** Three sdk names and one way to register (`debt_guard`: 93 → 96 and 16 → 17), and 90 kernel lines.
