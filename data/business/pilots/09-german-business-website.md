# Pilot 09: German business website (`sol:professional-site` × `geo:de`)

**Status:** draft pilot package, FD-54. Planning data only (FD-47, FD-52, FD-53). **Box:** 3 on a foreign-lane host (ADR 0029, nothing built), 2 for provisioning.
**Sources:** `data/business/features.csv`, ontology §1 rule 3 (market ≠ language ≠ currency), `docs/adr/0028-language-layer.md`, `docs/adr/0029-foreign-lane.md`, `docs/superpowers/specs/2026-12-17-foreign-lane-on-ger-rfc.md`, #515 (client theme package).

## 1. Summary

A small business in Germany (often Iranian-owned: a practice, a rug restorer, a barbershop, a consultant) wants a German site, often with English and Persian beside it. This pilot tests **a market where nothing is available**. The page builder, blocks, theme, sitemap, hreflang and cookieless analytics are built, but: German is not a supported language (`text::Lang` is a closed list of `fa`, `ar`, `en`; `feat:lang.other` unavailable); forms accept only Iranian mobiles and show Persian labels; the default layout is RTL Persian; and a site for a client outside Iran belongs on the **foreign lane** (ADR 0029: accepted, nothing built, slice S1 next, #474). No euro payment, no EU hosting record, and no German legal review exist. The honest result: in `geo:de` everything is **coming at best (through #474) or vision**, and this package is the template for "global planning without availability" (FD-52).

The pilot does **not** create a new solution. A German business website is `sol:professional-site` sold in market `geo:de`: the difference belongs to the offer (market, locale, currency, host lane), not to the solution (§17.1).

## 2. Persona and problems

| Id | Who | Plan free text |
|---|---|---|
| `persona:business-owner-de` | owner of a small business in Germany; a variant of `persona:business-owner` with a market attribute (§17.2) | business owner, physician in Germany, doctor, carpet restorer, barbershop owner |

| Id | Problem |
|---|---|
| `prob:legal-pages-de` | "I need a correct Impressum and privacy page, and I don't know what they must say." |
| `prob:cookie-consent-de` | "I don't want a cookie banner, or a fine for not having one." |
| `prob:bilingual-audience` | "My clients speak German, and some prefer Persian." |
| `prob:no-own-site` | "I only have a profile on a directory or on social media." (shared with pilot 05) |

## 3. Solution definition

| Field | Value |
|---|---|
| Id | `sol:professional-site` (existing; 127 plan rows); this pilot is its `geo:de` slice |
| Market | `geo:de`; locales `lang:de-DE` (base), `lang:en`, `lang:fa` (secondary); currency EUR (reference book, FD-53) |
| Host lane | foreign (ADR 0029); never an Iran-lane host, never Iranian providers |
| Capabilities | `cap:site_seo`, `cap:forms_leads`, `cap:analytics` |
| Out of scope | T3–T8, booking, shop, AI (each needs foreign-lane providers chosen per client, ADR 0029 point 3) |

## 4. Applicable tiers

T0 (a private preview on a foreign host: coming with #474) · T1 (coming at best) · T2 (German pages vision; English pages coming) · T3 (vision) · T4–T8 n/a for this pilot.

## 5. Feature entitlement matrix

| Tier | available | coming | vision |
|---|---|---|---|
| T0 Community/Free | `feat:fleet.demo`, `feat:site.private-preview` | `feat:theme.client-package` (#515) |  |
| T1 Static | `feat:site.pages`, `feat:site.blocks`, `feat:site.chrome`, `feat:theme.tokens`, `feat:theme.looks`, `feat:seo.sitemap`, `feat:seo.robots`, `feat:seo.canonical`, `feat:seo.hreflang`, `feat:text.rtl-font`, `feat:faq.block`, `feat:forms.lead-form`, `feat:forms.consent`, `feat:ops.backup`, `feat:ops.restore`, `feat:deploy.cloud` | `feat:seo.per-page-meta` (#439), `feat:seo.jsonld-business` (#439), `feat:seo.open-graph` (#439), `feat:deploy.custom-domain` (#196) | `feat:forms.intl-phone` (not offered), `feat:provider.cdn` |
| T2 Dynamic | `feat:blog.posts`, `feat:site.composer`, `feat:analytics.counting`, `feat:lang.pages`, `feat:lang.translations-screen`, `feat:lang.switcher` | `feat:lang.posts` (#484) | `feat:lang.other` (not offered), `feat:lang.form-labels` (not offered), `feat:lang.dashboard` (not offered) |
| T3 Interactive | `feat:booking.online` |  | `feat:lang.messages` (not offered) |
| T4 Operational | n/a: out of the pilot's scope: an informational site | | |
| T5 Automated | n/a: out of scope | | |
| T6 AI-Powered | n/a: out of scope | | |
| T7 Agentic | n/a: out of scope | | |
| T8 Autonomous | n/a: out of scope | | |

Counts: 25 available · 6 coming · 6 vision (claim status read from `data/business/features.csv` when this file was generated; the registry wins on any difference).

**Market adjustment.** The registry's claim status is for the Iran lane. In this pilot's target market the public label is lower:

| Feature | Label in the target market |
|---|---|
| `feat:text.rtl-font` | irrelevant for German (LTR); an English-base site's LTR rendering is not verified |
| `feat:forms.lead-form` | refuses non-Iranian numbers (feat:forms.intl-phone): **vision** in geo:de |
| `feat:lang.pages` | fa, ar, en only; German is feat:lang.other: **vision** for German pages; English pages **coming** with the foreign lane |
| `feat:seo.hreflang` | pages only; usable for de/en only once German exists |
| `feat:deploy.cloud` | Iran-lane hosts only; the foreign host is ADR 0029 slice S1 (#474): **coming** |
| `feat:analytics.counting` | cookieless by design, which suits EU consent rules; legal fit not assessed |
| `feat:booking.online` | Iranian mobiles, Persian labels and SMS: **vision** in geo:de |
| every other available row above | built in the Iran lane; geographic(geo:de) = unassessed, and no foreign-lane host exists (ADR 0029, nothing built): **coming** at best, through #474 |

## 6. Readiness per dimension

| Dimension | Value | Why |
|---|---|---|
| Technical | built for the Iran lane; foreign host **designed** (ADR 0029, RFC slices S1–S5); German language **none** | ADR 0028 decision 1 |
| Testing | nothing tested in `geo:de`; no LTR English-base site verified | RFC Q8 |
| Commercial | **unavailable** | FD-47, FD-52 |
| Geographic | `geo:de` **unassessed** for every feature | ontology §2 |
| Localisation | `de`: **none**; `en`: machine draft possible, form labels Persian | `feat:lang.form-labels` |
| Demo | **concept** | |
| Pricing | hypothesis (EUR reference ladder, `price-book-reference.csv`, `publication_allowed=false`) | |

## 7. Modules and packs

`core` only (pages, blocks, theme, SEO, forms, analytics, language layer). No pack. A German pack would need: Impressum and Datenschutz page templates (written with counsel), LTR theme check, German block wording, and the foreign-lane site configuration (#515 theme package for a client's look).

## 8. Agents and workflows

No `agent:` or `wf:` id in the plan's `geo:de` rows. The relevant planned roles are `agent:localisation.translator` and `agent:localisation.glossary` (translation drafts reviewed by a native speaker) and `agent:governance.residency` (where the client's data may live; ADR 0029 point 5), all vision.

## 9. Landing page content (English, with German notes; `page:sol.professional-site.de`)

Written in English for review. **The page must not be published** while every claim is coming or vision; it is a template for the day the foreign lane and German exist. German lines are machine-draft notes for a native reviewer (localisation: machine draft).

**Hero**
- Title: "Your business website for Germany, in German, English and Persian" — *DE note:* „Ihre Firmenwebsite für Deutschland – auf Deutsch, Englisch und Persisch"
- Subtitle: "Clear pages, your own look, search-friendly structure and visitor statistics without cookies. Coming: we are preparing hosting outside Iran for clients abroad." — *DE note:* „Klare Seiten, Ihr eigenes Design, suchmaschinenfreundlich und Besucherstatistik ohne Cookies. In Vorbereitung."
- Button: "Request a consultation" (*DE:* „Beratung anfragen")

**Sections**
1. **Pages built from blocks** (services, team, hours, gallery, FAQ, contact). Built (`feat:site.blocks`); German wording coming with the language work.
2. **Statistics without cookies.** Visitor counting with no cookies and no third-party script (`feat:analytics.counting`). Whether this removes the need for a consent banner is a legal question for counsel, not a promise.
3. **Several languages, one site.** Language switcher and hreflang links (`feat:lang.switcher`, `feat:seo.hreflang`). German itself is not supported yet.
4. **Legal pages.** Space for an Impressum and a privacy page you or your lawyer write. We provide the page, not the legal text.
5. **Coming.** A contact form that accepts German numbers and shows German labels (`feat:forms.intl-phone`, `feat:lang.form-labels`: no date).

**FAQ**
- *Where is my data hosted?* On a host outside Iran, separate from Iranian customers' data (ADR 0029). The host and its location are confirmed before any client data moves.
- *Is the site GDPR-compliant?* We do not give legal advice. We can show what data the site stores and for how long (`feat:privacy.retention`).
- *Can I pay in euros?* Not yet; no foreign payment exists.
- *Price?* Request a quote when the service opens; there is no price yet.

**CTA:** "Request a consultation" (*DE:* „Beratung anfragen"). The request form itself refuses German numbers today, so this CTA cannot run on a Karbaft form until `feat:forms.intl-phone` exists (§17.4).

## 10. Pricing

| Book | Charge lines |
|---|---|
| 1 Platform | recurring: `prod:site.dynamic` (EUR) · `pending` |
| 3 Services | one-time: setup and German content · `pending`; one-time: translation and native review (`prod:pack.language`) · `pending` |
| 6 Infrastructure | recurring: foreign-lane hosting (`prod:hosting`, foreign target) · `pending` |
| 7 Markets | EUR book; VAT (Umsatzsteuer) treatment · `pending`; a geography pack (`prod:pack.geography`, legal page templates) · `pending` |

Books 2, 4 and 5 do not apply in this slice. Assumptions (proposed): `asm:foreign-host-cost`, `asm:translation-hours-per-page-de`, `asm:native-review-cost-de`, `asm:eur-vat-treatment`, `asm:legal-template-cost-de`.

## 11. Demo specification

`demo:professional-site.de` (proposed). Needs the foreign-lane host (#474 slice S1), an English or German base (German impossible today), LTR rendering checked, and synthetic German business data. Not shown: forms (they refuse German numbers).

## 12. Localisation needs

The heaviest of the ten: `de` added to `text::Lang` (a kernel change under ADR 0024, `core-change` label); LTR layout and a Latin font (the vendored font is Vazirmatn); German form labels, number formats (1.234,56 €), dates (18.12.2026), phone validation (+49); Impressum and privacy templates written with counsel; native review. The foreign-lane RFC Q8 (English base, `/en/` URLs) shows the base-language prefix question that German would repeat.

## 13. Conversion path

`art:0644` / `art:0645` (awareness, education) → `page:sol.professional-site.de` (unpublished template) → consult via a channel outside the Karbaft form (since it refuses +49) → foreign-lane onboarding (none yet). Today the path ends at the article.

## 14. Related articles

`sol:professional-site` has 127 plan rows in all markets. Those in this pilot's market or language (German):

- `art:0645` Impressum and privacy pages for a website in Germany (available, geo:de, de;en;fa)
- `art:0646` Cookieless analytics and consent banners in Europe (vision, geo:de, de;en;fa)
- `art:0694` GDPR for a small business: a non-legal checklist (available, global, en;de;fr;fa)

Candidates to re-point to this solution (they belong to it but point elsewhere today):

- `art:0644` An Iranian-owned business in Germany: a German, English and Persian site (now `sol:multilingual-site`, vision)

The other `geo:de` rows are the same rule applied to other solutions (a market slice of the segment's own solution), not candidates for this one: `art:0129` and `art:0647` → `sol:medical-clinic` × `geo:de`; `art:0192` → `sol:beauty-salon` × `geo:de`; `art:0153` → `sol:handicrafts-export` or `sol:home-services` × `geo:de` (decide when briefed).

## 15. Evidence refs

`docs/adr/0028-language-layer.md` (closed `fa`/`ar`/`en` list); `docs/adr/0029-foreign-lane.md` (accepted, nothing built); `docs/superpowers/specs/2026-12-17-foreign-lane-on-ger-rfc.md` (Q4 data location, Q8 base-language URLs, slices S1–S5); features-report §2 (Iranian mobiles only; Persian form labels); `data/business/pricing/price-book-reference.csv` (EUR hypotheses).

## 16. Future engineering dependencies

#474 (foreign lane on `ger`, slice S1) · #515 (client theme package) · #484 (posts in a second language) · #439 (per-page SEO, Open Graph) · #196 (custom domains) · German in `text::Lang` (**no issue**; ADR 0024 kernel change) · international phone numbers and form labels (**no issue**) · LTR theme check (**no issue**) · foreign payment adapter (**no issue**; ADR 0029 point 3).

## 17. What this pilot taught us about the schema

1. **A market slice is an offer, not a solution.** "German business website" = `sol:professional-site` × `geo:de` × `lang:de-DE` × EUR × foreign lane. The ontology already says this (offer = solution × tier × entitlements × delivery × market × price-ref); the plan contradicts it by pointing `geo:de` rows at three different solutions (`sol:multilingual-site`, `sol:professional-site`, `sol:medical-clinic`). `sol:multilingual-site` (71 rows) and `sol:foreign-lane-site` (24 rows) are capabilities or lanes, not solutions.
2. **Personas need a market attribute,** not a new id per country. Keep `persona:business-owner` and add `market` on the persona-in-solution link.
3. **Host lane is a missing dimension.** The offer needs `lane` (`iran` · `foreign`) because providers, scripts and data location follow it (ADR 0029). The pricing standard's infrastructure axis has "foreign lane host" but the ontology does not.
4. **The CTA can depend on an unavailable feature.** A "request a consultation" form that refuses the visitor's phone number is a broken path. The conversion path needs a check: every step's features must be available in the page's market.
5. **Feature × market availability needs a table.** The registry has no market column; this pilot had to write the adjustments by hand. Add `features-markets.csv` (`feat`, `geo`, geographic readiness, reason, issue).
6. **Legal facts need `src:` evidence.** Impressum and consent rules are market facts; they belong in `intelligence/sources.csv`, with a `law` review cadence (ontology §3).
