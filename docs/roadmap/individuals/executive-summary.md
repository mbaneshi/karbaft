# Executive summary for the founder (خلاصهٔ اجرایی)

Research draft v0.1.0, 2026-12-20. **Everything below is a hypothesis unless tagged otherwise.** No code, issue, branch or decision was changed; #344 (personal-assistant idea), #380 (personal-assistant proposal) and #381 (personal-OS vision) remain on hold. Conclusions are conditional on weak evidence: of 171 needs only 6 are grade A and 41 grade B; 77 are C and 47 are D.

## 1. What we learned about Iranian individuals

- **Connectivity is the defining fact.** Near-total international cut-offs on 8 Jan 2026 and for ≈88 days from 28 Feb 2026 (access returning ≈27 May); a tiered/whitelist internet followed. Foreign-API aggregators degraded or died; a product that works on the national network is a differentiator ([iran-market-research.md](iran-market-research.md) §1).
- **AI is already in use, but skewed.** ISPA (Sept 2025, n=1,502): 32.3% of people 15+ use AI; 54.2% at ages 15–29, 16.1% at 50+; graduates >50%, below diploma 11.3%; provincial centres 43.7%, villages 12.4% [secondary via Zoomit]. ChatGPT dominates (≈90% of AI users, secondary) and is reached through VPNs (74.4% of respondents in an ISPA poll use VPNs).
- **Economic stress dominates what people ask** (budgeting, buy-or-wait, instalments): inflation is ≈74.5–91% depending on the source; BNPL has >5 M active users [secondary].
- **Admin friction and fraud are daily pains:** SMS codes failing, portal gating, rental tracking codes, phishing themed on subsidies.
- **Domestic super-apps matter:** Bale AI reports 17.5 M monthly users (company-reported); resellers (GapGPT) sell foreign models at 219k–1,699k toman/month.
- **What we do not know** is the main finding: no consumer demand, willingness-to-pay, acquisition cost or retention data exists for a Persian personal assistant.

## 2–3. Segments and needs

**25 segments** (23 direct + 2 cross-cutting/guarded: accessibility IND-24, child under 13 IND-25), **45 attributes**, **32 life domains**, **171 need rows (≈157 distinct** after merging 14 firm duplicates), 513 example Persian requests, 33 personas, 24 workflows ([README.md](README.md) for the index).

## 4. Needs shared by most individuals

66 of 171 needs score 3–4 for at least 12 of 23 segments (**partly an artefact of generous scoring**, see [methodology.md](methodology.md)). The most widely shared: a Jalali calendar with Iranian holidays and occasions (NEED-309), natural Persian register (NEED-003/338), transparent costs and caps in toman (NEED-334), reminders (NEED-200), seeing/editing/deleting what the assistant remembers (NEED-002/218/333), scam check and what to do if hijacked (NEED-227/228), notes (NEED-215), honest uncertainty (NEED-337), quick sourced facts (NEED-326). **Trust, daily utility and Persian quality, not feature breadth, are what everyone needs.**

## 5. Needs requiring specialised experiences

13 needs are high for ≤2 segments, e.g. Konkur planning, migration/study-abroad pipeline (NEED-032), field-worker quoting (NEED-026/306), licensed-professional client records, child health records (NEED-104), religious obligations (NEED-314). They are served by packs ([specialized-feature-packs.md](specialized-feature-packs.md)), not by the universal core.

## 6. Reusable capabilities with the greatest coverage

By weighted reach: **tasks/reminders CAP-026 (44.6%), conversation CAP-001 (40.6%), safety layer CAP-059 (38.3%)**, notifications CAP-052 (22.8%), summarisation CAP-010, documents CAP-016, writing CAP-009, memory CAP-023. The first ≈26 capabilities reach ≈80% *partial* coverage but only ≈38% *full* coverage (30 → ≈48%). **The "80% with a small shared set" hypothesis is supported only in the partial sense** ([capability-coverage-matrix.md](capability-coverage-matrix.md)). ≈42% of weighted reach is deterministic software, ≈28% hybrid, ≈30% pure AI.

## 7. Recommended onboarding

Hybrid (option E, a proposal): a working chat with example requests on the first screen, ≤3 skippable first-visit cards, progressive profiling inside real tasks, and an opt-in conversational "get to know me"; no sensitive question without a trigger; guarded path for minors. 50 candidate questions in Persian ([onboarding.md](onboarding.md), [onboarding-question-bank.md](onboarding-question-bank.md)).

## 8. Recommended initial segments (conditional)

Under our manual hypotheses, **creators and online sellers (IND-12)** are first in ≈93% of 3,000 sensitivity draws and **migration/study-abroad applicants (IND-05)** are in the top 3 in ≈82%; parents, owners, undergraduates and Konkur candidates are a tie for the remaining places. **This depends on four unvalidated inputs (population, AI propensity, reachability, willingness to pay)**; dropping willingness-to-pay changes the top 3. IND-12 also overlaps Karbaft Business; IND-05 faces sanctions/regulatory friction. Both are *candidates to validate*, not a decision ([prioritization.md](prioritization.md)). Alternative: a broad launch is easier to build but is a head-on fight with resellers on the same upstream models.

## 9. Recommended universal features (proposal, ≈15 capabilities)

Chat with streaming/cancel and Persian handling (CAP-001/002/003/004), reminders/tasks/notes (CAP-026/025), Jalali calendar and Iranian reference data (CAP-027/060), safety layer (CAP-059), extended redaction (CAP-049), memory with a "what you know about me" screen (CAP-023/044), per-person wallet and cost visibility (CAP-041/043), channels (CAP-052), phone sign-in (CAP-040), an offline-capable shell (CAP-051).

## 10. First five specialised packs (conditional on the audience)

PACK-12 content and social, PACK-31 small-business bridge, PACK-23 migration and study abroad, PACK-05 language learning, PACK-14 personal finance — plus three cross-cutting **modules** that should not wait for a pack decision: PACK-34 digital safety/scam shield, PACK-36 resilience/offline kit, PACK-33 cultural calendar.

## 11. First 20 high-value workflows

FLOW-01…FLOW-24 are written ([user-journeys.md](user-journeys.md)); the proposed first 20 exclude FLOW-16 (personal app builder), FLOW-10 (domestic trip), FLOW-11 (product comparison) and FLOW-14 (medical-appointment history), which depend on web search, health data or the highest-risk capability.

## 12. Commercial opportunities

Prepaid wallet in toman with receipts and caps fits FD-20 and the trust need; reseller prices (219k–1,699k toman/month, rising ≈35–45% in 8 months) and a measured cost of 37.5–80 toman per clinic-assistant message are the only anchors. Plans in Karbaft are one-off purchases without auto-renewal (Zibal per-transaction cap 50M toman [secondary]). **All pricing and conversion scenarios are illustrative** ([monetization.md](monetization.md)). Business bridge for creators/sellers is the most structural opportunity.

## 13. Main risks

Unit economics unmeasured; AvalAI/Kavenegar resale terms unreviewed; Persian quality unmeasured for chat, speech, OCR; voice/photos policy conflict (#359 AvalAI multimodal proposal vs #575 envelope design: "never to an online model"); trust deficit about state access; free-tier abuse (no consumer abuse design); sanctions exposure of foreign models; minors; kernel budget (26,724/26,750 lines) and ADR 0020 (one SQLite per business).

## 14. What Karbaft already provides (code audit, `dev` @ 94df145d)

Persian-first server rendering, Jalali and normalisation; prepaid wallet with hold/capture/release; phone-code sign-in for end users (web pages); Zibal/ZarinPal; storage with quotas; PII redaction before AI calls (phone/email/card only); durable agent engine with approvals and budgets (in code, **not in production**); Bale hub (text only); knowledge with Persian FTS5 search; one SQLite per site with ≈32–35 MB idle RSS.

## 15. What Karbaft is missing

Consumer chat UI; streaming and cancellation; vision, audio, embeddings, web search; long-term memory; per-person wallet and identity path (`wallet` has `CHECK (id = 1)`; end-user cookie cannot reach `/v1`); teen-safe mode; offline PWA service worker; Persian OCR/STT/TTS; broader redaction; a consumer abuse/rate-limit design.

## 16. Relationship with Karbaft Business

A personal workspace and a business workspace should stay separate, with consent-based, revocable exchange (appointments, orders, invoices, documents) as a **proposal**; 21 business capabilities are mapped to individual ones, several are the same implementation ([business-personal-bridge.md](business-personal-bridge.md)).

## 17. Critical assumptions needing real-world validation

That people return for reminders and memory (not only chat); that Persian quality of reachable models is good enough; that unit cost per active user is sustainable; that a first audience will pay; that SMS sign-in works at consumer scale; that "no VPN, rial payments, private" is a strong enough reason to switch from ChatGPT-by-VPN ([validation-plan.md](validation-plan.md), 30 items).

## 18. Decisions requiring founder input

Whether to build for individuals at all; first audience; brand (Karbaft vs Houshkar vs new; reconcile #427, houshkar product decision); voice/photo data policy; free tier and pricing; architecture direction; channels; spike budget; minors scope; pulling the business bridge forward ([open-decisions.md](open-decisions.md)). A qualified Iranian lawyer is needed for 7 listed questions.

## 19. Proposed next research (no building)

Persian-quality benchmark; real cost-per-conversation measurement (fill #527, AI unit economics); resale-terms check; primary ISPA/SCI data; 10–20 interviews and a short survey; legal review; offline/outage spike. Twelve candidate issues are drafted in [related-issues.md](related-issues.md) **but not filed**.

## 20. Index of documents and datasets

See [README.md](README.md): 28 documents plus 5 research files, 20 CSV datasets (+ `VERSION`), 5 generator tools and `tools/validate.py`.

## Open questions

- Do we run interviews now while the personal-assistant issues are on hold?
- Which first audience do we pick for validation: IND-12, IND-05 or a broad pilot?

## Sources

[methodology.md](methodology.md), [sources.md](sources.md), [related-issues.md](related-issues.md).
