# Pilot 04: online retail, mobile shop (`sol:mobile-shop`)

**Status:** draft pilot package, FD-54. Planning data only (FD-47, FD-53). **Box:** 3, and 2 for demos.
**Sources:** `data/business/features.csv`, ontology, `packs/mobile-shop/pack.json` (PR #346), `crates/modules/shop/tests/data/mobile.json`, #340.

## 1. Summary

A mobile phone shop publishes a catalogue (categories with attribute sets such as brand, storage and colour; products with one price, photos and specs) and takes purchase requests per product; the owner follows up by phone. This is **catalogue + request form, no checkout**, by design (FD-42 keeps online checkout out of scope; `feat:shop.checkout` unavailable). The demo `demo-mobile-shop.karbaft.ir` exists and is linked. The pilot tests the A3/A5 boundary: what "online retail" means when there is no cart, no stock, no variants and no Torob feed.

## 2. Persona and problems

| Id | Who | Plan free text |
|---|---|---|
| `persona:shop-owner` | owner of a phone and accessories shop (shared with other retail solutions) | mobile shop owner, shop owner |
| `persona:repair-shop-owner` | phone repair counter | phone repair shop owner |

| Id | Problem |
|---|---|
| `prob:price-questions-by-phone` | "Half our calls are 'how much is this model today?'" |
| `prob:catalogue-out-of-date` | "Our Instagram posts show phones we sold last month." |
| `prob:repair-status-calls` | "Customers call again and again to ask if the repair is done." |
| `prob:serials-and-warranty` | "We lose track of serials and warranty cards." |

## 3. Solution definition

| Field | Value |
|---|---|
| Id | `sol:mobile-shop` (existing; 7 plan rows). A sub-case of `sol:retail-shop` (59 rows); the ontology has no parent link (§17) |
| Segment | `fam:mobile-electronics`, `ind:isic-4741`, `ind:isic-9512` (repair); `arch:A3` |
| Organisation | `org:micro` |
| Markets | `geo:ir` |
| Capabilities | `cap:catalog`, `cap:forms_leads`, `cap:site_seo`; `cap:inventory`, `cap:orders_cart`, `cap:listing_sync`, `cap:pos` not built |

## 4. Applicable tiers

T0 (live demo) · T1 · T2 · T3 (catalogue and requests) · T4 (stock, invoices coming; POS unavailable) · T5 (alerts) · T6 (assistant) · T7 (inventory agent vision) · T8 n/a.

## 5. Feature entitlement matrix

| Tier | available | coming | vision |
|---|---|---|---|
| T0 Community/Free | `feat:fleet.demo`, `feat:fleet.packs`, `feat:site.pack-apply`, `feat:site.private-preview`, `feat:onboarding.sample-content` | `feat:fleet.self-serve-trial` (#195), `feat:fleet.explore-mode` (#263), `feat:fleet.feature-gates` (#200) |  |
| T1 Static | `feat:site.pages`, `feat:site.blocks`, `feat:site.chrome`, `feat:site.auto-menu`, `feat:site.not-found`, `feat:theme.tokens`, `feat:theme.looks`, `feat:theme.logo-favicon`, `feat:text.rtl-font`, `feat:text.jalali-dates`, `feat:text.yeh-kaf`, `feat:text.zwnj`, `feat:seo.sitemap`, `feat:seo.robots`, `feat:seo.meta-description`, `feat:seo.page-title`, `feat:seo.canonical`, `feat:faq.block`, `feat:forms.lead-form`, `feat:forms.consent`, `feat:forms.anti-spam`, `feat:site.enamad-seal`, `feat:ops.backup`, `feat:ops.offsite-backup`, `feat:ops.restore`, `feat:deploy.cloud`, `feat:ops.deploy`, `feat:ops.health` | `feat:seo.per-page-meta` (#439), `feat:seo.jsonld-business` (#439), `feat:seo.faqpage` (#439), `feat:seo.open-graph` (#439), `feat:seo.verification-tags` (#439), `feat:site.redirects` (#438), `feat:deploy.custom-domain` (#196), `feat:media.svg` (#451) |  |
| T2 Dynamic | `feat:blog.posts`, `feat:blog.posts-block`, `feat:site.composer`, `feat:site.page-draft`, `feat:site.revisions`, `feat:media.uploads`, `feat:media.image-variants`, `feat:media.files-screen`, `feat:analytics.counting`, `feat:analytics.reports`, `feat:dashboard.overview`, `feat:dashboard.navigation`, `feat:dashboard.mobile`, `feat:leads.inbox`, `feat:leads.owner-alert`, `feat:leads.retention`, `feat:auth.password`, `feat:auth.phone-code`, `feat:onboarding.checklist`, `feat:onboarding.lessons`, `feat:editor.markdown`, `feat:editor.jalali-datetime` | `feat:blog.excerpts-tags` (#449), `feat:forms.custom-fields` (#450), `feat:media.video` (#434), `feat:dashboard.app` (#342), `feat:ops.full-export` (#323) | `feat:site.scheduled-publish`, `feat:editor.paste-cleanup` |
| T3 Interactive | `feat:shop.catalogue`, `feat:shop.public-pages`, `feat:shop.request-form`, `feat:shop.products-block`, `feat:seo.jsonld-product`, `feat:site.module-pages` |  | `feat:shop.variants`, `feat:shop.bulk-price-edit`, `feat:shop.checkout` (not offered), `feat:shop.shipping` (not offered), `feat:payments.link`, `feat:provider.torob` |
| T4 Operational | `feat:crm.records`, `feat:ops.table-export` | `feat:shop.stock` (#329), `feat:shop.invoices` (#329) | `feat:shop.pos` (not offered), `feat:tax.moadian` (not offered) |
| T5 Automated | `feat:alerts.bale`, `feat:alerts.sms`, `feat:platform.outbox` |  | `feat:leads.auto-reply`, `feat:engine.workflow` (not offered) |
| T6 AI-Powered | `feat:assistant.chat`, `feat:assistant.changesets`, `feat:assistant.edit-scope`, `feat:assistant.observability`, `feat:privacy.ai-redaction`, `feat:wallet.ai-metering`, `feat:bale.owner-chat`, `feat:provider.avalai`, `feat:provider.ai-failover` | `feat:assistant.history`, `feat:assistant.media-input` (#297, #359), `feat:assistant.content-engine` (#361), `feat:provider.local-model` | `feat:assistant.visitor` (not offered) |
| T7 Agentic | `feat:engine.runs` (idle), `feat:engine.budgets` (idle), `feat:engine.approvals` (idle), `feat:engine.autonomy` (idle), `feat:wallet.short-alert` |  | `feat:engine.multi-agent` |
| T8 Autonomous | n/a: no goal type is defined for a shop; revisit after #393 has measured one outcome | | |

Counts: 80 available · 22 coming · 14 vision (claim status read from `data/business/features.csv` when this file was generated; the registry wins on any difference).

Notes: one price per product, no variants (`feat:shop.variants` proposed), so "colours and availability" (`art:0553`) and "stock" (`art:0087`) overstate the registry (§17). Not in the production `leads` build.

## 6. Readiness per dimension

| Dimension | Value | Why |
|---|---|---|
| Technical | built: catalogue, product pages, request form, Product JSON-LD | registry |
| Testing | **tested** on the mobile-shop demo | PR #346 |
| Commercial | **unavailable** (FD-47; build #325) | |
| Geographic | `geo:ir` | |
| Localisation | `fa`; the catalogue cannot be published in `en`/`ar` | `feat:lang.pages` limits |
| Demo | **working** (`demo-mobile-shop.karbaft.ir`) | `sites/karbaft.ir/pack.json` |
| Pricing | hypothesis | |

## 7. Modules and packs

`core`, `shop`, `leads`. `pack:mobile-shop`: 4 pages (home, about, contact, privacy) plus `/products`, 1 post («پیش از خرید گوشی این پنج نکته را بپرسید»), seed of 3 categories and 12 products; built from the `mobile.json` test fixture.

## 8. Agents and workflows

| Id | Status |
|---|---|
| `wf:order-to-delivery` (repair intake to pickup) | vision: no repair-order record; requests only |
| `wf:incident-to-resolution` (warranty claims) | vision |
| `agent:inventory.serials` | coming in the plan, but no serial or stock feature is built: should be vision (§17) |

## 9. Landing page content (Persian, `page:sol.mobile-shop`)

**Hero**
- عنوان: «کاتالوگ آنلاین فروشگاه موبایل، با درخواست خرید روی هر کالا»
- زیرعنوان: «گوشی‌ها و لوازم جانبی را با مشخصات، عکس و قیمت امروز نشان دهید. مشتری روی هر کالا درخواست خرید می‌فرستد و شما تماس می‌گیرید.»
- دکمه‌ها: «دیدن نمونهٔ فروشگاه» (→ `demo-mobile-shop.karbaft.ir`) · «درخواست قیمت»

**Sections**
1. **دسته‌ها و مشخصات.** برای هر دسته ویژگی‌های خودش (برند، حافظه، رنگ)؛ صفحهٔ جدا برای هر کالا. (`feat:shop.catalogue`, `feat:shop.public-pages`)
2. **درخواست خرید.** مشتری نام، شماره و پیامش را روی صفحهٔ کالا می‌فرستد؛ خبرش در بله یا با پیامک می‌رسد. سبد خرید و پرداخت آنلاین ندارد. (`feat:shop.request-form`, `feat:leads.owner-alert`)
3. **دیده شدن کالاها در جست‌وجو.** هر کالا دادهٔ ساخت‌یافتهٔ محصول دارد و در نقشهٔ سایت می‌آید. (`feat:seo.jsonld-product`, `feat:seo.sitemap`)
4. **کالاها در هر صفحه.** بخش «محصولات» را در صفحهٔ اول یا هر صفحهٔ دیگر بگذارید. (`feat:shop.products-block`)
5. **به‌زودی.** موجودی انبار و فاکتور فروش (#329).

**FAQ**
- *قیمت‌ها را چطور به‌روز کنم؟* از داشبورد، کالا به کالا. تغییر گروهی قیمت هنوز نیست.
- *مشتری می‌تواند آنلاین پرداخت کند؟* نه؛ فروش با تماس شما کامل می‌شود.
- *رنگ‌های مختلف یک گوشی قیمت جدا دارند؟* هر کالا یک قیمت دارد؛ برای قیمت جدا، کالای جدا بسازید.
- *قیمت سایت؟* درخواست قیمت بدهید.

**CTA:** «نمونهٔ فروشگاه را ببینید و درخواست قیمت بدهید.»

## 10. Pricing

| Book | Charge lines |
|---|---|
| 1 Platform | recurring: `prod:site.dynamic` · `pending` |
| 2 Modules | recurring: `prod:store` (catalogue mode) · `pending`; one-time: `prod:pack.industry` · `pending` |
| 3 Services | one-time: setup and product entry · `pending` |
| 4 AI | consumption: assistant · `pending` |
| 5 Automation | n/a |
| 6 Infrastructure | recurring: `prod:hosting`; storage for product photos (`feat:wallet.storage-metering` built) · `pending` |
| 7 Markets | third-party: alert SMS · `pending`; IRR |

Assumptions: existing server and AI rows. Proposed: `asm:products-per-shop`, `asm:product-entry-minutes`, `asm:photo-storage-per-shop`, `asm:requests-per-shop-month`.

## 11. Demo specification

| Item | Value |
|---|---|
| Demo id | `demo:mobile-shop` → `demo-mobile-shop.karbaft.ir` (exists, linked) |
| Built from | `pack:mobile-shop`, PR #346 |
| Screens | home, `/products` list, product pages with attributes, request form, about, contact, post |
| Synthetic data | 12 sample phones and accessories in 3 categories (from `mobile.json`); sample prices |
| Side effects | requests are recorded, nothing is sent |
| Reset | #262 planned; manual restore today |
| Not shown | the admin (catalogue editing), stock, payment |

## 12. Localisation needs

`fa`. Brand and model names stay in Latin script inside Persian text; ZWNJ and digits are handled (`feat:text.zwnj`, `feat:text.search-key`).

## 13. Conversion path

`art:0087` / `art:0553` → `page:sol.mobile-shop` → `demo:mobile-shop` → quote request → onboarding (product entry as a service).

## 14. Related articles

Plan rows whose `solution` is `sol:mobile-shop` (7):

- `art:0087` Mobile shops: showing stock and today's phone prices on the site (available, T2/T3, demo)
- `art:0088` Phone repair shops: telling customers the repair status without repeat calls (coming, T3/T5, consult)
- `art:0089` Mobile shops and Torob: keeping your product feed up to date (vision, T3/T5, consult)
- `art:0299` Tracking phone serials and warranty cards with an inventory agent (coming, T4/T7, demo)
- `art:0390` Repair orders in a mobile shop: intake receipt, estimate call and pickup (coming, T3/T4/T5, demo)
- `art:0430` Warranty claims in a mobile shop: from receipt to returned device (coming, T4/T5, demo)
- `art:0553` A catalogue for a mobile phone shop: models, colours and availability (available, T2/T3, demo)

## 15. Evidence refs

`packs/mobile-shop/pack.json`; PR #346 (mobile-shop pack and every-pack test); `crates/modules/shop/tests/data/mobile.json`; `crates/server/tests/demo_packs.rs`; `sites/karbaft.ir/pack.json`.

## 16. Future engineering dependencies

#329 (stock, invoices) · #386 (request wording) · #325 (build) · #262, #263 (demo) · variants and bulk price edit (**no issue**) · Torob feed (**no issue**, `feat:provider.torob` proposed) · repair orders (**no issue**).

## 17. What this pilot taught us about the schema

1. **Solutions need a parent.** `sol:mobile-shop` ⊂ `sol:retail-shop`. Add `parent` to `solutions.csv` so articles can point to the most specific solution and roll up.
2. **Article claims overstate the registry** (`art:0087` stock, `art:0553` colours, `art:0299` serials agent). The plan's `evidence` column plus a validator would catch all three.
3. **"Online retail" is not one capability.** Catalogue, request, cart, payment and shipping are separate features with separate statuses; the solution's name must not imply the missing ones.
