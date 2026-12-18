# Pilot 06: small manufacturing workshop (`sol:manufacturing-workshop`)

**Status:** draft pilot package, FD-54. Planning data only (FD-47, FD-53). **Box:** 3.
**Sources:** `data/business/features.csv`, ontology §5 ("operational complexity, mostly `coming`"), tiers proposal §6, `docs/roadmap/README.md` (archetype A7), #329, #330.

## 1. Summary

A small workshop (furniture, garments, pickles and jams, shoes, 3D printing) needs a catalogue for shopkeepers and wholesalers, a request-for-quote path, and then the operational core: orders, raw materials, stock, invoices and simple books. **Only the front half exists**: pages, a catalogue and a fixed-field request form. Structured RFQs and file uploads are designed (#450); stock and invoices are designed (#329); ledger, projects (jobs), payroll and Moadian are unavailable; the rules engine is unavailable. There is no pack and no demo. This pilot is meant to be mostly `coming`: it shows how a page for a segment we cannot yet serve stays honest.

## 2. Persona and problems

| Id | Who | Plan free text |
|---|---|---|
| `persona:workshop-owner` | owner-operator of a small production workshop | workshop owner, furniture workshop owner, small factory owner, manufacturer, small producer, home food producer, pickle and jam producer, garment producer, 3D printing bureau owner |
| `persona:purchasing-manager` | buys raw materials | purchasing manager, owner or purchaser |
| `persona:sales-engineer` | answers industrial buyers' inquiries | sales engineer |

| Id | Problem |
|---|---|
| `prob:catalogue-for-wholesalers` | "Shops in other cities want to see our products before they call." |
| `prob:rfq-form-too-thin` | "A contact form doesn't give us quantity, material and deadline." |
| `prob:paper-ledger` | "Orders and stock are in a paper book." |
| `prob:raw-material-prices` | "Material prices change weekly and our quotes go stale." |
| `prob:order-status-unknown` | "Nobody knows where a custom order is in production." |

## 3. Solution definition

| Field | Value |
|---|---|
| Id | `sol:manufacturing-workshop` (existing; 17 plan rows) |
| Segment | `fam:manufacturing`, `fam:food-production`, `fam:clothing`; `ind:isic-3100` (furniture) as the reference class |
| Archetype | `arch:A7` |
| Organisation | `org:micro`, `org:family-business`, `org:smb` |
| Markets | `geo:ir` |
| Capabilities | built: `cap:site_seo`, `cap:catalog`, `cap:forms_leads`, `cap:crm`; designed: `cap:inventory` (stock), invoices; unavailable: `cap:ledger`, `cap:bom`, `cap:payroll`, `cap:moadian_invoice`, `cap:projects` |

## 4. Applicable tiers

| Tier | Content | State |
|---|---|---|
| T0 | demo | n/a until a pack exists |
| T1 | company site and product catalogue page | available |
| T2 | editable catalogue, documents, blog | available |
| T3 | RFQ through the request form | available with fixed fields; structured RFQ and uploads coming (#450) |
| T4 | inventory, invoices, procurement | coming (#329); ledger, BOM, payroll, Moadian unavailable |
| T5 | workflows | vision (no rules engine) |
| T6 | document intelligence (photo of a supplier invoice to a draft purchase) | coming (#329's AI intake, #359) |
| T7 | procurement agent | vision |
| T8 | approved workflows | vision; only `feat:engine.goals` planned |

## 5. Feature entitlement matrix

| Tier | available | coming | vision |
|---|---|---|---|
| T0 Community/Free | n/a: no workshop pack exists, so there is no demo or trial to give; T0 applies once a pack exists | | |
| T1 Static | `feat:site.pages`, `feat:site.blocks`, `feat:site.chrome`, `feat:site.auto-menu`, `feat:site.not-found`, `feat:theme.tokens`, `feat:theme.looks`, `feat:theme.logo-favicon`, `feat:text.rtl-font`, `feat:text.jalali-dates`, `feat:text.yeh-kaf`, `feat:text.zwnj`, `feat:seo.sitemap`, `feat:seo.robots`, `feat:seo.meta-description`, `feat:seo.page-title`, `feat:seo.canonical`, `feat:faq.block`, `feat:forms.lead-form`, `feat:forms.consent`, `feat:forms.anti-spam`, `feat:site.enamad-seal`, `feat:ops.backup`, `feat:ops.offsite-backup`, `feat:ops.restore`, `feat:deploy.cloud`, `feat:ops.deploy`, `feat:ops.health` | `feat:seo.per-page-meta` (#439), `feat:seo.jsonld-business` (#439), `feat:seo.faqpage` (#439), `feat:seo.open-graph` (#439), `feat:seo.verification-tags` (#439), `feat:site.redirects` (#438), `feat:deploy.custom-domain` (#196), `feat:media.svg` (#451) |  |
| T2 Dynamic | `feat:blog.posts`, `feat:blog.posts-block`, `feat:site.composer`, `feat:site.page-draft`, `feat:site.revisions`, `feat:media.uploads`, `feat:media.image-variants`, `feat:media.files-screen`, `feat:analytics.counting`, `feat:analytics.reports`, `feat:dashboard.overview`, `feat:dashboard.navigation`, `feat:dashboard.mobile`, `feat:leads.inbox`, `feat:leads.owner-alert`, `feat:leads.retention`, `feat:auth.password`, `feat:auth.phone-code`, `feat:onboarding.checklist`, `feat:onboarding.lessons`, `feat:editor.markdown`, `feat:editor.jalali-datetime` | `feat:blog.excerpts-tags` (#449), `feat:forms.custom-fields` (#450), `feat:media.video` (#434), `feat:dashboard.app` (#342), `feat:ops.full-export` (#323) | `feat:site.scheduled-publish`, `feat:editor.paste-cleanup` |
| T3 Interactive | `feat:shop.catalogue`, `feat:shop.public-pages`, `feat:shop.request-form`, `feat:shop.products-block` | `feat:forms.file-upload` (#450), `feat:media.large-transfer` (#447) | `feat:shop.variants`, `feat:shop.checkout` (not offered), `feat:payments.link` |
| T4 Operational | `feat:crm.records`, `feat:crm.pipeline` | `feat:shop.stock` (#329), `feat:shop.invoices` (#329) | `feat:finance.ledger` (not offered), `feat:projects.jobs` (not offered), `feat:hr.payroll` (not offered), `feat:tax.moadian` (not offered), `feat:auth.staff-roles`, `feat:shop.pos` (not offered) |
| T5 Automated | `feat:alerts.bale`, `feat:alerts.sms`, `feat:platform.outbox`, `feat:platform.periodic-tasks` |  | `feat:engine.workflow` (not offered), `feat:leads.auto-reply` |
| T6 AI-Powered | `feat:assistant.chat`, `feat:assistant.changesets`, `feat:assistant.edit-scope`, `feat:assistant.observability`, `feat:privacy.ai-redaction`, `feat:wallet.ai-metering`, `feat:bale.owner-chat`, `feat:provider.avalai`, `feat:provider.ai-failover` | `feat:assistant.history`, `feat:assistant.media-input` (#297, #359), `feat:assistant.content-engine` (#361), `feat:provider.local-model` |  |
| T7 Agentic | `feat:engine.runs` (idle), `feat:engine.budgets` (idle), `feat:engine.approvals` (idle), `feat:engine.autonomy` (idle), `feat:wallet.short-alert` |  | `feat:engine.multi-agent` |
| T8 Autonomous |  | `feat:engine.goals` (#326) |  |

Counts: 74 available · 22 coming · 14 vision (claim status read from `data/business/features.csv` when this file was generated; the registry wins on any difference).

Notes: the counts are high because the generic website rows (T1, T2) are built; the rows that make this solution distinct (T4 stock, invoices, books, jobs; T5 rules) are all coming or vision. Shop rows are not in the production `leads` build.

## 6. Readiness per dimension

| Dimension | Value | Why |
|---|---|---|
| Technical | built for T1–T3 front end; **designed** for stock and invoices; unavailable for ledger, BOM, payroll, jobs | registry |
| Testing | catalogue tested on other demos; nothing workshop-specific | |
| Commercial | **unavailable** | FD-47 |
| Geographic | `geo:ir` | |
| Localisation | `fa` | |
| Demo | **concept** | no pack |
| Pricing | hypothesis | |

## 7. Modules and packs

`core`, `shop` (catalogue now; invoices and stock in commerce slices 2+, designed in `docs/superpowers/specs/2026-12-12-commerce-design.md`), `leads`, `crm`. **No pack.** A `pack:workshop` would reuse the handicrafts pack's catalogue pattern (attribute sets per category).

## 8. Agents and workflows

| Id | Status |
|---|---|
| `wf:order-to-delivery` (made-to-order furniture) | vision: no order record |
| `wf:procure-to-pay` (raw materials) | vision until #329 |
| `agent:procurement.buyer`, `agent:procurement.comparer` | vision |

## 9. Landing page content (Persian, `page:sol.manufacturing-workshop`)

The page describes only T1–T3. Operational modules appear as «به‌زودی» with no date.

**Hero**
- عنوان: «کاتالوگ آنلاین برای کارگاه‌های تولیدی، با فرم درخواست قیمت»
- زیرعنوان: «محصولاتتان را با مشخصات و عکس به فروشگاه‌ها و عمده‌فروش‌های شهرهای دیگر نشان دهید و درخواست‌هایشان را در یک فهرست بگیرید.»
- دکمه‌ها: «درخواست مشاوره» · «درخواست قیمت»

**Sections**
1. **کاتالوگ با ویژگی‌های هر دسته.** جنس، ابعاد، رنگ یا هر ویژگی دیگری که دستهٔ کالا لازم دارد. (`feat:shop.catalogue`)
2. **درخواست روی هر کالا.** خریدار درخواستش را روی صفحهٔ کالا می‌فرستد و خبرش به شما می‌رسد. (`feat:shop.request-form`, `feat:leads.owner-alert`)
3. **پیگیری خریداران.** فهرست خریداران و مرحلهٔ هر مذاکره. (`feat:crm.records`, `feat:crm.pipeline`)
4. **به‌زودی.** فرم درخواست قیمت با تعداد، جنس، مهلت و فایل نقشه (#450)؛ فاکتور فروش و خرید و موجودی انبار (#329).

**FAQ**
- *حساب‌داری و مودیان را هم انجام می‌دهد؟* نه. فاکتور و موجودی در دست طراحی است؛ اتصال به سامانهٔ مودیان هنوز تصمیم‌گیری نشده است.
- *خریدار می‌تواند فایل نقشه بفرستد؟* هنوز نه؛ به‌زودی.
- *قیمت؟* درخواست قیمت بدهید.

**CTA:** «با ما دربارهٔ کاتالوگ کارگاهتان صحبت کنید.»

## 10. Pricing

| Book | Charge lines |
|---|---|
| 1 Platform | recurring: `prod:site.dynamic` · `pending` |
| 2 Modules | recurring: `prod:store` (catalogue mode) · `pending`; `prod:erp` not offered |
| 3 Services | one-time: catalogue entry · `pending` |
| 4 AI | consumption: assistant · `pending`; invoice intake not offered |
| 5 Automation | not offered |
| 6 Infrastructure | recurring: `prod:hosting` · `pending` |
| 7 Markets | third-party: SMS · `pending` |

Assumptions: proposed `asm:products-per-workshop`, `asm:rfqs-per-workshop-month`. Everything else waits for #329.

## 11. Demo specification

`demo:workshop` (proposed). Needs a pack: home, catalogue with 2–3 categories (for example wooden furniture with material and size attributes), about, contact with the request form; synthetic products. Not shown: anything operational.

## 12. Localisation needs

`fa`. Trade vocabulary per sub-industry (furniture, textiles, food) varies: one pack will not fit all; variables in the pack (`{{business_name}}`, `{{city}}`) are not enough for sub-industry wording.

## 13. Conversion path

`art:0114` / `art:0868` → `page:sol.manufacturing-workshop` → consult → quote request. For T4 articles (`art:0115`, `art:0841`): read-next only, with "coming" and #329 linked; no CTA to buy.

## 14. Related articles

Plan rows whose `solution` is `sol:manufacturing-workshop` (17):

- `art:0083` Home food producers: permits and trust signals on the website (available, T1/T2, read-next)
- `art:0084` Pickle and jam workshops: a catalogue for shopkeepers and wholesalers (available, T2/T3, demo)
- `art:0099` Garment producers: a wholesale catalogue for shops in other cities (available, T2/T3, demo)
- `art:0114` Furniture workshops: an online catalogue and custom design orders (available, T2/T3, demo)
- `art:0115` Small factories: from a paper ledger to orders and stock records (coming, T4, consult)
- `art:0161` 3D printing services: receiving model files and pricing orders (coming, T3, consult)
- `art:0392` Made-to-order furniture: order, materials, production and delivery (coming, T3/T4/T5, demo)
- `art:0399` Ordering raw materials for a workshop when prices change weekly (coming, T4/T5, demo)
- `art:0612` Isfahan workshops: an online catalogue and quote requests (available, T2/T3/T4, consult)
- `art:0619` Tabriz carpet and shoe makers presenting to wholesalers (available, T1/T2/T3, consult)
- `art:0727` An RFQ form for workshops and manufacturers: which fields you need (coming, T3, demo)
- `art:0728` From inquiry to quote: why a plain contact form fails industrial buyers (coming, T3/T4, consult)
- `art:0740` A supplier portal: purchase requests, offers and documents (vision, T4, read-next)
- `art:0841` Procurement in a small workshop: from purchase request to delivery (coming, T4, read-next)
- `art:0842` Comparing supplier offers: from several quotes to a decision (vision, T4/T7, read-next)
- `art:0868` Made-to-order or mass production: the site and order form each needs (available, T2/T3, demo)
- `art:0869` A small producer selling direct without middlemen (available, T2/T3, demo)

## 15. Evidence refs

`docs/roadmap/README.md` (A7); `docs/superpowers/specs/2026-12-12-commerce-design.md`; #329; #330; features.csv rows above; tiers proposal §6.

## 16. Future engineering dependencies

#329 (invoices, stock, books, photo intake) · #330 (Moadian decision) · #450 (RFQ form with upload) · #447 (large files) · #359 (multimodal) · a workshop pack (**no issue**) · BOM and production orders (**no issue**; `cap:bom` in the matrix only).

## 17. What this pilot taught us about the schema

1. **"Mostly coming" needs a page policy.** The ontology says what `coming` means for a feature, not what a solution page does when most of its tiers are coming. Proposed rule: a solution page shows only tiers with at least one `available` feature as offered; the rest as a "roadmap" block with issues.
2. **Sub-industry variance.** One `sol:` covers furniture, food and garments with different vocabularies and compliance (food permits). Solutions need `variants` (or child solutions), the same lesson as pilot 04's `parent`.
3. **Capabilities with no feature row:** `cap:bom`, `cap:ledger` exist in the matrix; the registry's `feat:finance.ledger` is the only trace. A capability → feature coverage check belongs in the validator.
