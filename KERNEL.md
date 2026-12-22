# Kernel ledger

The kernel is the small, stable core that every site, plugin and business package builds on. It knows nothing about any one industry.

It is not designed upfront. It is extracted from real use.

**Two levels, kept apart.** The owner's content sites (wave 0) decide what belongs in the generic **CMS core**. They are all the same kind of consumer, so they can't justify **business-kernel** primitives such as money, invoices or bookings. Those wait for real businesses in later waves (A1–A7).

## Rules

- **Two to enter, three to freeze.** A capability enters the kernel as `proposed` at its second real consumer; its interface may still change. It is `admitted` (frozen) when a third consumer uses it without changing the interface. With one consumer it stays inside that module. Full catalog and build order: [`docs/PRIMITIVES.md`](docs/PRIMITIVES.md).
- **Review date.** Every `proposed` primitive carries a review date 60 days after it entered. No third consumer by then means deciding again whether it belongs in the kernel.
- **One line of justification.** Each admitted primitive states what it does and why it belongs in the kernel rather than in a plugin. If that line can't be written, it isn't kernel.
- **Never break the ABI.** The public API (`/v1/...`) and event schemas change only through versioning and deprecation.
- **Size alarm.** More than about 15 admitted primitives means application logic is leaking in.

## Admitted

| Primitive | What it does | Why it's kernel | Consumers | Admitted |
|---|---|---|---|---|

## Proposed

In the kernel with two consumers; interface may still change. Each row carries its review date.

| Primitive | What it does | Consumers | Review by |
|---|---|---|---|
| Event log | Append-only, hash-chained record of every change with before/after ([ADR 0005](docs/adr/0005-event-log.md)) | settings, entity stores (site, leads, faq), changesets | 2027-02-05 |
| Commands + Policy | Every action is a typed Command checked by a deny-by-default Policy, with agent autonomy levels ([ADR 0006](docs/adr/0006-commands.md)) | settings, generated entity commands (site, leads, faq), `page.*` (including `page.change`), `changeset.*` | 2027-02-05 |
| Ctx (Clock, IdGen) | Time and ids reach code only through a context, never globals | every write path (settings, entity stores, outbox, changesets) | 2027-02-05 |
| Entity store | A Rust struct → table, JSON Schema, validated optimistic-locked storage and generated create/update/delete Commands | `site` (page, post), `leads` (lead), `faq` (faq_item) | 2027-02-05 |
| Module registry | A module declares manifest, entities, settings and commands once; the registry builds tables, guarded commands and per-site enablement | `site`, `leads`, `faq` | 2027-02-05 |
| Erased commands | Typed Commands exposed uniformly (`/v1/commands`, `/v1/agent/tools`) via a type-erased registry | `/v1/commands`, `/v1/agent/tools`, the agent toolbox, changeset approval | 2027-02-05 |
| Module public pages | A module declares pages (address, read-only loader, template, optional intake entity), ships templates and sitemap entries; boot-checked, served by the server without naming the module ([ADR 0026](docs/adr/0026-module-public-pages.md)) | `shop` (`/products`, `/products/{slug}`); planned second: booking's `/b/` pages | 2027-03-13 |
| Binding: public sources a page block reads | A source is a named public read declared in code (module or server) over a record without personal data, with declared fields, filters and a maximum; a block's Definition gives its default binding, `bind` replaces it; the kernel projects and limits every read ([ADR 0036](docs/adr/0036-binding.md), #670) | the posts block (`site.posts`); the shop's `shop_products` (`shop.products`) | 2027-02-18 |
| Action: what a page block runs | A block whose Definition acts (the form) may carry `on.submit`: `<target>.intake` of a registered intake record that agrees with its target, its input as paths into the posted form; paths are the only expressions; one visitor path and one table of field messages serve the form block and module pages ([ADR 0036](docs/adr/0036-binding.md), #670) | the form block; module pages' request forms | 2027-02-18 |
| Jobs | A module or the kernel declares a command to run on an interval, or schedules one to run once at a set time on its own transaction; jobs run in three lanes, retry with back-off, report progress and can be stopped; the kernel keeps their state, pauses and lists them ([ADR 0031](docs/adr/0031-jobs.md), [ADR 0042](docs/adr/0042-jobs-once-lanes-progress.md)) | `appointments` (`appointments.due` hourly, `appointments.low_slots`, each hold's expiry and each reminder), `crm` (`crm.pulse`), the kernel (`outbox.send`, `payment.reconcile`, `wallet.hold.sweep`, each wallet hold's expiry, `proposal.sweep`, `inbox.notice`) | 2027-02-18 |
| Proposals | One store for a command a non-human wants and a person decides; the approver executes ([ADR 0037](docs/adr/0037-proposals-and-the-inbox.md)) | the engine's approvals (one consumer today; next: the chat assistant in stage 2b) | 2027-02-19 |
| Inbox | One read over what waits for a person, by source ([ADR 0037](docs/adr/0037-proposals-and-the-inbox.md)) | proposals, page changesets, `crm` drafts | 2027-02-19 |
| Document | One version per saved change of a document, kept beside its owner's row and numbered with the owner's version; history, open, revert (a new version through the owner's save path) and keep; retention keeps pinned, newest 20 and under 90 days ([ADR 0043](docs/adr/0043-documents.md), #725) | pages (`page`), the theme (`settings:theme`) | 2027-02-19 |
| Definition | One checked table of `x-` keywords; blocks and records described in one format, each with a version ([ADR 0032](docs/adr/0032-definition-vocabulary.md), #670) | page blocks (`site`, `shop`) and records (every entity module) | 2027-02-18 |
| Node | One envelope for anything visible, walked one way; a page stays stored as sections holding blocks ([ADR 0033](docs/adr/0033-node.md), #670); blocks hold children inside today's sections; containers declare what they accept ([ADR 0038](docs/adr/0038-layout.md), #670); a piece instance carries `version` and holds `slot` fills ([ADR 0039](docs/adr/0039-compositions.md)) | page sections and blocks; the header and footer slots | 2027-02-18 |
| Change | One list of operations on a page, applied and checked on the server ([ADR 0034](docs/adr/0034-change.md), #670); twelve kinds (`add`, `remove`, `move`, `set`, `style`, `variant`, `bind`, `on`, `unwrap`, `wrap`, `pin`, `detach`); new containers and new pieces only while the site's `layout` switch is on ([ADR 0038](docs/adr/0038-layout.md), [ADR 0039](docs/adr/0039-compositions.md)) | the dashboard page editor (its outline, at any depth); the assistant's changesets | 2027-02-18 |
| Composition | A piece: a Definition version with a body, props, slots and repeats; stored immutable per version; linked by pin or detached; checked by expansion with the page's own checks ([ADR 0039](docs/adr/0039-compositions.md), #670) | the site library (`composition` rows, `composition.save`); packs (`compositions`) | 2027-02-21 |
| Scale | Design values as named steps, per site ([ADR 0035](docs/adr/0035-scale.md), #670) | the derivation (every site); the ten looks; the breakpoints of `base.html`; section and block style (stage 3b); container style (5b) | 2027-02-18 |

Moved from Candidates on 2026-12-07 with the Architecture Baseline v1.0 (`docs/architecture/ARCHITECTURE_BASELINE.md`). None is `admitted` yet: module-qualified identifiers (ADR 0022) and the SDK boundary (baseline §7) will still change their interfaces in H1.

## Candidates

Primitives that M1 and S1 actually needed. "Needed by" lists the code that uses each one. That is not a count of consumers: most candidates have exactly one real consumer so far, and row 1 ([`docs/PRIMITIVES.md`](docs/PRIMITIVES.md)) brings the second.

| Primitive | What it does | Needed by | Notes |
|---|---|---|---|
| Settings registry | A Rust struct → JSON Schema with `x-label`/`x-widget` → generated dashboard form, validated, optimistic-locked | site settings (M1); the `layout` group, the page builder's switch ([ADR 0038](docs/adr/0038-layout.md), #670) | Next consumers: content types (M2), plugin settings (M3 analytics) |
| Event bus | In-process broadcast of domain events after commit | live config reload (M1) | Next: plugin hooks (M2), analytics (M3) |
| Auth / session | argon2id passwords, opaque session cookie whose token is stored only as a hash; a one-time owner setup link (`setup_link`, token stored only as a hash, 72 h, `POST /v1/auth/setup`) sets a new owner's first password | dashboard login (M1); provisioned sites' owners (#201) | Phone + OTP landed with #192 (#376): `core::otp` and `core::phone_signin`; codes go out through the SMS providers (and Bale when linked) |
| Persian text | `normalize_on_save` (ي/ك only) and `search_key` ([ADR 0004](docs/adr/0004-persian-text.md)) | settings strings (M1) | First search consumer: content (M2) |
| Capability seam | Providers (e.g. SMS) reach modules only through a trait in `Capabilities`, so a second provider can be added for failover | `sms` trait + contract harness | One consumer so far; the first real adapter (Kavenegar) is the second |
| Site model | Pages built from typed blocks (props validated by JSON Schema), blog posts and theme tokens (settings group `theme`); a built-in kernel module (S1-R1) the public renderer reads. The base catalogue lives in `crates/modules/blocks` ([ADR 0041](docs/adr/0041-catalogue-out.md), #670); the kernel keeps the contract | the `professional` starter pack (S1), through the public renderer and the dashboard block editor | One consumer: one pack, one business archetype. The next pack is the second. Blocks are built in, not yet pluggable |
| Intake entities + visitor actor | An entity declares `INTAKE_FIELDS`; a `<type>.intake` command keeps only those, runs as the anonymous `visitor` actor (Auto commands only) and is logged as `visitor` | `lead` via the public form route `POST /f/{slug}/{block}` (S1) | Retention declared per entity (`RETENTION_DAYS`); the retention sweep purges expired rows at start-up and then daily (H0-4) |
| Outbox | Messages enqueued inside the business transaction, delivered by a worker with retry and backoff; delivery bookkeeping is not event-logged (S1-R2) | lead notification to the owner, Bale chat-link confirmation (S1); owner alerts fanned out to Bale and SMS by `notify::owner` (#209) | Two channels (`bale`, `sms`); the channel list is a closed table in `outbox.rs`, so a new channel is a kernel change |
| Messenger capability | `send` + `updates` behind a trait in `Capabilities`, with `FakeMessenger` for tests | Bale provider (S1): outbox delivery and the `getUpdates` link poller | Second provider (e.g. SMS-as-messenger or a platform bot via the control plane) would test the interface |
| `ai` capability | `complete(messages, tools)` behind a trait in `Capabilities`, with failover across `[[ai]]` providers and `FakeAi` for tests; every request is redacted first | the owner's agent (S2) | One consumer so far; a second provider (a local model) is the second. The key is a secret, never logged |
| Changeset | A batch of queued commands, simulated against current state, previewed privately, then approved or rejected by a human; the approval runs the commands one by one (S2-R3) | the agent's page edits (S2) | One consumer: the agent. A second would be bulk imports or scheduled jobs |
| Redactor | Swaps mobile numbers, emails and card numbers for numbered placeholders before an AI call and restores them in the reply and tool arguments (S2-R5) | the agent turn (S2) | One consumer. National ids are not redacted: they look like rial prices |
| `ModuleBuilder::store_commands` hook | A module registers a closure that builds extra commands once the entity stores exist | the `changeset.*` and `page.*` block-edit commands in the site module (S2) | One consumer: the site module. A second module with store-backed commands would test it |
| `ai_invocation` telemetry | One content-free row per model call: provider, model, tokens, estimated cost, list price, charge, latency, outcome and error category, and the names of offered tools it called (any other name is stored as `unknown`); never a prompt, reply or key. Written by the agent turn (`run_turn_inner`), append-only, kept 400 days, read through `GET /v1/ai/invocations` | the agent turn, the dashboard's AI calls view (AI observability) | One consumer so far. A second would be any other module that calls `ai` |
| `bot_turn` replay record | One row per chat turn, keyed by `owner_sub:turn_ref` (the client's message id scoped to the linked user), so a retried message replays the stored reply instead of spending again; a failed or crashed turn deletes its own `running` row. Swept at 90 days with `agent_message` | `POST /v1/bot/chat` (chat link) | One consumer so far: the chat link |
| Chat link (`bot_link`) | A signed-in user gets a one-time code `<prefix>-<6 digits>` (`POST /v1/bot/link-codes`) and lists or revokes their links (`GET`/`DELETE /v1/bot/links`), all dashboard session routes. Redeeming the code (`POST /v1/bot/links/redeem`) binds an external chat to that user and returns a bearer token; redeem and `POST /v1/bot/chat` are server-to-server (code or bearer token, no `Origin`). Only `chat` needs a wallet row, unless `[bot] require_wallet = false` | the shared Bale bot through the hub (FD-30) | One consumer so far. A second messenger or client would test the interface |
| Language (`text::Lang`) | Which language a text is in decides how it is saved: closed list, `languages` setting, the record's own language ([ADR 0028](docs/adr/0028-language-layer.md)) | the save rule for entities and settings (slice 1) | Two consumers: the save rule (slice 1) and the translation store (slice 2a, `site::translatable`, `translation`) |
