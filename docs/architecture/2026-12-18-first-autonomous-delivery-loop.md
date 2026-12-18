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

**Excluded (fact):** clinical records, diagnosis, the visitor and patient assistant (FD-47 "later"), online payment by patients, and a custom domain (#196).

## 2. Two runs

| Run | Organisation | Purpose |
|---|---|---|
| **Internal (first)** | Karbaft itself, selling to a prospect. The demo is provisioned for a named lead, not for a paying customer | prove every step on our own operations, with no customer at risk |
| **External (second)** | one real Shiraz dental clinic (named publicly only with consent, FD-56(7)) | prove value, time and cost on a paying or pilot customer |

## 3. The loop, stage by stage: status today

Status: **auto** (runs without a human) · **assisted** (a tool exists; a human drives it) · **manual** · **blocked** (by a gap or a decision).

| # | Stage | How it runs today | Status | Blocker or gap | Track |
|---|---|---|---|---|---|
| 1 | Market research | founder; intelligence registries; competitor pass 1 | manual | — | B |
| 2 | Content | P0 drafts in the repo; publishing through the pack or dashboard | assisted | founder approval (FD-56(8)) | B |
| 3 | Landing page | `/dandanpezeshki` exists, unpublished; PR #544 (qualify the custom-domain claim) | assisted | FD-47; PR #544 | B |
| 4 | Solution composition | `pack:dental` + `karb pack apply --dry-run` | assisted | the standard customer build with appointments (#325, FD-56(4)) | A |
| 5 | Working demo | `demo-dental` through «ساخت دمو» (host agent, job runner, FD-48) | assisted | nightly reset (#262); explore mode (#263) | C |
| 6 | Pricing | pioneer dental plans on karbaft.ir (drafts) | blocked | P-series and prices unapproved (FD-47, FD-53) | B |
| 7 | Customer configuration | first-run checklist (#225) and lessons (#232) are merged; no business interview (#333) | manual | intake form or interview | C |
| 8 | Order | Zibal provider built; plans carry prices in rial | blocked | FD-47; Zibal activation and the payment gate (#175, founder's commercial checklist) | B |
| 9 | Provisioning | host agent `provision` verb (FD-48) | assisted | the founder's go per production step | C |
| 10 | Validation | health checks, H0 drills, backups | assisted | no per-delivery gate (tests, isolation, audit) | A |
| 11 | Delivery | onboarding pieces merged; cut-over on the founder's go | manual | owner onboarding (#202); FD-42: no preview link before onboarding | C |
| 12 | Operations | booking reminders, owner alerts, daily backups | auto | the Kavenegar line or the second gateway (#502) | A |
| 13 | Support | health status, alerts to the founder | manual | — | C |
| 14 | Feedback | interviews by the founder | manual | in-app feedback (parked) | B |

**Summary (fact):** stages 5, 9 and 12 already run with tools; 1, 2, 3, 4, 7, 10, 11, 13 and 14 need a person; 6 and 8 are blocked by founder decisions. **No new module is needed for the first loop.**

## 4. What to measure in every run

| Metric | Definition |
|---|---|
| Delivery time | from the accepted request to a healthy HTTPS site, minus recorded external delays (master reference §14) |
| Human effort | minutes per stage, per person (founder, agent session) |
| Cost per site | `asm:server-price-v` ÷ sites per server + SMS + AI from the wallet + human time (`data/business/pricing/assumptions.csv`) |
| Reliability | failed steps, retries, rollbacks, incidents in the first 30 days |
| Customer value | leads and bookings per month against the baseline the clinic reports, and the no-show trend (#393) |
| Repeatability | delivery time and human minutes for the 2nd and 3rd delivery against the 1st |

Records: `data/business/delivery-runs/<date>-<run>.md`, one per run, with the table above filled in. Nothing personal goes in the public repo.

## 5. Milestones

| Milestone | Exit test | Main dependencies |
|---|---|---|
| **L1 Internal dry run** | a prospect demo is provisioned, onboarded and handed over on a demo site; every stage is timed | #544, the standard build decision (#325) |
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
