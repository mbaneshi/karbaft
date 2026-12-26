# Channels module, slice S3 (send by hand) Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** A `channels` module where a person opens a conversation with a CRM contact over SMS or Bale, sends and replies by hand under the CRM's rules, and sees each message's real stage (queued, sent, delivered, not delivered, unknown, failed), with nothing received yet.

**Architecture:** A non-default compile-time module crate (`crates/modules/channels`) with two sealed record types (thread, message), five commands and one dashboard screen. Every send goes through `karb_module_crm::direct` (consent, opt-out line, quiet hours, daily cap) and so through the kernel outbox; a message keeps only the outbox row id and reads its stage from `sdk::outbox::progress`, never a copy. Inbound (S5 Bale, S4 SMS) plugs into the same records later through the intake (#1376).

**Tech Stack:** Rust (karb-core SDK, sqlx/SQLite, schemars), SvelteKit dashboard (TypeScript, vitest).

**Spec:** `docs/superpowers/specs/2026-12-24-channels-module-design.md` (r4, approved by the founder 2026-12-25; decisions D0–D9 in §8). Read §6.1, §6.2, §6.5, §6.6, §6.7 before starting.

## Global Constraints

- Module id `channels`; cargo feature `channels`, **not default**, in `crates/modules/all/Cargo.toml` and `crates/server/Cargo.toml` (D0: not in karbaft.ir's build until its privacy text covers it).
- `module.toml`: `requires = []` (spec §6.1). Channel availability is read by the screen from `GET /v1/overview` (`services.sms.configured`, `services.bale.own_bot`); modules cannot see capabilities.
- Retention: `RETENTION_DAYS = Some(180)` on both record types (D4, the founder's choice).
- Both record types go in `WITHHELD_TYPES` of `crates/server/tests/home_export.rs`; never in `home::RECORD_TYPES`.
- Message bodies and addresses never appear in events, logs, errors or `x-agent`; events carry names and ids only.
- Every send uses `karb_module_crm::direct`; no module code calls `sdk::outbox::enqueue` directly.
- Agents' sends are `Autonomy::Ask` (a proposal); humans need permission `channels:send`; reads need `channels:read`.
- Bale sends only to a chat that has written to this site's own bot first: refused with `needs_started_chat` (spec §6.5). In S3 nothing is received yet, so every Bale send is refused with that code; S5 lifts it.
- Refusals are codes stored on the message (`refused`), shown on screen, never a silent drop.
- Persian RTL UI, Jalali dates, mobile width first; no foreign assets.
- No kernel change in this slice. The pinned provider (S2b) is not needed until SMS replies to inbound texts (S4).

## Review Focus

1. **The same person typed three ways** (`09121234567`, `+989121234567`, `989121234567`): one thread, not three. Pinned in Task 4 (`same_number_three_ways_is_one_thread`).
2. **A double tap on send:** one message, not two. Pinned in Task 7 (`send_button_is_disabled_while_sending`); the server stays at-least-once as #607 says.
3. **A contact deleted after messages were sent:** the thread still opens, shows "contact removed", sends are refused with `no_contact`. Pinned in Task 5 (`reply_after_contact_deleted_is_refused`).
4. **An outbox row that is gone** (deleted brief, restored older backup): the message shows stage `unknown`, the screen does not fail. Pinned in Task 6 (`missing_outbox_row_reads_as_unknown`).
5. **A long Persian text with the opt-out line added** going over 400 characters: refused `body_too_long` before anything is queued, counted in characters not bytes. Pinned in Task 4 (`persian_body_over_limit_is_refused`).

---

### Task 1: The crate, its records and its wiring

**Files:**
- Create: `crates/modules/channels/Cargo.toml` (like `crates/modules/charges/Cargo.toml`, plus `karb-module-crm = { path = "../crm" }`)
- Create: `crates/modules/channels/module.toml` (`id = "channels"`, `label = "گفتگوها"`, `requires = []`, `provides = ["channels"]`)
- Create: `crates/modules/channels/src/lib.rs`, `crates/modules/channels/src/records.rs`
- Modify: `crates/modules/all/Cargo.toml` (optional dep + feature `channels = ["dep:karb-module-channels"]`), `crates/modules/all/src/lib.rs` (`#[cfg(feature = "channels")] modules.push(Box::new(karb_module_channels::Channels));`), `crates/server/Cargo.toml` (`channels = ["karb-modules/channels"]`), workspace `Cargo.toml` members if listed there
- Modify: `crates/server/tests/home_export.rs` `WITHHELD_TYPES`: `("channels_thread", "who a business talks to, by phone or Bale")`, `("channels_message", "what customers and the business wrote")`
- Modify: `.github/workflows/ci.yml` `cad` leg's `--features mcp,karb-server/charges` → add `,karb-server/channels`, so the export lock and kernel suites run with it
- Test: `crates/modules/channels/tests/records.rs`

**Interfaces:**
- Produces: `pub struct Channels;` (impl `Module`); `pub struct Thread` (TYPE `channels_thread`, table `channels_channels_thread`) with fields `channel: String` (`sms`|`bale`), `account: String` (`""` until inbound sets it), `address: String` (E.164 phone or Bale chat id), `contact_id: Option<String>` (`x-ref` `crm_contact`), `state: String` (`open`|`waiting`|`closed`), `last_in_at: Option<String>`, `last_out_at: Option<String>`, `unread: u32`, `assignee: Option<String>`; `pub struct Message` (TYPE `channels_message`) with `thread_id`, `direction` (`in`|`out`), `body`, `kind` (`text`), `origin` (`customer`|`human`|`agent`|`rule`|`code`), `proposal_id: Option<String>`, `purpose: Option<String>` (`service`|`marketing`), `provider_ref: Option<String>` (inbound only), `outbox_id: Option<String>`, `refused: Option<String>` (outbound only).
- `x-agent` readable: thread `channel`, `state`, `last_in_at`, `last_out_at`, `unread`, `contact_id`; message `direction`, `origin`, `kind`. Never `address` or `body`.

- [ ] **Step 1: Write the failing tests** in `tests/records.rs`: `both_types_are_registered` (the module's definitions include `channels_thread` and `channels_message`), `both_types_keep_180_days` (`RETENTION_DAYS == Some(180)` for both), `address_and_body_are_not_agent_readable` (`agent_fields()` excludes `address` and `body`).
- [ ] **Step 2: Run** `cargo test -p karb-module-channels --test records` — expect compile failure (crate missing).
- [ ] **Step 3: Implement** the crate, both records and the wiring above. `register` holds only `m.entity::<Thread>()` and `m.entity::<Message>()` for now.
- [ ] **Step 4: Run** `cargo test -p karb-module-channels --test records` (PASS), then `cargo test -p karb-server --features channels --test home_export --test reserved_module_prefixes` (PASS) and `cargo test -p karb-modules --features channels --test features` (PASS).
- [ ] **Step 5: Commit** `feat(channels): the module, its two records and its build feature`.

### Task 2: Seal the records

**Files:**
- Create: `crates/modules/channels/src/guard.rs` (pattern: `crates/modules/crm/src/guard.rs`, much smaller)
- Modify: `crates/modules/channels/src/records.rs` (entity hooks), `src/lib.rs` (`m.setup(guard::SETUP)`)
- Test: `crates/modules/channels/tests/guard.rs`

**Interfaces:**
- Produces: `pub(crate) const SETUP: &str` creating `channels_seal (kind TEXT NOT NULL)` and clearing it at boot; `pub(crate) async fn sealed(tx: &mut SqliteConnection, kind: &str) -> Result<(), CommandError>` that writes a seal row the next entity hook must consume; `pub(crate) async fn check_consumed(tx: &mut SqliteConnection) -> Result<(), CommandError>` that fails the command if a seal is left.
- Rule: every `on_created` / `on_updated` / `on_deleted` of both types refuses unless it consumes a seal (`anyhow!("channels: written only by its own commands")`). So the generic `/e/channels_*` create, update and delete cannot write either type.

- [ ] **Step 1: Write the failing tests:** `generic_create_of_a_message_is_refused`, `generic_update_of_a_thread_is_refused`, `generic_delete_of_a_message_is_refused` (each through the testkit's generic entity command, expecting an error and no row change), and `a_sealed_write_goes_through` (a test-only helper that seals then creates).
- [ ] **Step 2: Run** `cargo test -p karb-module-channels --test guard` — expect FAIL (writes succeed).
- [ ] **Step 3: Implement** `guard.rs` and the hooks.
- [ ] **Step 4: Run** the same command — PASS.
- [ ] **Step 5: Commit** `feat(channels): only the module's own commands write threads and messages`.

### Task 3: What the CRM must offer

**Files:**
- Modify: `crates/modules/crm/src/direct.rs`, `crates/modules/crm/src/lib.rs` (exports)
- Test: `crates/modules/crm/tests/direct_channels.rs`

**Interfaces:**
- Produces in `karb_module_crm::direct`:
  - `pub async fn contact_by_phone(conn: &mut SqliteConnection, phone: &str) -> Result<Option<String>, CommandError>`: the id of the one `crm_contact` whose `phone` matches by the same number keys `said_no` uses; `None` for zero or several.
  - `pub async fn contact_by_bale_id(conn: &mut SqliteConnection, chat_id: &str) -> Result<Option<String>, CommandError>`: same, on `bale_id`.
  - `pub async fn send_bale(conn: &mut SqliteConnection, ctx: &Ctx, source: &str, contact_id: &str, chat_id: &str, body: &str) -> Result<Result<String, &'static str>, CommandError>`: refuses `do_not_contact` when the contact or its business is closed, `body_too_long` over `MAX_SMS_CHARS`, then `limits` (quiet hours, daily cap); else `queue(conn, ctx, source, "bale", chat_id, body)` and returns the outbox id. No opt-out line on Bale (the user can block the bot).
  - `pub async fn contact_flags(conn: &mut SqliteConnection, contact_id: &str) -> Result<Option<ContactFlags>, CommandError>` with `pub struct ContactFlags { pub phone: Option<String>, pub bale_id: Option<String>, pub do_not_contact: bool, pub offers_ok: bool }`; `None` when the contact is gone.
- Consumes: existing `send_sms`, `check_sms`, `queue`, `limits`, `said_no::closed`.

- [ ] **Step 1: Write the failing tests:** `phone_lookup_matches_any_format` (`09121234567` stored, `+989121234567` asked → found), `phone_lookup_with_two_matches_is_none`, `bale_lookup_finds_one`, `send_bale_refuses_a_closed_contact` (`Err("do_not_contact")`, outbox empty), `send_bale_queues_and_counts` (one outbox row on channel `bale`, one `crm_outreach_direct` row with the given `source`), `contact_flags_of_a_deleted_contact_is_none`.
- [ ] **Step 2: Run** `cargo test -p karb-module-crm --test direct_channels` — FAIL (functions missing).
- [ ] **Step 3: Implement** the four functions in `direct.rs`.
- [ ] **Step 4: Run** it — PASS; then `cargo test -p karb-module-crm` — all existing CRM tests still PASS.
- [ ] **Step 5: Commit** `feat(crm): lookups by phone and Bale id, and send_bale under the same rules`.

### Task 4: `channels.send`, a new conversation by hand

**Files:**
- Create: `crates/modules/channels/src/send.rs`
- Modify: `src/lib.rs` (`m.command_with(|db| send::Send { db })`)
- Test: `crates/modules/channels/tests/send.rs`

**Interfaces:**
- Produces: command `channels.send`, permission `channels:send`, `AUTONOMY = Autonomy::Ask`. Input `SendInput { contact_id: String, channel: String, body: String, purpose: String }` (`channel` ∈ `sms`|`bale`; `purpose` ∈ `service`|`marketing`). Output `{ "thread_id": String, "message_id": String, "outbox_id": Option<String>, "refused": Option<String> }`.
- Produces (crate-internal, reused by Task 5): `pub(crate) async fn open_thread(tx, ctx, channel: &str, address: &str, contact_id: Option<&str>) -> Result<String, CommandError>` (finds by `(channel, account, normalized address)` or creates, sealed) and `pub(crate) async fn write_out(tx, ctx, thread_id: &str, body: &str, origin: &str, purpose: Option<&str>, sent: Result<String, &'static str>) -> Result<String, CommandError>` (writes the message sealed with `outbox_id` or `refused`, sets `last_out_at` when queued).
- Rules, in order: the CRM module must be on for the site (`crm_unavailable` otherwise; spec §6.1: threads still read); contact must exist (`no_contact`); `marketing` needs `offers_ok` (`no_offers_consent`); SMS needs a phone (`needs_mobile`) and goes through `send_sms` (opt-out line added there); Bale needs a `bale_id` (`needs_bale_id`) and, in S3, is always refused `needs_started_chat` (no inbound yet: check "the thread has a message with `direction = in`"). Addresses are normalized: SMS to E.164 `+98…`.
- Event: the entity writes emit `channels_message.created` / `channels_thread.*` with ids only (the kernel does this; check no body in the event's `after`).

- [ ] **Step 1: Write the failing tests:** `sms_to_a_contact_queues_one_message` (outbox has one `sms` row whose text ends with the CRM's opt-out line; message has `outbox_id`), `same_number_three_ways_is_one_thread`, `marketing_without_consent_is_refused` (message stored with `refused = "no_offers_consent"`, outbox empty), `bale_before_the_customer_wrote_is_refused` (`needs_started_chat`), `persian_body_over_limit_is_refused` (a 390-character Persian body plus the opt-out line → `body_too_long`, outbox empty), `an_agent_send_becomes_a_proposal` (actor kind agent → a proposal, no outbox row), `no_body_in_any_event` (event log rows for this send contain neither the body nor the phone).
- [ ] **Step 2: Run** `cargo test -p karb-module-channels --test send` — FAIL.
- [ ] **Step 3: Implement** `send.rs`.
- [ ] **Step 4: Run** it — PASS.
- [ ] **Step 5: Commit** `feat(channels): send a first message to a contact by hand`.

### Task 5: `channels.reply`, with the reply window and the stop rule

**Files:**
- Create: `crates/modules/channels/src/reply.rs`
- Modify: `src/lib.rs`
- Test: `crates/modules/channels/tests/reply.rs`

**Interfaces:**
- Consumes: `open_thread`/`write_out` (Task 4), `contact_flags`, `send_sms`, `send_bale` (Task 3).
- Produces: command `channels.reply`, permission `channels:send`, `AUTONOMY = Autonomy::Ask`. Input `ReplyInput { thread_id: String, body: String }`. Output as `channels.send`. The recipient is the thread's address; nothing in the input can change it.
- D6 (the founder's default): when the actor is a **person** and the thread's `last_in_at` is within **24 hours** of now, the reply is an answer: queue through `crm::direct::queue` semantics without the opt-out line and without quiet hours, but **still refused `do_not_contact`** and counted under source `channels.reply`. Every other case (no `last_in_at`, older than 24 h, agent, rule, code) uses `send_sms`/`send_bale` with every rule. Add to `direct.rs` the one function this needs: `pub async fn send_answer(conn, ctx, source: &str, channel: &str, contact_id: &str, recipient: &str, body: &str) -> Result<Result<String, &'static str>, CommandError>` (checks only do-not-contact and length).
- D7: a contact with `do_not_contact` gets nothing, whatever the window; lifting it is the CRM contact form, not this module.

- [ ] **Step 1: Write the failing tests:** `reply_outside_the_window_carries_the_optout_line`, `reply_inside_24h_by_a_person_has_no_optout_line` (seed a thread with `last_in_at` = now − 2 h through a sealed test helper), `reply_inside_24h_by_an_agent_keeps_every_rule`, `reply_to_a_stopped_contact_is_refused_even_inside_the_window` (`do_not_contact`), `reply_after_contact_deleted_is_refused` (`no_contact`; the thread still reads), `reply_to_a_closed_thread_reopens_it` (`state` back to `open`).
- [ ] **Step 2: Run** `cargo test -p karb-module-channels --test reply` — FAIL.
- [ ] **Step 3: Implement** `reply.rs` and `send_answer`.
- [ ] **Step 4: Run** it, then `cargo test -p karb-module-crm` — PASS.
- [ ] **Step 5: Commit** `feat(channels): reply on a thread, with the 24-hour answer window`.

### Task 6: Reading threads, messages and their stages

**Files:**
- Create: `crates/modules/channels/src/views.rs`
- Modify: `src/lib.rs`
- Test: `crates/modules/channels/tests/views.rs`

**Interfaces:**
- Consumes: `karb_core::sdk::outbox::{progress, Progress, Stage}`; `progress(conn: &mut SqliteConnection, ids: &[String]) -> anyhow::Result<HashMap<String, Progress>>` (an id that is gone is left out).
- Produces: command `channels.threads` (permission `channels:read`, `Autonomy::Never`; controller ruling 2026-12-26: all three views are Never), input `{ state: Option<String>, channel: Option<String>, limit: Option<u32> }` (default 50, max 200), output `{ items: [{ id, channel, contact_id, contact_name, address_masked, state, unread, last_at, last_preview_masked }] }` newest first; command `channels.thread` (`channels:read`), input `{ thread_id: String }`, output `{ thread: { id, channel, address_masked, state, unread, last_in_at, last_out_at }, contact: { id, name: String | null } | null, messages: [{ id, direction, origin, body, at, stage, why, refused }] }` oldest first, at most the latest 200. `stage` is the `Stage` from `progress` for `outbox_id`; `"unknown"` when the row is gone; `null` for inbound; `"refused"` when `refused` is set. Command `channels.mark_read` (`channels:read`, sealed update `unread = 0`).
- `address_masked`: first 4 and last 2 digits (`0912…67`); bodies are returned only by `channels.thread` to a holder of `channels:read`.

- [ ] **Step 1: Write the failing tests:** `stage_follows_the_outbox` (send, then the testkit's outbox delivery with a fake SMS provider that reports delivered → `stage = "delivered"`), `undelivered_shows_why` (`why = "fake:11"`), `missing_outbox_row_reads_as_unknown` (delete the outbox row directly → `"unknown"`, no error), `refused_message_reads_as_refused`, `threads_list_masks_the_address`, `a_role_without_channels_read_is_refused`.
- [ ] **Step 2: Run** `cargo test -p karb-module-channels --test views` — FAIL.
- [ ] **Step 3: Implement** `views.rs`.
- [ ] **Step 4: Run** it — PASS.
- [ ] **Step 5: Commit** `feat(channels): read threads and the real stage of each message`.

### Task 7: The screen

**Files:**
- Create: `web/dashboard/src/routes/channels/+page.svelte`, `web/dashboard/src/routes/channels/Thread.svelte`, `web/dashboard/src/routes/channels/menu.ts`, `web/dashboard/src/routes/channels/logic.ts`, `web/dashboard/src/routes/channels/channels.test.ts`
- Create: `web/dashboard/src/lib/api/channels.ts`, `web/dashboard/src/lib/messages/channels.ts` and `web/dashboard/src/lib/messages/en/channels.ts`
- Modify: `web/dashboard/src/lib/messages/guides.ts` and `en/guides.ts` (an entry for `/channels`), `web/dashboard/e2e/content.spec.ts` route list if it enumerates menu routes

**Interfaces:**
- Consumes: commands from Tasks 4–6 through the existing command request helper (as `lib/api/outbox.ts` does), `siteOverview()` for `services.sms.configured` and `services.bale.own_bot`.
- Produces: `menu.ts` exporting `menu: MenuDecl = ({ entities }) => entities.some((e) => e.type === 'channels_thread') ? [{ label: CHANNELS.title, href: '/channels', icon: 'chat', order: 40, permission: 'channels:read', section: 'audience', replaces: ['/e/channels_thread', '/e/channels_message'] }] : []`; `logic.ts` exporting `tick(stage: string | null): { mark: string; tone: 'muted' | 'ok' | 'warn' | 'bad' }` with `queued → '…'`, `sent → '✓'`, `delivered → '✓✓'`, `unknown → '?'`, `undelivered → '✗'`, `failed → '!'`, `refused → '⊘'`.
- Layout (spec §6.7): thread list on the right (RTL), conversation on the left, composer at the bottom; header chips `SMS ✓/✗`, `Bale ✓/✗` from the overview; "new conversation" picks a CRM contact, a channel and the purpose (`service` default). Refusal codes shown in Persian from `messages/channels.ts` (one line each: `do_not_contact`, `quiet_hours`, `daily_cap`, `body_too_long`, `needs_mobile`, `needs_bale_id`, `needs_started_chat`, `no_offers_consent`, `no_contact`, `optout_missing`). Tabs: Threads, Sent log (from `channels.threads` + `channels.thread`, filter by stage). Settings tab is not in S3. The contact's name in the thread header links to its CRM card (`/e/crm_contact/{id}`); an "open conversation" button on the CRM contact page waits for S5.

- [ ] **Step 1: Write the failing tests** in `channels.test.ts`: `tick maps every stage`, `menu shows only when channels_thread exists`, `send_button_is_disabled_while_sending` (mock the send to resolve later; second click does not call it again), `a refusal shows its Persian line`, `a channel without a provider shows its chip off`.
- [ ] **Step 2: Run** `pnpm -C web/dashboard test -- channels` — FAIL.
- [ ] **Step 3: Implement** the files above.
- [ ] **Step 4: Run** `pnpm -C web/dashboard test -- channels` and `pnpm -C web/dashboard check` — PASS.
- [ ] **Step 5: Commit** `feat(dashboard): the channels screen, send and reply by hand`.

### Task 8: Whole-branch run and the pull request

- [ ] **Step 1:** Ask `sv` for the shared build slot (one build at a time); say when it starts and ends.
- [ ] **Step 2:** Run every CI leg locally with `--no-fail-fast` (the list in `.github/workflows/ci.yml`; the `cad` leg now includes `karb-server/channels`), plus `cargo test -p karb-module-channels` and `pnpm -C web/dashboard test`. Expected: all green; a "database is locked" failure in an unrelated test is rerun alone and reported, not hidden.
- [ ] **Step 3:** Open one PR against `dev` (it touches `crates/core/tests/architecture.rs`, `crates/server/tests/kernel_invariants.rs` and `crates/server/Cargo.toml`, so the PR names them for the FD-63 second session), naming in its text: the feature is off by default and not in karbaft.ir's build (D0); Bale sends are refused `needs_started_chat` until S5; the spec and this plan.
- [ ] **Step 4:** Report the PR number to the founder and to `sv`; the release-agent merges.

---

## Later slices (outline only; each gets its own plan when its go is given)

- **S5, Bale in** (needs #1376 merged): a `bale` `InboundProvider` on `/hooks/bale/{secret}` (webhook mode, verified by the path secret; Bale's secret header is unverified) or one poll loop (onprem); `notify::poll_links` becomes the first handler (link codes), then the CRM's opt-out handler (whole-message match, one-tap undo), then a channels handler that finds or opens the thread by `(bale, bot, chat id)`, links the contact via `contact_by_bale_id`, writes the inbound message (sealed, `provider_ref` unique), sets `last_in_at`, `unread += 1`. Lifts `needs_started_chat` for that chat. Owner alert (count and channel only). Tests: linking still works in both modes.
- **S2b, pinned provider** (kernel, FD-63): `enqueue` gains an optional provider; `SmsSender` uses only it and the row waits with reason `provider_down`. Contract test run by appointments (pins nothing, no change) and channels' SMS reply.
- **S4, SMS in** (needs #1376 and S2b): smsgate `InboundProvider` for `sms:received` only, HMAC-SHA256 over body + `X-Timestamp`, 5-minute window, on the public `/hooks/smsgate/{secret}` route (D3); `channels.sms.register_hooks` command (registering the phone's webhook is the founder's go); SMS replies pinned to the line the text came in on.
- **Erasing a person** (spec §6.8): a sealed `channels.erase_contact` that deletes the contact's threads and messages, added with S5, when inbound starts storing what customers wrote.
- **Then:** S6 AI drafts (off until switched on, D5), S7 unanswered-thread rule, S8 price and metering at the outbox, S9 Kavenegar inbound. Telegram, Instagram and WhatsApp wait for the first customer.
