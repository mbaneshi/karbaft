# Pilot 10: multilingual export company, handicrafts and carpets (`sol:handicrafts-export`)

**Status:** draft pilot package, FD-54. Planning data only (FD-47, FD-52, FD-53). **Box:** 3 (Iran-lane site of an Iranian seller), 2 for demos.
**Sources:** `data/business/features.csv`, ontology §5 ("cross-border, fa/en/ar"), `packs/handicrafts/pack.json` (PR #349), `docs/adr/0028-language-layer.md`, features-report §2 ("the shop's catalogue blocks and product pages cannot be published in a second language yet").

## 1. Summary

An Iranian workshop or trading house sells handicrafts, kilims and carpets to buyers abroad (tourists, diaspora, wholesale buyers in the Gulf, Iraq and Europe). It needs a catalogue that foreign buyers can read, a way to ask for samples or wholesale prices, and trust signals (authenticity, the artisan's story, shipping limits). **The Persian half exists**: `demo-handicrafts.karbaft.ir` is live, with a catalogue of pottery, textiles and jewellery and a request form. **The foreign half does not**: pages can be published in `/en/` and `/ar/`, but the shop's catalogue and product pages cannot be translated yet, the request form refuses foreign numbers and shows Persian labels, and there is no shipping, foreign payment or German (`art:0152` asks for English, German and Arabic). The seller is in Iran, so the site belongs on the **Iran lane**; its buyers are abroad, so availability depends on the buyer's market. This pilot tests that split.

## 2. Persona and problems

| Id | Who | Plan free text |
|---|---|---|
| `persona:handicraft-exporter` | owner of a workshop or trading house that sells abroad | handicraft exporter, handicraft seller, master artisan, artisan, pottery workshop owner, shop owner, exporter, trading manager, saffron exporter |
| `persona:carpet-exporter` | carpet and kilim trader, often wholesale | carpet exporter |
| `persona:foreign-buyer` | the buyer abroad who reads the site (not the customer of Karbaft; a reader persona) | (not in the plan; new) |

| Id | Problem |
|---|---|
| `prob:foreign-buyers-cant-read` | "Foreign buyers can't read our Persian catalogue." |
| `prob:sample-requests-by-chat` | "Sample and wholesale requests come through WhatsApp and Instagram, without the details." |
| `prob:authenticity-doubt` | "Buyers doubt that a piece is hand-made and worth the price." |
| `prob:export-paperwork` | "Packing lists, customs papers and buyer updates take days." |

## 3. Solution definition

| Field | Value |
|---|---|
| Id | `sol:handicrafts-export` (existing; 15 plan rows) |
| Segment | `fam:handicrafts`, `ind:isic-1393` (carpets and rugs), `ind:isic-2393` (pottery) |
| Archetype | `arch:A5` (online seller) and `arch:A6` (wholesale) |
| Organisation | `org:micro`, `org:family-business` |
| Markets | seller `geo:ir`; buyers `global`, `geo:ae`, `geo:iq` (and Europe for carpets) |
| Locales | `lang:fa` (base), `lang:en`, `lang:ar` (enabled); `lang:de` wished, unsupported |
| Host lane | `iran` (Iranian providers only; foreign buyers reach the site over the open internet) |
| Capabilities | `cap:catalog`, `cap:forms_leads`, `cap:site_seo`; `cap:shipping`, `cap:orders_cart` not built |

## 4. Applicable tiers

T0 (live demo) · T1 · T2 (en/ar pages built; catalogue translation coming) · T3 (requests from foreign buyers: vision) · T4 (stock, invoices: coming) · T5 (alerts) · T6 (assistant; translation help is vision) · T7 (export agent: coming in the plan, unbacked) · T8 n/a.

## 5. Feature entitlement matrix

| Tier | available | coming | vision |
|---|---|---|---|
| T0 Community/Free | `feat:fleet.demo`, `feat:fleet.packs`, `feat:site.pack-apply`, `feat:site.private-preview`, `feat:onboarding.sample-content` | `feat:fleet.self-serve-trial` (#195), `feat:fleet.explore-mode` (#263), `feat:fleet.feature-gates` (#200) |  |
| T1 Static | `feat:site.pages`, `feat:site.blocks`, `feat:site.chrome`, `feat:site.auto-menu`, `feat:site.not-found`, `feat:theme.tokens`, `feat:theme.looks`, `feat:theme.logo-favicon`, `feat:text.rtl-font`, `feat:text.jalali-dates`, `feat:text.yeh-kaf`, `feat:text.zwnj`, `feat:seo.sitemap`, `feat:seo.robots`, `feat:seo.meta-description`, `feat:seo.page-title`, `feat:seo.canonical`, `feat:faq.block`, `feat:forms.lead-form`, `feat:forms.consent`, `feat:forms.anti-spam`, `feat:site.enamad-seal`, `feat:ops.backup`, `feat:ops.offsite-backup`, `feat:ops.restore`, `feat:deploy.cloud`, `feat:ops.deploy`, `feat:ops.health` | `feat:seo.per-page-meta` (#439), `feat:seo.jsonld-business` (#439), `feat:seo.faqpage` (#439), `feat:seo.open-graph` (#439), `feat:seo.verification-tags` (#439), `feat:site.redirects` (#438), `feat:deploy.custom-domain` (#196), `feat:media.svg` (#451) |  |
| T2 Dynamic | `feat:blog.posts`, `feat:blog.posts-block`, `feat:site.composer`, `feat:site.page-draft`, `feat:site.revisions`, `feat:media.uploads`, `feat:media.image-variants`, `feat:media.files-screen`, `feat:analytics.counting`, `feat:analytics.reports`, `feat:dashboard.overview`, `feat:dashboard.navigation`, `feat:dashboard.mobile`, `feat:leads.inbox`, `feat:leads.owner-alert`, `feat:leads.retention`, `feat:auth.password`, `feat:auth.phone-code`, `feat:onboarding.checklist`, `feat:onboarding.lessons`, `feat:editor.markdown`, `feat:editor.jalali-datetime`, `feat:lang.pages`, `feat:lang.translations-screen`, `feat:lang.switcher`, `feat:seo.hreflang` | `feat:blog.excerpts-tags` (#449), `feat:forms.custom-fields` (#450), `feat:media.video` (#434), `feat:dashboard.app` (#342), `feat:ops.full-export` (#323), `feat:lang.posts` (#484) | `feat:site.scheduled-publish`, `feat:editor.paste-cleanup`, `feat:lang.form-labels` (not offered), `feat:lang.other` (not offered), `feat:lang.dashboard` (not offered) |
| T3 Interactive | `feat:shop.catalogue`, `feat:shop.public-pages`, `feat:shop.request-form`, `feat:shop.products-block`, `feat:seo.jsonld-product` |  | `feat:forms.intl-phone` (not offered), `feat:lang.messages` (not offered), `feat:shop.variants`, `feat:shop.checkout` (not offered), `feat:shop.shipping` (not offered), `feat:payments.link` |
| T4 Operational | `feat:crm.records`, `feat:crm.pipeline` | `feat:shop.stock` (#329), `feat:shop.invoices` (#329) | `feat:tax.moadian` (not offered) |
| T5 Automated | `feat:alerts.bale`, `feat:platform.outbox` |  | `feat:leads.auto-reply`, `feat:engine.workflow` (not offered) |
| T6 AI-Powered | `feat:assistant.chat`, `feat:assistant.changesets`, `feat:assistant.edit-scope`, `feat:assistant.observability`, `feat:privacy.ai-redaction`, `feat:wallet.ai-metering`, `feat:bale.owner-chat`, `feat:provider.avalai`, `feat:provider.ai-failover` | `feat:assistant.history`, `feat:assistant.media-input` (#297, #359), `feat:assistant.content-engine` (#361), `feat:provider.local-model` |  |
| T7 Agentic | `feat:engine.runs` (idle), `feat:engine.budgets` (idle), `feat:engine.approvals` (idle), `feat:engine.autonomy` (idle), `feat:wallet.short-alert` |  | `feat:engine.multi-agent` |
| T8 Autonomous | n/a: no goal type for an exporter | | |

Counts: 82 available · 23 coming · 15 vision (claim status read from `data/business/features.csv` when this file was generated; the registry wins on any difference).

**Market adjustment.** The registry's claim status is for the Iran lane. In this pilot's target market the public label is lower:

| Feature | Label in the target market |
|---|---|
| `feat:shop.catalogue` | Persian only: module blocks and product pages cannot be published in /en or /ar (feat:lang.pages limits): **coming** for foreign buyers |
| `feat:shop.public-pages` | Persian only for now: **coming** for foreign buyers |
| `feat:shop.request-form` | refuses foreign numbers and shows Persian labels: **vision** for foreign buyers |
| `feat:forms.lead-form` | refuses foreign numbers and shows Persian labels: **vision** for foreign buyers |
| `feat:lang.pages` | en and ar pages work; German (asked for in art:0152) is feat:lang.other, vision |
| `feat:seo.hreflang` | pages only, not posts |

## 6. Readiness per dimension

| Dimension | Value | Why |
|---|---|---|
| Technical | built for the Persian catalogue and en/ar pages; **designed** for catalogue translation (language layer design, slice 4); none for foreign phone numbers, shipping, foreign payment | registry |
| Testing | catalogue tested on `demo-handicrafts`; en/ar pages built with tests (PR #412, #461, #467); no bilingual catalogue tested | |
| Commercial | **unavailable** | FD-47 |
| Geographic | seller `geo:ir` supported; buyers in `geo:ae`, `geo:iq`, Europe **restricted** (they can read en/ar pages, but cannot submit a request) | `feat:forms.intl-phone` |
| Localisation | `fa` native; `en`/`ar` by hand through the translations screen (no machine translation); Arabic needs a native reviewer | `feat:lang.translations-screen` |
| Demo | **working** for Persian (`demo-handicrafts.karbaft.ir`); none for en/ar | |
| Pricing | hypothesis | |

## 7. Modules and packs

`core` (pages, language layer, translations screen, hreflang), `shop`, `leads`. `pack:handicrafts`: 4 pages (home, about, contact, privacy) plus `/products`, 1 post (telling hand-woven from machine-made kilims), seed of 3 categories (pottery and ceramics, kilims and textiles, jewellery) with attribute sets and 10 products; `shop` and `leads` only.

## 8. Agents and workflows

| Id | Status |
|---|---|
| `wf:order-to-delivery` (export order from inquiry to shipped carpet) | vision: no order record, no shipping |
| `agent:logistics.export` | coming in the plan; no feature or issue backs it: should be vision (§17) |
| `agent:localisation.translator`, `agent:localisation.variant` | vision; translations are manual today |

## 9. Landing page content (English, with Arabic notes; `page:sol.handicrafts-export`)

The plan publishes this solution in `fa;en;ar`; the Persian page (for Iranian sellers) is the first publication, and the English text below is the canonical draft. Arabic lines are machine-draft notes for a native reviewer. Claims are limited to what an **Iranian seller** gets today; anything a foreign buyer would do is marked "coming".

**Hero**
- Title: "A catalogue for your handicrafts, with pages in English and Arabic" — *AR note:* «كتالوج لمنتجاتك اليدوية، مع صفحات بالإنجليزية والعربية»
- Subtitle: "Show every piece with its photos, materials and technique, tell the artisan's story, and receive buyers' requests in one list." — *AR note:* «اعرض كل قطعة بصورها وخاماتها وطريقة صنعها، واروِ قصة الحِرفي، واستقبل طلبات المشترين في قائمة واحدة.»
- Buttons: "See the sample catalogue" (→ `demo-handicrafts.karbaft.ir`) · "Request a quote" (*AR:* «اطلب عرض سعر»)

**Sections**
1. **A catalogue built for crafts.** Categories with their own attributes (technique, material, size), a page per piece, and a products section on any page (`feat:shop.catalogue`, `feat:shop.products-block`). Persian today.
2. **Pages in English and Arabic.** The home, about and story pages, translated side by side with the Persian, with a language switcher and hreflang links (`feat:lang.pages`, `feat:lang.translations-screen`, `feat:lang.switcher`, `feat:seo.hreflang`). Arabic pages are right-to-left.
3. **The story behind the price.** Pages and posts about the artisan, the technique and how to tell hand-made from machine-made (`feat:blog.posts`).
4. **Requests in one list.** Every request arrives in the dashboard with an alert in Bale (`feat:leads.inbox`, `feat:leads.owner-alert`). Requests from Iranian numbers only today.
5. **Coming.** The catalogue itself in English and Arabic; a request form that accepts foreign numbers and shows English and Arabic labels (no date).

**FAQ**
- *Can a buyer in Dubai send a request?* Not yet: the form accepts Iranian mobiles only. Buyers can read the English and Arabic pages and contact you by the details you publish.
- *Can buyers pay online or see shipping costs?* No. There is no online payment or shipping calculation.
- *Do you translate for me?* The translations screen shows the Persian beside each translation; the translation itself is yours or a translator's (no machine translation).
- *German?* Not supported yet.
- *Price?* Request a quote.

**CTA:** "See the sample catalogue, then request a quote." (*AR:* «شاهد الكتالوج النموذجي ثم اطلب عرض سعر»)

## 10. Pricing

| Book | Charge lines |
|---|---|
| 1 Platform | recurring: `prod:site.dynamic` · `pending` |
| 2 Modules | recurring: `prod:store` (catalogue mode) · `pending`; one-time: `prod:pack.industry` · `pending` |
| 3 Services | one-time: product entry and photos · `pending`; one-time: translation and native review (`prod:pack.language`) · `pending` |
| 4 AI | consumption: assistant · `pending` |
| 6 Infrastructure | recurring: `prod:hosting` (Iran lane) · `pending` |
| 7 Markets | IRR for an Iranian seller; a foreign currency only if a foreign-lane offer ever exists · `pending` |

Assumptions (proposed): `asm:products-per-exporter`, `asm:translation-words-per-product`, `asm:translation-cost-per-word-en`, `asm:translation-cost-per-word-ar`, `asm:native-review-cost-ar`.

## 11. Demo specification

| Item | Value |
|---|---|
| Demo id | `demo:handicrafts` → `demo-handicrafts.karbaft.ir` (exists, linked) |
| Built from | `pack:handicrafts`, PR #349 |
| Screens | home, `/products` with 3 categories, product pages with attributes, request form, about, contact, the kilim post |
| Synthetic data | 10 sample pieces with sample prices |
| Missing for this pilot | `/en/` and `/ar/` versions of the home and story pages (possible today, not seeded in the pack); the catalogue in en/ar (not possible yet) |
| Reset | #262 |
| Not shown | foreign requests, shipping, payment, the admin |

## 12. Localisation needs

`en` and `ar` translations of every page, reviewed by native speakers; Arabic RTL check; product attributes and categories in three languages (blocked on the shop's second-language support); international phone numbers and form labels (vision); currency display for foreign buyers (none; prices are rial); German (vision). Keep market ≠ language: an Arabic page for Iraqi buyers is `lang:ar` content with subject market `geo:iq`; the seller's offer stays `geo:ir`.

## 13. Conversion path

`art:0611` / `art:0875` (Persian, for Iranian sellers) → `page:sol.handicrafts-export` → `demo:handicrafts` → quote request → onboarding with product entry and translation as services. For buyer-side articles (`art:0152`, `art:0154`): read-next only until foreign requests exist.

## 14. Related articles

Plan rows whose `solution` is `sol:handicrafts-export` (15):

- `art:0090` Selling Isfahan handicrafts to foreign visitors with an English site (coming, T1/T2, demo)
- `art:0091` Photographing handicrafts for your site with a phone and daylight (available, T2, read-next)
- `art:0092` The artisan's story and authenticity: a page that explains the price (available, T2, read-next)
- `art:0093` Pottery workshops: classes and sales on one site (coming, T2/T3, demo)
- `art:0094` Shipping handicrafts abroad from Iran: limits and common routes (available, T2/T3, read-next)
- `art:0152` Persian carpet exporters: a catalogue in English, German and Arabic (coming, T2/T3, consult)
- `art:0154` Carpet and kilim exporters: handling sample requests and wholesale buyer inquiries (vision, T3/T4, demo)
- `art:0157` Saffron exporters: origin, grade and packaging pages (available, T2, demo)
- `art:0304` An agent for handicraft exporters: packing lists, customs papers and buyer updates (coming, T7, demo)
- `art:0391` An export order for handicrafts: from inquiry to shipped carpet (coming, T3/T4/T5, demo)
- `art:0611` Isfahan handicrafts and selling to foreign buyers (available, T1/T2/T3, demo)
- `art:0626` Kerman and Yazd: traditional products and souvenirs for online buyers (available, T2/T3, demo)
- `art:0666` Iranian suppliers presenting to buyers in Oman (vision, T2/T3, read-next)
- `art:0685` Iranian exporters presenting products to Turkmenistan (vision, T2, read-next)
- `art:0875` Selling handicrafts to foreign buyers: revenue models (available, T1/T2/T3, consult)

## 15. Evidence refs

`packs/handicrafts/pack.json`; PR #349 (handicrafts pack); `sites/karbaft.ir/pack.json` (demo card); `docs/adr/0028-language-layer.md` (slices 1, 2a, 2b built; closed language list); PR #412, #461, #467 (language pages, hreflang, translations screen); features-report §2 (Iranian mobiles only; Persian labels; shop not translatable).

## 16. Future engineering dependencies

Language layer slice 4 (shop and booking routes in a second language; **no issue number in the export**) · #484 (posts in a second language) · international phone numbers and form labels (**no issue**) · #329 (stock and invoices) · #386 (request-form wording: "ask for samples") · shipping and foreign payment (**no issue**; the foreign lane, ADR 0029, applies only if the seller moves abroad) · #262 (demo reset).

## 17. What this pilot taught us about the schema

1. **Seller market and buyer market are different.** The offer's `market` is the seller's (`geo:ir`, rial, Iran lane), but feature availability must also be checked for the **reader's** market (can a buyer in `geo:ae` submit the form?). The solution needs `markets_sell` and `markets_reach`, and `features-markets.csv` (pilot 09) needs the reach side.
2. **A reader persona is not a buyer persona.** `persona:foreign-buyer` never buys from Karbaft. Personas need a `role` (`buyer` · `user` · `reader`).
3. **Partial features need a scope field.** `feat:shop.catalogue` is available in Persian and not in English: a per-locale availability, not a single claim status. The feature × market table should carry locale too, or the feature row needs `locales`.
4. **Unbacked agents** (`agent:logistics.export`, coming with no feature or issue): same as pilots 04, 07 and 08; the `agents.csv` registry fixes it.
5. **The language roadmap has no issue numbers.** "Slice 4" lives only in the design doc; a pilot cannot link it. Every `coming` dependency needs an issue.
