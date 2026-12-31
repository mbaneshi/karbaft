# Next rows: Wallet's shop front, Notices and inbox, Studio

31 December 2026, code read on `train/b2` `d9f7a3ec9`. **Nothing is moved, nothing was tried.**

Measured with `LEAVES_ROW="<row>" cargo test -p karb-core --test leaves_map -- --nocapture`, and `wc -l`.
All three give the written numbers: 256 / 21 / 5, 678 / 13 / 21, 619 / 17 / 0 (lines / doors / calls).
The counter sees lower bounds: it does not list the `routes` lines in `api/mod.rs` for `wallet`, `inbox`, `outbox`, `studio`.

## What an address can do on this base (all three rows meet it)

- Served: `GET` that takes nothing. `POST` and a body are not built (`addresses.rs`, `Request::body`).
- Its query is filled for a public page only, so `?limit`, `?before`, `?story`, `?trackId` do not arrive.
- It answers a template page, a redirect, or JSON with a success status. No bytes, no own headers, no request headers but the user agent.
- It cannot read `ctx`: what needs the caller runs as a command.
- A refusal is one of the kernel's; there is none with a module's own code and status.
- `Who::Person` asks for **any one** of the rights it names, and must name one.
- `POST /v1/commands/{name}` runs any registered command today.

---

## Wallet's shop front: not whole. First an address for the gateway's return (query, same-site redirect) and a command that settles

`server/api/wallet.rs` 88, `server/pay.rs` 168.

**Shared program, not a module.** No feature, no switch: the four addresses are on every site and `pay` is a built-in part.

### Doors (HTTP)

| Door | Who calls it | What replaces it | Missing |
|---|---|---|---|
| `GET /v1/wallet` | dashboard: wallet, usage, home, unlock screens; view read `wallet.status` | a reading command, and an address that runs it | the command; the price list from config; which features this build sells (`modules.list`, `is_built_in`) |
| `GET /v1/wallet/ledger` | usage screen | a reading command with `before`, `limit` | the command; the query |
| `POST /v1/wallet/topup` | wallet screen | `POST /v1/commands/wallet.topup_request`: the same registry call | nothing; the screen's address changes |
| `GET /pay/callback` | the payment gateway, in the payer's browser | an address for anyone holding a visitor right | the query; a command that settles (only `payment.reconcile` exists); the intent's state and its purchase as reads; a redirect on the same site (`Leave` is described as "to another site", unsure) |

### The 21 names

| Names | Used for | What replaces it |
|---|---|---|
| `AppState`, `CurrentUser`, `Problem`, `Decision` | the web layer | `Address`, `Who::Person(["wallet:read"])`, `Refuse` |
| `wallet::status`, `ledger`, `prices` | the two reads | reading commands, in the kernel or through a door to it |
| `entitlement::Purchase` | `may_spend` reads its permission | the permission's text |
| `Config` | `base_url` for the return, `wallet.prices` | a site fact and a setting; `Site` has neither |
| `Payments`, `TopupRequest`, `Reconcile`, `Purpose`, `Settlement`, `Capabilities` | building the payments and their commands | stays wiring of the host and kernel: a program cannot build these through the sdk |
| `WalletSink`, `wallet::topup_tx` | `CoreWallet`, joins payments to the wallet | move beside `payment.rs` in the kernel |
| `ExpireHold`, `SweepHolds` | registering the kernel's commands | the kernel registers its own, as `Gate` and `SettingsStore` do |
| `plans::purchase_for_intent`, `receipt_path` | sending a buyer to the receipt | the settle command answers where to go; `receipt_path` is the Members and plans row's |

Also, not counted: a query of `payment_intent` in `settled_status`.

### The 5 calls

| Call | From | What replaces it |
|---|---|---|
| `may_spend` | `api/daftar.rs` | the permission check where it is asked |
| `api_routes` | `api/mod.rs` | gone with `POST /v1/wallet/topup` |
| `callback_routes` | `app.rs` | the address |
| `payments` | `app.rs` | stays with the host |
| `register` | `app.rs` | `ModuleBuilder`, as today (`part!("pay", ..)`) |

---

## Notices and inbox: not whole. First a decision: the kernel itself sends the owner's notice

`server/api/inbox.rs` 35, `server/api/outbox.rs` 48, `server/sms_alarm.rs` 120, `core/inbox.rs` 171, `core/notify.rs` 304.

`core/entitlement.rs` and `core/record_hook_calls.rs` call `notify::owner` / `owner_via`, and `core::sdk` hands both to modules.
A program outside the kernel cannot be called by it: `owner` stays in the kernel, or gets a kernel contract the program fills.

**Shared program, not a module.** No feature, no switch: served and sent on every site.
(A module's inbox source reads nothing while that module is off; the list itself stays.)

### Doors (HTTP, commands, loops)

| Door | Who calls it | What replaces it | Missing |
|---|---|---|---|
| `GET /v1/inbox` | dashboard: inbox and agent screens, view read `inbox.waiting` | a reading command `inbox.waiting`, and an address that runs it | a door to the gathered sources (proposals, changesets, modules'); `no-store` (an address sets it for a person); an address open to any signed-in person, since `Who::Person` must name a right |
| `GET /v1/outbox/failures` | outbox screen; `karb status` names it in its text | a reading command over `sdk::outbox::not_gone_out` (in the sdk) | the command; the query `limit` |
| `notify.link_code` | the `bale_link` widget | as today | nothing: built-in part `hooks` registers it; the code table needs `setup` or the kernel's table |
| `inbox.notice` | a `kernel` job | `m.command_with` + `m.job` | the sources door; the brief wraps them (`brief.rs`, `notice_inbox`); the job's module name changes |
| Bale link poll, every 3 s | `app.rs` loop | a job, or a loop door | a module has no messenger and no such loop; writing `bale_chat_id` (a module only reads settings) |
| SMS alarm, every 30 s | `app.rs` loop | a command over the gateway's health | the health lives in `SmsGate`, which a module is not handed |

### The 13 names

| Names | Used for | What replaces it |
|---|---|---|
| `AppState`, `CurrentUser`, `Problem`, `Decision` | the web layer | `Address`, `Who`, `Refuse` |
| `begin_write_in`, `eventlog::append`, `NewEvent` | link code, link, notice, alarm | `db.write(NAME)` and `audit`; `audit` takes no free text, these events hold none |
| `Commands` | registering `inbox.notice` | `m.command_with` |
| `SettingsGroup`, `SettingsStore` | the group `notify`; linking writes it | `m.settings`, not merged; its naming rule does not list `notify` as a kept name; a write door for the link |
| `SiteSettings` | the site's name in the confirmation | a fact of the site; `Site` has no name |
| `text::search_key` | the typed code, Persian digits | export it, or the program's own |
| `Capabilities` | the messenger | a door to the port |

Also, not counted: queries of `event_log`, `settings` and `notify_link_codes`.
`inbox_item.rs`, the contract, already stands in the kernel.

### The 21 calls

| Name | From | What replaces it |
|---|---|---|
| `owner`, `owner_via` | `entitlement.rs`, `record_hook_calls.rs`, `sdk.rs` (2), `engine_alerts.rs` | the kernel contract above |
| `NotifySettings` | `app.rs`, `brief.rs`, `api/brief.rs`, `api/colleagues.rs`, `api/onboarding.rs`, `status.rs` | a declared contract: "is a notice channel set", "this person's channel" |
| `Inbox` | `app.rs`, `brief.rs` | a kernel door that gathers, or a declared contract |
| `INBOX_LIMIT` | `brief.rs`, `api/brief.rs` | the same contract |
| `InboxSource` | `app.rs` | already the kernel's (`inbox_item`) |
| `LinkCode` | `hooks.rs` | the program registers it |
| `has_live_code`, `poll_links` | `app.rs` | the program's own job |
| `sms_alarm::look` | `app.rs` | the program's own job |
| `sms_alarm::recorded_failing` | `status.rs` | a named read the status asks |

The brief (row "Agent and brief") uses the inbox; by `LEAVES.md` it needs a declared, counted contract. None exists.

---

## Studio: not whole. First an answer of bytes with `ETag` and 304, and a door to the site's files

`server/api/studio.rs` 466, `server/studio_brand.rs` 153. The module `studio` holds the record, `studio_composition.change` and the renderer.

**A module.** The three addresses are not served when it is off (`module.disabled`) or not built in (`cfg(feature = "studio")`).

### Doors (HTTP)

| Door | Who calls it | What replaces it | Missing |
|---|---|---|---|
| `GET .../compositions/{id}/pages/{page}/preview` | editor screen | an address of the module | PNG bytes; `ETag`, `private, no-cache`, `nosniff`; `If-None-Match` and 304; the look (below) |
| `POST .../compositions/{id}/export` | editor screen | a command `studio_composition.export`, over `/v1/commands` | files door; **two** rights (`studio_composition:write` and `storage:write`; a command has one); autonomy `never` so no agent is offered it; its own error codes |
| `GET /studio/templates/tip/starter` | list screen | an address of the module | the query `story`; which packs seeded the site (`pack_seed`, a table of the Packs row) |

When off, an address says the site's "not found" page, not `module.disabled` in JSON, and asks "module on" before the right.

### The 17 names (`docs/handover/r1.md` on `claude/row-markdown` began this list)

| Names | Used for | What replaces it |
|---|---|---|
| `AppState`, `CurrentUser`, `Problem`, `Decision` | the web layer | `Address`, `Who`, `Refuse` |
| `storage::Kind`, `SITE_SUBJECT`, `Scope`, `storage::problem` | site cap, store a page, delete on failure, read the logo | a files door in the sdk: none |
| `SiteSettings` | name, logo id | facts a module may read; `Site` has neither |
| `ThemeSettings`, `FaceId`, `Mode`, `scale::data`, `scale::row_id` | fonts and colours of a template page | the derived look as a fact, or a pure theme library |
| `begin_write_in`, `eventlog::append`, `NewEvent` | `studio_composition.exported` | `db.write` and `audit_values` in the command |

Also needed, not counted as doors:

- The site's address (`base_url`'s host): not a fact.
- Refusals: `studio.render.*` (404 or 422), `studio.export.partial` with ids, the store's own. The editor reads the `studio.render.` codes.
- Busy: today `server.busy` with 429; `CommandError::Busy` says `server.busy` with 503 (this corrects item 7 of the list in `r1.md`).
- The draw queue (`tokio`, a blocking thread) and the logo's resize (`image`) go into the crate; whether a module may hold them is unsure.

### Calls

None counted. `api/mod.rs` lists `studio::routes`; `tests/studio_queue.rs` uses `DrawQueue`.
