# Pilot 05: freelancer or solo professional (`sol:solo-professional`)

**Status:** draft pilot package, FD-54. Planning data only (FD-47, FD-53). **Box:** 3.
**Sources:** `data/business/features.csv`, ontology §5 ("the smallest organisation, T1–T2"), `packs/professional/pack.json`, #383 (counselling demo pack).

## 1. Summary

One person (a designer, translator, consultant, tutor, accountant) needs a site that shows their work and makes it easy to ask for a quote or a meeting. T1–T2 fit fully and are built: pages, portfolio blocks, blog, the lead form with consent, owner alerts. T3 meeting requests fit through the booking module (in person, phone or "online" labels), but no video link is created, times show in the location's time zone, and only Iranian mobiles are accepted. **The pilot has no pack of its own**: `pack:professional` is written as an engineering office. The id `sol:solo-professional` is new; the plan's freelancer rows point to `sol:professional-site` (127 rows), which is too broad to be a solution.

## 2. Persona and problems

| Id | Who | Plan free text |
|---|---|---|
| `persona:freelancer` | sells project work (design, writing, development, translation) | freelancer, freelance accountant |
| `persona:solo-consultant` | sells time (consulting, coaching, tutoring) | solo professional, independent consultant, solo founder |

| Id | Problem |
|---|---|
| `prob:no-own-site` | "My work lives on a freelancing platform and Instagram; I own nothing." |
| `prob:projects-in-chats` | "Clients and projects get lost in chats." (shared with pilot 02) |
| `prob:no-time-to-follow-up` | "I am the only person; follow-ups slip." (shared with pilot 07) |
| `prob:trust-without-team` | "Clients doubt a one-person business." |

## 3. Solution definition

| Field | Value |
|---|---|
| Id | `sol:solo-professional` (**proposed** in this pilot; 0 plan rows point to it) |
| Segment | none: defined by organisation (`org:freelancer`, `org:solo-professional`), not industry |
| Archetype | `arch:A1` (project work) and `arch:A2` (time-based sessions) |
| Scale | `S0` (personal) |
| Markets | `geo:ir`; foreign clients (`art:0783`) are vision (foreign numbers, visitor time zones) |
| Capabilities | `cap:site_seo`, `cap:forms_leads`, `cap:booking`, `cap:crm` |

## 4. Applicable tiers

T0 (no pack of its own; private preview from `pack:professional` after rewriting it) · T1 · T2 · T3 (meeting requests) · T4 (lead list; the CRM is heavy for one person) · T5 (alerts, reminders) · T6 (dashboard assistant) · T7 n/a · T8 n/a.

## 5. Feature entitlement matrix

| Tier | available | coming | vision |
|---|---|---|---|
| T0 Community/Free | `feat:fleet.demo`, `feat:fleet.packs`, `feat:site.pack-apply`, `feat:site.private-preview`, `feat:onboarding.sample-content` | `feat:fleet.self-serve-trial` (#195), `feat:fleet.explore-mode` (#263), `feat:fleet.feature-gates` (#200) |  |
| T1 Static | `feat:site.pages`, `feat:site.blocks`, `feat:site.chrome`, `feat:site.auto-menu`, `feat:site.not-found`, `feat:theme.tokens`, `feat:theme.looks`, `feat:theme.logo-favicon`, `feat:text.rtl-font`, `feat:text.jalali-dates`, `feat:text.yeh-kaf`, `feat:text.zwnj`, `feat:seo.sitemap`, `feat:seo.robots`, `feat:seo.meta-description`, `feat:seo.page-title`, `feat:seo.canonical`, `feat:faq.block`, `feat:forms.lead-form`, `feat:forms.consent`, `feat:forms.anti-spam`, `feat:site.enamad-seal`, `feat:ops.backup`, `feat:ops.offsite-backup`, `feat:ops.restore`, `feat:deploy.cloud`, `feat:ops.deploy`, `feat:ops.health` | `feat:seo.per-page-meta` (#439), `feat:seo.jsonld-business` (#439), `feat:seo.faqpage` (#439), `feat:seo.open-graph` (#439), `feat:seo.verification-tags` (#439), `feat:site.redirects` (#438), `feat:deploy.custom-domain` (#196), `feat:media.svg` (#451) |  |
| T2 Dynamic | `feat:blog.posts`, `feat:blog.posts-block`, `feat:site.composer`, `feat:site.page-draft`, `feat:site.revisions`, `feat:media.uploads`, `feat:media.image-variants`, `feat:media.files-screen`, `feat:analytics.counting`, `feat:analytics.reports`, `feat:dashboard.overview`, `feat:dashboard.navigation`, `feat:dashboard.mobile`, `feat:leads.inbox`, `feat:leads.owner-alert`, `feat:leads.retention`, `feat:auth.password`, `feat:auth.phone-code`, `feat:onboarding.checklist`, `feat:onboarding.lessons`, `feat:editor.markdown`, `feat:editor.jalali-datetime`, `feat:lang.pages` | `feat:blog.excerpts-tags` (#449), `feat:forms.custom-fields` (#450), `feat:media.video` (#434), `feat:dashboard.app` (#342), `feat:ops.full-export` (#323) | `feat:site.scheduled-publish`, `feat:editor.paste-cleanup`, `feat:lang.form-labels` (not offered), `feat:forms.intl-phone` (not offered) |
| T3 Interactive | `feat:booking.online`, `feat:booking.location-mode`, `feat:booking.timezone`, `feat:booking.questions`, `feat:booking.provider-label`, `feat:booking.cancel-link`, `feat:media.member-files` | `feat:booking.calendar-sync` (#341), `feat:booking.payment` | `feat:payments.link` |
| T4 Operational | `feat:crm.records`, `feat:crm.pipeline`, `feat:crm.follow-ups-today` | `feat:inbox.unified` (#324) |  |
| T5 Automated | `feat:booking.reminder-sms`, `feat:alerts.bale`, `feat:alerts.sms` |  | `feat:leads.auto-reply`, `feat:leads.follow-up-automation` |
| T6 AI-Powered | `feat:assistant.chat`, `feat:assistant.changesets`, `feat:assistant.edit-scope`, `feat:assistant.observability`, `feat:privacy.ai-redaction`, `feat:wallet.ai-metering`, `feat:bale.owner-chat`, `feat:provider.avalai`, `feat:provider.ai-failover` | `feat:assistant.history`, `feat:assistant.media-input` (#297, #359), `feat:assistant.content-engine` (#361), `feat:provider.local-model` |  |
| T7 Agentic | n/a: a one-person business has no agent role to fill that the T6 assistant does not; no plan row or issue | | |
| T8 Autonomous | n/a: no goal type for a solo business | | |

Counts: 78 available · 23 coming · 7 vision (claim status read from `data/business/features.csv` when this file was generated; the registry wins on any difference).

Notes: `feat:booking.location-mode` is a label only, with no video link. `feat:booking.timezone` shows the location's time, never the visitor's. Booking is not in the production `leads` build.

## 6. Readiness per dimension

| Dimension | Value | Why |
|---|---|---|
| Technical | built for T1–T2; T3 booking built with consultant limits | registry |
| Testing | T1–T2 production-proven on karbaft.ir; booking tested on the law-office demo | features.csv |
| Commercial | **unavailable** (FD-47) | |
| Geographic | `geo:ir` | |
| Localisation | `fa`; an English page is possible, its form is not | `feat:lang.form-labels` |
| Demo | **concept**: no pack and no demo for this segment | |
| Pricing | hypothesis; the cheapest solution, so book 3 labour dominates (ontology §4) | |

## 7. Modules and packs

`core`, `leads`; optionally `appointments`. `pack:professional` exists (4 pages, 1 post, `leads` only, no chrome) but its content is an engineering office: it needs a generic rewrite or a new `pack:freelancer`. #383 (counselling demo pack: booking + leads) is the closest planned pack for the time-selling persona.

## 8. Agents and workflows

| Id | Status |
|---|---|
| `wf:lead-to-customer` | manual: lead inbox, owner alert, phone |
| `wf:owner-alerts` | available |
| `wf:appointment-to-service` | partly: booking and reminders, no video link |

The plan has no `agent:` row for this segment. `art:0780` (AI drafts you approve for a solo business) points to `sol:ai-workforce` and is the closest; its basis is the dashboard assistant (`feat:assistant.changesets`).

## 9. Landing page content (Persian, `page:sol.solo-professional`)

**Hero**
- عنوان: «سایت شخصی برای کار آزاد: نمونه‌کار، خدمات و فرم درخواست»
- زیرعنوان: «کارتان را در سایت خودتان نشان دهید، نه فقط در اینستاگرام. مشتری درخواستش را می‌فرستد و خبرش همان لحظه در بله به شما می‌رسد.»
- دکمه‌ها: «درخواست مشاوره» · «درخواست قیمت»

**Sections**
1. **نمونه‌کار و خدمات.** صفحه‌های نمونه‌کار با تصویر، خدمات، نظر مشتری‌ها و پرسش‌های متداول. (`feat:site.blocks`, `feat:faq.block`)
2. **درخواست با رضایت مشتری.** فرم کوتاه با نام، شماره و پیام، و خبر فوری در بله یا با پیامک. (`feat:forms.lead-form`, `feat:forms.consent`, `feat:leads.owner-alert`)
3. **وقت جلسه.** مشتری وقت جلسهٔ حضوری، تلفنی یا آنلاین را از ساعت‌های خالی شما انتخاب می‌کند و روز قبل پیامک یادآوری می‌گیرد. پیوند تماس تصویری را خودتان می‌فرستید. (`feat:booking.online`, `feat:booking.location-mode`, `feat:booking.reminder-sms`)
4. **وبلاگ و تجربه.** نوشته‌هایی که نشان می‌دهد کارتان را بلدید. (`feat:blog.posts`)
5. **ویرایش با یک جمله.** دستیار داشبورد تغییر را آماده می‌کند و شما تأیید می‌کنید. (`feat:assistant.changesets`)

**FAQ**
- *برای یک نفر زیاد نیست؟* از سایت ایستا شروع کنید؛ وبلاگ، فرم و نوبت را هر وقت لازم شد اضافه کنید.
- *مشتری خارجی هم می‌تواند درخواست بدهد؟* هنوز نه؛ فرم‌ها فقط شمارهٔ موبایل ایران را می‌پذیرند.
- *قیمت؟* درخواست قیمت بدهید.

**CTA:** «با ما دربارهٔ سایت شخصی‌تان صحبت کنید.»

## 10. Pricing

| Book | Charge lines |
|---|---|
| 1 Platform | one-time: `prod:site.static` · `pending`, or recurring: `prod:site.dynamic` · `pending` |
| 2 Modules | only if booking is added: `prod:module.booking` · `pending` |
| 3 Services | one-time: setup D1–D2 · `pending` (the main cost driver for a cheap site) |
| 4 AI | consumption: assistant · `pending` |
| 6 Infrastructure | recurring: `prod:hosting` · `pending` |
| 7 Markets | third-party: SMS · `pending`; IRR |

Assumptions: existing server rows. Proposed: `asm:setup-hours-solo-site`, `asm:self-serve-share` (how many solo customers would use #195 self-serve instead of D2 setup), `asm:churn-solo`.

## 11. Demo specification

| Item | Value |
|---|---|
| Demo id | `demo:solo-professional` (proposed; none exists) |
| Needs | a generic pack (portfolio, services, contact, optional booking), synthetic person and work samples |
| Reset | #262 |
| Not shown | the admin; booking with a video link (not built) |

## 12. Localisation needs

`fa`. A bilingual (fa + en) personal site is the natural upgrade, blocked at the form and booking (`feat:lang.form-labels`, `feat:forms.intl-phone`, both vision).

## 13. Conversion path

`art:0776` / `art:0778` → `page:sol.solo-professional` → (no demo) consult or, once #195 exists, self-serve trial → onboarding checklist and lessons.

## 14. Related articles

No plan row points to `sol:solo-professional` yet (the id is new in this pilot).

Candidates to re-point to this solution (they belong to it but point elsewhere today):

- `art:0776` A freelancer's own site: portfolio, rates and an order form (now `sol:professional-site`, available)
- `art:0777` Client tracking for freelancers when projects get lost in chats (now `sol:professional-site`, available)
- `art:0778` Solo professionals: building trust online without a marketing team (now `sol:professional-site`, available)
- `art:0782` One person, limited time: which repetitive task to automate first (now `sol:automation`, coming)
- `art:0784` Freelancers: keeping quotes and contracts in one place (now `sol:professional-site`, coming)
- `art:0783` An independent consultant with foreign clients: an English site and meeting requests (now `sol:consulting`, vision)
- `art:0050` Freelance accountants: your own site or freelancing platforms? (now `sol:accounting-office`, available)
- `art:0780` AI drafts you approve: replies, summaries and copy for a solo business (now `sol:ai-workforce`, coming)

## 15. Evidence refs

`packs/professional/pack.json` (hero «دفتر خدمات مهندسی»); features.csv `feat:booking.location-mode`, `feat:booking.timezone`, `feat:forms.intl-phone`; #383.

## 16. Future engineering dependencies

#195 (self-serve trial: the natural channel for S0) · #383 (counselling pack) · #450 (forms) · #341 (calendar sync) · a generic freelancer pack (**no issue**) · video links for online meetings (**no issue**).

## 17. What this pilot taught us about the schema

1. **A solution can be defined by organisation type, not industry.** `segment` (fam:/ind:) is empty here; the solution record needs `org` as a first-class driver, which `solutions.csv` now has.
2. **`sol:professional-site` is a web type, not a solution.** 127 rows point to it. Split it into segment solutions (solo, office, clinic) or rename it `web:business-site` and keep solutions for segments.
3. **The tier ladder is shorter for small organisations.** T7/T8 are n/a; the schema should allow `n/a` per solution × tier explicitly (the brief's convention), not by omission.
4. **Pack ↔ segment mismatch** (pilot 02, §17.3).
