# The thirteen rows against dev c7f3845da (session 7, 28 December 2026)

An independent reading of `what-a-program-declares.md` (7f3822ceb), a hypothesis of session F. Words of session 7, shortened in form only. Read and counted, nothing was run; all 19 modules plus the block catalogue, tests and comments cut out. Module paths start at `crates/modules/`, others at `crates/`. Spot-checked by session 5: `requires` is empty in all 19 `module.toml`; the event log hashes type, event and command names (`core/src/eventlog.rs:92-133`).

## 1. What no row holds
- a. Data that isn't a record: 49 tables in 11 modules, against 47 record types (crm 16, licenses 8, mcp 5, appointments 4, charges 4). licenses has no record type (`licenses/src/lib.rs:35-109`); charges keeps a ledger the database refuses to change (`charges/src/ledger.rs:62-87`).
- b. Work inside the same save: 48 hooks on create, update and delete in 11 modules (`appointments/src/model.rs:642-667`). An event comes after the save and can't refuse it.
- c. A read or an action offered to other modules. Rule 3 allows "a declared read", no row declares one. Today it is a direct call: `crm::direct` 14 times from appointments, channels and leads (`channels/src/reply.rs:76-103`, `leads/src/follow_up.rs:173`), journeys calls licenses 3 times (`journeys/src/pages.rs:77,139`). Most of the 14 run inside the caller's transaction, some of them sending.
- d. Changing or answering somebody else's page: seo (`server/src/seo.rs:240`), redirects and aliases (`server/src/public.rs:102,148`), shop's page frame (`public.rs:342`).
- e. Proving who somebody is: mcp turns a token into a user (`server/src/api/mcp.rs:108`).
- f. A built app under its own address (`cad/src/lib.rs`, app_mount), and sitemap entries (shop, licenses).
- g. "What is still missing before this can open", and rows for the delivery check: `server/src/booking_facts.rs:43,125`, `shop_facts.rs:22,42`.
- h. A time taken from a record and moved with it: reminders before a booking (`appointments/src/schedule.rs:32`). Row 7 has only "N days later".
- i. On a command: who may run it as a visitor (5), whether it only reads (6), a preview without writing (5).
- j. Something handed over at start: `all/src/lib.rs:26` gives crm a function of fleet.

## 2. One thing twice, or two things in one
- Twice: 5 is inside 3 and 2 (`core/src/entity/commands.rs:236-237`); row 7's "N days later" is 6 (`core/src/subscription.rs:45`); 12 is 2 today (three modules keep settings as a record); 11 runs through all the others (598 field labels sit inside the records).
- Two or more: 9 is four things; 6 is two, listening is declared, giving is not (30 events named by hand, a subscription to an event nobody gives passes the start check, `subscription.rs:66-100`); 1 is two, who I am and whom I need (`requires` means a capability, `core/src/module.rs:714`, and is empty in all 19); 13 is two.
- Wrong in "Today": row 4 isn't missing (about 24 check functions, 6 retention conditions, one "held by" rule; missing is a form for them as data). Row 8: the owner-work hook isn't on dev.

## 3. The six rules
- 1, names last: half testable. `karb contract check` finds lost commands, records, settings, views and reads, but no workflow runs it, and it doesn't see events, permissions, jobs or subscriptions.
- 2, no language, country or currency: testable, broken everywhere: 1,733 Persian strings in module code; a Persian label in all 19 `module.toml`; 17 public fields ending in `_rial` or alike; calendar, country or a language named in 48 places.
- 3, no foreign table: testable. Another module's table: 0. Kernel and site tables: 8 (`content/src/lib.rs:169`, `crm/src/notice.rs:668`). Around it by direct call: the 17 in 1c.
- 4, granting itself nothing: testable for a data file, there is none yet. In code a job or subscription names the permissions it runs with, in 12 places.
- 5, appears by itself: testable per kind. Missing in the export: events, permissions, jobs, subscriptions, pages, inbox sources, mounts. Several are kept back on purpose by reviewed lists (`server/tests/h0_safety.rs:295,376,571`): "by itself" and "reviewed" pull against each other.
- 6, one door: 16 is right for the builder; it leaves out about ten functions in `all/src/lib.rs`, booking_facts, shop_facts and hand-written routes for fleet, studio, booking, offers and mcp. Whether two doors are of one kind is judgement, not a test.

## 4. The dearest row to take back: row 2, records
- Its type name becomes the table, the commands, the permissions and the event names. The type, event and command names go into the hash of every log entry, so old entries can't be renamed without breaking the chain.
- There is no way to move stored rows to a new shape; every record is version 1.
- It conflicts with rule 2: "adding fields only" can't turn `price_rial` into an amount with a currency; the old field stays and both must be kept equal (`shop/src/order.rs`).
- Second dearest: the event half of row 6, for the same log.

**What could mislead:** strings and fields are counted by text, so labels, comments inside SQL and test-like samples may be among them; the 48 places include uses that are only a calendar conversion.
