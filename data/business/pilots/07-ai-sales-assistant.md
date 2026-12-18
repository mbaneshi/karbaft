# Pilot 07: standalone AI sales assistant (`sol:ai-sales-assistant`)

**Status:** draft pilot package, FD-54. Planning data only (FD-47, FD-53). **Box:** 3 (the business's own instance), 1 (the engine).
**Sources:** `data/business/features.csv`, ontology §5 ("a standalone agent, governance"), ADR 0025 (engine approvals), #415 (revenue circulation), #326 (goals and background agent), `crates/modules/crm/src/outreach.rs`.

## 1. Summary

A business buys an agent, not a website: it watches the lead list, drafts follow-ups for leads nobody answered, qualifies inquiries and keeps the pipeline clean, and **a human approves every message**. Today the parts are real but the product is not: the CRM, the pipeline, today's follow-ups, an outreach queue where each draft (from an approved message template, **not written by AI**) is approved one by one and sent through SMS or Bale, and the engine with durable runs, budgets, approvals and per-command autonomy, **idle with no production role** (#326). AI wording of drafts is slice S8 of #415, not started. The CRM is a B2B prospecting model built for Karbaft's own sales. So Karbaft is the **first internal customer** (the founder's sales loop, #415) and this solution is `coming` at best for anyone else. The pilot tests a solution with no website, a governance-heavy product and FD-47's "assistant later" rule.

## 2. Persona and problems

| Id | Who | Plan free text |
|---|---|---|
| `persona:sales-lead` | the person who answers inquiries and closes (often the owner) | sales lead or owner |
| `persona:business-owner` | owner of a small business, cross-industry (shared with pilots 08 and 09) | business owner, business owner in Dubai |

| Id | Problem |
|---|---|
| `prob:leads-go-cold` | "By the time we call back, the customer has bought elsewhere." |
| `prob:no-time-to-follow-up` | "Nobody follows up on day three and day seven." (shared with pilot 05) |
| `prob:messy-pipeline` | "Our list is full of duplicates, stale deals and missing phones." |
| `prob:ai-cost-fear` | "I am afraid of an AI bill I can't predict, or an AI that messages customers on its own." |

## 3. Solution definition

| Field | Value |
|---|---|
| Id | `sol:ai-sales-assistant` (**proposed**; the plan's rows point to `sol:ai-workforce`, 122 rows) |
| Segment | cross-industry; no `fam:` |
| Organisation | `org:micro`, `org:smb`, `org:one-person-ai` |
| Markets | `geo:ir` (Iranian SMS and Bale; Persian tone, `art:0263`); Dubai bilingual agent (`art:0264`) is foreign lane and vision |
| Capabilities | `cap:crm`, `cap:lead_inbox`, `cap:follow_up`, `cap:auto_reply`, `cap:attribution`, `cap:ai_assistant` |
| Agent maturity | target AG4 (workflow agent) with approvals; today AG0 (none in production) |
| Governance | every external message needs approval (tiers proposal §3 rule 4; ADR 0025); budget caps from the wallet; kill switch; redaction before any AI call (`feat:privacy.ai-redaction`) |

## 4. Applicable tiers

| Tier | Content |
|---|---|
| T0–T3 | n/a (see matrix) |
| T4 | the CRM the agent works on: available (B2B model) |
| T5 | approval queue and sending: available (templates, one by one); automatic follow-up sequences vision |
| T6 | AI-drafted replies and summaries: coming (#415 S8 after #359) |
| T7 | the follow-up and qualifier agents on the engine: engine available but idle; roles coming (#326) |
| T8 | a goal such as "answer every lead within an hour": coming as `feat:engine.goals` (#326) only |

## 5. Feature entitlement matrix

| Tier | available | coming | vision |
|---|---|---|---|
| T0 Community/Free | n/a: no standalone demo path: a demo would be a CRM with sample data, not covered by fleet.demo | | |
| T1 Static | n/a: not a website | | |
| T2 Dynamic | n/a: not a website | | |
| T3 Interactive | n/a: not a website | | |
| T4 Operational | `feat:crm.records`, `feat:crm.pipeline`, `feat:crm.follow-ups-today`, `feat:crm.csv-import`, `feat:crm.funnel`, `feat:crm.demo-from-lead`, `feat:leads.inbox` | `feat:crm.contacts-import` (#331) | `feat:leads.to-crm`, `feat:leads.assign` |
| T5 Automated | `feat:crm.outreach`, `feat:leads.owner-alert`, `feat:platform.outbox`, `feat:provider.kavenegar`, `feat:provider.bale` | `feat:inbox.unified` (#324), `feat:sms.log` (#343), `feat:wallet.sms-metering` (#343) | `feat:leads.auto-reply`, `feat:leads.follow-up-automation`, `feat:sms.campaigns`, `feat:engine.workflow` (not offered) |
| T6 AI-Powered | `feat:assistant.chat`, `feat:assistant.observability`, `feat:privacy.ai-redaction`, `feat:wallet.ai-metering`, `feat:wallet.ledger`, `feat:provider.avalai`, `feat:provider.ai-failover` |  | `feat:assistant.visitor` (not offered) |
| T7 Agentic | `feat:engine.runs` (idle), `feat:engine.budgets` (idle), `feat:engine.approvals` (idle), `feat:engine.autonomy` (idle), `feat:wallet.short-alert`, `feat:knowledge.agent-search`, `feat:audit.event-log` |  | `feat:engine.multi-agent` |
| T8 Autonomous |  | `feat:engine.goals` (#326) |  |

Counts: 26 available · 5 coming · 8 vision (claim status read from `data/business/features.csv` when this file was generated; the registry wins on any difference).

## 6. Readiness per dimension

| Dimension | Value | Why |
|---|---|---|
| Technical | CRM and outreach queue built; engine built and idle; AI drafting not started; agent roles planned (#326) | registry, #415 |
| Testing | CRM unit-tested; outreach approval rules tested in `crm`; no agent run in production | |
| Commercial | **unavailable**; internal use first (Karbaft's own sales) | FD-47, #415 "not started" |
| Geographic | `geo:ir` | Iranian channels |
| Localisation | `fa` (dashboard, CRM and messages are Persian only) | `feat:lang.dashboard` |
| Demo | **concept** | no demo of an agent exists |
| Pricing | hypothesis; agents are "allowance + metered use, with caps; unlimited AI is never sold" (pricing standard §9) | |

## 7. Modules and packs

`crm` (records, pipeline, follow-ups, outreach, funnel), `leads`, `engine` (runs, budgets, approvals, autonomy; ADR 0025), `core` (outbox, wallet, assistant, redaction). No pack. A standalone product still needs a Karbaft instance (one SQLite per business, FD-24/33): "standalone" means "no public website pages", not "no site".

## 8. Agents and workflows

| Id | Status in this solution |
|---|---|
| `agent:sales.followup` | coming in the plan; basis: `feat:crm.outreach` (built) + engine role (#326) + AI wording (#415 S8) |
| `agent:sales.qualifier` | coming in the plan; needs inbound conversation (`feat:inbox.unified`, #324) |
| `agent:sales.quote-drafter` | coming in the plan; there is no quote feature (pilot 02 §17.1): should be vision |
| `agent:sales.pipeline` | coming in the plan; would use `crm` commands only |
| `agent:sales.winback` | coming in the plan; needs purchase history (not in a B2B CRM) |
| `agent:governance.approvals`, `agent:governance.budget`, `agent:governance.kill-switch` | the governance roles that wrap the sales agent; backed by `feat:engine.approvals`, `feat:engine.budgets` |
| `wf:lead-to-customer` | the workflow the agent serves |
| `wf:quote-to-cash` | out of scope until quotes exist |

## 9. Landing page content (Persian, `page:sol.ai-sales-assistant`)

This page can only be a **coming** page. It describes the approval model and the parts that exist, and asks for a consultation. There is nothing to quote yet, so the CTA is «درخواست مشاوره», not «درخواست قیمت» (§17).

**Hero**
- عنوان: «دستیار فروش هوشمند، که هیچ پیامی را بی‌اجازهٔ شما نمی‌فرستد (به‌زودی)»
- زیرعنوان: «دستیاری که درخواست‌های بی‌جواب را پیدا می‌کند، پیام پیگیری را آماده می‌کند و برای تأیید پیش شما می‌گذارد. هزینه‌اش از کیف پول پیش‌پرداخت و با سقفی که خودتان می‌گذارید کم می‌شود.»
- دکمه: «درخواست مشاوره»

**Sections**
1. **همین حالا: فهرست مشتری‌ها و پیگیری‌ها.** مشتری‌ها، فرصت‌ها و مرحلهٔ هر کدام، فهرست پیگیری‌های امروز، و پیام‌هایی که یکی‌یکی تأیید و از راه پیامک یا بله فرستاده می‌شوند. (`feat:crm.records`, `feat:crm.follow-ups-today`, `feat:crm.outreach`)
2. **به‌زودی: پیش‌نویس با هوش مصنوعی.** دستیار متن پیام را آماده می‌کند؛ شما ویرایش، تأیید یا رد می‌کنید. (#415)
3. **قانون‌ها از روز اول.** هیچ پیامی بدون تأیید شما نمی‌رود؛ هر کار دستیار با سقف هزینه و در فهرست تأییدها ثبت می‌شود؛ اطلاعات شخصی پیش از هر درخواست هوش مصنوعی حذف می‌شود. (`feat:engine.approvals`, `feat:engine.budgets`, `feat:privacy.ai-redaction`)
4. **هزینهٔ روشن.** هزینهٔ هوش مصنوعی از کیف پول کم می‌شود و ریز آن را در داشبورد می‌بینید. (`feat:wallet.ai-metering`, `feat:wallet.screens`)

**FAQ**
- *دستیار خودش به مشتری پیام می‌دهد؟* نه. هر پیام پیش از ارسال تأیید شما را لازم دارد.
- *کی آماده می‌شود؟* تاریخ اعلام نشده است. ابتدا در فروش خود کاربافت آزموده می‌شود.
- *بدون وب‌سایت هم کار می‌کند؟* بله؛ فهرست مشتری‌ها می‌تواند از فایل CSV وارد شود.
- *قیمت؟* هنوز قیمتی ندارد؛ درخواست مشاوره بدهید تا وقتی آماده شد خبرتان کنیم.

**CTA:** «درخواست مشاوره دربارهٔ پیگیری مشتری‌ها»

## 10. Pricing

| Book | Charge lines |
|---|---|
| 1 Platform | recurring: instance without public pages (no unit yet; `prod:site.dynamic` misfits) · `pending` |
| 2 Modules | recurring: `prod:module.crm` · `pending` |
| 4 AI | one-time: agent configuration (`prod:ai.agent`) · `pending`; recurring: agent allowance · `pending`; consumption: runs from the wallet with a cap · `pending` |
| 5 Automation | consumption: follow-up runs (`prod:automation.runs`, WF2–WF4) · `pending` |
| 6 Infrastructure | recurring: `prod:hosting` · `pending` |
| 7 Markets | third-party: SMS (`prod:sms`) · `pending`; Bale messages carry no provider fee (assumption to check) |

Assumptions: existing `asm:ai-cost-per-message`. Proposed: `asm:leads-per-business-month`, `asm:drafts-per-lead`, `asm:approval-rate`, `asm:tokens-per-draft`, `asm:agent-run-cost`, `asm:bale-message-cost`.

## 11. Demo specification

`demo:ai-sales-assistant` (proposed). Screens: the CRM pipeline with synthetic businesses, the outreach approval queue with drafts, a refusal shown (outside quiet hours, no consent), the wallet screen. Data: synthetic businesses and reserved fake phones the outbox refuses (#257 rule). Not shown: AI-written drafts (not built), automatic sending (never without approval). Reset: #262.

## 12. Localisation needs

`fa` only. Polite Persian tone (`art:0263`) needs a reviewed template set; a bilingual Dubai agent (`art:0264`) needs the foreign lane, foreign numbers and Arabic labels: vision.

## 13. Conversion path

`art:0362` (the first hour decides) → `art:0258` (follow-up agent) → `page:sol.ai-sales-assistant` (coming page) → consult lead → waiting list. No onboarding until #326 and #415 S8.

## 14. Related articles

No plan row points to `sol:ai-sales-assistant` yet (the id is new in this pilot).

Candidates to re-point to this solution (they belong to it but point elsewhere today):

- `art:0258` A follow-up agent for leads nobody answered: how it will work (now `sol:ai-workforce`, coming)
- `art:0259` Lead qualification by an agent: asking the right questions before your call (now `sol:ai-workforce`, coming)
- `art:0260` An agent that drafts quotes from a phone conversation note (now `sol:ai-workforce`, coming)
- `art:0261` Cleaning a messy sales pipeline with an agent: duplicates, stale deals, missing phones (now `sol:ai-workforce`, coming)
- `art:0262` A win-back agent for customers who stopped buying (now `sol:ai-workforce`, coming)
- `art:0263` Teaching a sales agent the polite Persian tone your customers expect (now `sol:ai-workforce`, coming)
- `art:0264` Handling Arabic and English leads in Dubai with a bilingual sales agent (now `sol:foreign-lane-site`, coming)
- `art:0365` An automatic first reply within minutes: what it should say (now `sol:automation`, coming)
- `art:0366` A follow-up sequence for unanswered leads: day one, three and seven (now `sol:automation`, coming)
- `art:0362` Why the first hour decides whether a lead becomes a customer (now `sol:automation`, available)
- `art:0371` Moving a lead through CRM stages until it becomes a customer (now `sol:automation`, available)

## 15. Evidence refs

`crates/modules/crm/src/outreach.rs` (drafts from approved message assets; separate approve permission); PR #494 (outreach); PR #472 (demo from a lead); `crates/engine/` (PR #220); `docs/adr/0025-engine-approvals-approver-executes.md`; #415 body (slices, "not started"); features-report §1 (T7 "built and idle").

## 16. Future engineering dependencies

#326 (goals and a background agent; agent roles in production) · #415 S5 (follow-up drafts on a timer) and S8 (AI wording) · #382 (engine phase-A gaps; closed in the export, so re-check what remains) · #359 (multimodal) · #324 (unified inbox) · #343 (SMS metering) · #200 (entitlements for an agent product).

## 17. What this pilot taught us about the schema

1. **An agent product has no unit for its host.** Book 1 prices sites; a standalone agent still needs an instance. Add `prod:instance` (headless) or define the platform unit as an instance, with pages as an entitlement.
2. **The CTA set is too narrow.** `quote` is wrong when nothing is quotable. Add `waitlist` (or `notify`) to the plan's `cta` enum for coming-only solutions.
3. **Agent ids need a registry with status and dependencies.** The plan uses 120+ `agent:` ids with no record. `agents.csv` needs: dept, AG level, required features, required issues, governance roles, external effects, and a derived claim status, so `agent:sales.quote-drafter` cannot be `coming` while quotes do not exist.
4. **Internal customer is a status.** Karbaft uses the CRM and outreach itself. Add `internal-use` to the commercial readiness scale (between unavailable and pilot) so "first internal customer" is visible.
5. **`sol:ai-workforce` is a category, not a solution** (122 rows). Same fix as `sol:professional-site`.
