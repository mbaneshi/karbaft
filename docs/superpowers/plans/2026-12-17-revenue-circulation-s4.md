# Revenue Circulation S4: Outreach drafts, the approval queue and channels Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** The founder turns a lead into a drafted message (from a template, with the demo tracking link), reads it in an approval queue, approves it, and the system either queues the send through a channel or, for the `manual` channel, records that he sent it by hand. Nothing is sent without his approval, "do not contact" always wins, and every send, reply and refusal is an activity with the asset tag.

**Architecture:** `crm` gains an `OutreachDraft` entity and five commands (`draft`, `approve`, `reject`, `mark_sent`, `log_reply`). A small in-module channel table names three channels (`manual`, `bale`, `sms`) and what each can do; `bale` and `sms` send through the kernel's existing transactional outbox (`core::sdk::outbox::enqueue`, which already retries and sits behind the provider capabilities), so no provider code changes. Consent, caps and quiet hours are enforced above the channels, inside `approve`. The dashboard gets one page, the approval queue.

**Tech Stack:** Rust (`crates/modules/crm`), SvelteKit dashboard (`web/dashboard`, vitest, `pnpm check`).

**Spec:** `docs/superpowers/specs/2026-12-17-revenue-circulation-design.md` §5.2 (do-not-contact), §5.4 (approval and sending), §5.8 (ports), §6 S4, §8 (legal gate). Tracking issue #415.

## Rulings that change the spec (mine, recorded here; the founder said "keep going" on 2026-12-17)

1. **"Ask" does not hold a human's click.** In the kernel `Autonomy::Ask` only stops an *agent* (`NeedsApproval`); a signed-in human runs an `Ask` command directly. So the spec's "kernel command held by the Ask path" does not give an approval queue. Instead the queue is data: an `OutreachDraft` row in state `draft`, and `crm.outreach.approve` is the founder's click. `approve` is `Autonomy::Never`, so no agent can ever approve; `draft` may be `Auto` (the later pulse drafts through it).
2. **No new port crate; the outbox is the port.** The spec's `ChannelPort` is realised as a channel table in `crm` plus the kernel outbox, which already has `bale` and `sms` channels, backoff and capabilities (`core/src/outbox.rs`). Adding a channel later means adding a row to the table (and an outbox channel in core if it needs delivery). The ger channels stay out of scope.
3. **Landlines cannot receive SMS.** S2 imports only a clinic's landline. So the first channel that can reach those leads is `manual` (the founder calls or messages by hand, the system drafts the text and logs it). `sms` and `bale` need a *contact* with a mobile (`crm_contact.phone`) or a Bale id the founder adds. The queue says so when a draft's channel has no usable recipient.
4. **The cold-SMS gate is configuration.** `sms` has `cold_contact = true` and is refused by `approve` unless the site setting `crm.cold_sms_enabled` is true. It defaults to false and the founder flips it only after reading the cold-SMS wording (§8). `manual` and `bale` need no gate.
5. **Defaults for the open values** (all settings, changeable without code): per-day cap 20, quiet hours 21:00 to 09:00 site time, one touch per contact every 14 days.

## Global Constraints

- No change in `crates/core`. Files outside `crm`, `server` tests and `web/dashboard`: `Cargo.lock` and `SYSTEM_MAP.md` only. The PR states the count. The core line budget is nearly full, so any need for a core edit stops the task and is reported.
- A raw recipient number is never put in an activity, an audit value or a log line; the queue shows it masked and the detail view reveals it (as CRM contacts do). `OutreachDraft.body` is masked in audit values.
- `do_not_contact` (a bool on `crm_business` and `crm_contact`) is checked by `approve` and cannot be overridden by any flag, setting or role.
- Every outreach activity carries the draft's `asset_tag`; a draft without an approved `growth_asset` tag cannot be approved.
- Persian-first copy in `messages.ts`; Jalali dates; no new dependency. Run the WHOLE `cargo test -p karb-server --no-fail-fast` and regenerate `docs/architecture/SYSTEM_MAP.md` before the server-side PR is ready. Reuse `CARGO_TARGET_DIR=/Users/bm/svelte-rust-stack/target`; never cold-build.

## Review Focus

1. A business or contact with `do_not_contact` is refused by `approve` with a clear code, nothing is enqueued, and a refusal is logged as an activity. [Task 3]
2. `approve` called by an agent actor is forbidden; a second `approve` on an already approved or rejected draft changes nothing and enqueues once at most. [Task 3]
3. Per-day cap, quiet hours and the 14-day re-contact rule each refuse with their own code and leave the draft in `draft`; the rules use the site clock and time zone. [Task 4]
4. `sms` is refused while `cold_sms_enabled` is false; `manual` is never gated; a landline recipient on `sms` is refused with a "needs a mobile" code. [Tasks 2, 3]
5. The draft body is filled only from the business and the opportunity's tracking link; a placeholder with no value (no demo yet) leaves the draft unapprovable instead of sending the raw `{demo_link}`. [Task 3]
6. The queue never shows a raw number and never offers «تأیید» on a draft whose checks fail. [Task 5]

---

### Task 1: Prerequisites and the `OutreachDraft` entity

**Files:**
- Modify: `crates/modules/crm/src/lib.rs`, `crates/modules/crm/src/tests.rs`, `crates/modules/crm/tests/crm.rs`
- Test: same

**Interfaces:**
- Produces: `Business.do_not_contact: bool`, `Contact.do_not_contact: bool` (both `#[serde(default)]`, in `AUDIT_VALUES`); `GrowthAsset.created_by: Option<String>` (set from `ctx.actor` by the store, not typed) and `GrowthAsset.body_file: Option<String>`; entity `OutreachDraft` (`TYPE = "crm_outreach_draft"`): `opportunity` (x-ref), `contact` (x-ref, optional), `asset_tag` (string, pattern as `GrowthAsset.tag`), `channel` (`manual|bale|sms`), `body` (text, max 1000, masked), `state` (`draft|approved|sent|rejected|failed`), `reason` (text, max 300, why drafted or why refused), `decided_at`.

- [ ] **Step 1: Write failing tests:** `do_not_contact_defaults_false_on_old_rows`, `outreach_draft_rejects_unknown_channel_and_oversized_body`, `outreach_draft_body_is_masked_in_audit`, `growth_asset_records_created_by`. Also correct the S1 `GrowthAsset` doc comment claim so it matches reality.
- [ ] **Step 2: Run** `cargo test -p karb-module-crm`; expect failure.
- [ ] **Step 3: Implement** the fields and the entity (follow `GrowthAsset`'s schema attributes; register the entity; no migration beyond the module setup).
- [ ] **Step 4: Run** the crm tests and `cargo test -p karb-server --test kernel_invariants --test crm_module` (entity-count and sample-arm tests need updating, as in S1).
- [ ] **Step 5: Commit** `feat(crm): do-not-contact flags and the outreach draft entity (#415)`.

### Task 2: The channel table and the settings

**Files:**
- Create: `crates/modules/crm/src/channel.rs`
- Modify: `crates/modules/crm/src/lib.rs` (mod, settings registration)
- Test: `crates/modules/crm/src/channel.rs` (unit tests)

**Interfaces:**
- Produces: `pub enum Channel { Manual, Bale, Sms }` with `fn parse(&str) -> Option<Channel>`, `fn cold_contact(self) -> bool` (true only for `Sms`), `fn needs_recipient(self) -> bool` (false for `Manual`), `fn outbox_name(self) -> Option<&'static str>` (`bale`, `sms`); `pub struct OutreachSettings { cold_sms_enabled: bool, daily_cap: u32, quiet_from_hour: u8, quiet_to_hour: u8, recontact_days: u32 }` with the defaults from Ruling 5 and `Default`.

- [ ] **Step 1: Write failing tests** for `parse`, the three predicates, and `OutreachSettings::default()` values.
- [ ] **Step 2: Run** the unit tests; expect failure.
- [ ] **Step 3: Implement** `channel.rs`; register the settings the way another module registers its own (read how `faq` or `shop` do it) so the founder edits them in the dashboard settings page; a missing setting falls back to the default.
- [ ] **Step 4: Run** `cargo test -p karb-module-crm`.
- [ ] **Step 5: Commit** `feat(crm): outreach channels and settings (#415)`.

### Task 3: The commands `draft`, `approve`, `reject`, `mark_sent`, `log_reply`

**Files:**
- Modify: `crates/modules/crm/src/lib.rs` (or a new `outreach.rs` if `lib.rs` would pass about 1,200 lines; the builder's call)
- Test: `crates/modules/crm/tests/crm.rs`, `crates/server/tests/kernel_invariants.rs` (sample arms), `crates/server/tests/h0_safety.rs` (agent allowlist)

**Interfaces:**
- Consumes: Task 1 entity and fields, Task 2 `Channel` and `OutreachSettings`, `core::sdk::outbox::enqueue`.
- Produces, all in module `crm`:
  - `crm.outreach.draft` `{opportunity, asset_tag, channel, contact?}` → `{id}`; permission `crm_outreach_draft:write`, `Autonomy::Auto`. Fills the body from the approved `growth_asset` of that tag (kind `message`): placeholders `{business}`, `{demo_link}` (the tracking link `https://<host>/d/<demo_tag>`; refused with code `demo.missing` when the opportunity has no tag).
  - `crm.outreach.approve` `{id}` → `{state}`; `Autonomy::Never`; runs the Task 4 checks, then for `bale`/`sms` enqueues through the outbox on the same transaction and sets `approved`, for `manual` sets `approved` and waits for `mark_sent`; always logs an `outreach_sent`-kind activity only when a message was actually queued or marked sent.
  - `crm.outreach.reject` `{id, reason}`; `crm.outreach.mark_sent` `{id}` (manual channel, logs `outreach_sent`, moves discovered/qualified to contacted per spec §5.2); `crm.outreach.log_reply` `{opportunity, stop: bool}` (logs `reply`; with `stop` sets the business `do_not_contact`).

- [ ] **Step 1: Write failing tests** for each Review Focus line 1, 2, 4 and 5 (names: `approve_refuses_do_not_contact_and_logs_it`, `agent_cannot_approve`, `approve_twice_enqueues_once`, `sms_refused_while_cold_sms_disabled`, `sms_to_a_landline_needs_a_mobile`, `manual_is_never_gated`, `draft_without_demo_tag_is_unapprovable`, `mark_sent_moves_stage_once`, `log_reply_with_stop_sets_do_not_contact`), plus `draft_fills_placeholders_from_the_asset_body`.
- [ ] **Step 2: Run** `cargo test -p karb-module-crm`; expect failure.
- [ ] **Step 3: Implement** the five commands in one write transaction each, following `AttachDemo`; refusal codes are stable strings the dashboard maps to Persian copy (`do_not_contact`, `cold_sms_disabled`, `needs_mobile`, `demo.missing`, `wrong_state`).
- [ ] **Step 4: Run** the crm tests, `cargo test -p karb-server --test kernel_invariants --test crm_module --test h0_safety`, then the whole `cargo test -p karb-server --no-fail-fast`; regenerate the system map.
- [ ] **Step 5: Commit** `feat(crm): outreach drafts, approval and send (#415)`.

### Task 4: The sender limits

**Files:**
- Modify: `crates/modules/crm/src/lib.rs` (or `outreach.rs`)
- Test: `crates/modules/crm/tests/crm.rs`

**Interfaces:**
- Consumes: `OutreachSettings`, the site clock and time zone from `ctx`.
- Produces: the checks inside `approve`, each with its own refusal code: `cap.daily`, `quiet_hours`, `recontact`.

- [ ] **Step 1: Write failing tests:** `daily_cap_refuses_the_21st` (cap 20, counts today's approved-or-sent drafts in site time), `quiet_hours_refuse_at_22_and_allow_at_10` (use the test clock in `Asia/Tehran`), `recontact_refuses_within_14_days_and_allows_after`, `refused_draft_stays_in_draft`.
- [ ] **Step 2: Run** the crm tests; expect failure.
- [ ] **Step 3: Implement** the three checks (counts through SQL on the draft table in the same transaction, so two approvals cannot both pass at cap-1).
- [ ] **Step 4: Run** the crm tests and the whole server suite.
- [ ] **Step 5: Commit** `feat(crm): daily cap, quiet hours and re-contact rule (#415)`.

### Task 5: The approval queue in the dashboard

**Files:**
- Create: `web/dashboard/src/routes/crm/queue/+page.svelte`, `web/dashboard/src/routes/crm/queue/logic.ts`, `web/dashboard/src/routes/crm/queue/queue.test.ts`
- Modify: `web/dashboard/src/routes/crm/messages.ts`, `web/dashboard/src/routes/crm/menu.ts` (a «صف تأیید» entry), `web/dashboard/src/lib/api/crm.ts`

**Interfaces:**
- Consumes: the Task 3 commands and the `crm_outreach_draft` list.
- Produces: `logic.ts`: `refusalMessage(code: string): string` (Persian copy for each refusal code), `maskRecipient(phone: string): string`, `canApprove(d: Draft, ctx: { coldSmsEnabled: boolean; contact?: Contact }): { ok: boolean; code?: string }`.

- [ ] **Step 1: Write failing tests** for `refusalMessage` (every code), `maskRecipient`, `canApprove`, and a component test: a draft with `do_not_contact` shows no «تأیید» button and the Persian reason; a passing draft shows body, masked recipient, tag, channel; approve calls the command once and the row leaves the queue; reject asks for a reason.
- [ ] **Step 2: Run** `pnpm exec vitest run` for the new file; expect failure.
- [ ] **Step 3: Implement** the page (list drafts in `draft`, newest first; per row: body, masked recipient, tag, channel, why drafted, buttons «تأیید و ارسال» or «ثبت ارسال دستی» for manual, «رد»); a small «ثبت پاسخ / درخواست توقف» action on the opportunity card that calls `log_reply`.
- [ ] **Step 4: Run** `pnpm exec vitest run` (whole suite), `pnpm check` (0 errors), `pnpm lint:styles`; then a walkthrough on a release build with a temp data dir (as the S3 browser check): draft, see the queue, approve a manual draft, mark sent, funnel «پیام فرستاده‌شده» goes up, a stop reply blocks the next approve.
- [ ] **Step 5: Commit** `feat(dashboard): the outreach approval queue (#415)`.
