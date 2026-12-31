# The kernel's closing list, part 2: nine rows

31 December 2026, by r1, for `F` (one closed list with k1's eight rows) and 5. Read at `train/b2` `ecb8cdad3` and the branches 5 named; nothing was built or tried. "Agent and brief" and "Page builder" come from G's maps, not read again. File and line are of `train/b2`; `s/` is `crates/server/src/`, `c/` is `crates/core/src/`.

**In short:** 15 doors that two or more rows need. The largest blocks are not doors: who owns the sign-in, tables a kernel migration made, and how one shared program calls another.

## The rows

"Today" is what can be moved now as it is, each move with the founder's yes. **It is not "done":** the last column says what would still reach back by a closed name.

| Row | Lines | (a) today | What that is, and what still reaches back | (b) doors, by number below | (d) decisions |
|---|---|---|---|---|---|
| Search engines | 397 | 116 | the texts of sitemap and rss, `url`, `day`, `escape`; nothing reaches back. The rest is F's cut of 03:19 | 1, 2 | - |
| Visitor numbers | 2,935 | 2,935 | the whole row as a crate. Three closed names stay: `begin_write_in`, `came_from`, `counted_as`; the server still mounts it (`s/api/visits.rs`) | 15 | A |
| Members and plans | 3,297 | 0 | the kernel calls it: `c/payment.rs:585`, `c/retention.rs:162` | 2, 3, 4, 5, 6, 8, 10, 12, 14 | A, B, D |
| Sign-in and staff | 2,205 | 0 | - | 2, 3, 5, 7, 8, 9, 10, 11, 12 | B, C |
| Files | 4,233 | 948 | `local.rs` (483) as a provider crate beside `s3`; `media.rs` (465) as a library **under** the kernel, still called by it | 3, 4, 6, 7, 9, 12 | A, B |
| Languages | 2,369 | 809 | the words (`wording`, `wording_pt`, `dates`) as a library; it takes the four sample lines of `sample_site.rs` along | 2, 10, 13 | A, D, F |
| Dashboard shell | 5,772 | 3,271 | the views' JSON (3,079) and `views.rs` as a crate; it reaches back to `core::view` until door 15 | 1, 2, 7, 11, 12, 15 | E |
| Agent and brief | 7,266 | 2,064 | already built: `claude/row-agent-loop` (1,763), `claude/row-engine-alerts` (301) | 7, 9, 10, 11 | A, D |
| Page builder and look | 18,564 | 3,470 | already built: theme (2,375), markdown (1,095). Then G's order | 1, 2, 6, 10, 13 | A, D |

## The doors (b), and who else needs them (c)

Names are proposals. A row in *italics* is one of k1's; I saw the call in the code but leave the judgement to k1.

| # | The call the other side writes | Where it is needed | Rows |
|---|---|---|---|
| 1 | `if req.holds(&tag) { .. }` and a text or picture that carries `tag` and how long it may be kept | `s/seo.rs:365`, `s/public.rs:1760`, `s/admin.rs:256` | Search engines, Page builder, Dashboard shell, *Studio* `s/api/studio.rs:264` |
| 2 | `site().address`, `.name`, `.sample`, `.languages` (the ready ones) beside today's five facts | `s/seo.rs:15`, `s/language.rs:515`, `s/end_users.rs:422`, `s/api/auth.rs:82`, `s/phone_codes.rs:116`, `s/api/onboarding.rs:406` | six of mine, *Packs* |
| 3 | `m.config::<EndUsersConfig>("end_users")`: the program's own section of the site's config file | `s/end_users.rs:72`, `s/storage.rs:295`, `s/phone_codes.rs:46` | Members, Sign-in, Files, *Wallet's shop front*, *Control room* |
| 4 | `Who::Anybody` with `req.member() -> Option<&str>`: a page that differs when a customer is signed in, and an address a person or a customer may call | `s/end_users.rs:479`, `s/plans.rs:228`, `s/api/storage.rs:219` | Members, Files |
| 5 | `Answer::SignedIn { token, to }` and `Answer::SignedOut { to }`: the kernel writes the cookie; `req.session()` for "all but this one" | `s/api/auth.rs:146`, `:211`, `s/end_users.rs:415` | Sign-in, Members |
| 6 | `Answer::Page { status, .. }` and `Answer::Go("/u/account")`: a page with 401, 422 or 429, and a 303 inside the site | `s/end_users.rs:336`, `:393`, `s/plans.rs:268`, `s/storage.rs:552` | Members, Files, Page builder, *Booking* `s/booking.rs:628` |
| 7 | `Refuse::Said { status, code, text }`, with one number (`left`): a refusal with the program's own code | `s/api/auth.rs:283`, `s/api/storage.rs:475`, `s/api/onboarding.rs:173` | Sign-in, Files, Dashboard shell, Agent, *Studio* |
| 8 | `db.sms().send_code(phone, code, text)`: sent now, never stored; the outbox would keep the code | `s/phone_codes.rs:124`, `s/end_users.rs:618` | Sign-in, Members, *Booking* `s/booking.rs:926` |
| 9 | `req.after(work)`: goes on when the caller has hung up or is already answered. A run-once job is not enough: its input is stored | `s/phone_codes.rs:115`, `s/api/storage.rs:448`, `s/api/agent.rs:479`, `s/api/bot.rs:301` | Sign-in, Files, Agent, *Studio* `:294`, *Keys* `s/api/keyed.rs:287` |
| 10 | `req.lang()` and `req.t("member_err_phone")`: the language of this page, and a word in it. `m.wording` gives words in; nothing hands them out | `s/end_users.rs:289`, `:340`, `s/phone_codes.rs:117` | Members, Sign-in, Languages, Page builder, Agent (brief), *Booking* |
| 11 | `read.ask("kernel.outbox", {})`: the kernel answers named reads about its **own** tables: outbox, backup, migrations, notices, a person's phone, "was this set by a person" | `s/api/overview.rs:146` to `:211`, `s/api/onboarding.rs:221`, `:235`, `s/api/colleagues.rs:64`, `s/brief.rs:393` | Dashboard shell, Sign-in, Agent |
| 12 | `req.may("storage:members")`, and `Who::Person` that takes people only, no agent | `s/api/storage.rs:203`, `s/api/daftar.rs:127`, `s/api/end_users.rs:39`, `s/api/colleagues.rs:31` | Files, Dashboard shell, Members, Sign-in |
| 13 | `m.tool("translations import", ..)`: a command line of a program, run beside the server | `s/main.rs:830`, `:886`, `:1236` | Languages, Page builder, *Packs* |
| 14 | `m.paid("purchase", ..)`: the owner's part of a paid intent, inside the kernel's transaction; and `db.payments().start(..)` | `c/payment.rs:585`, `s/plans.rs:298` | Members, *Wallet's shop front* `s/pay.rs:98` |
| 15 | `m.view(ViewDecl)`; the reads the views name are F's `.screen(..)` on the named read | `s/views.rs:177`, `:183` | Dashboard shell, Visitor numbers, *Control room*, *Notices*, *Wallet* |

Doors that are planned already and are needed here too: `site()` and `m.settings`, limits (all four sign-in counters give a use back on success), POST/PUT/DELETE, the signed-in customer, `CUSTOMER` (an account's **files** go before the account, outside the transaction: `s/end_users.rs:192`), files (k1's `db.files()`).

## Asked by one row only: no door

| Wish | Row | What instead |
|---|---|---|
| add to a count without an event, many rows every minute (`s/bazdid/mod.rs:730`, `s/analytics.rs:182`) | Visitor numbers | decision A: named beside the engine as an exception |
| hear of every page served, and write once more at shutdown (`s/api/visits.rs`, `s/main.rs:1500`) | Visitor numbers | the public program calls it; the server keeps the two lines |
| `hold`, `capture`, `release` of the wallet (`c/storage/mod.rs:484`) | Files | a narrow contract of the wallet, unless k1 finds a second row |
| send a stored file, a slow upload's end, one upload at a time | Files | its own crate, with the server's web parts |
| every record type with its table (`s/api/daftar.rs:93`) | Dashboard shell | see E. Keys, Agent and Packs use `list_for`, not this |
| what modules add to the sitemap | Search engines | in F's cut |

## Decisions, not doors (d)

**A. Tables a kernel migration made** (`visit_*`, `end_user*`, `plan*`, `storage_*`, `translation`). Who owns them after the move, with not a byte changed? Declaring them as side tables is the way; `visit_*` cannot (above), and plans and storage write several tables in one transaction. Largest of all: it holds four of my seven rows.
**B. A person's data and money.** Members, Sign-in and Files each go alone, never in a train with others.
**C. Sign-in.** My advice: `staff`, `phone_signin` and `otp` (1,190 lines) **stay** in the kernel beside `auth`, as part 1, "who". They write `users`, `sessions` and `setup_link` in one transaction (`c/staff.rs:115`). Then 1,015 lines are left to leave, and doors 5 and 8 carry them. Otherwise the kernel needs a contract for exactly one caller.
**D. One program calling another.** Members, Languages and the brief need the page's frame, the frame needs Languages, plans need "is there a page `terms`" (`s/plans.rs:244`). Data goes by named read. **Functions** (a translated page, a finished frame) have no way yet; G asked the same.
**E. Two pieces that perhaps do not leave.** `s/admin.rs` (287) hands out the built dashboard: that is the server's own work. `s/api/daftar.rs` (312) sees every table by purpose: a named exception like the engine, not a door that every module then has.
**F. Languages' place.** `translation.rs` checks a text against `Page`, `Post` and chrome (`c/translation.rs:13` to `:15`), so it goes after the page's tree (G's D1), not before.

## Where a shared program differs from a module

- **Always on.** It never answers "module off"; the built-in parts on `train/b2` (`is_built_in`) already give this.
- **Existing tables.** A module brings its own; these programs take over the kernel's (A).
- **Config file.** Modules have settings; programs have sections of the config (door 3).
- **Others call it.** 235 calls go into Page builder, 70 into Languages, 49 into Sign-in. A module needs no contract outward beyond named reads (D).
- **Right before the module's code** is not always enough: signing in has no right yet, and an address that is for both a person and a customer has two (doors 4, 5, 12).

## What I am not sure of

The lines of (a) are whole files or functions, counted, tests in the file included; none was compiled outside its place. Doors 6 and 10 for Page builder and 7 and 10 for Agent follow from G's maps, not from my own reading. Whether door 9 may keep a secret in memory only is F's question.
