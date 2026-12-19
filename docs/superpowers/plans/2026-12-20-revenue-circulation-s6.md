# Revenue circulation S6: close by hand, then ask for a referral — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** The founder can close a deal by hand with one audited command (stage `won`, amount, date), and the pulse then drafts one referral ask for the customer after N days, through the same approval queue as every other message.

**Architecture:** Module `crm` only, no kernel change. A new command `crm.opportunity.mark_won` closes an open opportunity. The pulse (S5) gains a second step that drafts one referral message per won opportunity through the shared `create_draft`. Nothing is sent or approved by the pulse. The automatic "payment event to won" link is NOT in this slice: claim-by-payment (a site reference on purchases and entitlements, claim tokens) does not exist in the code and would be a `crates/core` change.

**Tech Stack:** Rust (module `crm`), SvelteKit dashboard (`web/dashboard/src/routes/crm`), SQLite.

**Spec:** `docs/superpowers/specs/2026-12-17-revenue-circulation-design.md` §5.1 (Close, Onboard/referral rows), §5.3, §5.4, §6 (S6), §8 ("Payment to won").
Builds on S5: `docs/superpowers/plans/2026-12-18-revenue-circulation-s5.md`.

## Global Constraints

- No change under `crates/core` (the core line budget is 26,618 of 26,650). No new dependency.
- Sending stays human-approved (S4 queue). The pulse never sends and never approves. Do not approve Bale or SMS drafts before that provider is live.
- Lead and customer data is personal data: no names, numbers, message bodies or recipients in audit values, activity notes, logs or refusal codes.
- Persian-first RTL UI, Jalali dates, no foreign CDN. All copy in `web/dashboard/src/routes/crm/messages.ts`.
- Refusals are `Ok({"refused": "<code>"})`, as in S4/S5, never an `Err` for a business rule.
- `Autonomy`: `crm.opportunity.mark_won` is `Ask` with permission `crm_opportunity:write` (same as `attach_demo`). The pulse stays `Never` / `crm:system`.
- Marker for referral drafts: `REFERRAL_REASON = "درخواست معرفی"` (a `pub const` in `pulse.rs`, copied to `queue/logic.ts` with a twin comment, pinned by a unit test like the follow-up marker).
- Commit trailer: `Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>`. Add files by path, never `git add -A`.

## Rulings (controller, to be recorded in the ledger)

1. **Close by hand first** (founder, 2026-12-20): no payment-event link in S6.
2. **Referral clock:** `won_at` if set, else the opportunity's `updated_at` (the generic form can also set stage `won`, so the clock must not depend on the command). Eligible stages: `won` and `onboarding`.
3. **One referral per opportunity:** the hidden `referral_asked_at` is set in the same transaction as the draft. The generic form could clear it and cause one more draft; harm is bounded by approval and the re-contact limits, so no new guard table (unlike the follow-up cap).
4. **Channel and contact** are inherited from the latest decided draft of that opportunity exactly as follow-ups do; none means skipped `no_prior_outreach`.
5. **Settings:** `referral_asset_tag` (default empty = referrals off), `referral_after_days` (default 30, range 1..=365). The existing `pulse_enabled` switch gates everything.
6. **Closing clears the follow-up machinery:** `mark_won` clears `next_follow_up` and `stale`; the follow-up and stale steps already only scan open stages.

## Review Focus

- Closing an opportunity that is already `won`, `lost` or `onboarding`, or one that does not exist: refused with a code, nothing written.
- A negative or absurd amount, or a missing amount: negative refused; missing allowed (amount unknown).
- Referral for a do-not-contact business or contact, or with no prior outreach, or with an unapproved/missing asset: skipped with a code, no draft, `referral_asked_at` untouched.
- Two ticks in a row, and a form edit that sets stage `won` without `won_at`: exactly one referral draft per opportunity.
- No name, number, body or recipient in the audit values, activity note, `tracing` line or skip codes.

---

### Task 1: Data and settings

**Files:**
- Modify: `crates/modules/crm/src/lib.rs` (`Opportunity`, `OutreachSettings`, settings schema/defaults)
- Modify: `crates/modules/crm/src/outreach.rs` (`settings_set` validation)
- Test: `crates/modules/crm/src/tests.rs` and `crates/modules/crm/tests/outreach.rs`

**Interfaces:**
- Produces: `Opportunity.won_at: Option<String>`, `Opportunity.won_value_rial: Option<i64>` (shown when stage is `won`/`onboarding`, label «ارزش قرارداد (ریال)»), `Opportunity.referral_asked_at: Option<String>` (hidden); `OutreachSettings.referral_asset_tag: String` (default ""), `OutreachSettings.referral_after_days: u32` (default 30); refusal codes `referral_days_range` (outside 1..=365) and `referral_tag_shape` (same shape rule as `followup_tag_ok`, empty allowed).

- [ ] **Step 1: Write failing tests** `settings_set_refuses_referral_days_out_of_range`, `settings_set_refuses_a_bad_referral_tag`, `settings_default_has_referrals_off` (empty tag, 30 days) and `opportunity_old_rows_still_parse_without_the_new_fields`.
- [ ] **Step 2: Run them; expect FAIL.**
- [ ] **Step 3: Add the fields** (all `#[serde(default)]`, hidden ones with `"x-hidden" = true`), the two settings, and the two refusals in `settings_set`, mirroring the S5 pattern for `followup_asset_tag` and `stale_days`.
- [ ] **Step 4: Run the crm unit and outreach tests; expect PASS.**
- [ ] **Step 5: Commit** `feat(crm): won fields and referral settings (#415)`.

### Task 2: `crm.opportunity.mark_won`

**Files:**
- Modify: `crates/modules/crm/src/lib.rs` (command, registration), `crates/server/tests/kernel_invariants.rs` (fixture arm), `docs/architecture/SYSTEM_MAP.md` (regenerate with `KARB_UPDATE_MAP=1 cargo test -p karb-modules --test system_map`)
- Test: `crates/modules/crm/tests/crm.rs`, `crates/server/tests/crm_module.rs`

**Interfaces:**
- Consumes: Task 1 fields.
- Produces: `crm.opportunity.mark_won` with `MarkWonInput { opportunity: String, value_rial: Option<i64> }`, output `{ "stage": "won", "won_at": "<RFC3339 UTC>" }` or `{ "refused": code }`. Codes: `not_found` is an `Err(EntityNotFound)` as elsewhere; `already_closed` (stage is won, lost or onboarding); `value_negative`.

- [ ] **Step 1: Write failing tests**: closes an open opportunity (stage `won`, `won_at` set, `won_value_rial` stored, `next_follow_up` cleared, `stale` false, one version-checked update); refuses `already_closed` for won/lost/onboarding and writes nothing; refuses `value_negative`; amount `None` accepted; an agent actor is not auto-allowed (`Ask`) and a visitor is refused (extend `crm_module.rs`); the activity logged carries a fixed Persian note with no names or numbers.
- [ ] **Step 2: Run; expect FAIL.**
- [ ] **Step 3: Implement** the command in one write transaction, modelled on `AttachDemo` (permission `crm_opportunity:write`, `Autonomy::Ask`), logging one `crm_activity` of kind `Note` with the fixed text «قرارداد بسته شد». Add the `kernel_invariants` fixture arm and regenerate the system map.
- [ ] **Step 4: Run crm tests, `kernel_invariants`, `h0_safety`, `crm_module`, `system_map`; expect PASS.**
- [ ] **Step 5: Commit** `feat(crm): close a deal by hand with crm.opportunity.mark_won (#415)`.

### Task 3: The pulse drafts one referral ask

**Files:**
- Modify: `crates/modules/crm/src/pulse.rs` (`REFERRAL_REASON`, `referrals` step, `PulseOut.referrals_drafted`), `crates/modules/crm/src/outreach.rs` (reject keeps the referral marker as a prefix, like the follow-up marker)
- Test: `crates/modules/crm/tests/pulse.rs`

**Interfaces:**
- Consumes: `create_draft(tx, ctx, opportunity, asset_tag, channel, contact, reason)` and the S5 `draft_one` inheritance and skip helpers; Task 1 settings and fields.
- Produces: `pub const REFERRAL_REASON: &str = "درخواست معرفی"`; `PulseOut.referrals_drafted: u32`; new skip codes `referral_asset_missing`, plus the existing `dnc`, `open_draft`, `no_prior_outreach`, `needs_mobile`, `needs_bale_id`, `contact_missing`, `unreadable_date`.

- [ ] **Step 1: Write failing tests** in `pulse.rs`: a won opportunity 31 days old with approved referral asset, prior sent message and the pulse on gets exactly one draft whose reason is the marker and `referral_asked_at` set; a second tick drafts nothing; at 29 days nothing; `onboarding` stage also eligible; `won_at` empty falls back to `updated_at`; empty `referral_asset_tag` = no referrals; unapproved asset = skipped `referral_asset_missing`; do-not-contact business = skipped `dnc` and `referral_asked_at` stays empty; no prior outreach = `no_prior_outreach`; an open draft on the opportunity = `open_draft`; the shared `BATCH` of 20 drafts per tick is respected across follow-ups and referrals; counts-only `tracing` line includes `referrals_drafted` and nothing else personal.
- [ ] **Step 2: Run; expect FAIL.**
- [ ] **Step 3: Implement** the referral step after the follow-up step inside the same transaction, scanning won/onboarding opportunities with empty `referral_asked_at` (same `SCAN` cap), parsing the clock as UTC like S5 (unparseable = `unreadable_date`), reusing `draft_one`'s channel/contact inheritance and DNC checks, and setting `referral_asked_at` in the same transaction as the draft. The pulse stays off when `pulse_enabled` is false.
- [ ] **Step 4: Run crm tests, `kernel_invariants`, `h0_safety`, `crm_module`, `system_map`, clippy `-D warnings`; expect PASS.**
- [ ] **Step 5: Commit** `feat(crm): the pulse drafts one referral ask per won deal (#415)`.

### Task 4: Dashboard

**Files:**
- Modify: `web/dashboard/src/routes/crm/` (opportunity page and board: a «قرارداد بستیم» action with an amount field and confirm), `routes/crm/queue/+page.svelte` and `queue/logic.ts` (badge «درخواست معرفی» via `isReferral`), `routes/crm/messages.ts` (copy and refusal codes `already_closed`, `value_negative`, `referral_days_range`, `referral_tag_shape`), queue settings form (referral tag and days), `lib/api/crm.ts`.
- Test: `routes/crm/queue/queue.test.ts`, `routes/crm/crm.test.ts`

**Interfaces:**
- Consumes: Task 2 command and Task 1 settings; marker twin of `REFERRAL_REASON`.

- [ ] **Step 1: Write failing vitest tests**: the badge shows on exactly the referral draft; the close action calls `crm.opportunity.mark_won` with the typed amount (toman input converted to rial like the board does) and shows the refusal copy for `already_closed` without storing it as a baseline; the settings form patches only changed fields and validates the days range client-side with the shared `RANGES` table.
- [ ] **Step 2: Run; expect FAIL.**
- [ ] **Step 3: Implement.** Keep all copy in `messages.ts`; the marker twin comment names `pulse.rs`.
- [ ] **Step 4: Run vitest (whole), `pnpm check`, `pnpm lint:styles`, `pnpm build`; expect PASS.**
- [ ] **Step 5: Commit** `feat(dashboard): close a deal by hand and the referral badge (#415)`.

### Task 5: Verify in the real app

**Files:** none changed unless the check finds a defect.

- [ ] **Step 1:** Fresh data directory under `/private/tmp/claude-501/s6-browser/` (copy the helper approach of the S5 check: `karb migrate`, `karb user add`, `karb serve`, a small node script with `fetch`).
- [ ] **Step 2:** Seed a business, contact, opportunity at `proposal`, an approved message asset and an approved referral asset; draft, approve and mark sent one `manual` message; turn the pulse on with `referral_asset_tag` set and `referral_after_days` 30.
- [ ] **Step 3:** `crm.opportunity.mark_won` with an amount; confirm the stage, `won_at`, cleared follow-up. Move `won_at` 31 days back through the entity API; run `crm.pulse.run` once.
- [ ] **Step 4: Expect:** one referral draft with the «درخواست معرفی» badge in the queue (screenshot); a second run drafts nothing; a do-not-contact twin is skipped; the outbox table has no new row.
- [ ] **Step 5:** Run the whole `karb-server` suite and the dashboard suite once more; record the counts for the PR body.

## Self-review notes

- Spec §5.1 Close and Onboard/referral rows map to Tasks 2 and 3. The payment-event variant of Close is explicitly deferred (needs claim-by-payment, a core change).
- Names used across tasks: `mark_won`, `won_at`, `won_value_rial`, `referral_asked_at`, `referral_asset_tag`, `referral_after_days`, `REFERRAL_REASON`, `referrals_drafted`.
- Not in this slice: payment-event close, funnel read model (spec §5.5), a per-segment referral asset, AI wording (S8), referral tracking of who was referred.
