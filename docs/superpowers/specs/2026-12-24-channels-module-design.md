# Channels module: conversations with customers over SMS and Bale, then every other channel

Status: **draft r2, for the founder's approval** (r2 folds in `sv`'s review of 2026-12-24 against v0.18.30). Docs only; nothing is built. Extends issue #324 (unified inbox). Author: the session "Nkarbaft server diagnostics", 2026-12-24, after read-only inspection of `dev` at 32055476 and of the open draft PRs, and after a status check with `sv`.
Builds on: `2026-12-21-foreign-adapter-contracts.md` (messenger v2, inbound intake, opt-in record), `2026-12-22-foreign-channels-credentials-and-relay-rfc.md` (webhooks both ways, secrets in root-only files, hub on ger), `2026-12-22-inbound-event-intake-design.md` (the `/hooks` door), `2026-12-18-envelope-design.md` (the later single door), ADR 0023 (integration kinds), 0029 (two lanes), 0031/0042 (jobs), 0037 (proposals and the approval inbox), 0049 (subscriptions), 0050 (read projection), 0051 (workflows), 0052 (AI gate), FD-20 (prepaid wallet), FD-21 (Iranian critical path), payment gate #829/#1307/#1369.

## 1. Intent

The founder, 2026-12-24: build "the sms, whatsapp, telegram, bale, instagram dashboard in karbaft, such that we can receive things, process things, send things, log things", "for ourself, while we think how we made it such that later we can give them to our client as feature flag behind payment gateway", "modular, industry standard, solid principles, coherent on any part of other section of app: event driven, autonomous at the end, file understanding, proactive, lead, context, memory, tool, be on his own home and git repo, workflow, skill". Same day he chose: a separate `channels` module on the existing primitives, **SMS and Bale first**.

Earlier words that still govern: 13 Dec "configurable, extensible, not for me but for our customer as well"; 14 Dec "SMS, dashboard, back-and-forth messages" (#324); 22 Dec "each feature behind gate for payment"; 22 Dec relay RFC answers (event-driven both ways, own sites first).

What it does for the founder, plainly: every message a customer sends to Karbaft by SMS or Bale lands in one place, next to that person's CRM card; he (or later the agent, with his one tap) answers from there; code and rules can send too, under the same consent and limits; and everything sent or received has a status he can see.

## 2. Goals, non-goals, anti-goals

**Goals**
1. One thread per person per channel, stored in the site, linked to the CRM contact when one matches.
2. Receive: SMS through the phone gateway, Bale through the site's own bot. Event-driven, verified, de-duplicated.
3. Send: by hand from the dashboard, from code (keyed API, commands), from rules and workflows; every send through the existing outbox and the CRM's consent rules.
4. Know what happened: per message `received / queued / sent / delivered / failed`, with the reason.
5. Process: events that rules, workflows and the agent subscribe to; AI-drafted replies as proposals a person approves.
6. A module with its own id, so the payment gate can sell it per site and the wallet can meter it.
7. A shape the foreign channels (Telegram, Instagram, WhatsApp through the ger hub) plug into without changing the module.

**Non-goals (this spec)**
- Telegram, Instagram, WhatsApp adapters (drafts exist: #850, #1366, #1368, #881; they plug in later, §6.12).
- Bulk campaigns and marketing lists (the CRM notice and outreach already cover these; channels only shares their rules).
- Kavenegar inbound (slice S8; its callback format is unverified).
- Voice, files and photos in threads (envelope phases; §6.13). Text only in v1, with the attachment kind recorded so nothing is silently dropped.
- A customer-facing chat widget on the site.

**Anti-goals (would be failure even if it works)**
- A customer's text choosing a tool, a recipient or an action. Message bodies are data, never instructions.
- Message bodies or phone numbers in events, logs, the home repository, GitHub, or the control room.
- A second outbox, a second consent store, a second approval inbox, or a second Bale update poller.
- A channel or brand hard-coded in the module (channels are data, 13 Dec).
- An Iranian-lane site calling a foreign provider (ADR 0029).

## 3. Constraints

- **Lanes:** karbaft.ir is `iran`. SMS (phone gateway, Kavenegar) and Bale are Iranian and need no hub. Foreign channels reach karbaft.ir only through the hub on ger (relay RFC §9–10).
- **Platform facts (checked 2026-12-24, sources in `docs/research/2026-12-24-channel-platform-facts.md`):** WhatsApp Business Platform excludes Iranian businesses and recipients in Iran. Telegram and Instagram bots cannot message first. SMS is the only channel where the business may start a conversation freely; Bale's business API only reaches users who started the bot. The phone gateway (SMS Gateway for Android, capcom6, v1.75 on the s22) pushes `sms:received`, `sms:sent`, `sms:delivered`, `sms:failed` webhooks, signed (HMAC-SHA256 over body + timestamp), but in local mode only to `http://127.0.0.1` or to HTTPS with a trusted certificate. Advertising SMS in Iran needs prior consent and the «لغو ۱۱» line.
- **Kernel rules:** events carry names, ids and counts, never content (eventlog `safe_payload`). A kernel change needs a second session to run it (FD-63) and only `release-agent` merges. Nothing is pushed before #1369 (v0.18.30) merges.
- **Home and repository:** new record types must be listed in `WITHHELD_TYPES` or `RECORD_TYPES` (`crates/server/tests/home_export.rs`). Threads and messages are withheld.
- **Customer data is theirs:** the control room sees counts for metering and health, never messages.
- **Founder's 23 Dec rule:** no new build starts without his go. This spec is design only.

## 4. What exists today (dev, 32055476)

| Piece | State |
|---|---|
| Outbox `core/src/outbox.rs` | `enqueue(tx, ctx, channel, recipient, body)`, channels `bale`, `sms`; states `pending/sent/failed`; backoff and retry; **the provider's message id is thrown away; no delivered state** |
| SMS | `SmsSender` with failover smsgate → kavenegar. Send only. `SmsGate::delivery_state` exists, unused |
| Bale | Site's own bot (`[bale] token`) gives the messenger capability; `getUpdates` only, no webhook. `notify::poll_links` consumes updates only for 6-digit link codes and moves the offset past everything else |
| karb-hub | Shared bot for owner and staff → `POST /v1/bot/chat` (agent turn). Not a customer inbox |
| CRM | `crm_contact` (phone, bale_id, consent_note, do_not_contact, offers_ok); `crm::direct::send_sms` checks do-not-contact, opt-out line, 400 chars, quiet hours, daily cap, then enqueues. **No Bale counterpart. No lookup by phone or Bale id** |
| Intake | Drafts #839 (core: `InboundProvider`, `inbound_event`), #845 (`POST /hooks/{provider}/{secret}`), #848 (`inbound.process` job → `InboundHandler` by kind). Not merged; waiting for the founder's word |
| Primitives | Jobs (`m.job`, `sdk::at`), subscriptions (`m.on`), proposals (`Proposals::submit`, server-side only), read projection (`x-agent`), AI gate (server-side), workflows (`workflows/*.toml` in the engine folder): all on dev |
| Payment gate | `module:<id>` key, `Guarded` commands; on branch `batch/m-paid-modules` (#1369), not on dev |
| Dashboard | `web/dashboard`, menu by `routes/<x>/menu.ts`; approval `inbox/`, failed `outbox/`; no conversation screen |

## 5. Approaches

1. **A `channels` module on the existing primitives (chosen by the founder, 2026-12-24).** Its own records, commands, events and screen; receives through the intake door; sends through the outbox under the CRM's rules; reacts through subscriptions, workflows and proposals. Modular, sellable per site, reuses every primitive. Cost: depends on the intake drafts landing.
2. **Grow the CRM module to receive.** Fastest, but the CRM swells, nothing else can reuse it, and it cannot be sold separately. Rejected.
3. **Wait for the envelope spine and build on it.** Purest, but the envelope is unmerged draft code (#828, shipped dark) and not yet reconciled with the intake drafts. Rejected for now; §6.13 keeps the move cheap.

## 6. Design

### 6.1 The module

`crates/modules/channels`, manifest id `channels`, **non-default** cargo feature `channels` in `modules/all` and the server (like `content`), so no build carries it until it is named (decision D0). `requires = []`: `requires` names capabilities, not modules, and lists all of them, so naming both would switch off a site that has only its Bale bot. Each channel instead asks `caps.has("sms")` / `caps.has("messenger")` itself, and the screen says which channel is missing and why. The CRM is used as a library, the way `leads` uses `crm::direct`; while the CRM module is off or locked, threads still store and show, but contact linking and every send are refused with `crm_unavailable`. Box: customer space (one per site). The payment key `module:channels` exists as soon as the module is built on v0.18.30. Menu entry `/admin/channels`, shown when the module is on.

**States.** The `/hooks/{provider}` route belongs to the provider, not to this module: it answers whenever that provider is configured for the site. **Owner link codes and opt-out words run first, in every state** (§6.3). Only then does the module's state decide:
- on, or paid period ended: the message is stored and readable (period ended: no send, no drafts);
- never bought, or switched off by the owner: nothing is stored, and the raw hook body is cleared at once instead of after 7 days.
One test per state (on, ended, never bought, switched off), each also checking that a link code and an opt-out word still work.

### 6.2 Records

**`channels_thread`** (entity type `channels_thread`): one per (channel, account, address).
- `channel` (`sms` | `bale`, later others), `account` (which number or bot of the site; the provider's account id), `address` (phone in E.164 or Bale chat id; masked, not `x-agent`), `contact_id` (optional link to `crm_contact`), `state` (`open` | `waiting` | `closed`), `last_in_at`, `last_out_at`, `unread` (count), `assignee` (optional user).
- `x-agent` readable: `channel`, `state`, times, `unread`, `contact_id`. Not the address.

**`channels_message`** (entity type `channels_message`): one per message in or out.
- `thread_id`, `direction` (`in` | `out`), `body` (text; masked; never `x-agent` by default), `kind` (`text`, or the attachment kind recorded as `unsupported:<kind>` in v1), `status` (`received` | `queued` | `sent` | `delivered` | `failed`), `reason` (failure code, no content), `provider_ref` (the provider's message id), `outbox_id`, `origin` (`customer` | `human` | `agent` | `rule` | `code`), `proposal_id` (when an agent's draft was approved), `purpose` (`service` | `marketing`, for outbound).
- `RETENTION_DAYS = 365` (a constant in the kernel's entity contract; changing it is a code change), so both types are withheld from the home export by the existing lock.
- **Sealed like the CRM's outreach records** (`crates/modules/crm/src/guard.rs`): the generic create/update/delete commands every entity gets cannot write a message, change its direction, status or origin, or delete it; only the channels handler and commands can, through a seal row consumed in the same transaction.
- Unique on (`channel`, `account`, `provider_ref`) for inbound, so a re-delivered webhook never makes a second row.

### 6.3 Receiving

One path for every channel: **provider → `/hooks/{provider}/{secret}` (intake #845) → verified, de-duplicated `inbound_event` → `inbound.process` job (#848) → the handler for kinds `message` and `status`.**

The handler, in one transaction:
1. Finds or opens the thread by (channel, account, address).
2. Links a contact when exactly one `crm_contact` matches the phone or Bale id (a new exported CRM lookup, §6.6). No match: the thread stays unlinked and shows "add to CRM" (decision D1).
3. Writes the message (`direction=in`, `origin=customer`), bumps `unread` and `last_in_at`.
4. The entity write emits `channels_message.created` (names only), which is what everything else subscribes to. It also fires for our own replies, so **every reaction checks `direction = in` first**, or a reply would start a draft.

**Before channels sees anything** (works whether or not channels is on, bought or locked): the intake's handler for a provider first runs the kernel-level checks: a 6-digit owner link code goes to linking; opt-out words («لغو», «11», "stop"; a list in settings) set `do_not_contact` through the CRM rules. **A whole-message match only**, never a word inside a sentence; because a bare «11» can be an honest answer, the thread marks "contact closed by this message" with a one-tap undo for a person. Only then is the message handed to channels, if channels is on.
For `status` it updates the outbound message found by `provider_ref` and never moves a status backwards.

**SMS adapter** (`crates/providers/smsgate`, inbound part): implements `InboundProvider` for the phone gateway: `verify` checks `X-Signature` (HMAC-SHA256 of raw body + `X-Timestamp`) with the site's signing key and the 5-minute window; `parse` maps `sms:received` to kind `message` and `sms:sent|delivered|failed` to kind `status`. Webhooks are registered on the phone by a command (`channels.sms.register_hooks`) that calls the gateway's `POST /webhooks`, so setup is repeatable and visible.
Transport (decision D3, *default turned round after sv's review*): the phone only posts to HTTPS with a trusted certificate. Default: **the site's public, signed `/hooks/smsgate/{secret}` route** on karbaft.ir's existing certificate. The Bale webhook needs that door anyway, a customer's phone cannot join our tailnet, and Tailscale is a foreign service that should not sit on an Iranian site's critical path (FD-21). Tailscale stays the operator's admin path (sending to the phone's API), not the receiving path.
**Selling note:** SMS-in only works for a site with its own number (its own phone or its own Kavenegar line); a reply to a number shared by several sites cannot be matched to one of them. Bale with the site's own bot has no such limit.

**Bale adapter** (`crates/providers/bale`, inbound part): the relay RFC's answer 4 (event-driven, not polling) applies where the site is reachable. **One consumer of the bot's updates per site, in one of two modes** (a site setting, *builder's call recorded here*): `webhook` (default on cloud sites: `setWebhook` on `https://<site>/hooks/bale/{secret}`, verified by the bot's secret header; Telegram's `secret_token`; **UNVERIFIED for Bale**: the docs do not show it and `docs/runbooks/bale-hub-live-probe.md` has empty setWebhook rows; test on a throwaway bot before S5, and if Bale has no secret header the unguessable path secret is the only check) or `poll` (for onprem sites and any site Bale cannot reach: one long-poll loop that persists its offset and hands each update to the same intake as if it had arrived by webhook). Either way **`notify::poll_links` stops being its own loop and becomes a handler**: a 6-digit code goes to linking first, everything else to channels. No offset race, and owner linking keeps working on onprem sites. Until S5 lands, nothing changes for linking.

### 6.4 Processing (event-driven, autonomous by steps)

Everything reacts to `channels_message.created` through subscriptions (`m.on`), so each reaction is a separate, replaceable piece:
- **Notice:** the owner gets a short Bale or SMS alert through `notify::owner` (count and channel only, no text) unless they are already looking at the screen within the last minutes. Setting, default on.
- **Draft reply (slice S6), in ADR 0051's shape:** a subscription (direction `in` only) starts the workflow `channels.reply_draft`, a file in the site's engine folder. Fixed steps run first: one fixed step reads the last N messages of the thread (bodies stay out of `x-agent`; the step is server-side). Then **one model step, last**, through the AI gate with redaction, sees that text as fenced data, and its only tool is `channels.reply` for this thread. The working example is #825 (lead follow-up). Step results are kept in the run's journal, so **message text lands there: the journal is covered by the same retention and by erasure** (§6.8). Because `channels.reply` is `Ask`, the reply becomes a **proposal** in the approval inbox; the card shows the recipient and the text before the approve button (the founder's 21 Dec one-tap rule).
- **Proactive (slice S7):** a recurring job finds threads `open` with an unanswered customer message older than N hours (setting) and raises one notice or a draft. Rules are workflow files, so they live in the site's home and can be changed without code.
- **Lead:** a first message from an unknown number may create a lead (decision D1); the leads module's own follow-up rules then apply.

The customer's text is untrusted input: the workflow's tools are fixed by the workflow file, the recipient is fixed to the thread, and nothing in the body can widen either.

### 6.5 Sending

Commands (all through the existing outbox, so retries, backoff and failure screens are shared):
- `channels.reply { thread_id, body }`: the recipient comes from the thread. Humans with `channels:send` run it; agents get `Ask` (a proposal).
- `channels.send { contact_id | address, channel, body, purpose }`: for code, rules and the keyed API. `purpose=marketing` requires `offers_ok` and adds the opt-out line; `service` (a reply, a booking, a receipt) does not. Agents get `Ask`.
- **A reply stays on the thread's account** (*my call*): a reply to a text that came to the phone's number goes out through the phone, never through Kavenegar, because the customer's next answer would land on another line. If the phone is down, the message waits as `queued` with reason `gateway_down`, the owner is alerted, and the thread offers "send from the Kavenegar line instead" as an explicit, per-message choice. `channels.send` (a new conversation) may use the normal failover order. This needs the outbox's pinned provider (S2).
- **Bale sends only to a chat that started this site's bot** (*my call*): `send_bale` refuses with `needs_started_chat` unless the site has received at least one message from that chat id on its own bot. A `bale_id` typed by hand or from the shared @KarBaftBot is not enough.
- **Rules depend on who starts** (decision D6, *sv's default*): a **person's reply within a set time after the customer's last message** (default 24 h) is an answer, not outreach: no opt-out line, no quiet hours, its own daily count; do-not-contact still applies. **Everything else** (agents, rules, code, and anything outside that window) goes through `crm::direct`'s full rules: do-not-contact, opt-out line, length, quiet hours, the shared daily cap, extended with a Bale counterpart (§6.6). A refusal is a code shown on the message, never a silent drop. A customer who said stop and later asks a question is the founder's call (D7).
- Keyed API: the keyed door belongs to the `mcp` module (`/v1/api/commands/{name}`), which is not in released builds yet, and a key's change waits for the owner. So "a script sends" means **one tap per send** unless the founder decides otherwise (D8).

**Outbox change (kernel, slice S2, first):** the outbox row keeps the provider's message id (`provider_ref`), a pinned provider (`via`, optional: when set, `SmsSender` uses only that provider and the row waits instead of failing over), and a module can read a row's state by id. That is how a delivery webhook finds its message and how a reply stays on its line, and both must sit in the kernel because `SmsSender` and the outbox are there. One kernel PR, run by a second session (FD-63), coordinated with #607 (idempotency) and #499 (cancel); sending SMS with `withDeliveryReport` is part of it. **Metering** (one charge per message, FD-20) also belongs at the outbox, for every sender, not in this module; it is noted for that PR or its own, not built here.

### 6.6 Changes in the CRM module

- Exported lookups `contact_by_phone(conn, e164)` and `contact_by_bale_id(conn, id)` (indexed on the JSON fields).
- `direct::send_bale` beside `direct::send_sms`, same rules, so Bale sends share the cap and the do-not-contact list.
- `channels` shows the CRM card beside the thread and adds "open thread" to the contact page.

### 6.7 The screen

```
Channels                                      [SMS ✓] [Bale ✓]   search…
┌──────────────────────────┬─────────────────────────────────────────────┐
│ ● Ali Rezaei   SMS  2m   │  Ali Rezaei · 0912…34 · CRM card ›          │
│   "سلام، قیمت پکیج…"      │                                             │
│ ○ +98 935…71   Bale 1h   │   سلام، قیمت پکیج دندانپزشکی چنده؟   10:02  │
│ ○ Clinic Sara  SMS  1d   │                                             │
│                          │   ┌ AI draft (needs your OK) ─────────────┐ │
│ filter: all ▾ open ▾     │   │ سلام آقای رضایی، پکیج پایه ...          │ │
│                          │   │            [edit]  [approve & send]   │ │
│                          │   └───────────────────────────────────────┘ │
│                          │                           ممنون ✓✓ 10:05    │
│                          │  [ type a reply…                   ] [send] │
└──────────────────────────┴─────────────────────────────────────────────┘
 Tabs: Threads · Sent log · Settings (channels, opt-out words, quiet hours, templates)
```
- Ticks: `✓` sent, `✓✓` delivered, `!` failed with the reason on hover and a retry.
- **Sent log:** every outbound message with origin (human, agent, rule, code), status and reason; filter by channel and status.
- **Settings:** which channels are on, the gateway's health (battery, signal, last seen, from its `/health`), opt-out words, the unanswered-thread delay, reply templates.
- RTL, Jalali dates, mobile width first.

### 6.8 Logging and observability

- The message rows are the log. Audit events (`channels_message.created/updated`, `channels_thread.*`) carry names and ids only.
- Counters per channel for the control room: received, sent, delivered, failed, refused, last success. No content, no numbers.
- Metering (FD-20): at the outbox (§6.5), and the AI gate's own units for drafts.
- **Erasing a person** reaches the thread, its messages, the outbox rows, the stored hook bodies (already self-expiring after 7 days) and the run journal entries that hold their text.

### 6.9 Payment gate

`module:channels` exists once the module is built on v0.18.30 and gates the whole module when the operator sets a price; no price means free. Locked behaviour is in §6.1. Finer keys are reserved, not built: `channels.ai_drafts`, `channels.code_api`. Karbaft's own site has no price, so it is on for us.

### 6.10 Home, repository, memory, skills

- **Into the site's home repository:** which channels are on, opt-out words, templates, workflow files (`channels.reply_draft`, the unanswered rule), prompt packs. These are definitions.
- **Never:** threads, messages, contacts, phone numbers, secrets. The home-export test pins it.
- **Memory (program stage 11):** a per-contact summary written by a run, through the AI gate, stored as a record the read projection exposes, so the next draft has context without rereading the whole thread.
- **Skills (stage 10):** reply styles and Persian case sets as prompt packs, chosen per site.

### 6.11 Code and automation for the founder

The founder asked for "send SMS to our customers by code": a site key calls `POST /v1/api/commands/channels.send` once the `mcp` module is in the build; each send waits for one tap unless D8 says otherwise. The same command is what workflows and rules call. One door, one set of rules.

### 6.12 Foreign channels later

Telegram, Instagram and WhatsApp arrive as new `InboundProvider`s (on foreign-lane sites directly; for karbaft.ir through the hub on ger) that emit the same `message` / `status` kinds. Messenger v2 (#855) adds the reply window and templates; `channels.reply` asks the adapter's `window(chat)` and refuses with a code outside it. No change to records, screen or rules. WhatsApp stays foreign-lane only (Meta's rules exclude Iran).

### 6.13 Moving onto the envelope later

`channels_message` already carries what the envelope spine needs (origin, policy through `purpose`, lineage through `proposal_id` and `provider_ref`). When the envelope lands, a message becomes an envelope with a channel projection; attachments, voice and photos then follow the envelope's AI-gate rules (personal photos and voice: local model or wait).

## 7. Slices (each: one issue, one PR, the founder's go before it starts; nothing pushed before #1369 merges)

| Slice | What | Done when | Kernel? |
|---|---|---|---|
| S0 | This spec approved | Founder's yes recorded | no |
| S2 | Outbox: `provider_ref`, pinned provider, state by id, delivery reports. **First.** | Existing outbox tests unchanged; new tests; second-session run (FD-63) | yes |
| S1 | Intake lands: #839, #845, #848 as drafted (kinds `message`, `message_edited`, `other`), plus kind `status`; one handler per provider kind that does link codes and opt-out words first, then hands to channels. Channels is the first real user #839 waited for | Fake provider tests green; second-session run; the founder's word on #839 | yes |
| S3 | `channels` module: sealed records, screen, `channels.reply`/`send` by hand, CRM lookups, `send_bale` | Owner sends from a thread; status shows | no |
| S5 | Bale in: webhook (cloud) or one poll loop (onprem); `poll_links` becomes a handler | A Bale message appears; owner linking works in both modes | no |
| S4 | SMS in: smsgate `InboundProvider` on the public `/hooks` route, hook registration command | A text to the phone appears; delivery ticks move | no (registering the phone's webhook is a host step: the founder's go) |
| S6 | AI draft replies (ADR 0051 shape) as proposals; one-tap card | A draft waits in the inbox and sends on approve | no |
| S7 | Proactive: unanswered-thread job and workflow files | A stale thread raises one notice | no |
| S8 | Metering at the outbox (if not in S2) | A charge per message in the wallet | yes |
| S9 | Kavenegar inbound (after verifying its callback format) | A reply to the Kavenegar line appears | no |
| S10 | Foreign channels through the hub (existing drafts #850, #1366, #855) | Its own go per the relay RFC | — |

**First milestone (sv's suggestion, adopted): Bale both ways = S2, S1, S3, S5.** Bale needs neither the phone nor a line, and a screen that only sends shows little. SMS in (S4) follows.
**Release order:** nothing branches from dev for S2, S3 or S5 until #1369 and then the Portuguese-language PR are merged, because the latter changes `sms.rs`, `notify.rs`, `crm/direct.rs` and `outreach.rs`.

## 8. Decisions for the founder (asked one at a time, each with a default)

- **D0 Privacy text and production.** Channels keeps customers' messages and numbers for a year. Default: a non-default cargo feature, left out of karbaft.ir's build until the privacy text says so; the founder reads the new paragraph once. Before S6 the text must also name the AI provider that drafts replies.
- **D1 Unknown sender.** Default: the thread opens unlinked with an "add to CRM" button; nothing is created automatically. Alternative: auto-create a lead.
- **D2 Which Bale bot customers write to.** Default: the site's own bot (karbaft.ir's bot), so each customer site later has its own. Alternative: the shared @KarBaftBot through the hub.
- **D3 Phone gateway transport.** Default: the public signed `/hooks` route on karbaft.ir. Alternative: Tailscale HTTPS (foreign service on the path; customers' phones cannot use it).
- **D4 Message retention.** Default 365 days (a constant; changing it is a code change).
- **D5 AI drafts.** Default off until S6 is built and he switches it on.
- **D6 Reply rules.** Default: a person's reply within 24 h of the customer's last message has no opt-out line, no quiet hours and its own count; agents, rules and code keep every limit.
- **D7 Stop, then a question.** A customer who sent «لغو» later writes again. Default: the thread shows it, but nothing is sent until a person lifts do-not-contact for that contact.
- **D8 Sends from code.** Default: each keyed send waits for one tap. Alternative: the owner allows a key to send without a tap, within the daily cap.

## 9. Risks

- **The phone is a single point of failure** (it was down 14–24 Dec). Mitigation: health on the settings tab, owner alert when it goes quiet, Kavenegar failover for outbound (already there); inbound has no failover until S9.
- **Personal SIM throttling** if used for volume; marketing sends should use Kavenegar or Melli Payamak (the `purpose` field makes routing possible later).
- **Bale webhook switch** could break owner linking if done half-way; S5 moves both in one change, with a linking test in both modes (webhook and poll).
- **Duplicates** (#607): inbound is de-duplicated by the intake; outbound stays at-least-once until #607 is fixed.
- **Kernel queue:** S2 and S1 wait on a second session (FD-63) and, for #839, the founder's word.

## 10. Left to the builder

Table indexes, exact command input schemas, the screen's component split, the opt-out word list's first contents, the counters' names, and the test layout, within the rules above.
