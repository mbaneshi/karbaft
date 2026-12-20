# Bridge: Karbaft Personal and Karbaft Business (پل شخصی و کسب‌وکار)

**Status: PROPOSAL for founder review. Research only; nothing here is built or decided.** Names "Karbaft Personal" and "Karbaft Business" are working labels. The brand is not decided (the hold on #344 (personal-assistant proposal), #380 (personal assistant that becomes your software) and #381 (personal OS vision) stays; the brand question Karbaft vs Houshkar is open, see `docs/superpowers/specs/2026-12-19-multi-brand-multi-market-model.md`). Where this file says "should", read "if the founder proceeds".

Registry used: `data/capabilities.csv` (CAP-xxx), `data/needs.csv` (NEED-xxx), `data/segments.csv` (IND-xx), `data/feature-packs.csv` (PACK-xx). Business-side ids come from `docs/roadmap/matrix.csv` (`crm`, `booking`, `shop` family = `catalog`, `orders_cart`, and so on). Evidence tags: [VERIFIED] read in code or docs, [SECONDARY], [INFERENCE], [HYPOTHESIS].

## 1. Why a bridge matters

- Several segments are both a person and a business owner: IND-08 (small-business owner), IND-12 (creator and online seller), IND-11 (freelancer), IND-14 (tradesperson), IND-10 (licensed professional). `segments.csv` already flags IND-08 and IND-12 as bridges to Karbaft Business, and PACK-31 is the "small business bridge".
- Every individual is also a *customer* of some business: clinic, school, landlord, shop. The business-side Karbaft sites already hold the other half of those relationships (CRM, bookings, orders).
- The strongest wedge for the business side so far is "get customers" (roadmap README: growth before back office). An individual-side assistant that can *send a well-formed request to a Karbaft business* is a distribution path for the business product, and a business that already runs on Karbaft is a supply of useful structured services for the individual product. [HYPOTHESIS: needs validation, see VAL-24 and VAL-25 in `validation-plan.md`.]
- Risk to guard against: collapsing the two into one blob of data. A person's private life must not leak into the business they own, and a business customer's record must not become part of someone's personal memory without consent.

## 2. Constraints found in the code audit (read these first)

Source: code audit recorded in `data/capabilities.csv` (`karbaft_evidence` column), `docs/adr/0020-deployment-model.md`, `KERNEL.md` figures quoted in `analysis_summary.md`. Audit base: `dev` at 94df145d (v0.18.13).

| Constraint | Evidence | Consequence for the bridge |
|---|---|---|
| The wallet is per site (a single row, `CHECK id=1`), not per person | CAP-041 `wallet.rs per SITE`; per-person wallet is #446 (per-user wallet and tool execution, open) | A person paying a business and a person paying for their own assistant are two different wallets today. A "personal wallet" needs new design before any payment bridge |
| One SQLite database and one process per business; shared multi-tenant process was rejected | ADR 0020 (approved 2026-12-07) | There is no shared database where a person's data and a business's data can sit side by side. Any exchange is *between instances over an API*, as the control room already does ("talks to sites only through their API", FD-24) |
| End-user sign-in exists (phone code, `end_user` table), but the end-user cookie does not open `/v1` | CAP-040 evidence: "End-user cookie does not open /v1" | A signed-in end user of a business site cannot call the same API an owner or agent uses. Delegated access by a person needs a new token type (the Android owner-app design already lists "bearer-token auth for devices" as a needed server change) |
| End-user identity is per site (one `end_user` table per site database) | `core/src/end_user.rs`, ADR 0020 | "One identity across businesses" does not exist. It would be a linking layer (proposal in section 4), not a refactor of the existing table |
| Cookie scope under a shared parent domain gives no isolation between customers | ADR 0020 warning (`*.karbaft.ir`, `SameSite=Lax`, until same-origin check H0-11) | A personal workspace must not live on a subdomain next to business sites without that fix; own domain or separate origin first |
| Permission model for sharing is only proposed | CAP-047 (`proposed`, #381 universal permission model) | Consent grants in section 5 are all new work |
| Agent approvals exist in the engine, no production roles | CAP-037 `partial`: ADR 0025 approvals implemented, #234 and #235 open | Agent-to-agent exchange can reuse approvals, but consumer roles and limits are not built |
| Plans are one-off purchases without auto-renew | CAP-042 evidence: `plans.rs` | Business-to-person subscriptions (packages, memberships) cannot renew by themselves |
| Redaction before model covers phone, email, card only | CAP-049 | Shared documents carrying names, addresses or health text are not covered by the current redaction |
| Kernel line budget is almost used: 26,724 of 26,750 lines | `analysis_summary.md`, `KERNEL.md` | Everything in the bridge should be modules and adapters, not kernel growth; each kernel change needs the `core-change` route (FD-50) |

[INFERENCE] Together these say: the bridge is feasible only as **API-level exchange between separate instances**, using proposals that match existing patterns (hub model of ADR 0020 amendment: thin, own SQLite, talks to sites through their API, holds little data). Whether that is one personal instance per person ("business of one", as the Android design suggests) or a central personal hub is an open architecture decision, not made here.

## 3. Model (proposal)

```mermaid
flowchart LR
    P[Person: one verified phone identity] --> PW[Personal workspace: private by default]
    P --> XW[Professional workspace: business of one or owner view]
    XW --> BS[Karbaft Business site: separate instance]
    PW -- consent grant with scope purpose expiry --> BS
    BS -- service offers and status events --> PW
    PW -. personal agent .-> BA[Business agent]
    BA -. typed commands, approvals .-> PW
```

Terms:

- **Identity (هویت):** the person, proved by phone number (the existing phone sign-in, CAP-040). One person, possibly several sites and workspaces.
- **Personal workspace (فضای شخصی):** memory (CAP-023), files (CAP-032), notes, goals, finances, health, family. Default visibility: private. Nothing from here is visible to any business unless the person grants it.
- **Professional workspace (فضای حرفه‌ای):** what the person does for income. For an employee it can stay empty. For a freelancer or a creator it is a "business of one" (same account, SMS and wallet model as a small business, as the Android design states). For an owner it is the owner's view of the Karbaft Business site(s). The professional workspace is a *different* store from the personal one, even when the same human opens both.
- **Relationship (رابطه):** the record on the business side that "this person is our customer". It belongs to the business (its CRM `Party`), under the business's retention rules. The person sees their side of it (visits, orders, documents shared) in their own workspace.
- **Grant (مجوز):** a person-created, scoped, time-limited, revocable permission. See section 5.

## 4. Shared identity, separate workspaces

| Question | Proposal | Reason |
|---|---|---|
| One login for both worlds? | One person-level identity (phone-verified). Workspaces are separate stores under it | Fits "business of one" and avoids two accounts for freelancers |
| Same data in both? | No. Linking happens only through explicit grants | Personal data private by default |
| Can the business owner see their own staff's or customers' personal workspace? | Never by default. The owner sees the business site only | The business-side CRM already treats customer data as personal data (retention, audit, redaction) |
| Who is the "customer" on the business side? | A Party record created by the business, optionally linked to the person's identity when the person grants it | Linking is the person's act, not the business's |
| Display | Clear mode switch and badge ("شخصی" / "کاری"), never mixed feeds | Avoid accidental disclosure; [HYPOTHESIS: needs prototype test, VAL-21] |
| Cookie/origin | Personal workspace on its own origin, not under `*.karbaft.ir` business subdomains | ADR 0020 cookie warning |

[OPEN, architecture] Linking identities across separate instances needs a discoverable person id and per-business pairwise pseudonyms (so two businesses cannot correlate the same person). Not designed here.

## 5. Consent-based exchange (principles)

Grant fields (proposal): `who` (business or professional), `scope` (named fields or documents, never "all"), `purpose` (one sentence shown to the person), `expiry`, `use` (read once, read while valid, or write), `revoked_at`, `audit` (each access logged and visible to the person). Rules:

1. Private by default; no grant means no access and no inference leakage (no "we noticed you...").
2. Share a *copy with a purpose*, not a live window onto the workspace, unless the person chooses live. A copy lets the business keep its record under its own retention; a live link can be revoked completely.
3. Revoking stops future access and asks the business to delete or archive per its retention rule. It cannot recall what the business already stored. State this honestly in the UI. [SECONDARY] The e-commerce law (Arts. 58 to 59, research D section 1) points the same way: explicit consent for sensitive categories, stated purpose, minimisation, and subject access, correction and deletion on request; **needs a qualified Iranian lawyer** (research D "Needs a qualified Iranian lawyer", item 1).
4. Sensitive categories (health, children, finances, religion) need an explicit per-item confirmation, not a blanket "I agree".
5. Minors: personal workspace of IND-23 and IND-25 is excluded from any business grant by default (needs parental and legal review; research D gap).
6. Every grant and every access is visible in one list: "who knows what about me" (NEED-002, CAP-044).

## 6. Nine scenarios (proposals; each is a hypothesis until validated)

Notation: **P** = person side, **B** = business side (`matrix.csv` ids). "Exchanged" lists the minimum data that moves.

| # | Scenario | Flow (proposal) | Exchanged (with consent) | Individual side | Business side | Constraint to resolve | Evidence |
|---|---|---|---|---|---|---|---|
| S1 | **Appointment with a clinic** | Person asks assistant "book me a dentist"; assistant looks up a Karbaft clinic's public availability, proposes slots, person confirms; clinic books; reminders go to both | name, phone, preferred slot, reason (short), optional: relevant history the person chooses | NEED-042 (find doctor, book, remember visits), CAP-026, CAP-027, CAP-052 | `booking`, `crm`, `forms_leads`, `drv_sms` | Clinic online booking exists on business side ([VERIFIED] merged, #211 (clinic online booking)); person-side agent has no API route into it (end-user cookie vs `/v1`) | NEED-042 confidence C |
| S2 | **Parent and school** | Parent asks assistant to track the child's schedule and notices; school or tutor posts notices and homework; parent grants the school permission to message them | parent phone, child's class (not full child profile), notice channel | NEED-103 (coordinate with school), NEED-013, CAP-050 (teen-safe mode), CAP-052 | `crm`, `sms_campaigns` or Bale notices, `site_seo` for notices | No school business pack exists today (only [VERIFIED] shop, clinic, licence and other packs; school pack NOT FOUND). Children's data is the highest sensitivity | IND-17 high needs; school pack = gap |
| S3 | **Tenant and real-estate agency** | Tenant keeps rental contract, rent dates, tracking code; an agency or landlord on Karbaft shares the contract and reminders | contract copy, rent dates, deposit terms, agency contact | NEED-130, NEED-232, NEED-234 (rental agreement and tenancy), CAP-016, CAP-026, CAP-054, CAP-063 | `crm`, `quotes`, `projects` (documents and follow-up) | Real-estate vertical not in the business matrix archetypes (A1 to A7); tracking-code process facts need a legal check (research D gap) | NEED-130/232 confidence B |
| S4 | **Quotation request** | Person asks "get me quotes for kitchen renovation"; assistant packages a structured brief; sends to several Karbaft businesses; quotes come back as documents | brief (scope, budget range, city), contact, optional photos | NEED-010 (compare options), NEED-129 (read contract), CAP-009, CAP-014, CAP-021 | `forms_leads` (intake), `lead_inbox`, `quotes`, `follow_up` | Consent per business; spam risk if many businesses are contacted; marketplace dynamics not studied | Business matrix: `quotes` core for A1 and A6; individual demand HYPOTHESIS |
| S5 | **Invoice** | Freelancer or seller issues an invoice to a customer; customer sees it in their personal workspace, pays, keeps receipt | invoice document, payment status, receipt | Payer: NEED-211 (keep receipts), NEED-116 (warranties). Issuer: NEED-302 (invoices and e-invoice obligations), CAP-021, CAP-032, CAP-041 | `moadian_invoice`, `payment_link`, `ledger`, `drv_zibal`, `drv_moadian` | Per-person wallet missing (#446); Zibal cap 50M toman per transaction (see `monetization.md`); e-invoice side is a legal requirement and not yet connected | NEED-302 confidence C |
| S6 | **Freelancer becomes business owner** | Person using the assistant for personal invoicing grows: moves to a Karbaft Business site, keeps history, separates personal and professional money | selected history exported from professional workspace to the new business instance; personal workspace untouched | NEED-300 to NEED-306, PACK-13, PACK-31, CAP-047 | whole business matrix (site, `crm`, `moadian_invoice`, shop) | Upgrade path = data export from one instance and import into another (export CAP-045 partial); one-way copy only, never merge of personal into business | PACK-31 W5 hypothesis |
| S7 | **Order tracking** | Person buys from a Karbaft shop; assistant shows order status across shops; alerts on dispatch and delivery | order id, status events, tracking number; no browsing history | NEED-113 (price comparison and buy-or-wait), NEED-116, NEED-317 (watch and alert), CAP-052, CAP-026 | `orders_cart`, `shipping`, `drv_bale`, `drv_sms` | Status events must be *pushed by the business with the person's grant*; there is no cross-shop view today. Non-Karbaft shops (Digikala, Divar) have no consumer API (research C) | cross-shop = HYPOTHESIS |
| S8 | **Selected information shared with a trusted professional** | Person shares chosen documents or a summary with their accountant, doctor or lawyer for a fixed period | named documents, masked fields, expiring link | NEED-214 (share ID copies without misuse), NEED-025 (professional side), CAP-063 (document vault with masking and expiring links), CAP-047 | `crm` (client file), `projects` | The professional may not be on Karbaft; expiring link must work for non-users. CAP-063 is only `proposed` | NEED-214 confidence D |
| S9 | **Business gives a personalised service** | A clinic or shop offers the person a personalised follow-up (reminder, reorder prompt, check-in) *because the person opted in*, drawing only on what the person chose to share | opt-in flag and the scope granted | CAP-034 (context-aware suggestions), CAP-033 (briefing), NEED-044 (medicine reminders) | `follow_up`, `auto_reply`, `sms_campaigns` | Promotional SMS needs opt-in and unsubscribe (roadmap rules); personalisation from the person's private memory must stay opt-in per business, never a default feed | HYPOTHESIS |

Notes on the scenarios:

- S1, S5, S7 have the clearest existing business-side modules; S2, S3 have no business vertical yet. S4 and S8 are the most sensitive to spam and misuse.
- None of these needs a person to hold credentials for third-party apps: official consumer APIs for Snapp, Digikala, Divar, banks and government portals are not generally reachable (research C summary, "Strongest verified foundation"). The bridge works only between **Karbaft** instances and with user-provided data elsewhere.

## 7. Cross-cutting topics

### Payments (پرداخت)
- Person to business: via the business's gateway (Zibal adapter built, wallet top-up and plan purchase [VERIFIED] in PRIMITIVES #15). Person pays a business invoice from their *own* money source; the Karbaft wallet is for AI and SMS usage, not for paying merchants (FD-20 prepaid wallet for metered usage).
- Hard limits: 50M toman per transaction cap [SECONDARY, third-party summary in `docs/business/2026-12-10-catalog-zibal-readiness.fa.md`]; invoices above it need splitting or another channel.
- Do not let the personal assistant's wallet pay businesses silently. Any money movement needs a per-action approval (ADR 0025, "paid operations with receipts 100%" is also #380's own target).

### Appointments (نوبت)
Business side publishes availability; person side holds the calendar (Jalali, CAP-027). Share only the slot, not the whole calendar. Cancellations and reminders flow both ways through the outbox (PRIMITIVES #9).

### Documents (اسناد)
Person's vault (CAP-032, CAP-063) holds originals. Sharing = expiring link or masked copy. The business stores its copy as part of the customer record. CAP-016 and CAP-017 (document and OCR) run on either side but must redact before any model call (CAP-049 gap: names and addresses not covered).

### Customer relationships (رابطه با مشتری)
Business owns its CRM. The person sees "what this business knows about me" only if the business exposes a view and the person has linked identity [OPEN]. Subject access and deletion requests flow through that view. The business's own marketing needs separate opt-in (roadmap rules).

### Personal agents talking to business agents (عامل شخصی و عامل کسب‌وکار)
- Proposal: the person's assistant talks to a business only through *typed commands over the business's `/v1`*, the same way tools = Commands in the engine (ADR 0006, PRIMITIVES #12). No free-text agent chat between two LLMs carrying personal data.
- Both sides log the exchange; the person-side agent acts only inside the grant; sensitive or money-moving steps need approval (CAP-037).
- Risks to design against, from research D section 5 (OWASP Top 10 for LLM apps 2025: prompt injection, sensitive information disclosure, excessive agency): a malicious business or quote document tries to instruct the personal agent; a personal request leaks into a business's model prompt. Rule: treat all inbound business text as untrusted data.

### Data ownership and revocation (مالکیت داده و لغو)
| Data | Owner | Where stored | On revoke | On account deletion |
|---|---|---|---|---|
| Person's memory, files, notes | Person | personal workspace | n/a | erased, including derived indexes (CAP-046; backup retention disclosed) |
| Grant record and access log | Person (business sees its own accesses) | both sides | grant marked revoked, log kept | person's copy erased; business copy per its retention rule |
| Copy of a document sent to a business | Business (as customer record), subject to person's rights | business instance | business asked to delete or restrict; cannot be forced technically | business retention rule |
| Business's own records about the person | Business | business instance | unchanged | per retention and legal duty |

### Trust boundaries (مرزهای اعتماد)
1. Person to business: only what is granted. 2. Business to person: only structured service offers and status events; no push into memory. 3. Personal agent to business agent: typed, logged, approval-gated. 4. Personal workspace to professional workspace of the same person: separate stores, explicit copy only. 5. Karbaft operator (control room) to either side: API only, no data access beyond metering; same as the existing three-boxes rule (FD-24). 6. Model provider boundary: redaction before any call (CAP-049) and the lane rule (FD-21, Iranian providers on the critical path).

## 8. Capability crosswalk: one implementation, two audiences

Legend: **Same** = one module serves both (different views and scopes); **Shared core** = common adapter or primitive, different product surface; **Separate** = keep apart on purpose. CAP ids are individual-side capabilities from `data/capabilities.csv`. Business ids are from `matrix.csv` unless marked "primitive" (`docs/PRIMITIVES.md` row numbers).

| Business capability (matrix.csv) | Individual capability (CAP) | Verdict | Note |
|---|---|---|---|
| `ai_assistant`, `drv_ai` (AvalAI + local model) | CAP-001, CAP-005, CAP-007, CAP-009, CAP-010 | **Same** | One AI adapter and engine; personal and business "brains" differ in memory and permissions, not code. Consumer chat UI is absent today (CAP-001 partial: owner chat only) |
| `drv_sms` (Kavenegar + second gateway) | CAP-052, CAP-040 (OTP) | **Same** | Same outbox and gateway failover (PRIMITIVES #9). Cost model differs (see `monetization.md`) |
| `drv_bale` | CAP-052 | **Same** | Bale hub already shared (thin hub). Personal bot and business bot are different bots |
| `drv_zibal`, `payment_link` | CAP-041, CAP-042 | **Shared core** | Same gateway adapter; wallet scope differs (per site vs per person, #446) |
| `subscriptions` | CAP-042 | **Shared core** | Both lack auto-renew (one-off plans). One renewal-reminder flow could serve both |
| `booking` | CAP-026, CAP-027 (calendar), NEED-042 | **Shared core** | Business publishes slots; person holds calendar. Share the Jalali calendar component and scheduler (primitive #10) |
| `crm` | CAP-022, CAP-023 (profile and memory) | **Separate** | Same `Party` primitive pattern (primitive #7) but opposite data ownership. Never one table |
| `forms_leads`, `lead_inbox` | CAP-052 (unified inbox), CAP-009 | **Shared core** | A creator's inbox of DMs and orders (IND-12) is a lead inbox; same module |
| `follow_up`, `auto_reply` | CAP-036 (recurring tasks), CAP-037 (agents with approval) | **Same** | Same engine park/wake scheduler and approval flow (ADR 0025) |
| `content_engine` | CAP-009, NEED-138, PACK-12 | **Same** | One content engine, different brand voice and data |
| `quotes` | CAP-021 (file generation), CAP-016 | **Shared core** | Document generation shared; business quoting vs a person's request brief differ |
| `moadian_invoice`, `drv_moadian` | NEED-302, CAP-021, CAP-018 | **Same** (freelancer = business of one) | Legal requirement; per-tenant signing keys. A person-level user needs natural-person registration (research C: unconfirmed) |
| `ledger`, `payroll`, `sayadi_cheque` | CAP-056 (calculators and ledgers), CAP-053 (obligation ledger) | **Shared core** | Deterministic engines; cheque and instalment tracking (NEED-037) uses the same due-date logic |
| `catalog`, `orders_cart`, `inventory`, `pos` | NEED-304, NEED-138, PACK-12, PACK-31 | **Same** for IND-12 | A creator-seller is a shop owner; the shop module is the product. Do not rebuild it inside the personal app |
| `shipping` | NEED-317 (watch and alert), CAP-052 | **Shared core** | Order tracking on the buyer side consumes the shop's status events |
| `site_seo`, `page_builder`, `analytics`, `attribution` | none | **Separate** (business only) | Not an individual need except creators wanting a micro-site (hypothesis) |
| `projects` | CAP-029 (projects) | **Shared core** | Same project concept, different owner and visibility |
| `drv_neshan`, `drv_torob`, `drv_divar`, `listing_sync` | CAP-006 (web search), NEED-113, NEED-233 | **Shared core, verify first** | Each is "verify before design" in the matrix; consumer reach is unverified (research C: Torob no official API found, Divar Kenar scope unverified) |
| primitive #3 identity (phone OTP) | CAP-040, CAP-048 | **Same** | Existing end-user sign-in; needs a person-level layer for the bridge |
| primitive #6 media/storage | CAP-032, CAP-063 | **Same** | One storage adapter and quotas (quota per person not wired, #117) |
| primitive #18 connections and metering | CAP-043 (usage visibility and caps) | **Shared core** | Same metering and caps; personal needs a simple toman-denominated view |
| primitive #17 export and backup | CAP-045, CAP-046 | **Same** | Needed for the freelancer-to-owner path (S6) |

Reading: the **same** rows (AI engine, SMS and Bale outbox, shop, invoicing, follow-up) are the places where individual and business demand add up for one implementation. The **separate** rows (`crm` vs personal memory) are where sharing code would be a privacy bug.

## 9. What would have to be true (to test, not assume)

| Claim | Why it matters | Test |
|---|---|---|
| People will let an assistant send requests to businesses | If not, S1 and S4 are dead; the bridge is only business-of-one tooling | VAL-24 |
| Karbaft businesses see personal-side leads as valuable | Otherwise no business-side pull | VAL-25 |
| The same human accepts a clear personal/professional separation | Else the separate-workspace design adds friction for nothing | VAL-21 |
| Grants and "who knows what" are understood and used | Trust is the entry ticket (research D section 3) | VAL-09, VAL-21 |

## Open questions

- One personal instance per person, or a central personal hub? (Both fit the thin-client and API-only patterns; ADR needed. Not decided.)
- Does the founder want the bridge to be a Wave 0 design constraint (identity and grant shape) even though the product is on hold?
- Which Karbaft business packs (clinic, shop, licence) are mature enough to be the first counterpart for S1 and S7?
- How should a person link identities across businesses without letting two businesses correlate them?
- Is the freelancer path (S6) served by "export and import" or by moving the instance?
- Legal: do grants and agent-to-agent exchange create duties under the e-commerce law or any licensing regime? (Needs an Iranian lawyer.)

## Sources

- Research D (legal, trust): sections 1, 3, 5 and "Needs a qualified Iranian lawyer" (scratchpad `research-D-legal-trust.md`, 2026-12-20).
- Research C (integrations): payments table, "Strongest verified foundation" summary, government section (`research-C-integrations.md`, 2026-12-20).
- Business side: `docs/roadmap/README.md`, `docs/roadmap/matrix.csv`, `docs/PRIMITIVES.md`, `docs/adr/0020-deployment-model.md`, `docs/superpowers/specs/2026-12-17-android-owner-app-design.md`, `docs/superpowers/specs/2026-12-19-multi-brand-multi-market-model.md`, `docs/business/2026-12-10-catalog-zibal-readiness.fa.md`.
- Registry: `data/capabilities.csv` (code-audit evidence), `data/needs.csv`, `data/feature-packs.csv`, `data/segments.csv`.
- #380 (personal assistant that becomes your software): measures section 13 (proposed targets).
