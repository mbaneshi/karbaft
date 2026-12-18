# Milestone spec: Karbaft First Autonomous Delivery Loop

**Date:** 2026-12-18 · **Status:** milestone approved in FD-55; the details below are proposed. **Tracks:** A (product and platform) · B (market, content and commercial) · C (autonomous Karbaft, demos and delivery). Gaps: `data/platform/gaps.csv`.
**Rule:** the goal is not to build 63 modules before the first delivery. It is to deliver one useful, validated solution end to end, measure it, and remove human steps one at a time. Each statement below is marked **fact** (verified in the repo or the registries), **hypothesis** or **recommendation**.

## 1. The smallest commercially meaningful solution

**Recommendation:** a **dental clinic at T1–T3 in Shiraz, in Persian**: a site, blog, lead form, online booking with SMS confirmation and reminders, owner alerts and the owner checklist and lessons.

Why (facts):
- master reference §2: dental clinics in Shiraz and Fars first; the target is five paying customers;
- `pack:dental` exists and `demo-dental` is live (#340);
- booking, reminders, cancellation and rescheduling are `built` and tested on demos (`features.csv`, `feat:booking.*`);
- three P0 drafts already exist (`art:0001`, `art:0003`, `art:0005`);
- pilot 1 is the strongest of the ten (`data/business/pilots/01-dental-clinic.md`).

**Excluded (fact):** clinical records, diagnosis, the visitor and patient assistant (FD-47 "later"), online payment by patients, a custom domain (#196), **cold SMS outreach** (needs a new FD-34 decision plus legal wording) and **AI-written outreach** (S8 not built).

## 2. Two runs

| Run | Organisation | Purpose |
|---|---|---|
| **Internal (first)** | Karbaft itself, selling to a prospect. The demo is provisioned for a named lead, not for a paying customer | prove every step on our own operations, with no customer at risk |
| **External (second)** | one real Shiraz dental clinic (named publicly only with consent, FD-56(7)) | prove value, time and cost on a paying or pilot customer |

## 3. The loop, stage by stage: status today

**Corrected 2026-12-18** after checking against latest `dev` (`356b01c`) and the founder's description (`docs/business/2026-12-18-first-commercial-loop-readiness.md`, `data/business/first-loop-readiness.csv`).

Status: **auto** (runs without a human) · **assisted** (a tool exists; a human drives it) · **manual** · **blocked** (by a gap or a decision).

| # | Stage | How it runs today | Status | Blocker or gap | Track |
|---|---|---|---|---|---|
| 1 | Prospect discovery | the founder's private `find-clinic` data exported by `tools/lead-scout`, imported as CSV into the CRM (S2, #454) | assisted | discovery runs **outside the repo** | B |
| 2 | Digital-presence audit | opt-in homepage check, scored 0–5, written to `report.json` (not to the CRM); covers clinics with a website only | assisted (thin) | a richer audit, if any, is outside the repo | B |
| 3 | Opportunity identification | a 0–100 score typed in by hand; one opportunity per imported business | manual | the scoring rules are not built | B |
| 4 | Outreach content | template text plus a demo site from `pack:dental` with name and city | assisted | AI wording (S8) and the content engine (#361) are not built | B |
| 5 | Outreach preparation | drafts and the approval queue (S4, #494); demo from a lead with a tracking link (S3, #472) | assisted | **merged, but in no release tag**: probably not live on karbaft.ir | B |
| 6 | Human-reviewed sending | the founder approves in the queue and sends by hand; opens are counted | manual | cold SMS needs a new FD-34 decision, legal wording and an opt-out line; the clinics have landlines only | B |
| 7 | Response and follow-up | logged in the CRM; follow-up timer (S5, #516) is an open PR | manual | — | B |
| 8 | Proposal | manual; the pioneer dental plans are drafts | blocked | P-series and pricing go (FD-47, FD-53) | B |
| 9 | Payment | Zibal sandbox only; ZarinPal merchant approved (#517), provider PR #543 needs the `core-change` label; card transfer against an invoice (#319) | blocked | founder: price, receipt and VAT (#175); provider window ends about 2026-12-24 (FD-34) | B |
| 10 | Solution composition | `pack:dental` + `karb pack apply --dry-run` | assisted | the standard customer build with appointments (#325, FD-56(4)) | A |
| 11 | Provisioning | host agent `provision` verb (FD-48); per-feature-set binaries on arvan-box (`deploy/karb-host-ops`) | assisted | the founder's go per production step | C |
| 12 | Delivery and owner hand-over | setup link sent once by SMS; fallback `karb user create-owner --setup-link`; checklist (#225) and lessons (#232) merged | assisted | the link is never retried (#356); Kavenegar `412 invalid sender` (#319); the FD-42 onboarding gate is the founder's call while #202 is open | C |
| 13 | Operations | booking reminders, owner alerts, daily backups | auto, **if SMS works** | #356, #319; the second gateway (#505) refuses links | A |
| 14 | Support and feedback | health status, alerts; interviews by the founder | manual | in-app feedback (parked) | C |

**Summary (fact):** no new module is needed. The first paying customer is blocked by four things only, all of them the founder's: an approved pilot price, a lawful way to be paid with a receipt, a reliable owner hand-over, and three production go-aheads (import the prospect list into the live CRM, accept the site request, cut over from preview to live). Releasing S3 and S4 is cheap: it is a tagged release, which the agent can install on karbaft.ir under FD-50.

## 4. What to measure in every run

| Metric | Definition |
|---|---|
| Delivery time | from the accepted request to a healthy HTTPS site, minus recorded external delays (master reference §14) |
| Human effort | minutes per stage, per person (founder, agent session) |
| Cost per site | `asm:server-price-v` ÷ sites per server + SMS + AI from the wallet + human time (`data/business/pricing/assumptions.csv`) |
| Reliability | failed steps, retries, rollbacks, incidents in the first 30 days |
| Customer value | leads and bookings per month against the baseline the clinic reports, and the no-show trend (#393) |
| Repeatability | delivery time and human minutes for the 2nd and 3rd delivery against the 1st |
| Acquisition | response rate, link-open rate, time to first reply, cost per acquisition (the funnel already counts per message tag, S1) |

Records: `data/business/delivery-runs/<date>-<run>.md`, one per run, with the table above filled in. Nothing personal goes in the public repo.

## 5. Milestones

| Milestone | Exit test | Main dependencies |
|---|---|---|
| **L1 Internal dry run** | the release with S3 and S4 is deployed; one manual outreach cycle is logged through the queue; a prospect demo is provisioned, onboarded and handed over; every stage is timed | a tagged release with #472 and #494; #544; the standard build decision (#325) |
| **L2 First external delivery** | one Shiraz clinic is live with booking and reminders; metrics recorded; consent for naming asked | P-series and the pricing go; Zibal or manual invoicing; onboarding (#202) |
| **L3 Second delivery** | the 2nd clinic takes **≤ 50% of L2's human minutes** | nightly demo reset (#262); intake form; delivery gate |
| **L4 Self-serve trial** | a visitor goes from the dental landing page to a trial site without a human step (FD-48 v2, #195) | security and governance gaps closed first (FD-56(1)) |
| **L5 One-click standard delivery** | order → validated, delivered site for the standard dental configuration, with human escalation only on exceptions | payment, entitlements (#200), operations wrappers (FD-50 style) |

## 6. Gap Intelligence Agent (future, planning only)

`agent:intel.gaps` (catalog row in `data/business/intelligence/agents.csv`, status `proposed`). It would watch code, tests, releases, the feature registry, deployments, market intelligence, customer feedback and delivery-run records, to:
- detect gaps that open or close;
- detect outdated claims (an article or page whose `evidence` feature changed status);
- recommend roadmap changes.
It writes proposals to `data/platform/gaps.csv` and to issues, commenting on an existing issue rather than opening a duplicate. It never changes claims, prices or the roadmap itself. **No monitoring infrastructure in this phase** (`PARKING.md`, continuous market-intelligence engine).
