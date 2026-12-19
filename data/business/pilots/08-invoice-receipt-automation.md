# Pilot 08: invoice and receipt automation (`sol:invoice-automation`)

**Status:** draft pilot package, FD-54. Planning data only (FD-47, FD-53). **Box:** 3.
**Sources:** `data/business/features.csv`, ontology §5 ("a standalone workflow, Moadian dependency"), `docs/superpowers/specs/2026-12-12-commerce-design.md`, #329, #330, #359.

## 1. Summary

A small business photographs a supplier's invoice or the day's sales note; a draft purchase or sale appears; the owner approves; stock and simple books move; sale invoices are ready for the national e-invoicing system (سامانه مودیان). **None of this is built.** The commerce design covers invoices (sale, purchase, returns, expense; posted invoices immutable), stock moves and simple books, and **AI intake from a photo**, with the rule that the AI never changes stock, money or prices on its own (#329); the spec has no formal founder approval yet (#329's first acceptance box). Moadian is an open decision (#330: keep "not now", go through a trusted provider, or integrate directly); its registry row is `unavailable`. What exists: plans with receipts for visitor purchases and the Zibal provider (sandbox merchant only), the table export, the audit log, AI redaction and wallet metering. This is the pilot of a **standalone workflow product** whose core is designed but not built, with a regulatory dependency that is not decided.

## 2. Persona and problems

| Id | Who | Plan free text |
|---|---|---|
| `persona:business-owner` | owner of a small shop, workshop or office (shared with pilot 07) | business owner, small business owner, owner or purchaser, operations manager |
| `persona:bookkeeper` | keeps the books in-house or part-time | owner or bookkeeper, bookkeeper, accountant |

| Id | Problem |
|---|---|
| `prob:receipts-in-a-drawer` | "Receipts pile up and my accountant asks for them at year end." |
| `prob:invoices-typed-twice` | "We write an invoice by hand and then type it again." |
| `prob:moadian-uncertainty` | "I don't know what Moadian needs from me or when." |
| `prob:overdue-payments` | "Customers pay late and I feel awkward reminding them." |

## 3. Solution definition

| Field | Value |
|---|---|
| Id | `sol:invoice-automation` (**proposed**; related rows point to `sol:business-os` and `sol:ai-workforce`) |
| Segment | cross-industry; most relevant to `arch:A3`, `arch:A6`, `arch:A7` (3,083 of 4,904 licences sit in families that need invoicing, #330) |
| Organisation | `org:micro`, `org:smb` |
| Markets | `geo:ir` (Moadian is Iranian; rial accounting) |
| Capabilities | `cap:moadian_invoice`, `cap:ledger`, `cap:inventory` (all not built); `cap:payment_link` (proposed) |
| Workflow class | WF4 (cross-module) to WF6 (AI-enhanced) |
| Boundary | no tax or accounting advice; drafts only; a human posts every invoice |

## 4. Applicable tiers

T0–T2 n/a (no demo path; not a website) · T3 receipts and payment (only visitor plan purchases today) · T4 invoices, stock, books: **coming** (#329); Moadian and ledger: vision · T5 automation: vision (no rules engine) · T6 photo intake: coming (#329, #359) · T7 bookkeeper agent: engine idle, agent vision · T8 n/a.

## 5. Feature entitlement matrix

| Tier | available | coming | vision |
|---|---|---|---|
| T0 Community/Free | n/a: no demo path | | |
| T1 Static | n/a: not a website | | |
| T2 Dynamic | n/a: not a website | | |
| T3 Interactive | `feat:plans.catalogue`, `feat:payments.zibal` | `feat:payments.zarinpal` (#517) | `feat:payments.link` |
| T4 Operational | `feat:ops.table-export`, `feat:audit.event-log` | `feat:shop.invoices` (#329), `feat:shop.stock` (#329) | `feat:tax.moadian` (not offered), `feat:finance.ledger` (not offered) |
| T5 Automated | `feat:platform.outbox`, `feat:alerts.bale` | `feat:sms.log` (#343) | `feat:engine.workflow` (not offered) |
| T6 AI-Powered | `feat:provider.avalai`, `feat:privacy.ai-redaction`, `feat:wallet.ai-metering`, `feat:assistant.observability` | `feat:assistant.media-input` (#297, #359) |  |
| T7 Agentic | `feat:engine.runs` (idle), `feat:engine.budgets` (idle), `feat:engine.approvals` (idle), `feat:engine.autonomy` (idle), `feat:wallet.short-alert` |  | `feat:engine.multi-agent` |
| T8 Autonomous | n/a: no goal type; a goal-driven bookkeeper is out of scope (no financial autonomy) | | |

Counts: 15 available · 5 coming · 5 vision (claim status read from `data/business/features.csv` when this file was generated; the registry wins on any difference).

## 6. Readiness per dimension

| Dimension | Value | Why |
|---|---|---|
| Technical | **designed** (commerce spec, not formally approved); Moadian **undecided** (#330) | registry, #329 |
| Testing | untested (nothing built) | |
| Commercial | **unavailable** | |
| Geographic | `geo:ir` only, and Moadian compliance not assessed | #330 |
| Localisation | `fa`, Jalali fiscal year (Esfand closing, `art:0402`) | |
| Demo | **concept** | |
| Pricing | hypothesis | |

## 7. Modules and packs

`shop` (commerce slices 2+: invoices, stock, books, per the commerce design), `core` (wallet, audit, redaction, assistant), the AvalAI provider for multimodal (#359). No pack. A Moadian adapter (if #330 picks option 2 or 3) would be a provider crate with a failover (provider rule), after an RFC.

## 8. Agents and workflows

| Id | Status |
|---|---|
| `wf:quote-to-cash` | vision: no quotes, invoices designed |
| `wf:procure-to-pay` | vision: purchase invoices designed |
| `wf:record-to-report` | vision: simple books designed |
| `agent:finance.bookkeeper` | coming in the plan; rests on #329's AI intake: should stay coming only with #329 linked |
| `agent:finance.moadian` | coming in the plan, but `feat:tax.moadian` is unavailable and #330 undecided: should be **vision** (§17) |
| `agent:finance.collections` | coming in the plan; needs invoices and outreach |

## 9. Landing page content (Persian, `page:sol.invoice-automation`)

A **coming** page. Nothing here is available except receipts for online plan purchases; the page explains the approach and links #329. CTA: «درخواست مشاوره».

**Hero**
- عنوان: «فاکتور و رسید، از عکس تا دفتر (به‌زودی)»
- زیرعنوان: «از فاکتور خرید یا یادداشت فروش روز عکس بگیرید؛ پیش‌نویس آماده می‌شود و تا شما تأیید نکنید، نه موجودی تغییر می‌کند نه حساب.»
- دکمه: «درخواست مشاوره»

**Sections**
1. **به‌زودی: فاکتور فروش و خرید.** فاکتور پیش‌نویس قابل ویرایش است؛ فاکتور ثبت‌شده تغییر نمی‌کند و اصلاح آن با برگشت یا ابطال است. (#329)
2. **به‌زودی: موجودی و دفتر ساده.** ثبت هر فاکتور موجودی و حساب را با هم جابه‌جا می‌کند. (#329)
3. **به‌زودی: ورود از عکس.** هوش مصنوعی فقط پیش‌نویس می‌سازد؛ تأیید با شماست. (#329, #359)
4. **مودیان.** زمان و روش اتصال به سامانهٔ مودیان هنوز تصمیم‌گیری نشده است؛ شکل فاکتورها طوری طراحی می‌شود که اتصال بعدی را ممکن کند. (#330)
5. **همین حالا.** رسید پرداخت برای خریدهای آنلاین از سایت، و خروجی CSV هر جدول برای حسابدارتان. (`feat:plans.catalogue`, `feat:ops.table-export`)

**FAQ**
- *جای نرم‌افزار حسابداری را می‌گیرد؟* نه. دفتر ساده برای کسب‌وکار کوچک طراحی شده، نه نرم‌افزار حسابداری برای حسابدار.
- *فاکتور را به مودیان می‌فرستد؟* هنوز نه؛ تصمیمش گرفته نشده است.
- *قیمت؟* هنوز قیمتی ندارد؛ درخواست مشاوره بدهید.

**CTA:** «درخواست مشاوره دربارهٔ فاکتور و رسید»

## 10. Pricing

| Book | Charge lines |
|---|---|
| 2 Modules | recurring: invoices and stock (no unit; `prod:erp` is too large, `prod:store` does not fit) · `pending` |
| 3 Services | one-time: opening stock and data import (#323) · `pending` |
| 4 AI | consumption: photo intake per document (`prod:ai.assistant` or a skill unit) · `pending` |
| 5 Automation | `prod:workflow` (WF4–WF6) configuration · `pending`; runs · `pending` |
| 6 Infrastructure | recurring: `prod:hosting`; image storage · `pending` |
| 7 Markets | third-party: a Moadian trusted-provider fee if option 2 of #330 (`prod:integration`) · `pending`; VAT and tax lines · `pending` |

Assumptions (all proposed): `asm:invoices-per-business-month`, `asm:photo-intake-cost`, `asm:intake-approval-minutes`, `asm:moadian-provider-fee`, `asm:moadian-integration-effort`.

## 11. Demo specification

`demo:invoice-automation` (proposed; needs #329). Screens: a photo upload, the draft purchase, approve, the stock move and the journal line, a posted invoice that cannot be edited. Data: synthetic suppliers and goods. Not shown: Moadian submission.

## 12. Localisation needs

`fa`; rial storage and toman display (principle 5, ADR 0003); Jalali fiscal year; Persian OCR quality on handwritten notes is unmeasured (#359).

## 13. Conversion path

`art:0589` / `art:0832` → `page:sol.invoice-automation` (coming) → consult lead → waiting list → (after #329) demo → pilot.

## 14. Related articles

No plan row points to `sol:invoice-automation` yet (the id is new in this pilot).

Candidates to re-point to this solution (they belong to it but point elsewhere today):

- `art:0279` A bookkeeping agent that sorts receipts into categories for your accountant (now `sol:ai-workforce`, coming)
- `art:0280` Preparing invoices for Moadian with an agent: what will be checked before submission (now `sol:ai-workforce`, coming)
- `art:0282` Polite reminders for overdue invoices, drafted by an agent and approved by you (now `sol:ai-workforce`, coming)
- `art:0379` Issuing Moadian e-invoices as part of your sales workflow (coming) (now `sol:business-os`, coming)
- `art:0384` Sending a receipt by SMS after every payment (now `sol:business-os`, coming)
- `art:0376` Taking a deposit before starting work: payment links and receipts (now `sol:business-os`, coming)
- `art:0402` The Esfand checklist: closing the Iranian fiscal year without panic (now `sol:business-os`, coming)
- `art:0403` A weekly sales report that builds itself from invoices and leads (now `sol:business-os`, coming)
- `art:0588` Issuing e-invoices from your business software: what is coming (now `sol:business-os`, coming)
- `art:0589` Sales and purchase invoices in the same system as your site and CRM (now `sol:business-os`, coming)
- `art:0591` Simple books or full accounting software (now `sol:business-os`, coming)
- `art:0832` A small finance desk: quotes, invoices and payment follow-up (now `sol:business-os`, coming)
- `art:0398` Purchase invoices and Moadian: what the buyer needs to check (now `sol:business-os`, vision)
- `art:0941` Zibal payments for your customers: payment links, deposits and receipts (now `sol:business-os`, coming)

## 15. Evidence refs

`docs/superpowers/specs/2026-12-12-commerce-design.md`; #329 body (designed, not built; AI intake rule); #330 body (three options, 3,083 of 4,904 licences); features.csv `feat:shop.invoices`, `feat:tax.moadian`, `feat:plans.catalogue` (receipts and refunds for visitor purchases; Zibal sandbox).

## 16. Future engineering dependencies

#329 (invoices, stock, books, AI intake; founder approval of the commerce design first) · #330 (Moadian decision, then an RFC) · #359 (multimodal OCR) · #297 (images in the assistant) · #323 (data import) · #517 (a second payment gateway) · payment links (**no issue**; `feat:payments.link` proposed).

## 17. What this pilot taught us about the schema

1. **A regulatory dependency is not a feature status.** Moadian is `unavailable`, but the real state is "decision pending" (#330). Add `decision` (an open founder question) as a dependency type on features and solutions, apart from issues.
2. **Workflow products need a record.** `wf:` ids exist only as plan refs. `workflows.csv` should carry the WF0–WF8 class, the modules it crosses, the human approval points and the required features, so a workflow's claim derives from them.
3. **Articles claim `coming` for unavailable features** (`art:0280` Moadian agent). The validator rule from pilot 02 applies.
4. **The units registry lacks a commerce unit** between `prod:store` and `prod:erp`.
