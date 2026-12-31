# What eight rows still need from the kernel, before its list is closed

By k1, 31 December. Code read on `train/b2` `ecb8cdad3`; `r1` has the other nine rows; `F` makes one list of both.
Counted as there: GET, POST, PUT, DELETE · side tables · named reads · `site()` · `m.settings` · limits · files · the signed-in customer.
Also as decided: `tx.run` (step 7) and mcp's page form (`038112fbd`).
Read before and not repeated: `rows-next.md` and `row-work.md` (`claude/row-work`), `mcp-tables.md`, `brief-what-is-missing.md`.
Paths are under `crates/server/src/` unless they begin with `core/`. Nothing was moved or run. Booking, Keys, Control room: read in full except `fleet/jobs.rs`, `poller.rs` and `transport.rs` (in part). Packs: only the lines that touch the site.

**In short: eleven doors serve more than one row (table 2). No row of the eight leaves whole today.**

## 1. The rows

"Today" is what could be moved without a new door, as a guess. The project's rule, a started row is finished whole, speaks against moving parts.

| Row | (a) Today, lines | (b) Missing (letters: table 2) | (c) Shared with | (d) A decision, not a door |
|---|---|---|---|---|
| **Booking** 1,684 | ~200: checks, labels, addresses | **A** `booking.rs:853` `:1166` `:1370` · **B** `:576` `:651` `:667` `:628` · **C** `:926` · **D** `:813` · **E** `:553` `:845` | Members and plans, Sign-in | Founder: the choosing of service, day and hour stands inside a page and is drawn from `?s&p&d` (`:340`), and a wrong name draws that page again (`:794`). Only Booking needs this. Without a door it becomes a page of the module, `/b/...`: visitors see a change |
| **Studio** 619 | ~100: file names, faces, the queue | **F** `api/studio.rs:158` · **G** `:349` `:368` `studio_brand.rs:73` · **E** `studio_brand.rs:60` `:116` · picture with a tag `api/studio.rs:264` | Files, Packs, Agent; tag and 304: the public program (F, 03:19) | Founder: Studio is off in production builds "until the founder says so" (`crates/server/Cargo.toml:28`). Is it worth doors before that? |
| **Keys and MCP** 1,453 | ~210: OpenAPI and JSON-RPC texts | **H** `api/mcp.rs:96` `api/keyed.rs:330` · **I** `api/keyed.rs:80` `:477` `:543` `:614` · **F** `:261` `:409` `:439` | Control room, Agent and brief, Tasks | None. For F: module off says `module.disabled` today, an address says `not_found` |
| **Control room** 2,616 | ~1,500: `demos`, `domain`, `settings`, `transport`, three of four addresses | **H** `fleet/checkin.rs:153` · **C** `fleet/jobs.rs:493` (the set-up link must not lie in the outbox) | Keys; Booking, Sign-in, Members | None. For F: the poller as jobs: a host may take 30 s, and a lane runs one job at a time |
| **Notices and inbox** 678 | ~50: `api/outbox.rs` as a reading command | **J** `api/inbox.rs:22` · **K** `core/inbox.rs:154` `sms_alarm.rs:87` · **E** the site's name | Agent and brief, Dashboard shell | For F: `notify::owner` stays in the kernel, which calls it itself |
| **Wallet's shop front** 256 | ~40: the ledger as a reading command | **B** `pay.rs:102` · **E** the site's address | Members and plans, Booking | Founder: it is money, so a version of its own. For F: building the payments (`pay.rs:149`) stays with the host |
| **Packs and samples** 5,741 | ~280: `opening.rs`, `sample_text.rs`; about 1,800 more name neither server nor database | none for a module: it is a tool. 31 queries over any record's table (`pack.rs:370` `:2050`, `home.rs:376`), and **K** `pack_demo_remove.rs:168` | Languages, Dashboard shell (its data browser) | Founder: a program of its own, or a part of `karb`? For F: may a tool use `karb-core` beyond the sdk? If yes, it needs no door |
| **Tasks** 244 | ~210, with `m.settings` and two named reads (`row-work.md`) | **I** `work_rules.rs:122`: does a proposal wait for this request | Keys, Agent and brief | With `work` off, the job says `skipped` and no longer "ok, nothing changed" |

## 2. The doors that more than one row needs

| | The call | Rows |
|---|---|---|
| **A** | A page's form runs a named command and draws the page with its errors: mcp's `Form { runs: "appointment.confirm", .. }`. Language and frame come with the page | Booking · Members and plans (`end_users.rs:96`, `plans.rs:93`) |
| **B** | A page says its status, and leads on inside the site: `Answer::Page { status, .. }`, `Answer::To("/path")` | Booking · Wallet · Members and plans |
| **C** | A text now, with its result, not through the outbox: `db.sms().send_now(phone, text)` | Booking · Control room · Members (`end_users.rs:618`) · Sign-in (`phone_codes.rs:124`) |
| **D** | One limit that several rows count on: `req.take("codes.phone", phone)`. Apart, one phone could get twice as many codes | Booking · Members (`end_users.rs:573`). Sign-in counts its own (`phone_codes.rs:33`) |
| **E** | Facts of the site: `site().name`, `site().address` | Booking · Studio · Notices · Wallet · the brief · Sign-in · Members · the public program |
| **F** | A refusal in the module's own words: `Refuse::Own { status, code, detail }` | Studio · Keys · Files · Agent (`api/bot.rs`) |
| **G** | The site's files: `db.files().keep / undo`. In `k1.md`, with F now | Studio · Packs · Agent |
| **H** | A caller known by a key which the module checks: `Who::Key`, with `req.header(name)` and the bytes as they came | Keys · Control room · Agent (`api/bot.rs:79`) |
| **I** | The agent's door: `agent.offered()`, `agent.submit(name, input, why)`, `agent.waiting(..)`, `agent.state(id)`. `core/entity/partial.rs` goes behind it | Keys · Agent and brief (`proactive.rs:279`) · Tasks (`waiting` only) |
| **J** | What waits for a person, from every source: `read.inbox(ctx)`; and `Who::SignedIn`, any signed-in person | Notices · the brief · Dashboard shell (`api/views.rs:27`, `SignedIn` only) |
| **K** | The event log: `tx.note(event)` for one that belongs to no record, `read.history(..)` for reading | Notices · the brief · Packs (read) · Dashboard shell (`api/onboarding.rs:222`, read) |

J and K are each two small calls. If one must wait: G, with Studio.

## 3. Wishes of one row, and how it does without

| Wish | Instead |
|---|---|
| Studio: a picture with a tag | with the public program's ETag and 304, not alone |
| Studio: which packs seeded the site (`api/studio.rs:190`) | the screen sends the trade |
| Studio: fonts and colours | a pure library beside `karb-look`, fed by a named read of the theme |
| Keys: 202 without a body (`api/mcp.rs:243`) | `Answer::Data` leaves the body out for 202 with nothing in it; no name |
| Keys: the six queries of a repeated call | its side table, with `set_rows` |
| Control room: its part of the site's file, the signing key | the host hands them over when it builds the module |
| Control room: the sample's sentence and header (`sample_site.rs`) | a small shared crate; the kernel names neither |
| Control room: waking when a request changes | `m.on`, there already |
| Notices: reading the bot for a link code, every 3 s | the host reads and hands the text to a command |
| Notices: writing the linked chat into the settings | `tx.run("settings.update", ..)`, step 7 |
| Notices: the gateway's health (`sms_alarm.rs`, 120 lines) | stays with the host, beside the gateway |
| Wallet: settling at the gateway's return | the kernel registers the command, as it does `payment.reconcile` |
| Booking: is the page there, with this block (`booking.rs:482`) | a named read of `site` |
| Booking: the hidden word of where a visitor came from (`:848`) | the kernel fills the cause when it takes a page's form |
