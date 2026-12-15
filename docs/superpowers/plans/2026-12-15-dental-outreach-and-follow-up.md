# Dental clinic outreach and follow-up implementation plan

**Status** Proposed for Karbaft on `dev`, 15 December 2026. All new names and pilot limits below are proposals. Merging this document enables no automation.

**Goal** A salesperson selects eligible dental clinics in the existing CRM, reviews a Persian introduction, and sees replies and follow-ups in the same opportunity. Measure how many clinics request a demo and how many become customers. No patient records enter this workflow.

## First release

Run on the seller's Karbaft instance only. Start with one city selected by sales, one approved two-way SMS route, one introduction and one reminder after 72 hours of silence. The first release requires review of each outbound message. It can run entirely in simulation. Keep new discovery, automatic preview generation, negotiations, payments and provisioning outside this first release. Use an existing approved demo link only after interest is confirmed.

| Decision | Pilot default | Reason |
| --- | --- | --- |
| Audience | Up to 100 verified clinics, one opportunity and one contact per clinic | Count clinics once even when several staff numbers exist |
| Sender | Identified Karbaft business sender with tested reply capture | Replies must stop reminders |
| Window | Saturday–Wednesday, 10:00–16:00 Asia/Tehran, configurable excluded dates | Keep the sales desk available for replies |
| Limit | 10 total outbound SMS per local day including reminders, two per enrollment | Bound cost and review load |
| Expiry | End unanswered sequence seven days after the accepted reminder | Preserve the opportunity for manual review |
| Launch | Disabled by default, then simulation, internal test numbers, then 10 eligible clinics | Review the first cohort before expanding |

Sales must confirm sender, permitted use, source restrictions, evidence of permission, wording, working hours, demo URL and spend ceiling before live activation. If the route cannot receive replies, keep automated dispatch off and use CRM call tasks. A public listing or a phone number alone never authorizes a send.

## Existing integration points

| Source | Reuse and required change |
| --- | --- |
| [CRM module](../../../crates/modules/crm/src/lib.rs) | Keep Business, Contact, Opportunity and Activity as the customer record. Check verification, usage restrictions, contact provenance and consent note. Contact and opportunity each reference a business. Validate both before linking them. |
| [Module registry](../../../crates/modules/all/src/lib.rs) | Register a small `karb-module-outreach` crate through the existing module list and manifest. Keep campaign setup and commands behind seller permissions and an off-by-default site switch. |
| [CRM activity command](../../../crates/modules/crm/src/lib.rs) | `crm.log_activity` uses `Autonomy::Ask` and updates the opportunity when supplied a date. Omitting the date leaves the old one in place. Extract a transaction-aware audited helper for the workflow and preserve existing command behavior. |
| [Server engine](../../../crates/server/src/engine.rs) and [scheduler](../../../crates/engine/src/park.rs) | The minute tick runs with valid per-site engine config. Scheduler wakes waiting and approved runs. Add a bounded due-enrollment scan for new work. Keep business deadlines in SQLite. |
| [Run store](../../../crates/engine/src/run.rs), [config](../../../crates/engine/src/config.rs) and [runner](../../../crates/engine/src/runner.rs) | Pin the config hash and code version. Set max turns and budget on each NewRun. Keep tool restrictions, budget checks, approvals, journal and stop controls. |
| [Kavenegar](../../../crates/providers/kavenegar/src/lib.rs) | Reuse SmsProvider for outbound traffic. Verify inbound authentication, correlation, delivery reports and sender capabilities separately before enabling a real route. |

## Workflow contract

Campaign state is independent of CRM stage. Store timestamps in UTC using the project clock. Display dates in Tehran time. Compute the next permitted slot after the actual acceptance timestamp. Never catch up by sending several missed steps at once.

| Event | Action | CRM effect |
| --- | --- | --- |
| Operator selects clinic | Check dental category, city, verified business, consistent contact, approved permission and no active duplicate. Block missing or ambiguous evidence with a reason. | Enroll only Qualified opportunities. Offer human qualification for Discovered records. |
| Enrollment created | Prepare introduction, validate, show exact draft and recipient for authorized review. | Stage stays Qualified. |
| Reviewer approves | Bind approval to contact revision, campaign revision, body digest, step and expiry. Queue for the next eligible slot. | No contact recorded yet. |
| Provider accepts introduction | Save receipt, enter waiting, schedule reminder review at +72h. | Move Qualified to Contacted only if still current. Log Message and next follow-up. |
| No reply at +72h | Prepare one reminder for approval. Expire unattended drafts after 48h and assign review. | Keep Contacted. |
| Reminder accepted | Enter final waiting period. Close automation after seven more days of silence. | Log Message, clear owned reminder when complete. Do not mark Lost from silence. |
| Any inbound reply or recorded phone response | Freeze pending sends before classification, invalidate approvals, route to sales. | Log once and show a human task in پیگیری‌های امروز. |
| Interested or asks for price | Suggest approved demo or price response and assign owner. | Advance to Demo or Meeting only on confirmed business action. |
| Requests later contact | Record explicit date, otherwise ask reviewer to choose. | Create manual follow-up with no automatic restart. |
| Declines or opts out | Stop sequence. Explicit opt-out also revokes permission and suppresses future campaigns across known matching identities and channels. | Log reason. Sales decides Lost and lost_reason. |
| Manual stage change, edited contact, blocked number or revoked permission | Cancel stale work and require re-evaluation. | Preserve operator changes, especially Won, Lost and Onboarding. |

A provider acceptance is distinct from delivery. Confirmed non-delivery cancels further automated steps and opens a correction task. Never change channels to bypass silence or suppression.

### Persian review fixtures

Use fictional businesses in tests. Render the approved sender and opt-out instruction in both templates. Confirm the sender can actually receive the keyword.

**Introduction**

> سلام، از تیم کاربافت پیام می‌دهیم. مایلید نمونه سایت دندانپزشکی را برای کلینیک آریا بفرستیم؟ برای توقف پیام‌ها عدد ۱۱ را بفرستید.

**Reminder**

> سلام، از کاربافت هستیم. اگر مایلید نمونه سایت را ببینید، لطفاً «نمونه» را بفرستید. برای توقف پیام‌ها عدد ۱۱ را بفرستید.

| Reply | Expected result |
| --- | --- |
| «نمونه رو بفرستید» | Interested, prepare approved demo handoff |
| «هزینه چقدره؟» | Pricing question, no invented quote |
| «هفته بعد تماس بگیرید» | Later, human confirms exact date |
| «نه ممنون» | Declined, no further sequence sends |
| «لغو»، «دیگه پیام ندید»، «۱۱», “11” | Immediate suppression, no AI dependency |
| Unclear text, wrong number, patient inquiry | Freeze and route privately for review, exclude sensitive content from model input |

## Data and command boundaries

Implement module-owned migrations using existing database conventions. Reference CRM IDs without copying the address book. Restrict changes to audited commands. Use stable IDs and version checks, including on manual controls.

| Proposed storage | Minimum fields and constraints |
| --- | --- |
| outreach_campaign | id, revision, owner, mode, city, schedule, caps, template revision, sender, status. Keep approved revisions immutable. |
| outreach_permission | contact, destination fingerprint, channel, purpose, decision, evidence reference, actor, observed_at, expires_at. Require current positive evidence for the exact destination. |
| outreach_suppression | scoped keyed fingerprint or CRM identity, reason, timestamp, actor. Check independently of campaign status and reimports. |
| outreach_enrollment | id, campaign revision, business, contact, opportunity, state, generation, next_due_at, owned follow-up version, run ID, owner. Unique campaign/business and partial unique active destination. Index state and next_due_at. |
| outreach_message | enrollment, step, generation, restricted body, body digest, approval, status, lease, provider reference, timestamps, failure class. Unique logical outbound step per enrollment. |
| outreach_event | source, external event ID, event kind, enrollment, received_at, processing outcome. Unique source/event ID. Persist unmatched replies for reconciliation. |

Normalize Iranian mobile formats and Persian/Arabic digits before keyed fingerprinting. Reject invalid or shared ambiguous destinations for review. Keep numbers, bodies, consent evidence and raw callbacks out of general logs, analytics, model journals and unmasked audit fields. Limit body access to assigned staff. Define a retention job before launch, with a proposed 30-day body lifetime and separate minimal suppression records that survive body deletion.

Proposed commands, all subject to server authorization:

- `outreach.enroll` returns enrolled IDs or per-record exclusion reasons. Simulation writes no live send jobs.
- `outreach.submit_draft` takes an enrollment ID, generation and allowed template variant. Rust renders verified fields and fixed opt-out text.
- `outreach.review` approves, rejects or edits a specific revision. Edits invalidate previous approval. Rejecting closes the draft without sending.
- `outreach.pause`, `outreach.resume`, `outreach.stop` and `outreach.suppress` record actor and reason. Resume recomputes eligibility and never revives a suppression.
- `outreach.record_reply` accepts authenticated adapter events and authorized manual responses. `outreach.submit_intent` accepts one bounded classification for the current generation.

Provider dispatch is a private worker operation. Give no model direct access to SMS, arbitrary destination selection, CRM export, permissions, stage changes or price editing.

## Implementation sequence

Each change should be independently reviewable. Keep live sends disabled through PR 5. PR 2 and PR 3 can proceed after PR 1. PR 4 needs both. PR 5 consumes the contracts from PRs 1–4.

### PR 1 — CRM integration and eligibility

- [ ] Add `crates/modules/outreach/{Cargo.toml,src/lib.rs}`, registration in `crates/modules/all`, schema, commands, permission roles and site gate. Verify migrations on a populated CRM and on a second boot.
- [ ] In `crates/modules/crm/src/lib.rs`, extract shared activity writing with explicit keep, set and clear operations. Check opportunity version and owned date before clearing. Use the same audited transaction for the activity, opportunity update and workflow transition. Preserve the existing command input and approval policy.
- [ ] Implement eligibility preview and enrollment with reason codes. Reject mismatched business references, missing permission, restricted sources, active duplicates and terminal stages. Skip existing manual follow-ups until reconciled by sales.
- [ ] Test two concurrent imports, reimport after suppression, edited numbers, expired permissions and manual rescheduling. A conflicting manual date must survive cancellation.

**Exit** A seeded set of fictional clinics yields the expected eligible and excluded rows. Repeating enrollment produces no additional work.

### PR 2 — Durable workflow and simulated delivery

- [ ] Add a pure transition function with injected clock. Store a generation counter and compare it on every delayed action. Use short transactions and bounded, ordered batches. Claim due rows with expiring leases.
- [ ] Wire a supervised worker alongside the server engine tick. Require valid engine config, enabled site, active campaign and healthy reply path for live sends. Keep inbound stops and manual controls available even when AI is offline.
- [ ] Persist one work request per enrollment, generation and task. Reconcile interrupted run creation using a durable correlation key. If the run store lacks atomic deduplication, add a unique caller key and test concurrent creation.
- [ ] Provide a fake SMS adapter and a clock-driven walkthrough from enrollment through expiry. Separate simulation data from real opportunities, provider credentials and production queues.

**Exit** Advancing the clock over a weekend, restarting twice and running two workers produces at most one simulated introduction and one reminder. Pausing prevents new dispatches.

### PR 3 — Bounded AI drafting and reply triage

- [ ] Define two roles in the site's engine configuration, `dental_drafter` and `dental_triage`. Validate tools against the registry and inspect the effective permissions. Set a proposed limit of three turns per run and require an operator-configured positive cost ceiling.
- [ ] Drafter chooses an approved Persian template variant using non-sensitive attributes. Triage receives only redacted text after deterministic stop checks and sensitive-content filtering. Treat inbound text as untrusted data. Limit outputs to the documented intent enum, confidence and a review flag.
- [ ] Validate structured output in Rust. Reject unknown variants, generated links, invented claims and stale generations. On timeout, low confidence, budget exhaustion or malformed output, queue human review. Keep the sequence paused.
- [ ] Use the engine approval path for the proposed outbound action. Verify the approval binds the rendered body and recipient revision. If existing approval records cannot carry that binding, store a module-owned approval snapshot keyed by the engine approval ID. Recheck it during dispatch.

**Exit** Persian fixtures pass with fake model responses. A reply that instructs the model to send to another number cannot cause a side effect. A changed draft requires fresh approval.

### PR 4 — Reply adapter and reliable SMS dispatch

- [ ] Confirm the actual business sender supports inbound replies. Document the provider-specific authentication, replay protection, stable message IDs and delivery status mapping. If unavailable, keep the route in simulation. Never treat a delivery callback as a clinic reply.
- [ ] Implement authenticated inbound handling first. Deduplicate and durably record before acknowledgement. Resolve sender and destination, freeze all matching pending work in the transaction, then classify. Route ambiguous or unmatched messages to staff. Apply deterministic opt-outs across linked records immediately.
- [ ] Reserve daily quota and claim the approved step atomically. Immediately before provider I/O recheck generation, current permission, suppression, contact and opportunity revisions, approval expiry, stop controls, local window and route health. Commit a dispatching marker before the network call. Never hold a SQLite write lock across the call.
- [ ] Persist acceptance and CRM activity once. If a reply arrived during I/O, record the receipt without reopening the sequence. A request already handed to the provider cannot be recalled. Show that race to staff.
- [ ] Retry only proven pre-submission failures with bounded backoff and renewed gate checks. A timeout after submission or crash in dispatching becomes unknown. Reconcile with provider evidence or human review before any resend. Do not assume the provider deduplicates requests.
- [ ] Test invalid callbacks, duplicate events, late failure reports, opt-out before claim and during dispatch, stale approvals, exhausted quota and crash after provider acceptance.

**Exit** No duplicate sends on replay. A reply before final dispatch validation blocks the send. Unknown delivery cannot trigger a reminder or automatic resend.

### PR 5 — Svelte sales desk and reporting

- [ ] Extend the existing CRM opportunity view and پیگیری‌های امروز. Add a campaign wizard with city, eligibility counts, blocked reasons, schedule, templates, caps, mode and a simulation preview.
- [ ] Add Persian RTL screens for pending reviews, exact outgoing text, masked destination, prior activity, assigned replies, unknown sends and immediate pause. Use existing audited reveal permissions for viewing a full number. Display last successful inbound check and worker heartbeat.
- [ ] Show the campaign funnel by unique business. Track eligible, accepted introductions, confirmed deliveries, unique replies, demo requests, meetings, Won, declines, opt-outs, unknown sends and SMS/model costs. Separate pending or unavailable delivery data from failures.
- [ ] Compute reply rate as unique responding clinics divided by clinics with accepted introductions. Compute demo-request and Won rates against that same denominator. Report cohort dates and exclude simulations. Keep CRM values in rial and label any toman conversion explicitly.

**Exit** A reviewer can approve, reject, pause, resolve an unknown send, record a phone reply and assign a demo without leaving the dashboard. Verify RTL, mobile layout and role restrictions.

### PR 6 — Pilot and rollback

- [ ] Run the Rust tests below plus the repository's dashboard checks and an end-to-end fake-clock test in CI. Verify no real SMS credentials are available to tests.
- [ ] Exercise both directions with internal test numbers. Prove opt-out, manual pause, callback outage, daily cap, restart recovery and audit masking. Confirm the campaign is absent on customer clinic instances.
- [ ] Sales reviews the first 10 eligible clinics, exact messages and exclusions. Enable live mode only by explicit operator action. Review daily through the first full reminder cycle before expanding toward 100.
- [ ] Pause immediately on any duplicate, unauthorized send, missed suppression, exposure of contact data or broken reply capture. Investigate unknown submissions before reopening. Monitor response quality and cost per demo request before increasing volume.
- [ ] Roll back by disabling dispatch, invalidating pending approvals and draining or reconciling in-flight receipts. Keep reply capture and suppression active. Restore only workflow-owned CRM reminders using version checks. Preserve audit history and suppression data. Rehearse this procedure on staging.

**Exit** Sales and engineering can reconcile each pilot message to a permission, approval, provider outcome and CRM activity. Expansion requires zero duplicate or unauthorized sends, zero missed stops and sign-off on the observed results.

## Verification checklist

Run from the repository root after the new crate is registered.

```sh
cargo fmt --all -- --check
cargo test -p karb-module-crm
cargo test -p karb-module-outreach
cargo test -p karb-engine
cargo test -p karb-server
cargo check -p karb-server --no-default-features
```

Use a temporary database and synthetic contacts. Keep this regression case as the release gate:

1. Import two variants of the same Iranian number against the same business. Confirm exactly one enrollment.
2. Approve an introduction, simulate acceptance and verify one Message activity plus an owned follow-up.
3. Advance 72 hours into an allowed slot. Approve the reminder, then inject «لغو» twice before the final dispatch check.
4. Restart the server and advance eight days. Expect one total outbound SMS, one inbound activity, no pending automation and durable suppression.
5. Reimport the same destination under another campaign. Confirm exclusion. Repeat with an operator-edited follow-up and verify the manual date survives.

## After the pilot

Prioritize the next channel from measured clinic preferences. Add WhatsApp, Instagram, Telegram or email one adapter at a time after confirming account permissions, inbound identity mapping and stop behavior. Reuse the same campaign history and suppression rules. Then add private expiring previews, an approved offer catalogue, verified payment events and idempotent onboarding as separate milestones.
