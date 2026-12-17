# Revenue Circulation S4: Outreach drafts, the approval queue and channels Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** The founder turns a lead into a drafted message (from a template, with the demo tracking link), reads it in an approval queue, approves it, and the system either queues the send through a channel or, for the `manual` channel, records that he sent it by hand. Nothing is sent without his approval, "do not contact" always wins, and every send, reply and refusal is an activity with the asset tag.

**Architecture:** `crm` gains an `OutreachDraft` entity, a singleton `OutreachSettings` entity and a handful of commands (`draft`, `check`, `approve`, `reject`, `mark_sent`, `log_reply`, `reconcile`, `settings_set`). A small in-module channel table names three channels (`manual`, `bale`, `sms`); `bale` and `sms` send through the kernel's existing transactional outbox (`core::sdk::outbox::enqueue`, which already retries and sits behind the provider capabilities), so no provider code changes. Consent, caps and quiet hours are enforced above the channels, inside `approve`. The dashboard gets one page, the approval queue.

**Tech Stack:** Rust (`crates/modules/crm`), SvelteKit dashboard (`web/dashboard`, vitest, `pnpm check`).

**Spec:** `docs/superpowers/specs/2026-12-17-revenue-circulation-design.md` §5.2 (do-not-contact), §5.4 (approval and sending), §5.8 (ports), §6 S4, §8 (legal gate). Tracking issue #415. Builds on S3 (`demo_tag`, `crm.opportunity.attach_demo`, branch `feat/415-revenue-s3`, PR #472): do not start before S3 is merged.

## Rulings that change the spec (mine, recorded here; the founder said "keep going" on 2026-12-17; a fact-check against the code is in the ledger)

1. **"Ask" does not hold a human's click.** In the kernel `Autonomy::Ask` only stops an *agent* (`command.rs` `authorize`); a signed-in human runs an `Ask` command directly. So the queue is data: an `OutreachDraft` in state `draft`, and `crm.outreach.approve` is the founder's click. `approve` and `mark_sent` are `Autonomy::Never` (no agent can approve or record a send); `draft` and `check` are `Auto` (the later pulse drafts through `draft`); `reject` and `log_reply` are `Ask`.
2. **No new port crate; the outbox is the port.** The spec's `ChannelPort` is a channel table in `crm` plus the kernel outbox (`bale` and `sms` channels, backoff, capabilities). Adding a channel later adds a row and, if it needs delivery, an outbox channel in core (a core change, out of scope here).
3. **Landlines cannot receive SMS.** S2 imports only a clinic's landline. So the first channel that reaches those leads is `manual` (the founder calls or messages by hand, the system drafts the text and logs it). `sms` needs a *contact* with a mobile (`crm_contact.phone`, checked with `sdk::normalize_ir_mobile`); `bale` needs a new `Contact.bale_id` and only reaches people who already messaged the bot (a bot cannot open a chat with a stranger).
4. **The cold-SMS gate is data the founder owns.** `sms` has `cold_contact = true` and is refused by `approve` unless `OutreachSettings.cold_sms_enabled` is true **and** `optout_line` is non-empty (the founder's own wording, appended to every sms body). Default false. Modules cannot declare settings groups (`core/src/module.rs` refuses), so settings are a singleton entity `crm_outreach_settings` read with a Default fallback when no row exists, written only by `crm.outreach.settings_set` (`Autonomy::Never`, so no agent can flip the gate).
5. **A refusal is a normal result, not an error.** `approve` returns `Ok({"refused": "<code>"})` and commits one `note`-kind activity («ارسال رد شد: <code>») and leaves the draft in `draft`; an `Err` would roll the log back. Codes are snake_case: `do_not_contact`, `cold_sms_disabled`, `needs_mobile`, `needs_bale_id`, `demo_missing`, `link_base_missing`, `wrong_state`, `cap_daily`, `quiet_hours`, `recontact`.
6. **Delivery is asynchronous.** `approve` moves a bale/sms draft to `queued` and stores the outbox id; `crm.outreach.reconcile` (idempotent, called when the queue opens) turns `queued` into `sent` or `failed` from the outbox row and logs the activity once. If the module cannot read the outbox row without a core change, stop and report: then the draft stays `queued`, the queue shows failures from `/v1/outbox/failures`, and the PR says the failure activity is deferred.
7. **Defaults for the open values** (fields of `OutreachSettings`, changeable without code): `daily_cap` 20, quiet hours 21:00 to 09:00 (the window wraps midnight) in `timezone` (default `Asia/Tehran`, resolved as the appointments module does: `appointments/src/messages.rs:84`, `engine.rs:148`), `recontact_days` 14, keyed by contact id when the draft has a contact, else by business id. `link_base` (the public base URL of this site, e.g. `https://karbaft.ir`) is a setting; a draft without one is refused (`link_base_missing`).
8. **One channel per draft in S4.** The spec's per-segment fallback order is a later slice (S4b); S4 lets the founder choose the channel per draft. `GrowthAsset.created_by` is not added (the kernel row already records its author); the file reference and `do_not_contact` are.

## Global Constraints

- No change in `crates/core`. Files outside `crm`, `server` tests and `web/dashboard`: `Cargo.lock` and `SYSTEM_MAP.md`. `chrono` and `chrono-tz` are already workspace dependencies used by `appointments`: adding them to `crm` adds no new crate. The core line budget is nearly full, so any need for a core edit stops the task and is reported.
- A raw recipient number is never put in an activity, an audit value or a log line; the queue shows it masked. `OutreachDraft.body` is masked in audit values.
- `do_not_contact` (bool on `crm_business` and `crm_contact`) is checked by `approve` and nothing can override it.
- Every outreach activity carries the draft's `asset_tag`; a draft needs a `growth_asset` of that tag with status `approved` or `published` and kind `message`.
- Every new command has a `kernel_invariants` sample arm; `h0_safety` allowlists are updated only for commands an agent may run (`draft`, `check`).
- Persian-first copy in `messages.ts`; Jalali dates. Tests use the test clock with explicit UTC instants and an explicit `timezone`. Run the WHOLE `cargo test -p karb-server --no-fail-fast` and regenerate `docs/architecture/SYSTEM_MAP.md` before the server-side PR is ready. Reuse `CARGO_TARGET_DIR=/Users/bm/svelte-rust-stack/target`; never cold-build.

## Review Focus

1. A business or contact with `do_not_contact` is refused by `approve` (`refused: do_not_contact`), nothing is enqueued, and the refusal is committed as an activity. [Task 3]
2. `approve` and `mark_sent` by an agent actor are forbidden; a second `approve` on a queued, sent or rejected draft changes nothing and enqueues at most once. [Task 3]
3. Cap, quiet hours (a window that wraps midnight) and the re-contact rule each refuse with their own code, leave the draft in `draft` and use the settings' time zone, not UTC. [Task 4]
4. `sms` is refused while `cold_sms_enabled` is false or `optout_line` is empty; a landline or malformed number is `needs_mobile`; `manual` is never gated; the opt-out line is in the queued body. [Task 3]
5. A placeholder with no value (no demo tag, no `link_base`) makes the draft unapprovable instead of sending a raw `{demo_link}`. [Task 3]
6. The queue never shows a raw number and shows «تأیید» only when `crm.outreach.check` says ok; an agent cannot change `cold_sms_enabled`. [Tasks 1, 3, 5]

---

### Task 1: Prerequisites, `OutreachDraft` and `OutreachSettings`

**Files:**
- Modify: `crates/modules/crm/src/lib.rs`, `crates/modules/crm/src/tests.rs`, `crates/modules/crm/tests/crm.rs`, `crates/modules/crm/Cargo.toml`

**Interfaces:**
- Produces: `Business.do_not_contact: bool`, `Contact.do_not_contact: bool`, `Contact.bale_id: Option<String>` (all `#[serde(default)]`, audited; `bale_id` masked); `GrowthAsset.body_file: Option<String>`; entity `OutreachDraft` (`TYPE = "crm_outreach_draft"`): `opportunity` (x-ref), `contact` (x-ref, optional), `asset_tag`, `channel` (`manual|bale|sms`), `body` (max 1000, masked), `state` (`draft|queued|sent|failed|sent_manual|rejected`), `reason` (max 300), `outbox_id` (optional), `decided_at`; singleton entity `OutreachSettings` (`TYPE = "crm_outreach_settings"`): `cold_sms_enabled`, `optout_line`, `daily_cap`, `quiet_from_hour`, `quiet_to_hour`, `timezone`, `recontact_days`, `link_base`; `fn load_settings(tx) -> OutreachSettings` returning the Ruling 7 defaults when no row exists.

- [ ] **Step 1: Write failing tests:** `do_not_contact_defaults_false_on_old_rows`, `outreach_draft_rejects_unknown_channel_and_oversized_body`, `outreach_draft_body_is_masked_in_audit`, `settings_default_when_no_row`, `settings_reject_bad_hours_and_unknown_timezone`, `link_base_must_be_https`. Also fix the S1 `GrowthAsset` doc comment so it states what is now present.
- [ ] **Step 2: Run** `cargo test -p karb-module-crm`; expect failure.
- [ ] **Step 3: Implement** the fields and both entities (follow `GrowthAsset`'s schema attributes; register them; hide `outbox_id` and `decided_at` in the generic form as S3 did for `demo_tag`).
- [ ] **Step 4: Run** the crm tests and `cargo test -p karb-server --test kernel_invariants --test crm_module` (entity counts and sample arms need updating, as in S1).
- [ ] **Step 5: Commit** `feat(crm): do-not-contact, outreach drafts and settings (#415)`.

### Task 2: The channel table

**Files:**
- Create: `crates/modules/crm/src/channel.rs`
- Modify: `crates/modules/crm/src/lib.rs` (mod)
- Test: unit tests in `channel.rs`

**Interfaces:**
- Produces: `pub enum Channel { Manual, Bale, Sms }` with `parse(&str) -> Option<Channel>`, `cold_contact(self) -> bool` (true only for `Sms`), `outbox_name(self) -> Option<&'static str>` (`bale`, `sms`), and `recipient_for(self, contact: Option<&Contact>) -> Result<Option<String>, &'static str>`: `Manual` gives `Ok(None)`; `Sms` gives the normalised mobile or `Err("needs_mobile")`; `Bale` gives `bale_id` or `Err("needs_bale_id")`.

- [ ] **Step 1: Write failing tests** for `parse`, `cold_contact`, `outbox_name` and `recipient_for` (landline, malformed, `+98` and `09` forms, missing contact, missing bale id).
- [ ] **Step 2: Run** the unit tests; expect failure.
- [ ] **Step 3: Implement** `channel.rs`, using `sdk::normalize_ir_mobile`.
- [ ] **Step 4: Run** `cargo test -p karb-module-crm`.
- [ ] **Step 5: Commit** `feat(crm): outreach channels (#415)`.

### Task 3: The commands

**Files:**
- Modify: `crates/modules/crm/src/lib.rs` (or a new `outreach.rs` if `lib.rs` would pass about 1,200 lines; the builder's call)
- Test: `crates/modules/crm/tests/crm.rs`, `crates/server/tests/kernel_invariants.rs` (sample arms), `crates/server/tests/h0_safety.rs`

**Interfaces:**
- Consumes: Tasks 1-2, `core::sdk::outbox::enqueue`.
- Produces, in module `crm` (permission `crm_outreach_draft:write` unless noted):
  - `crm.outreach.draft` `{opportunity, asset_tag, channel, contact?}` → `{id}`, `Auto`. Body from the asset: `{business}`, `{demo_link}` (`link_base` + `link_path` of the opportunity's `demo_tag`); unfilled placeholder refuses `demo_missing` / `link_base_missing`.
  - `crm.outreach.check` `{id}` → `{ok, code?, recipient_masked, channel}`, `Auto`, read-only, runs every refusal rule including Task 4's.
  - `crm.outreach.approve` `{id}` → `{state}` or `{refused: code}`, `Never`: check, then `bale`/`sms` enqueue on the same transaction (sms body gets the opt-out line) and `queued` with `outbox_id`, or `manual` → `approved` waiting for `mark_sent`; a hook `check_limits(&Settings, &mut Tx, &Draft) -> Result<(), &'static str>` that returns `Ok` until Task 4 fills it.
  - `crm.outreach.reject` `{id, reason}`, `Ask`; `crm.outreach.mark_sent` `{id}`, `Never` (manual, logs `outreach_sent`, moves discovered/qualified to contacted); `crm.outreach.log_reply` `{opportunity, stop: bool}`, `Ask` (logs `reply`, sets the opportunity's next follow-up to the next day, and with `stop` sets the business `do_not_contact`); `crm.outreach.reconcile` `{}`, `Auto` (Ruling 6); `crm.outreach.settings_set` `{...}`, `Never`.

- [ ] **Step 1: Write failing tests** for Review Focus 1, 2, 4, 5 and 6: `approve_refuses_do_not_contact_and_commits_the_note`, `agent_cannot_approve_or_mark_sent`, `approve_twice_enqueues_once`, `sms_refused_while_cold_sms_disabled_or_optout_empty`, `sms_to_a_landline_is_needs_mobile`, `manual_is_never_gated`, `sms_body_carries_the_optout_line`, `draft_without_demo_tag_or_link_base_is_refused`, `draft_needs_an_approved_message_asset`, `mark_sent_moves_stage_once`, `log_reply_with_stop_sets_do_not_contact_and_follow_up`, `reconcile_logs_sent_once`, `agent_cannot_change_settings`, `check_matches_approve` (every code `check` reports is what `approve` returns).
- [ ] **Step 2: Run** `cargo test -p karb-module-crm`; expect failure.
- [ ] **Step 3: Implement** the commands, one write transaction each, following `AttachDemo`.
- [ ] **Step 4: Run** the crm tests, `cargo test -p karb-server --test kernel_invariants --test crm_module --test h0_safety`, then the whole `cargo test -p karb-server --no-fail-fast`; regenerate the system map.
- [ ] **Step 5: Commit** `feat(crm): outreach drafts, approval and send (#415)`.

### Task 4: The sender limits

**Files:**
- Modify: `crates/modules/crm/src/lib.rs` (or `outreach.rs`)
- Test: `crates/modules/crm/tests/crm.rs`

**Interfaces:**
- Consumes: Task 3's `check_limits` hook and `OutreachSettings`.
- Produces: the three limit checks with their own codes (`cap_daily`, `quiet_hours`, `recontact`).

- [ ] **Step 1: Write failing tests:** `daily_cap_refuses_the_21st_in_site_time` (cap 20, counts today's queued, sent and approved drafts in `timezone`), `quiet_hours_refuse_at_22_and_at_02_and_allow_at_10` (the window wraps midnight; test clock set to explicit UTC instants), `recontact_refuses_within_14_days_per_contact_and_per_business_without_contact`, `refused_draft_stays_in_draft_and_logs_a_note`, `two_approvals_cannot_both_pass_at_cap_minus_one` (counts in the same transaction).
- [ ] **Step 2: Run** the crm tests; expect failure.
- [ ] **Step 3: Implement** the checks inside `check_limits` (SQL counts on the draft table in the same write transaction).
- [ ] **Step 4: Run** the crm tests and the whole server suite.
- [ ] **Step 5: Commit** `feat(crm): daily cap, quiet hours and re-contact rule (#415)`.

### Task 5: The approval queue in the dashboard

**Files:**
- Create: `web/dashboard/src/routes/crm/queue/+page.svelte`, `web/dashboard/src/routes/crm/queue/logic.ts`, `web/dashboard/src/routes/crm/queue/queue.test.ts`
- Modify: `web/dashboard/src/routes/crm/messages.ts`, `web/dashboard/src/routes/crm/menu.ts` (a «صف تأیید» entry), `web/dashboard/src/lib/api/crm.ts`

**Interfaces:**
- Consumes: Task 3's commands and the `crm_outreach_draft` list.
- Produces: `logic.ts`: `refusalMessage(code: string): string` (Persian copy for every code in Ruling 5, and an honest fallback for an unknown one), `stateLabel(state: string): string`.

- [ ] **Step 1: Write failing tests** for `refusalMessage` (every code) and `stateLabel`, and component tests: a draft whose `check` is not ok shows no «تأیید» and shows the Persian reason; an ok draft shows body, masked recipient, tag, channel; approve calls the command once and the row leaves the queue; a `{refused}` result shows its Persian message and the row stays; reject asks for a reason; opening the page calls `reconcile` once.
- [ ] **Step 2: Run** `pnpm exec vitest run` for the new file; expect failure.
- [ ] **Step 3: Implement** the page (drafts in `draft` and `queued`, newest first; per row body, masked recipient, tag, channel, why drafted, «تأیید و ارسال» or «ثبت ارسال دستی» for manual, «رد»); an opportunity-card action «ثبت پاسخ / درخواست توقف» calling `log_reply`; a small settings form for `OutreachSettings` (the cold-SMS switch shows a warning that the wording must be read first).
- [ ] **Step 4: Run** `pnpm exec vitest run` (whole suite), `pnpm check` (0 errors), `pnpm lint:styles`; then a browser walkthrough on a release build with a temp data dir (as the S3 check): draft, see the queue, approve a manual draft, mark sent, the funnel «پیام فرستاده‌شده» goes up, a stop reply blocks the next approve.
- [ ] **Step 5: Commit** `feat(dashboard): the outreach approval queue (#415)`.
