# What leaves the server and the kernel

A direction, no leave to move anything: every move is asked for on its own ([`KERNEL.md`](../../KERNEL.md)).

## What the words mean

- **Lines**: what is still at the old place.
- **Doors**: names the row uses that a module may not use, that is kernel names outside `core::sdk` and names of server files in another row.
- **Calls**: names of the row that files outside it use, each once per file.

A file that moves into a library has left its row, but not what we carry: its lines stand in a "Stays: …, library" row that says whether the library is under the kernel or only under the server, and a fall is reported together with that row.

A row is done only when lines and doors are both zero: code moved to a new folder that still reaches back through closed doors has moved in name only. Calls say what a move breaks for others: each needs a door of its own first.

"Page builder and look" counts as finished only when the kernel's own code no longer names `karb-theme`. `karb-theme` still lies under the kernel, through `karb-tree`, as a pure library; that is counted in "Stays: theme, pure". The counter does not see names of a library under the kernel, so a test holds this: `karb-theme` is not a dependency of `karb-core`.

**A shared program** (proposed by F and 5, the founder confirms) is a crate of its own, always built in, not switchable per site, that uses only what the kernel offers in public. What can be switched off is a module.

- It registers through the same doors as a module. It has no private way to register, and the server does not know its name except in the build list.
- It depends on no module.
- A module reaches it only through a declared contract, and those names are counted; otherwise every shared program becomes a second `core::sdk`. No such crate exists today, so nothing counts them yet.

## How it is held

[`leaves_map.rs`](../../crates/core/tests/leaves_map.rs) counts all three and runs in `scripts/boundary-check`. It is red when a crate under `crates/` is neither counted nor named as one that took nothing, when a file stands in no row or in two, and when lines or doors rise above the one written here. A rise that must be is written here with `UPDATE_LEAVES=1 scripts/boundary-check`, and its reason in the same commit: `Raises: leaves:<row>:<lines|doors> old -> new: why`. Calls are written down, not limited. A number falls because code left; moving lines about only to make it fall is no progress.


`LEAVES_ROW="Booking" cargo test -p karb-core --test leaves_map -- --nocapture` lists the doors and the calls of a row. A name reached through a method or a macro is not seen, so doors and calls are lower bounds.

## The rows

The numbers below are the starting numbers, counted on `dev` `67052936f`: the first version in `dev` is the definition. The same table for 10:33 that day: [`2026-12-28-leaves-start.md`](../operations/2026-12-28-leaves-start.md). "Page builder and look" starts at 87 doors; an earlier draft on this branch said 85, because the counter changed since, not the code.

| Row | Where it goes | Lines | Doors | Calls |
|---|---|---|---|---|
| Booking | closed (F, 1 January 2027): taking a time stays in the server, not gone; the rest of the flow is the module's. Moves when the page's form is next changed, or a second module wants its form drawn again on a page of the site. Its 823 lines are counted in Stays: server | 0 | 0 | 0 |
| Shop | the `shop` module | 0 | 0 | 0 |
| Content plan | the `content` module | 0 | 0 | 0 |
| Tasks and colleagues' work | the `work` module | 0 | 0 | 0 |
| Studio | the `studio` module | 0 | 0 | 0 |
| Keys and MCP | the `mcp` module | 0 | 0 | 0 |
| Search engines | the `seo` module | 0 | 0 | 0 |
| Control room | the `fleet` module; closed (`F`, 1 January): what is left in the server is a listener. A lane is not woken for a job just written; the day the kernel wakes it, the listener goes. Counted under Stays: server, not gone | 0 | 0 | 0 |
| Agent and brief | closed (`F`, 1 January 2027). The assistant's outer door stays in the server, not gone: POST /agent/chat, /bot/chat, /bot/links/redeem (692 lines). What they do is in karb-engine; their answers are read by karb-hub and would need two kernel doors nobody else asks for. | 0 | 0 | 0 |
| Page builder and look | a shared program; finished: the kernel's own code names `karb-theme` nowhere, and who needs `ThemeSettings` takes it from `karb_theme::settings`. Its last 49 lines stay, counted in Stays: kernel, not gone, because `core/site/page.rs` joins `Page`, a type of `karb-tree`, to `Entity`, the kernel's, so no third crate can hold the `impl` (F, 1 January 2027, 09:46), and `core/site/mod.rs` is the kernel's half of the site model | 0 | 0 | 0 |
| Visitor numbers | a shared program | 0 | 0 | 0 |
| Members and plans | closed (F, 1 January 2027): the customer's sign-in and its cookie stay, and a door that opens a session is given to no module; the account page, the export, erasing an account and the list hang on that session, and stay with it (991 lines, counted in Stays: server, not gone). **Gone: `karb-plans`** holds the selling of plans, its seven writes (the kernel has seven fewer) and its pages | 0 | 0 | 0 |
| Sign-in and staff | closed (the founder's yes, 31 December 2026, 23:48 Tehran, to session 5: the sign-in of staff and customers stays in the kernel; before it `F`, 19:55 UTC): sign-in stays, a door that opens a session is given to no module; its files are counted in Stays: server and Stays: kernel, not gone. Left beside it: `EndTurns` (to be taken out after the big version), the server's short list of ready-role rights (until those two parts have a manifest), and later, for the founder, one kernel function for the order of signing in with a code | 0 | 0 | 0 |
| Files | a shared program; its disk adapter (487 lines) is `karb-provider-disk` beside `s3`, counted in the row Stays: providers; the kernel's own `end_user.rs` still asks the table `storage_object` whether an account has files. **Stayed, not gone:** in the kernel the contract of the store (`storage/`, `storage_config.rs`, 572 lines; the founder's yes to session 5, 31 December 2026, 23:48 Tehran); in the server (`F`, 31 December, 19:58 UTC) the choice of the store and its sweep, since only the host knows the disk and S3; the disk's own signed addresses `/blob`, since with S3 they are S3's; who is calling, since the host tells a person from a customer; and `POST /small`, since its limit is the site's config and cutting off a slow body is the work of who listens. Every other address is `karb-files`' own since 1 January 2027; what that crate still names of the kernel is counted in `sdk_boundary.rs` | 0 | 0 | 0 |
| Languages | a shared program; `translation.rs` with its two commands and table has gone with the pages to `karb-site` | 0 | 0 | 0 |
| Notices and inbox | `crates/notices`; settled as staying (`F`, 31 December, 05:29 and 09:13 UTC): `inbox.rs` and `notify.rs` in the kernel, about 550 lines, not gone; the founder is asked on 31 December | 0 | 0 | 0 |
| Wallet's shop front | closed (`F`, 1 January): the host's glue, which stays; the SQL of `settled_status` goes to `Payments` the day payment opens. Counted under Stays: server, not gone | 0 | 0 | 0 |
| Packs and samples | `crates/packs`; closed (`F`, 31 December): its last 212 lines are counted elsewhere, not gone: 48 in `karb-public`, 164 under Stays: server | 0 | 0 | 0 |
| Public side | closed (`F`, 31 December): of 212 lines 48 went to `karb-public`, 164 stayed; the gate before all addresses is given to no module, because its owner could shut or change everybody else's answers. Counted under Stays: server | 0 | 0 | 0 |
| Dashboard shell | closed (`F`, 1 January 2027, 00:27 UTC): what is left stays in the server or goes with the pages, said below; counted in Stays: server, not gone | 0 | 0 | 0 |
| Stays: server | the program that starts, listens and hands out | 20,173 | – | – |
| Stays: kernel | the eleven parts and what they stand on | 33,973 | – | – |
| Stays: tree, pure | `karb-tree`, the pure part of the page tree, under the kernel beside `karb-theme`; it is not counted as gone | 6,358 | – | – |
| Stays: look, pure | `karb-look`, a library under the kernel | 258 | – | – |
| Stays: theme, pure | `karb-theme`, a library beside `karb-look`; it went under the kernel | 2,968 | – | – |
| Stays: markdown, pure | `karb-markdown`, a library beside `karb-look`; it went out of the server | 1,115 | – | – |
| Stays: words, library | `karb-words`, a library under the server only; it went out of the server | 897 | – | – |
| Stays: media, pure | `karb-media`, pictures made smaller and clean; it went under the kernel, and is not counted as gone | 467 | – | – |
| Stays: base, pure | `karb-base`, a library under the kernel; it left the kernel's row, not what we carry | 211 | – | – |
| Stays: files | `karb-files`, the service behind the server's addresses; it went out of the kernel, writes only its four old tables, and is not counted as gone | 2,660 | – | – |
| Stays: packs | `karb-packs`, a tool of the host that may see `karb-core` (F); it went out of the server | 5,692 | – | – |
| Stays: pages, the program | `karb-pages`, the shared program of the row "Page builder and look", and `karb-site`, the library of what a site stored, for which ten kernel functions are open (listed in `debt_guard.rs`); what moved there is counted here, not as gone | 5,010 | – | – |
| Stays: brand, library | `karb-brand`, whose name the site shows, a library under the server only; it went out of the server | 492 | – | – |
| Stays: sheet, pure | `karb-sheet`, the style sheets of a public page written from values; it went out of the server, and is not counted as gone | 1,293 | – | – |
| Stays: public side | `karb-public`, the shared program of the public side; it went out of the server | 3,518 | – | – |
| Stays: visits | `karb-visits`, the visitor numbers as a shared program; it went out of the server | 3,163 | – | – |
| Stays: notices | `karb-notices`, the addresses of what waits and what did not go out; they went out of the server | 76 | – | – |
| Stays: engine | the part of `karb-engine` that came from the kernel (the chat loop) and the server (the alerts, a chat's files and history, the brief); the rest of the crate was never counted | 4,161 | – | – |
| Stays: fleet net | `karb-fleet-net`, what the control room asks of the network; it went out of the server | 354 | – | – |
| Stays: providers | `karb-provider-disk`, out of the kernel, and `karb-provider-fleet-http`, out of the server | 925 | – | – |
| Stays: languages, library | `karb-languages`, a library under the server only: the rules of a second language that need no site; they went out of the server | 133 | – | – |
| Stays: plans | `karb-plans`, selling plans: it went out of the kernel whole, with writes to its three old tables only | 1,663 | – | – |
| Stays: views | `karb-views`, the shared program of the views; of the kernel it names `core::sdk` only | 5,200 | – | – |
| Stays: assistant | `karb-assistant`, the assistant's doors as a shared program; they went out of the server and are carried on here | 289 | – | – |

## The fields of `AppState` that one row reads

The server's state has 42 fields, a number that may only fall (L8 of
`crates/server/tests/boundary_ratchet.rs`). These 13 are read by one row
alone. A row that leaves takes its own fields in the same commit. A field
marked with * is also read by the server itself, so it cannot go until that
read has gone too. Rows not named here have none.

- Booking: `booking_limiter`, `booking_limits`
- Control room: `bus` *
- Agent and brief: `bot_limits`, `agent` *, `assistant` *, `readers` *, `proposals` *
- Sign-in and staff: `passwords`, `login_by_ip`, `login_by_user`
- Notices and inbox: `inbox`
- Packs and samples: `sample_forms`

**2,001 lines were never the page builder's** (F, 31 December, 13:22), so they are counted in the rows that stay, and none of them as gone:
`server/pages_cli.rs` (675: a command line belongs to the host), `core/document.rs` and `core/document/` (1,120: a version of
anything is written in the save of any record or settings group that keeps versions), `core/site/source.rs` (187: modules say
their public reads with it) and `core/site/action.rs` (19: forms are checked against records at start). The 1,326 lines of
the three in the kernel stay there by the founder's yes (31 December, as the coordinating session passed it on): the
versions are of everything, not of pages alone. The 1,464 lines of the

**What is left of the Dashboard shell** (F, 1 January 2027):

- `server/admin.rs` stays: the server serves the dashboard it carries.

- `server/api/overview.rs` stays: the server's report on itself; nearly every line asks its configuration.

- `server/api/onboarding.rs`, in parts:

  - the steps read from pages (`name`, `contact`, `logo`, `privacy`, `sample_text`, `first_post`) go with the pages, when the pages are a crate of their own;

  - `bale`, `alerts` and `phone` stay: the kernel has no `Readiness` of its own, and their answer hangs on the service that is connected;

  - `permit`, `food_facts` and `craft_facts` stay until a pack can say its own steps, after the big version;

  - collecting the modules' steps, judging them and `confirm` stay: the host's work.

change sets (`site/changeset.rs`, `core/changeset_op.rs`, `server/api/changesets.rs`) count to "Page builder and look", no longer

to "Agent and brief". `changeset.rs` has since left the kernel for `karb-site`, and `changeset_op.rs` after it,

with the pages' module (`site/` apart from `page.rs`, `source.rs` and `action.rs`) and `translation.rs`.


**`core/site/page.rs` stays in the kernel** (F, 1 January, 09:46): `Page` is a type of `karb-tree` and `Entity` is the

kernel's, so no third crate can hold the `impl`. `site/mod.rs` is what names the three and `karb-tree`'s parts.


**What the host keeps of the row "Page builder and look"** (F, 1 January 2027, 09:45 UTC; it takes the place of what F wrote on

31 December, 19:36; the founder is asked for the sentence). It is counted in "Stays: server" as stayed and wrongly counted

before, none of it as gone; nothing of the row stays in the kernel but what is named above:

- `server/action.rs` and `server/forms.rs`: the one path a visitor's send takes.

- `server/public.rs`: the routes, the old addresses, the trailing slash. No door answers "/" and "/{slug}".

- `server/public/draw.rs`, `frame.rs` and `blog.rs`: they put together what several programs say, and `karb-pages` and

  `karb-public` do not call each other. The reads of a page or a post are out of them, in `karb-site` (`store/stored.rs`).


- `server/render.rs`: the renderer with this program's words.

- `server/api/theme.rs`, both its addresses (F, 1 January, 11:11): a helper of the brand page that checks a value as a save

  would and stores nothing; the registry of settings is the host's.

- `server/api/views.rs` (F, 1 January, 12:54): it has only `/v1/sources`. The host asks any module's public source, checks

  that it is on and gives it a deadline; taking it out would need a new door and free nothing.

**Gone since** (F, 1 January, 12:54): the two reads of `compositions.rs`, `shipped` and `uses`, and `posts_source.rs`

are `karb-site`'s. The source name `site.posts` and its owner `site` stay, for they are written in stored pages.

**Stayed, not gone: `adopt` and the change sets over HTTP** (`server/api/compositions.rs`, `server/api/changesets.rs`;

counted in "Stays: server"). `adopt` proposes a change set and goes only with the change sets (F, 12:54), and those

cannot stand in `karb-site` today: the preview is drawn as the live page is, by the server's renderer, and `from_file`

asks the assistant's own rows in `karb-engine`, which depends on `karb-site`, so that would be a circle. Taking them

out needs the host to hand both in through the kernel, which is a new name there.

**What the host keeps of the row "Languages"** (F, 1 January 2027, 14:02 UTC), stayed, not gone:

- `server/language.rs`: it puts the setting, the live site and the site's address together (a page's language, its

  links, which languages are ready), beside `public/frame.rs`. What only read stored pages and posts is `karb-site`'s.

- `core/base_lang.rs`, `core/settings/languages.rs`: every save of a record asks the site's base language.

- `core/wording.rs`: a module's words go into one table when it is registered.

- `core/portuguese.rs`: days and hours in Portuguese, plain arithmetic beside the Jalali days.















## Order of the moves

Proposed by F and 5. Each move still needs the founder's own yes.

1. The door with its new names (branch `refactor/owner-work-train`).
2. **Shop.** Done: its two setup steps are said through `Readiness::owner_steps`, and the delivery check reads every record type marked `x-sample-text`.
3. P1 (as `NOW.md` on the branch `supervisor` names it), then the buyer's limits in `action.rs` and `forms.rs`. They are the shop's, but stand in the row "Page builder and look" because the files do. The shop's file does not wait for them.
4. **Offers, tasks, search engines.** The calls agree with this order: 2, 3 and 5. Two things to know first:
   - Tasks asks leads and booking by name since 31 December (`named-read.md`). It still waits for its own settings and for a word on drafts that wait (`proposal`).
   - Offers and search engines use the server's own web parts (`AppState`, `server_error`), which no module may use today.
5. **Booking**, after P1: 23 doors and 18 calls.

Agent and brief: 821 lines stay for good (`server/engine.rs` 350, `core/bot_link.rs` 471); the changeset's 1,464 go with the page builder; 1,807 leave: `proactive.rs` 690, `api/agent.rs` 426, `api/bot.rs` 393, `api/brief.rs` 298.

Those 821 now stand under the rows where they stay: `server/engine.rs` (the engine's wiring at boot and its minute tick) in Stays: server, `core/bot_link.rs` in Stays: kernel. The follow-up scan and the assistant's doors went into crates of their own: Stays: engine and Stays: assistant. The row Agent and brief is closed: new work of the assistant is written in `karb-engine` or `karb-assistant`, never in `server/api/agent.rs` or `server/api/bot.rs`, which stay a door only. It is looked at again when a second program asks for a refusal with its own number, or for a whole turn by key.


## Files

- **Booking** no file left in the server that is to go: taking a time stays
- **Shop** no file left in the server
- **Content plan** no file left in the server
- **Tasks and colleagues' work** no file left in the server
- **Studio** no file left in the server
- **Keys and MCP** no file left in the server
- **Search engines** no file left in the server
- **Control room** no file left in the server
- **Agent and brief** no file left in the server that is to go as this row
- **Page builder and look** no file left at the old place: what stays is named in the row
- **Visitor numbers** no file left in the server
- **Members and plans** no file left in the server that is to go: sign-in stays
- **Sign-in and staff** no file left in the server that is to go: all stay
- **Files** no file left in the server that is to go: what stays is named in the row
- **Languages** no file left in the server that is to go: what stays is said above
- **Wallet's shop front** no file left in the server
- **Notices and inbox** no file left in the server, two in the kernel's own row
- **Packs and samples** no file left in the server
- **Public side** no file left in the server
- **Dashboard shell** no file left in the server that is to go as this row
- **Stays: server** `server/held.rs`, `server/fleet/`, `server/pay.rs`, `server/api/agent.rs`, `server/api/bot.rs`, `server/engine.rs` (turns the program on), `server/offer_seen.rs` (goes with offers as records), `server/admin.rs`, `server/api/onboarding.rs`, `server/api/overview.rs`, `server/action.rs`, `server/forms.rs`, `server/public.rs`, `server/public/draw.rs`, `server/public/frame.rs`, `server/public/blog.rs`, `server/api/theme.rs`, `server/api/views.rs`, `server/render.rs`, `server/storage.rs`, `server/api/storage_small.rs`, `server/brand.rs`, `server/addresses.rs`, `server/api/ai_usage.rs`, `server/api/commands.rs`, `server/api/entities.rs`, `server/api/inbound.rs`, `server/api/mod.rs`, `server/api/modules.rs`, `server/api/settings.rs`, `server/api/site.rs`, `server/api/visits.rs`, `server/app.rs`, `server/app_mounts.rs`, `server/contract.rs`, `server/faults.rs`, `server/flash.rs`, `server/health.rs`, `server/hooks.rs`, `server/inbound_work.rs`, `server/lib.rs`, `server/limiter.rs`, `server/live.rs`, `server/main.rs`, `server/maintenance.rs`, `server/module_pages.rs`, `server/origin.rs`, `server/problem.rs`, `server/readiness.rs`, `server/sample_site.rs`, `server/send_once.rs`, `server/status.rs`, `server/supervise.rs`, `server/to_the_end.rs`, `server/api/auth.rs`, `server/phone_codes.rs`, `server/api/colleagues.rs`, `server/colleagues.rs`, `server/sms_alarm.rs`, `server/pages_cli.rs`, `server/translations_import.rs`, `server/language.rs`, `server/api/compositions.rs`, `server/api/changesets.rs`, `server/booking.rs`, `server/booking_facts.rs`, `server/api/end_users.rs`, `server/end_users.rs`
- **Stays: kernel** `core/bot_link.rs` (a changed password closes the chat link at once), `core/storage/`, `core/storage_config.rs`, `core/by_creation.rs`, `core/address/`, `core/asked.rs`, `core/inbox.rs`, `core/notify.rs`, `core/agent_door.rs`, `core/side_declaration.rs`, `core/manifest.rs`, `core/actor.rs`, `core/ai_usage.rs`, `core/auth.rs`, `core/backup.rs`, `core/came_from.rs`, `core/capability/`, `core/chat_history.rs`, `core/clock.rs`, `core/command.rs`, `core/command_error.rs`, `core/config.rs`, `core/ctx.rs`, `core/customer.rs`, `core/customer_checks.rs`, `core/customer_records.rs`, `core/db.rs`, `core/entitlement.rs`, `core/entity/`, `core/eventlog.rs`, `core/events.rs`, `core/hash.rs`, `core/ids.rs`, `core/inbound.rs`, `core/inbox_item.rs`, `core/jalali.rs`, `core/jobs.rs`, `core/jobs/`, `core/kernel_reads.rs`, `core/lane.rs`, `core/lib.rs`, `core/limits.rs`, `core/module/`, `core/module_db.rs`, `core/money.rs`, `core/named_read.rs`, `core/outbox.rs`, `core/owner_work.rs`, `core/payment.rs`, `core/policy.rs`, `core/proposal.rs`, `core/proposal/`, `core/public_page.rs`, `core/record_hook.rs`, `core/record_hook_calls.rs`, `core/ready_roles.rs`, `core/records.rs`, `core/reserved.rs`, `core/retention.rs`, `core/sdk.rs`, `core/settings/commands.rs`, `core/settings/mod.rs`, `core/shape_change.rs`, `core/shape_stamp.rs`, `core/side_rows.rs`, `core/site_facts.rs`, `core/side_table.rs`, `core/subscription.rs`, `core/subscription/`, `core/testkit.rs`, `core/types/`, `core/wallet.rs`, `core/record_type.rs`, `core/command_tools.rs`, `core/otp.rs`, `core/phone_signin.rs`, `core/staff.rs`, `core/user_code.rs`, `core/document.rs`, `core/document/`, `core/site/source.rs`, `core/site/action.rs`, `core/end_user.rs`, `core/base_lang.rs`, `core/portuguese.rs`, `core/settings/languages.rs`, `core/wording.rs`, `core/site/mod.rs`, `core/site/page.rs`
- **Stays: look, pure** `look/color.rs`, `look/lib.rs`, `look/style_use.rs`
- **Stays: base, pure** `base/field_errors.rs`, `base/hash.rs`, `base/lib.rs`, `base/slug.rs`, `base/text.rs`, `base/validate.rs`
- **Stays: tree, pure** `tree/action.rs`, `tree/blocks.rs`, `tree/change.rs`, `tree/composition.rs`, `tree/definition.rs`, `tree/expand.rs`, `tree/fixtures.json`, `tree/layout.rs`, `tree/lib.rs`, `tree/node.rs`, `tree/page.rs`, `tree/source.rs`, `tree/stored_shapes.rs`, `tree/translatable.rs`, `tree/translation_text.rs`, `tree/view.rs`, `tree/questions.rs`
- **Stays: theme, pure** `theme/derive.rs`, `theme/lib.rs`, `theme/palette.rs`, `theme/presets.rs`, `theme/scale.rs`, `theme/settings.rs`, `theme/v1_snapshot.txt`
- **Stays: markdown, pure** `markdown/lib.rs`, `markdown/markdown.rs`, `markdown/mathml.rs`
- **Stays: words, library** `words/dates.rs`, `words/fa.rs`, `words/lib.rs`, `words/wording.rs`, `words/wording_pt.rs`
- **Stays: media, pure** `media/lib.rs`
- **Stays: files** `files/lib.rs`, `files/shelf.rs`, `files/upload.rs`, `files/caller.rs`, `files/address.rs`, `files/address/`, `files/store/`
- **Stays: packs** `packs/`
- **Stays: pages, the program** `pages/lib.rs`, `pages/look.rs`, `pages/settings/`, `pages/verdict.rs`, `pages/frame.rs`, `site/`
- **Stays: brand, library** `brand/`
- **Stays: sheet, pure** `sheet/`
- **Stays: public side** `public/`
- **Stays: visits** `visits/`
- **Stays: notices** `notices/`
- **Stays: engine** `engine/agent/`, `engine/owner_alerts.rs`, `engine/chat.rs`, `engine/brief.rs`, `engine/brief_today.rs`, `engine/desk.rs`, `engine/store/brief.rs`, `engine/proactive.rs`, `engine/store/proactive.rs`
- **Stays: fleet net** `fleet-net/`
- **Stays: providers** `providers/disk/`, `providers/fleet_http/`
- **Stays: languages, library** `languages/lib.rs`
- **Stays: plans** `plans/`
- **Stays: views** `views/`
- **Stays: assistant** `assistant/`
