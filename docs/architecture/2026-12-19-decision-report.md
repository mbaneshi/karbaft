# Decision report: what is settled, what is open, what to do next

**Date:** 2026-12-19 · **Role:** consultancy, research and planning only (FD-57). Nothing here authorises implementation, releases, outreach or financial commitments.
**This document supersedes the scattered decision lists** in `docs/architecture/2026-12-18-foundation-dual-track-report.md` §15, the "Still open" table in `docs/business/2026-12-18-pricing-decisions.md`, and the founder-decision sections of the architecture docs. Those stay as evidence.
**Labels:** **F** fact · **H** hypothesis · **R** recommendation.

## 1. Established decisions and where they are recorded

| Topic | Decision | Recorded in |
|---|---|---|
| Philosophy, identity, dual track, engineering principles, adjustable kernel budget, Business as a Cell or Codebase, ecosystem, commercial principles, consultancy role and escalation rule | settled | **FD-57** |
| Global-first architecture, research and content; Iran as the initial validation market; FD-42 and FD-43 order unchanged | settled | FD-52, `VISION.md`, master reference §11 |
| Tiers T0–T8 with Persian labels; not cumulative; standalone products and bundles; availability per solution × feature × market; EUR reference; no price approved | settled | FD-53 |
| The 1,000-topic baseline; ten pilots; market intelligence (planning) | settled | FD-54 |
| Autonomous Karbaft in principle; milestone "First Autonomous Delivery Loop" | settled | FD-55; #545 (delivery loop milestone) |
| Event-driven modules as the direction; L0–L5; dashboard-only approvals; standard validated customer build; no claim before delivery; licence-accurate open-source claims; customer naming with consent; one gap registry, three tracks | settled | FD-56 |
| Nothing unbuilt is sold; plans stay drafts | settled | FD-47 |
| Prepaid wallet; provider activation package; production steps and narrow wrappers | settled | FD-20, FD-34, FD-48, FD-50 |
| Initial outreach is manually controlled | settled | the founder's direction, 2026-12-18 (D-F6); `docs/business/2026-12-18-first-commercial-loop-readiness.md` |

## 2. Audit questions already resolved by existing principles (closed; not escalated)

| Question | Resolved by | Resolution |
|---|---|---|
| D-F2 kernel budget | FD-57 | adjustable by justified decision; each kernel change is judged on the FD-57 criteria |
| D-F6 cold SMS | the founder's direction + FD-34 | manual outreach only; automation is evaluated case by case |
| D-F9 philosophy and principles | FD-57 | recorded |
| D-F5 staff accounts | FD-57 (evidence-driven abstraction) | build them when a pilot customer needs them; nothing before |
| D-F4 onboarding gate | FD-56(5) + FD-42 | judged by **verified operational readiness** (a reproducible hand-over that works), not by merged documents. Becomes a test in L1 (#545) |
| P-1 identity | FD-57 | multi-industry platform plus services; first customers are SMBs (dental first, not only) |
| P-3 platform unit | FD-24 + FD-53 | per business instance, with modules, seats and consumption on top |
| P-5, P-6, P-7, P-10, P-16, P-18 | FD-20, FD-53, master reference §1 | resolved earlier (see the pricing decisions file) |
| P-9 four public families | FD-53 (bundles allowed) | a presentation choice; left to the pricing page work, not a founder decision |
| P-11 price visibility | FD-47 + FD-57 (transparency) | standard prices public once approved and FD-47 is lifted per page; custom by quote |
| P-13 free offer | FD-53 (T0 Community) + FD-57 | the community edition and demos with stated limits; trial terms come with the self-serve work (#195) |
| P-19 feature requests | FD-57 + FD-22 | evaluate the general value: roadmap if reusable, paid custom work otherwise, never a promised date |
| P-12, P-15, P-17 | — | deliberately deferred (§11) |
| The GitHub as codebase question | FD-57 | deliberately open |

## 3. Genuinely unresolved founder decisions (only these)

### U1. The meaning of ADR 0022 for stored names *(irreversible; due before the first customer's data)*
- **Exact decision:** what happens to an entity, command or permission name once it is stored in a customer's hash-chained event log or role rows.
- **Existing:** ADR 0022 (FD-2) says module-qualified names, with short aliases removed "over one major version". F6 guards the names.
- **Evidence (F):** appointments uses bare `booking`, `service`, `provider`, `booking:write`; CRM uses `crm_business`, which becomes the table `crm_crm_business` (foundation audit A). Production karbaft.ir builds `leads` only, so **no customer log holds appointments names yet**; only the resettable demo sites do.
- **Alternatives:**
  - (a) keep the current ADR, so aliases expire and old logs carry names the code no longer knows;
  - (b) **names that reach stored data are permanent; aliases for them are never removed**, and the expiry rule applies only to API-only names;
  - (c) (b), and also rename appointments to qualified names **now**, while only demo data holds them, keeping the bare names as permanent aliases.
- **Trade-off:** (c) costs a small module change now and saves a permanent dual naming in every clinic's log.
- **Recommendation: (c).** Amend ADR 0022 with rule (b), and schedule the appointments rename before the first clinic goes live.
- **Cost of delay:** after the first live clinic, the bare names are permanent in that log.

### U2. Payment and receipt route for the first customers *(financial and legal)*
- **Exact decision:** how the first customers pay and what document they receive.
- **Existing:** FD-47, FD-53; #319 (activate the SMS line and Zibal), #175 (founder commercial checklist), #543 (ZarinPal provider).
- **Evidence (F):** Zibal is built (verified callbacks, no double payment, plan receipts); ZarinPal uses the same seam (#543 open). The buyer gets a **payment receipt, not a tax invoice** (no seller tax id, no VAT line, no Moadian adapter). A card transfer can be recorded only as wallet credit (`karb wallet topup --ref`). **Founder fact:** two providers are available and SMS is ready; production activation and an end-to-end test are not yet evidenced in the repo (§8).
- **Alternatives:** card transfer + numbered manual invoice · Zibal IPG on karbaft.ir · ZarinPal IPG after #543 · a formal Moadian invoice from the start.
- **Recommendation:** confirm the legal form and VAT status with an accountant first. Then card transfer against a numbered invoice for the first clinics; then ZarinPal (lower fee) with Zibal as config fallback; plan the Moadian adapter before 1406 (`docs/business/2026-12-18-payment-and-receipt-options.md`, with 16 accountant questions).
- **Cost of delay:** the provider activation window (FD-34) ends around 2026-12-24.

### U3. Exchange-rate policy *(financial)*
- **Exact decision:** which Iranian rate (CBI remittance, exchange centre, free market) is used for (i) foreign-cost conversion, (ii) foreign quotes, (iii) the reference-book translation.
- **Evidence (F):** CBI USD 2,031,442 IRR vs free market 2,865,000 IRR (2026-12-17/18), a gap of about 41%. Market factors measured in local currency make the local price nearly rate-independent (4.22 vs 4.23 million rial in the illustration), but costs paid abroad are not.
- **Recommendation:** the free-market rate for costs paid abroad (it's what Karbaft actually pays), local-currency indices for local prices, and a quarterly review.
- **Cost of delay:** low until a foreign quote is made.

### U4. Cold outreach channel scope *(legal; can wait)*
The FD-34 activation package covers sign-in codes and owner alerts, not marketing SMS. Imported clinics have landlines only. **Recommendation:** keep this open; outreach stays manual (phone, in person, Bale) until consented mobiles exist. Escalate only when SMS outreach is wanted.

That is the whole list. Everything else is either resolved (§2) or deliberately open (§11).

## 4. Contradictions and inconsistencies needing attention
1. **Claims vs measurement:** "17 MB per site" is stale; production is about 32 MB (`asm:ram-per-site`). Cutoff resilience and on-prem are untested but claimed in README and VISION. **R:** qualify these in public copy (FD-56(5)).
2. **The ADRs vs the code on replay:** ADR 0005 and 0009 promise rebuilding a module's past from the log, but the log holds field names only since K6. **R:** an ADR note, and the event seam gets its own contract.
3. **Bale approvals:** #178, #182 and engine spec R-053 still describe approving in Bale, against FD-56(3). **R:** a docs correction.
4. **Ledger gaps:** FD-49 (content engine) lives only on an unmerged branch, and FD-51 (page budget) has no row. **R:** add the rows when those PRs merge.
5. **Customer names in public issue titles** (#187, #188, #425), against FD-56(7). **R:** rename them neutrally (founder or release desk).
6. **Tracking drift:** #415 (revenue circulation) lists S1–S4 unchecked although they are merged; the S4 plan file isn't on dev.
7. **The README says "open source"** without naming licences, while the module crates are Apache-2.0 and the workspace AGPL-3.0 (FD-56(6)).

## 5. Revised foundational priorities (kernel budget adjustable; judged on FD-57 criteria)
| Order | Item | Why now | Kernel impact |
|---|---|---|---|
| 1 | ADR 0022 permanence + the appointments rename (U1) | one-way door before the first clinic | none (module) |
| 2 | Contract snapshot + grow-only schema tests | catch silent data loss and renames | none (tests) |
| 3 | Reproducible release: CI builds the image (#476); the feature-set registry (#325) | "standard validated build" (FD-56(4)) | none |
| 4 | Safe external effects: demo outbox isolation, the provider idempotency key, the SMS log | at-least-once sends; demo safety | small (outbox) |
| 5 | Authority: engine owner and requester columns, one actor format, one approval inbox, requester ≠ approver for money | before any agent acts | engine crate |
| 6 | **Design** the integration-event contract (ADR), implementation deferred | FD-56(1), FD-57: design the contract, defer the capability | decision now; implementation later, budget by ruling |
| 7 | Party, roles, entitlements (#200), site specs (#201) | scaling | when consumers appear |

## 6. Global economic and pricing methodology (summary of `docs/business/2026-12-18-global-pricing-economics.md`)
- **Local price** = EUR reference price × market factor **F**, converted at the market rate. The floor is the delivery cost ÷ (1 − margin); the ceiling is a share of the value created. Then local rounding and VAT.
- **F** = a weighted geometric mean of the general price level, the wage of the role the product saves time for, local competitor prices, and willingness to pay (weight 0 until measured). Germany = 1. Starting weights 0.2 / 0.4 / 0.4 are to calibrate.
- **Services (book 3)** are priced on hours × the loaded local cost ÷ (1 − service margin), checked against local agency rates, never scaled by F.
- **Why not PPP alone (F):** PPP is economy-wide; Karbaft's AI and hosting costs don't fall with local prices; value follows wages and business revenue. B2B regional pricing in practice sits near exchange-rate parity (Shopify Plus charges India 0.87 of the US price, although India's price level is 0.23).
- **Illustration only:** for a T3 dental clinic, Iran comes out near 420,000 toman a month (close to the existing pioneer 500,000 toman), the UAE AED 52–82, Germany €39. **The key finding:** the Iranian level cannot carry included human support at a 70–80% margin, so the product must be self-service by default with support sold as a service. This follows FD-57's no-underselling rule.
- **Missing before any real price book:** the server price V, setup and support hours, dental economics (fees, admin minutes per booking), local agency rates, willingness-to-pay evidence, UAE competitors, and legal review for foreign collection.
- **Indicators:** 328 rows for 20 markets (246 known), with sources (`data/business/pricing/economics.csv`).

## 7. Product strengths and differentiation (summary of `docs/business/2026-12-18-product-strengths.md`)
- **Verified differentiators (F, absent from competitors' pricing pages; confirm before public comparison):**
  - a tamper-evident, hash-chained audit log
  - AI changes that a human approves
  - cookie-free analytics with no foreign page scripts
  - SMS and AI provider failover
  - automatic demo sites from packs
  - a transactional outbox
  - rollback deploys and encrypted off-site backup
- **Parity, not a differentiator:** Persian-first (in Iran), fa/ar/en pages, phone sign-in, FAQ and knowledge.
- **Do not claim yet:**
  - working through cutoffs (never drilled)
  - on-prem (never installed on a mini PC)
  - "full export" (per table today)
  - "17 MB"
  - "business OS" (an honest headline today is "a multi-industry website with booking")
- **Servable now with configuration:** clinics (administrative), salons, law and counselling, professional and engineering sites, multilingual sites. **Needs configuration:** restaurants and cafés, mobile shops, handicrafts. **Needs development:** seat-based classes, checkout retail, POS, invoicing and accounting, export trade.
- **Only 15 of 243 features are production-proven.** Booking and the shop run only on demo builds.

## 8. Actual readiness of SMS, payment and delivery
| Item | Provider available | Integration | Configured in production | End-to-end verified |
|---|---|---|---|---|
| SMS: smsgate (founder's phone) | yes | built | yes (owner alerts) | partly: a single phone, cap 20 a day, failed hand-over 2026-12-14 (#356) |
| SMS: Kavenegar | yes | built | line inactive (`412 invalid sender`, #319) | no |
| SMS: Melli Payamak | **founder: ready** | PR #505 (draft; refuses links) | no | no |
| Payment: Zibal | approved | built (verify, no double payment, receipts, wallet) | sandbox | no |
| Payment: ZarinPal | approved (#517) | PR #543 (needs `core-change`) | no | no |
| Owner hand-over | — | setup link + CLI fallback | yes | link never retried (#356) |
| Delivery build | — | per-feature-set binaries on the demo host | production is `leads` only | demos only |

**R:** the founder's "SMS ready" most likely refers to the Melli Payamak account or the phone gateway. Ask for one recorded end-to-end send on the production host; that closes the question. **Unknowns (D-F10):** karbaft.ir's running version (the version endpoint needs a login), any richer audit or scoring outside the repo, and off-site backup coverage for new sites (#187 paused since 2026-11-21).

## 9. Blockers by gate
| Gate | Blockers |
|---|---|
| **First customer** | U1 (stored names); U2 (payment and receipt route; legal form and VAT); a tagged release with S3 and S4 on karbaft.ir; the standard build with booking (#325, #476); one verified SMS send and a reliable hand-over (#356); demo isolation verified; the founder's go-aheads (CRM import, site request, cut-over) |
| **Automation** | engine owner and requester; one approval inbox; requester ≠ approver for money; enforced engine caps; the send idempotency key; an SMS log and metering; a phone-keyed suppression list and inbound stop; #234 and #235 decided; U4 |
| **Scaling** | the integration-event seam implementation; Party; roles and invitations; entitlements (#200); site specs (#201); the single-opener lock; a Moadian adapter (before 1406); full export (#323) |

## 10. Next ten recommended tasks (specifications only; each needs its own authorisation)
| # | Task | Owner | Acceptance |
|---|---|---|---|
| 1 | Accountant session: legal form, VAT, Moadian (16 questions ready) | founder | written answers attached to #175 |
| 2 | Decide U1; draft the ADR 0022 amendment PR (docs) | founder → Claude | ADR text merged by release-agent |
| 3 | Spec: appointments qualified names with permanent aliases | Claude (spec) | issue with migration and test plan |
| 4 | Spec: contract snapshot + grow-only schema tests | Claude (spec) | issue with acceptance tests |
| 5 | Spec: a standard customer build, a feature-set registry and lint, CI release image (#325, #476) | Claude (spec) | issue updates with acceptance |
| 6 | One recorded end-to-end SMS send and one sandbox-to-live payment test on the production host | founder | log lines and screenshots in #319 |
| 7 | Release planning: a tag that includes S3 and S4 (#472, #494) | release-agent / founder | karbaft.ir on that tag |
| 8 | Spec: demo outbox isolation + the provider idempotency key + the SMS log | Claude (spec) | issue with tests |
| 9 | Public copy correction list (17 MB, cutoffs, on-prem, export, open-source wording, Bale approvals) | Claude (draft) | PR(s) for review |
| 10 | Pricing data collection plan: the server price V, setup and support hours, five clinic interviews (dental economics and willingness to pay), UAE competitors | founder + Claude | the assumptions register filled; an interview guide |

## 11. Deliberately open until evidence emerges
- actual prices and the regional formula weights (needs costs, interviews and pilots)
- the kernel size ceiling (decided per change under FD-57)
- per-customer feature scope (from real requests)
- GitHub as the codebase substrate (FD-57)
- implementation authorisation (outside this phase)
- the exact operational state of services (needs tests: task 6)
- P-12 autonomous pricing, P-15 enterprise, P-17 partners
- cold SMS outreach (U4)
- the foreign-lane payment and legal entity (lawyer)
- the value-share ceiling for pricing (assumed 10–30%; needs evidence)
