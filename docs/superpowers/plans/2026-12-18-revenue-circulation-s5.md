# Revenue circulation S5: the pulse (follow-up drafts on a timer) Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** A server timer finds opportunities whose follow-up is due, writes a follow-up draft for each into the S4 approval queue, and flags opportunities that have gone quiet. It never sends.

**Architecture:** One new CRM command, `crm.pulse.run` (`Never` for agents, system actor only, permission `crm:system`), does all the deterministic work in one write transaction, reusing S4's draft creation and guard seal. The server calls it every 10 minutes from a supervised task, copied from `spawn_appointments_due`. The pulse is switched off by default and is a plain function, so the later goal-driven heartbeat can call the same steps.

**Tech Stack:** Rust (`crates/modules/crm`, `crates/server`), SvelteKit dashboard (`web/dashboard/src/routes/crm`), SQLite.

**Spec:** `docs/superpowers/specs/2026-12-17-revenue-circulation-design.md` §5.3 (the pulse), §5.4 (approval and limits), §6 row S5. Builds on S4 (PR #494, branch `feat/415-revenue-s4`): this plan is stacked on it and must be rebased onto `dev` once #494 has merged.

## Global Constraints

- No `crates/core` change (the core line budget is 26,618 of 26,650). Everything lives in `crates/modules/crm`, `crates/server` and `web/dashboard`.
- The pulse **never sends** and never approves. It only creates drafts in state `draft` and flags opportunities.
- The pulse is a system task: `Autonomy::Never`, permission `crm:system`, refuses visitors (`no_visitors`), and an agent actor cannot run it.
- `do_not_contact` on the business or the contact is never overridden (spec §5.4).
- Lead data is personal data: an audit row, a note or a log line never carries a name, number, body or recipient.
- UI copy is Persian, RTL, Jalali dates. Every new command and entity field keeps the module's `x-label` conventions; `SYSTEM_MAP.md` is regenerated.
- Reuse `CARGO_TARGET_DIR=/Users/bm/svelte-rust-stack/target`; never cold-build (disk is tight).

## Rulings (made while planning; the founder can change them)

1. **Off by default.** New setting `pulse_enabled` (default `false`). A site that never turns it on gets no drafts.
2. **The follow-up delay is `recontact_days`** (minimum 1 day). One number, so a follow-up is never due before the S4 re-contact rule would allow approving it.
3. **The channel and contact of a follow-up are those of the opportunity's latest decided outreach draft** (`sent`, `sent_manual`, `approved`, `queued`). No earlier outreach means no follow-up (skip reason `no_prior_outreach`). A follow-up therefore never opens a cold channel.
4. **One shared follow-up asset**: setting `followup_asset_tag`, an approved or published `message` asset using the same `{business}` and `{demo_link}` placeholders.
5. **A cap on nagging**: setting `max_followups` (default 2, range 0..=10) counts follow-up drafts in any state, rejected ones included.
6. **"Stale" is a flag, not a stage**: `Opportunity.stale` (bool). Stages are kept as they are (spec §5.2). Stale means: an open stage, no activity for `stale_days` (default 30, range 1..=365), and no open draft.
7. **The audit of a tick** is the per-row audit the entity writes already (drafts and opportunity updates, by the system actor), plus one `tracing` line with counts only. No kernel audit change.
8. **No "run now" button** in this slice; the walkthrough runs the command with curl as the owner.

## Review Focus

- Two ticks in a row make one draft, not two (the first tick moves `next_follow_up` forward).
- An opportunity with an open draft, a stopped business or contact, or a `won`, `lost` or `onboarding` stage gets no draft.
- A missing or unapproved follow-up asset, or an empty `link_base`, skips with a reason and the other opportunities still get theirs.
- A prior SMS draft whose contact has since lost their mobile or been stopped is skipped, not sent anywhere.
- A follow-up due exactly at the tick time (equal timestamps) counts as due.
- The pulse with `pulse_enabled` false changes nothing and writes no row.
- No outbox row is ever created by the pulse.

## File Structure

- Modify `crates/modules/crm/src/lib.rs`: `OutreachSettings` (4 fields), `Opportunity.stale`, register the command.
- Create `crates/modules/crm/src/pulse.rs`: `PulseRun` command and the helpers it needs.
- Modify `crates/modules/crm/src/outreach.rs`: extract the draft creation from `DraftOutreach::execute` into a shared function; `log_sent` sets the first follow-up; `SettingsPatch` takes the new fields.
- Create `crates/modules/crm/tests/pulse.rs`.
- Modify `crates/server/src/app.rs`: `spawn_crm_pulse`; modify `crates/server/tests/kernel_invariants.rs`, `h0_safety.rs`; regenerate `SYSTEM_MAP.md`.
- Modify `web/dashboard/src/routes/crm/`: `queue/+page.svelte` and `logic.ts` (follow-up badge, settings fields), `messages.ts`, `FollowUps.svelte` or `logic.ts` (stale badge), tests.

---

### Task 1: Settings and the stale flag

**Files:**
- Modify: `crates/modules/crm/src/lib.rs` (`OutreachSettings`, `Opportunity`, its `AUDIT_VALUES`)
- Modify: `crates/modules/crm/src/outreach.rs` (`SettingsPatch`, `SetOutreachSettings` validation)
- Test: `crates/modules/crm/tests/outreach.rs` (extend `settings_set_upserts_and_validates`), `crates/modules/crm/src/tests.rs`

**Interfaces:**
- Produces: `OutreachSettings { pulse_enabled: bool (default false), followup_asset_tag: String (max 40, default ""), max_followups: u32 (default 2, range 0..=10), stale_days: u32 (default 30, range 1..=365) }`; `Opportunity.stale: bool` (default false, in `AUDIT_VALUES`, label «بی‌حرکت»).
- Consumes: S4's `SettingsPatch` merge and `settings_set` refusal style (`Ok({refused: code})`).

- [ ] **Step 1: Write the failing tests.** In `outreach.rs` tests: `settings_set_takes_the_pulse_fields` (set all four, read back), `settings_set_refuses_bad_pulse_values` (refused codes `max_followups_range`, `stale_days_range`, `followup_tag_shape`; a tag must be empty or 3..=40 of `[a-z0-9-]`, the shape `growth_asset.tag` already uses), `settings_default_pulse_off` (a fresh site reads `pulse_enabled == false`).
- [ ] **Step 2: Run them; expect FAIL** (`cargo test -p karb-module-crm --test outreach settings`).
- [ ] **Step 3: Add the four fields** with `serde(default)` and the Persian `x-label` and `x-hint` (hint for `pulse_enabled`: «روشن: پیگیری‌ها خودکار پیش‌نویس می‌شوند؛ چیزی بدون تأیید شما فرستاده نمی‌شود.»); extend `SettingsPatch` and its validation; add `Opportunity.stale` as a hidden-in-form field (`x-hidden`).
- [ ] **Step 4: Run the crm tests; expect PASS.** Regenerate `SYSTEM_MAP.md` if the entity listing changes (the `system_map` check in `kernel_invariants` tells you).
- [ ] **Step 5: Commit** `feat(crm): pulse settings and the stale flag (#415)`.

### Task 2: The first send schedules the first follow-up

Today `log_sent` (`outreach.rs`) writes `outreach_sent` with no `next_follow_up`, so nothing would ever be due.

**Files:**
- Modify: `crates/modules/crm/src/outreach.rs` (`log_sent`)
- Test: `crates/modules/crm/tests/outreach.rs`

**Interfaces:**
- Produces: after a send is logged (`mark_sent`, the `reconcile` path), the opportunity's `next_follow_up` is `now + max(recontact_days, 1)` days (format `%Y-%m-%dT%H:%M:%S%.3fZ`) **only when** the stage is open (`discovered`..`proposal`) and `next_follow_up` is empty or already past. A future date the founder set is kept.

- [ ] **Step 1: Write the failing tests:** `first_send_schedules_the_follow_up` (a `manual` draft approved and marked sent: the opportunity gets `next_follow_up` = send time + 14 days with the default settings), `send_keeps_a_future_follow_up_the_founder_set`, `send_does_not_schedule_on_a_won_opportunity`.
- [ ] **Step 2: Run; expect FAIL.**
- [ ] **Step 3: Implement** inside `log_sent`: it already reads and updates the opportunity for the stage move; do both changes in one `tx.update`. Load the settings with `load_settings` for `recontact_days`.
- [ ] **Step 4: Run the whole crm suite; expect PASS** (the S4 tests must not change except where they assert the opportunity row).
- [ ] **Step 5: Commit** `feat(crm): a send schedules the first follow-up (#415)`.

### Task 3: `crm.pulse.run`

**Files:**
- Create: `crates/modules/crm/src/pulse.rs`
- Modify: `crates/modules/crm/src/outreach.rs` (extract `pub(crate) async fn create_draft(tx: &mut Tx, ctx: &Ctx, opportunity: &str, asset_tag: &str, channel: OutreachChannel, contact: Option<String>, reason: &str) -> Result<Value, CommandError>` from `DraftOutreach::execute`; the command calls it and passes `reason = ""`, so its behaviour and tests do not change)
- Modify: `crates/modules/crm/src/lib.rs` (`mod pulse;`, `m.command_with(|db| pulse::PulseRun { db })`)
- Test: `crates/modules/crm/tests/pulse.rs`

**Interfaces:**
- Produces: command `crm.pulse.run`, input `{}`, output `{ "ran": bool, "drafted": u32, "skipped": { "<reason>": u32 }, "stale_marked": u32, "stale_cleared": u32 }`. Constants `FOLLOWUP_REASON = "پیگیری خودکار"` (the draft's `reason`, also the marker `max_followups` counts), `BATCH = 20` drafts per tick.
- Consumes: `create_draft`, `check_limits` is **not** called (limits apply at approval, spec §5.4), `usable_asset`, `fill`, `load_settings`, `no_visitors`, the guard seal that `create_draft` takes.

Behaviour, in this order, in one `self.db.write` transaction, as the system actor:
1. `pulse_enabled == false`: return `{ran: false, ...zeros}`, write nothing.
2. Due: opportunities with an open stage and `next_follow_up <= now` (string compare on the stored UTC form), oldest first, at most `BATCH`. Skip reasons, each counted: `dnc` (business or the chosen contact stopped), `open_draft` (any draft of the opportunity in `draft`, `approved`, `queued`), `no_prior_outreach`, `max_followups`, `followup_asset_missing` (`followup_asset_tag` empty or `usable_asset` is `None`), and any refusal code `create_draft` returns (`demo_missing`, `link_base_missing`, `needs_mobile`, ...) under its own code.
3. For each draftable one: `create_draft(... reason = FOLLOWUP_REASON)`, then move the opportunity's `next_follow_up` to `now + max(recontact_days, 1)` days. A skipped one is **not** moved, so it is retried next tick and shows in «پیگیری‌های امروز».
4. Stale: for open-stage opportunities with no draft in `draft`/`approved`/`queued`, set `stale = true` when the newest `crm_activity.occurred_at` (or, with no activity, the opportunity row's `created_at` column, which every entity table has) is older than `stale_days`; clear it when a newer activity exists. Update only on change (counts `stale_marked`, `stale_cleared`).
5. One `tracing::info!` with the counts when anything changed.

- [ ] **Step 1: Write the failing tests** in `tests/pulse.rs` (use the helpers of `tests/outreach.rs`: copy `run_on`, `fx`, `settings`, `patch`; the S4 tests are the model):
  - `pulse_off_by_default_changes_nothing`
  - `due_follow_up_gets_one_draft_and_moves_on` (run twice: one draft, `next_follow_up` moved by 14 days, second run drafts 0)
  - `draft_inherits_channel_and_contact_of_the_last_send` (an SMS send to a contact, then the follow-up is an `sms` draft for that contact)
  - `no_prior_outreach_is_skipped`
  - `open_draft_blocks_a_new_one`
  - `stopped_business_or_contact_is_skipped`
  - `won_lost_and_onboarding_are_never_followed_up`
  - `max_followups_stops_the_chain` (rejected follow-ups still count)
  - `missing_followup_asset_skips_and_the_rest_still_run` (two opportunities; one has no `demo_tag`: skip reason `demo_missing`, the other is drafted)
  - `due_exactly_now_counts`
  - `stale_flag_set_and_cleared`
  - `pulse_creates_no_outbox_rows`
  - `agent_and_visitor_cannot_run_the_pulse`
- [ ] **Step 2: Run; expect FAIL** (`cargo test -p karb-module-crm --test pulse`).
- [ ] **Step 3: Extract `create_draft`**, run the S4 tests (`--test outreach`, `--test guard`): all still pass before any pulse code is added.
- [ ] **Step 4: Implement `PulseRun`** per the behaviour above; `const NAME = "crm.pulse.run"`, `PERMISSION = "crm:system"`, `AUTONOMY = Autonomy::Never`. Permissions are plain strings on the command (as `appointment:system` is); nothing is declared in `module.toml`.
- [ ] **Step 5: Run `cargo test -p karb-module-crm`; expect PASS.**
- [ ] **Step 6: Commit** `feat(crm): the pulse drafts due follow-ups and flags stale opportunities (#415)`.

### Task 4: The server timer and the kernel checks

**Files:**
- Modify: `crates/server/src/app.rs` (`spawn_crm_pulse`, called next to `spawn_appointments_due`)
- Modify: `crates/server/tests/kernel_invariants.rs` (a `"crm.pulse.run" => json!({})` arm in the fixture match, with one due opportunity so the run does real work), `crates/server/tests/h0_safety.rs` (the system-only list, as `crm.outreach.reconcile` is, so an agent cannot run it)
- Regenerate: `SYSTEM_MAP.md`

**Interfaces:**
- Produces: `fn spawn_crm_pulse(state: &AppState)`: `const CRM_PULSE_EVERY: Duration = Duration::from_secs(10 * 60)`, `supervise_on(&state.tasks, "crm-pulse", ...)`, `MissedTickBehavior::Delay`, `Ctx` with `Actor { perms: vec!["crm:system".into()], ..Actor::system() }`, runs `crm.pulse.run`; `NotFound`, `ModuleDisabled`, `ModuleUnknown` are ignored quietly (a build or site without CRM), other errors are logged with `tracing::warn!` and retried next tick. Copy `spawn_appointments_due` and change names, interval and command.

- [ ] **Step 1: Write the failing test:** in `kernel_invariants.rs` the fixture arm (the existing "every command has a sample and a policy" test fails until it exists) and, in the server tests, `crm_pulse_runs_as_system_and_an_agent_is_refused` (run as the system actor: ok; run with an agent actor: forbidden).
- [ ] **Step 2: Run `cargo test -p karb-server --test kernel_invariants --test h0_safety`; expect FAIL.**
- [ ] **Step 3: Implement** the spawn function and call it; add the fixtures.
- [ ] **Step 4: Regenerate `SYSTEM_MAP.md`** (the command count rises by 1; the `system_map` check names the file and the way to regenerate it).
- [ ] **Step 5: Run the whole `karb-server` suite; expect 0 failures.**
- [ ] **Step 6: Commit** `feat(server): run the CRM pulse every ten minutes (#415)`.

### Task 5: The dashboard

**Files:**
- Modify: `web/dashboard/src/routes/crm/queue/+page.svelte`, `queue/logic.ts` (settings form: a switch «پیگیری خودکار», the follow-up asset tag, `max_followups`, `stale_days`; a «پیگیری» badge on a draft row whose `reason` is the follow-up marker)
- Modify: `web/dashboard/src/routes/crm/FollowUps.svelte` and `logic.ts` (a «بی‌حرکت» badge on a stale opportunity; due opportunities that already have an open draft link to the queue)
- Modify: `web/dashboard/src/routes/crm/messages.ts` (all copy), `web/dashboard/src/lib/api/crm.ts` (the settings wrapper already patches; add the new keys to its type)
- Test: `queue/queue.test.ts`, `crm.test.ts`

**Interfaces:**
- Consumes: S4's queue page, `settings_set` wrapper, `Badge` component; the constant `FOLLOWUP_REASON = 'پیگیری خودکار'` mirrored in `queue/logic.ts` with a comment naming `pulse.rs` as its twin.

- [ ] **Step 1: Write the failing tests:** `queue shows a follow-up badge for a pulse draft`, `settings form saves the pulse fields and refuses a bad max`, `the follow-ups card marks a stale opportunity`, `a due opportunity with an open draft links to the queue`.
- [ ] **Step 2: Run `pnpm vitest run`; expect FAIL.**
- [ ] **Step 3: Implement** the four changes; copy lives only in `messages.ts`.
- [ ] **Step 4: `pnpm vitest run`, `pnpm check` (0 errors), `pnpm lint`, `pnpm build`; expect PASS.**
- [ ] **Step 5: Commit** `feat(dashboard): pulse settings, follow-up badge and stale mark (#415)`.

### Task 6: Verify in the real app

**Files:** none changed unless the check finds a defect.

- [ ] **Step 1:** Start the real local server on a fresh data directory (the same way the S3 and S4 browser checks did; temp data under `/private/tmp/claude-501/s5-browser/`).
- [ ] **Step 2:** In the dashboard: create a business, a contact and an opportunity with a demo tag, an approved follow-up asset, `link_base` set; draft, approve and mark sent a `manual` message; turn on the pulse in the queue settings; set the opportunity's follow-up to the past; run `crm.pulse.run` once with curl as the owner.
- [ ] **Step 3: Expect:** one new draft with the «پیگیری» badge in the queue and the follow-up date moved; a second run drafts nothing; with the stopped flag on the business a third case drafts nothing; the outbox table has no new row. Take screenshots.
- [ ] **Step 4:** Run the whole `karb-server` suite and the dashboard suite once more; record the counts in the PR body.

## Self-review notes

- Spec §5.3 steps 1-4 map to Task 3 steps 2-5 and Task 4; the approval list is S4's queue (Task 5 adds the reason badge only).
- Names used across tasks: `FOLLOWUP_REASON`, `create_draft`, `pulse_enabled`, `followup_asset_tag`, `max_followups`, `stale_days`, `Opportunity.stale`, `crm.pulse.run`, `crm:system`.
- Not in this slice: "run now" button, a per-segment follow-up asset, AI wording (S8), inbound reply capture.
