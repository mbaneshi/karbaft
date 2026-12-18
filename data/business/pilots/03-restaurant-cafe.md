# Pilot 03: restaurant or café (`sol:restaurant-cafe`)

**Status:** draft pilot package, FD-54. Planning data only (FD-47, FD-53). **Box:** 3, and 2 for demos.
**Sources:** `data/business/features.csv`, ontology, tiers proposal §6, `packs/restaurant/pack.json` (PR #364).

## 1. Summary

A restaurant or café shows its menu as a catalogue (categories, dishes, prices, photos), takes table reservations through the booking module (tables are shared resources with capacity), and receives "order" or event requests through the shop's request form. This pilot tests **composition**: the menu is `shop`, reservations are `appointments`, inquiries are `leads`, and no restaurant-specific code exists. The limits are clear: no cart, checkout or online payment (`feat:shop.checkout` unavailable), no stock or purchasing (#329), the request form says "buy" until #386 (per-site wording), and the catalogue cannot be published in a second language.

## 2. Persona and problems

| Id | Who | Plan free text |
|---|---|---|
| `persona:restaurant-owner` | owner of a restaurant, café or catering kitchen | restaurant owner, café owner, cloud kitchen operator |
| `persona:restaurant-manager` | runs the floor and the reservation book | restaurant manager, catering manager |

| Id | Problem |
|---|---|
| `prob:menu-out-of-date` | "Our menu is a PDF on Instagram and the prices are always old." |
| `prob:reservations-on-paper` | "Reservations are in a notebook by the till, and Friday nights double-book." |
| `prob:delivery-app-commission` | "Delivery apps take a large share; we want direct orders." |
| `prob:event-orders-scattered` | "Catering and party requests come by phone without the details we need." |

## 3. Solution definition

| Field | Value |
|---|---|
| Id | `sol:restaurant-cafe` (existing; 18 plan rows) |
| Segment | `fam:restaurant`, `ind:isic-5610`, `ind:isic-5630`; `arch:A4` |
| Organisation | `org:micro`, `org:family-business` |
| Markets | `geo:ir`; Saudi Arabia (`art:0127`) and Dubai (`art:0187`) are vision or coming in the plan, unsupported |
| Capabilities | `cap:catalog`, `cap:booking`, `cap:forms_leads`, `cap:site_seo`; `cap:orders_cart`, `cap:inventory`, `cap:pos` not built |

## 4. Applicable tiers

| Tier | Content |
|---|---|
| T0 | pack and a demo that ran (registry note on `feat:booking.online`); not linked publicly |
| T1 | menu page, hours, location |
| T2 | editable menu, offers, blog |
| T3 | table reservations; order and event requests by form (no payment) |
| T4 | stock, purchasing, invoices: coming (#329); POS unavailable |
| T5 | booking reminders and alerts built; campaigns vision |
| T6 | dashboard assistant; the customer assistant is "later" |
| T7 | purchasing agent vision |
| T8 | routine operations vision; only `feat:engine.goals` planned |

## 5. Feature entitlement matrix

| Tier | available | coming | vision |
|---|---|---|---|
| T0 Community/Free | `feat:fleet.demo`, `feat:fleet.packs`, `feat:site.pack-apply`, `feat:site.private-preview`, `feat:onboarding.sample-content` | `feat:fleet.self-serve-trial` (#195), `feat:fleet.explore-mode` (#263), `feat:fleet.feature-gates` (#200) |  |
| T1 Static | `feat:site.pages`, `feat:site.blocks`, `feat:site.chrome`, `feat:site.auto-menu`, `feat:site.not-found`, `feat:theme.tokens`, `feat:theme.looks`, `feat:theme.logo-favicon`, `feat:text.rtl-font`, `feat:text.jalali-dates`, `feat:text.yeh-kaf`, `feat:text.zwnj`, `feat:seo.sitemap`, `feat:seo.robots`, `feat:seo.meta-description`, `feat:seo.page-title`, `feat:seo.canonical`, `feat:faq.block`, `feat:forms.lead-form`, `feat:forms.consent`, `feat:forms.anti-spam`, `feat:site.enamad-seal`, `feat:ops.backup`, `feat:ops.offsite-backup`, `feat:ops.restore`, `feat:deploy.cloud`, `feat:ops.deploy`, `feat:ops.health` | `feat:seo.per-page-meta` (#439), `feat:seo.jsonld-business` (#439), `feat:seo.faqpage` (#439), `feat:seo.open-graph` (#439), `feat:seo.verification-tags` (#439), `feat:site.redirects` (#438), `feat:deploy.custom-domain` (#196), `feat:media.svg` (#451) |  |
| T2 Dynamic | `feat:blog.posts`, `feat:blog.posts-block`, `feat:site.composer`, `feat:site.page-draft`, `feat:site.revisions`, `feat:media.uploads`, `feat:media.image-variants`, `feat:media.files-screen`, `feat:analytics.counting`, `feat:analytics.reports`, `feat:dashboard.overview`, `feat:dashboard.navigation`, `feat:dashboard.mobile`, `feat:leads.inbox`, `feat:leads.owner-alert`, `feat:leads.retention`, `feat:auth.password`, `feat:auth.phone-code`, `feat:onboarding.checklist`, `feat:onboarding.lessons`, `feat:editor.markdown`, `feat:editor.jalali-datetime` | `feat:blog.excerpts-tags` (#449), `feat:forms.custom-fields` (#450), `feat:media.video` (#434), `feat:dashboard.app` (#342), `feat:ops.full-export` (#323) | `feat:site.scheduled-publish`, `feat:editor.paste-cleanup` |
| T3 Interactive | `feat:shop.catalogue`, `feat:shop.public-pages`, `feat:shop.request-form`, `feat:shop.products-block`, `feat:seo.jsonld-product`, `feat:site.module-pages`, `feat:site.module-sections`, `feat:booking.online`, `feat:booking.resources`, `feat:booking.provider-label`, `feat:booking.durations`, `feat:booking.closures`, `feat:booking.status`, `feat:booking.cancel-link`, `feat:booking.staff-booking` | `feat:booking.payment` | `feat:shop.variants`, `feat:shop.checkout` (not offered), `feat:shop.shipping` (not offered), `feat:payments.link`, `feat:deploy.onprem-cutoff-booking` |
| T4 Operational | `feat:crm.records` | `feat:shop.stock` (#329), `feat:shop.invoices` (#329) | `feat:shop.pos` (not offered), `feat:finance.ledger` (not offered), `feat:tax.moadian` (not offered), `feat:auth.staff-roles` |
| T5 Automated | `feat:booking.reminder-sms`, `feat:booking.confirmation-sms`, `feat:booking.owner-alert`, `feat:alerts.bale`, `feat:alerts.sms`, `feat:platform.outbox` |  | `feat:sms.campaigns`, `feat:engine.workflow` (not offered) |
| T6 AI-Powered | `feat:assistant.chat`, `feat:assistant.changesets`, `feat:assistant.edit-scope`, `feat:assistant.observability`, `feat:privacy.ai-redaction`, `feat:wallet.ai-metering`, `feat:bale.owner-chat`, `feat:provider.avalai`, `feat:provider.ai-failover` | `feat:assistant.history`, `feat:assistant.media-input` (#297, #359), `feat:assistant.content-engine` (#361), `feat:provider.local-model` | `feat:assistant.visitor` (not offered) |
| T7 Agentic | `feat:engine.runs` (idle), `feat:engine.budgets` (idle), `feat:engine.approvals` (idle), `feat:engine.autonomy` (idle), `feat:wallet.short-alert` |  | `feat:engine.multi-agent` |
| T8 Autonomous |  | `feat:engine.goals` (#326) |  |

Counts: 91 available · 24 coming · 15 vision (claim status read from `data/business/features.csv` when this file was generated; the registry wins on any difference).

Notes: the shop and booking rows are not in the production `leads` build (pilot 01 note). `feat:shop.request-form` has no cart or total, and its wording is fixed to "buy" (#386).

## 6. Readiness per dimension

| Dimension | Value | Why |
|---|---|---|
| Technical | built (catalogue, request form, reservations with resources) | registry |
| Testing | **tested on a demo**: booking on the restaurant demo, catalogue on the mobile-shop and handicrafts demos | features.csv notes |
| Commercial | **unavailable** (FD-47; build question #325) | |
| Geographic | `geo:ir` | |
| Localisation | `fa`; menus in English for tourists need the catalogue in a second language (coming) | `feat:lang.pages` limits |
| Demo | **prototype**: the pack exists and a demo ran, but none is linked from the karbaft.ir home page | `sites/karbaft.ir/pack.json` |
| Pricing | hypothesis | |

## 7. Modules and packs

`core`, `appointments` (tables as resources, the provider question set per site, `feat:booking.provider-label`), `shop` (menu), `leads`. `pack:restaurant`: 5 pages (home, `rezerv` table booking, about, contact, privacy), the menu at `/products`, 1 post, seed of 4 menu categories, 12 dishes, 4 booking services, 2 providers, 6 provider-service links, 28 availability rules.

## 8. Agents and workflows

| Id | Status |
|---|---|
| `wf:order-to-delivery` (pre-orders for pickup) | partly: the request form takes the order; confirmation and preparation are by phone |
| `wf:procure-to-pay` | vision (no stock, no purchasing) |
| `wf:seasonal-campaign` (Ramadan iftar) | partly: seasonal hours are built (availability rules with dates); campaigns are vision |
| `wf:feedback-to-improvement`, `wf:incident-to-resolution` | vision; no feature backs them |
| `agent:procurement.buyer` | vision |

## 9. Landing page content (Persian, `page:sol.restaurant-cafe`)

**Hero**
- عنوان: «سایت رستوران و کافه، با منوی همیشه به‌روز و رزرو میز»
- زیرعنوان: «منو را با عکس و قیمت خودتان به‌روز نگه دارید، میز را آنلاین رزرو کنید و سفارش جشن و دورهمی را با جزئیاتش بگیرید.»
- دکمه‌ها: «درخواست مشاوره» · «درخواست قیمت»

**Sections**
1. **منو، نه فایل PDF.** دسته‌ها، غذاها، عکس و قیمت هر غذا در صفحهٔ خودش؛ قیمت را یک بار عوض می‌کنید و همه‌جا درست است. (`feat:shop.catalogue`, `feat:shop.public-pages`)
2. **رزرو میز.** مهمان روز، ساعت و تعداد را انتخاب می‌کند؛ ظرفیت میزها و ساعت‌های باز بودن را خودتان تعیین می‌کنید، و روز قبل پیامک یادآوری می‌رود. (`feat:booking.online`, `feat:booking.resources`, `feat:booking.reminder-sms`)
3. **درخواست سفارش و جشن.** فرم درخواست روی هر غذا یا برای مراسم؛ خبرش در بله یا با پیامک به شما می‌رسد و خودتان تماس می‌گیرید. پرداخت آنلاین ندارد. (`feat:shop.request-form`, `feat:booking.owner-alert`)
4. **ساعت‌های ویژه.** ساعت کاری ماه رمضان یا تعطیلات را از پیش تعیین کنید. (`feat:booking.closures`)
5. **به‌زودی.** دستیاری که به پرسش مهمان‌ها جواب بدهد؛ موجودی انبار و خرید روزانه (#329).

**FAQ**
- *سفارش آنلاین با پرداخت دارد؟* نه. مهمان درخواست می‌فرستد و شما تأیید می‌کنید؛ پرداخت حضوری یا به روش خودتان است.
- *منو به انگلیسی هم می‌شود؟* صفحه‌های معمولی بله؛ خود منو هنوز نه، به‌زودی.
- *اگر اینترنت قطع شود؟* سایت روی سرور ابری داخل ایران است. نسخهٔ نصب در محل هست، اما کارکرد رزرو در قطعی اینترنت آزموده نشده است.
- *قیمت؟* درخواست قیمت بدهید.

**CTA:** «نمونهٔ منو و رزرو را با هم ببینیم.»

## 10. Pricing

| Book | Charge lines |
|---|---|
| 1 Platform | recurring: `prod:site.dynamic` · `pending` |
| 2 Modules | recurring: `prod:module.booking` (per location) · `pending`; recurring: `prod:store` as a menu (catalogue only, no orders) · `pending` |
| 3 Services | one-time: setup and menu entry (dishes, photos) · `pending` |
| 4 AI | consumption: dashboard assistant · `pending` |
| 5 Automation | reminders are part of booking; no separate line |
| 6 Infrastructure | recurring: `prod:hosting` · `pending` |
| 7 Markets | third-party: SMS (`prod:sms`) · `pending`; IRR |

Assumptions: existing server and AI rows. Proposed: `asm:menu-items-per-restaurant`, `asm:reservations-per-restaurant-month`, `asm:sms-per-reservation`, `asm:menu-entry-hours`. Note: `prod:store` has the unit "per store per month" with orders as a secondary unit; a menu with no orders fits badly (§17).

## 11. Demo specification

| Item | Value |
|---|---|
| Demo id | `demo:restaurant` (proposed; the registry says a restaurant demo ran booking, but none is public) |
| Built from | `pack:restaurant`, PR #364 |
| Screens | home, `/products` menu with categories, product pages, `/rezerv` table booking, about, contact |
| Synthetic data | 12 sample Iranian dishes in 4 categories, sample tables and hours |
| Side effects | SMS code off; nothing sent |
| Reset | #262 (planned) |
| Not shown | payment, delivery, stock, the admin |

## 12. Localisation needs

`fa`. An English or Arabic menu for tourists needs the shop's catalogue in a second language (coming, language layer slice 4) and form labels (`feat:lang.form-labels`, vision).

## 13. Conversion path

`art:0073` (QR menu) / `art:0074` (reservations) → `page:sol.restaurant-cafe` → consult (until `demo:restaurant` is public) → quote request → onboarding with the menu entered as a service (book 3).

## 14. Related articles

Plan rows whose `solution` is `sol:restaurant-cafe` (18):

- `art:0073` A restaurant QR menu: a web page or a PDF? (available, T1/T2, demo)
- `art:0074` Table reservations from your website, without the notebook by the till (available, T3, demo)
- `art:0075` Direct food orders without delivery-app commission: what is realistic (available, T3, read-next)
- `art:0076` Cafés: an events page for music and book nights (available, T2, demo)
- `art:0077` Restaurants during internet cutoffs: why an on-premises server matters (available, T1/T3, consult)
- `art:0078` Catering: a quote request form that captures the event details (coming, T3, quote)
- `art:0079` Restaurant stock and purchasing: when the paper book stops being enough (coming, T4, consult)
- `art:0127` Restaurant menus in Saudi Arabia: calorie display and disclosure rules (vision, T1/T2, read-next)
- `art:0187` Cloud kitchens in Dubai: one kitchen, several brands and menus (coming, T3/T4, consult)
- `art:0295` A purchasing agent for a restaurant: weekly orders drafted from stock counts (vision, T7, demo)
- `art:0386` Restaurant pre-orders for pickup: taking, confirming and preparing on time (available, T3, demo)
- `art:0397` Daily purchasing for a restaurant kitchen: from shortage list to supplier order (coming, T4/T5, demo)
- `art:0431` When the kitchen fridge breaks: an incident workflow for restaurants (coming, T4/T5, read-next)
- `art:0483` Using diner feedback to change the menu each season (coming, T2/T4, demo)
- `art:0499` Iftar reservations and pre-orders during Ramadan (coming, T3/T5, demo)
- `art:0624` Rasht and Gilan: restaurants and northern tourism (available, T1/T2/T3, demo)
- `art:0732` Restaurant sites: a menu with phone orders or online ordering (coming, T2/T3, demo)
- `art:0876` Restaurants adding catering and corporate orders (available, T2/T3, demo)

## 15. Evidence refs

`packs/restaurant/pack.json`; PR #364 (restaurant pack, menu as catalogue and table booking); `crates/modules/shop/`; `crates/modules/appointments/`; features.csv `feat:booking.online` notes; #386 (request-form wording); #385 (provider label).

## 16. Future engineering dependencies

#386 (per-site request-form wording: "order food") · #329 (stock and invoices) · #325 (build) · #262 (demo fleet) · language layer slice 4 (shop routes in a second language; no issue number in the export) · #450 (event details form).

## 17. What this pilot taught us about the schema

1. **Pricing units follow modules, not uses.** A menu is the `shop` module used without orders, but `prod:store` is priced per store with orders. Units need a `mode` (catalogue only vs. ordering), or the module book needs `prod:module.catalogue` apart from `prod:store`.
2. **Claims that depend on wording.** `art:0075` and `art:0386` (direct orders, pre-orders) are `available`, and they are true only as "request, then phone". The plan needs a `claim_scope` note or the evidence column to keep that nuance.
3. **On-prem claims.** `art:0077` (cutoffs and on-prem) is `available` while `feat:deploy.onprem-cutoff-booking` is vision: another case for the evidence column and validator.
4. **A demo that "ran" is not a demo record.** Same as pilot 02.
