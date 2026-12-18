# Pilot 02: surveying and engineering office (`sol:engineering-office`)

**Status:** draft pilot package, FD-54. Planning data only; nothing here is an offer (FD-47, FD-53). **Box:** 3 (the office's site), 2 for demos.
**Sources:** `data/business/features.csv`, ontology §1–§5, tiers proposal §6, `packs/engineering/pack.json`, `packs/professional/pack.json`, `VISION.md` (the Shiraz surveying office as wave 0's real business).

## 1. Summary

A surveying or engineering office (A1, professional and project services) needs to be found locally, to show its licences and past projects, and to turn a vague inquiry into a quote. Karbaft can do the first two today with pages, blocks, a blog and the lead form. The quote is the weak point: the lead form has fixed fields (name, Iranian mobile, message), so location, plot size, deadline and a photo of the deed need #450 (multi-step forms with upload). There is **no quote, proposal or project feature in the registry at all**; `feat:projects.jobs` is unavailable and invoices are designed (#329). The `cad` module exists but is off by default and in production. This pilot is the archetype-A1 test, and the Shiraz surveying office of `VISION.md` is its natural first customer.

## 2. Persona and problems

| Id | Who | Plan free text mapped here |
|---|---|---|
| `persona:engineering-office-owner` | owner of a surveying, design or supervision office | engineering office owner, surveying office owner, small-town engineer, building contractor, contractor, business owner |
| `persona:surveying-engineer` | the engineer who does field work and talks to clients | surveying engineer, building supervisor, drone survey operator |
| `persona:office-manager` | runs quotes, files and follow-ups | engineering office manager, office manager, project manager |

| Id | Problem in the customer's words |
|---|---|
| `prob:not-found-locally` | "Clients look on maps and search, and they find the office in the provincial capital." |
| `prob:thin-inquiries` | "People write 'how much for a map?' with no location or plot size, and we call each one back." |
| `prob:quotes-take-long` | "Preparing a quote takes a site visit and several calls." |
| `prob:projects-in-chats` | "Project files and client messages are scattered across chats." (shared with pilot 05) |
| `prob:trust-before-contract` | "A stranger wants to see our licences and past work before signing." |

## 3. Solution definition

| Field | Value |
|---|---|
| Id | `sol:engineering-office` (existing; 25 plan rows) |
| Segment | `fam:engineering`, `ind:isic-7110`; `arch:A1` |
| Organisation | `org:micro`, `org:smb` |
| Markets | `geo:ir` (Iraq, `art:0195`, is vision: Arabic forms and foreign numbers are not supported) |
| Capabilities | `cap:site_seo`, `cap:forms_leads`, `cap:crm`, `cap:quotes` (no feature), `cap:projects` (unavailable) |
| Boundary | no engineering judgement by AI; any proposal or standard lookup is a draft a licensed engineer signs |

## 4. Applicable tiers

| Tier | Fits? | Content |
|---|---|---|
| T0 | yes | the engineering pack; no public demo yet |
| T1 | yes | portfolio, services, contact |
| T2 | yes | project gallery, articles (UTM maps, separation plans) |
| T3 | partly | quote request = the plain lead form today; structured fields and uploads coming (#450) |
| T4 | partly | leads and the B2B CRM fit an office well; projects and invoices are not built |
| T5 | partly | owner alerts only |
| T6 | partly | dashboard assistant; knowledge sources searchable by the assistant |
| T7 | no sellable feature | proposal and project agents are coming or vision |
| T8 | vision | project monitoring; only `feat:engine.goals` is planned (#326) |

## 5. Feature entitlement matrix

| Tier | available | coming | vision |
|---|---|---|---|
| T0 Community/Free | `feat:fleet.demo`, `feat:fleet.packs`, `feat:site.pack-apply`, `feat:site.private-preview`, `feat:onboarding.sample-content` | `feat:fleet.self-serve-trial` (#195), `feat:fleet.explore-mode` (#263), `feat:fleet.feature-gates` (#200) |  |
| T1 Static | `feat:site.pages`, `feat:site.blocks`, `feat:site.chrome`, `feat:site.auto-menu`, `feat:site.not-found`, `feat:theme.tokens`, `feat:theme.looks`, `feat:theme.logo-favicon`, `feat:text.rtl-font`, `feat:text.jalali-dates`, `feat:text.yeh-kaf`, `feat:text.zwnj`, `feat:seo.sitemap`, `feat:seo.robots`, `feat:seo.meta-description`, `feat:seo.page-title`, `feat:seo.canonical`, `feat:faq.block`, `feat:forms.lead-form`, `feat:forms.consent`, `feat:forms.anti-spam`, `feat:site.enamad-seal`, `feat:ops.backup`, `feat:ops.offsite-backup`, `feat:ops.restore`, `feat:deploy.cloud`, `feat:ops.deploy`, `feat:ops.health` | `feat:seo.per-page-meta` (#439), `feat:seo.jsonld-business` (#439), `feat:seo.faqpage` (#439), `feat:seo.open-graph` (#439), `feat:seo.verification-tags` (#439), `feat:site.redirects` (#438), `feat:deploy.custom-domain` (#196), `feat:media.svg` (#451) |  |
| T2 Dynamic | `feat:blog.posts`, `feat:blog.posts-block`, `feat:site.composer`, `feat:site.page-draft`, `feat:site.revisions`, `feat:media.uploads`, `feat:media.image-variants`, `feat:media.files-screen`, `feat:analytics.counting`, `feat:analytics.reports`, `feat:dashboard.overview`, `feat:dashboard.navigation`, `feat:dashboard.mobile`, `feat:leads.inbox`, `feat:leads.owner-alert`, `feat:leads.retention`, `feat:auth.password`, `feat:auth.phone-code`, `feat:onboarding.checklist`, `feat:onboarding.lessons`, `feat:editor.markdown`, `feat:editor.jalali-datetime`, `feat:licenses.catalogue` | `feat:blog.excerpts-tags` (#449), `feat:forms.custom-fields` (#450), `feat:media.video` (#434), `feat:dashboard.app` (#342), `feat:ops.full-export` (#323), `feat:knowledge.library` (#443) | `feat:site.scheduled-publish`, `feat:editor.paste-cleanup` |
| T3 Interactive | `feat:media.member-files`, `feat:booking.online`, `feat:booking.location-mode`, `feat:auth.end-users` | `feat:forms.file-upload` (#450), `feat:media.large-transfer` (#447) | `feat:fleet.customer-portal` (not offered) |
| T4 Operational | `feat:crm.records`, `feat:crm.pipeline`, `feat:crm.follow-ups-today`, `feat:crm.csv-import`, `feat:knowledge.sources`, `feat:cad.editor`, `feat:platform.app-mounts`, `feat:platform.api`, `feat:audit.event-log` | `feat:shop.invoices` (#329) | `feat:projects.jobs` (not offered), `feat:finance.ledger` (not offered), `feat:auth.staff-roles`, `feat:tax.moadian` (not offered) |
| T5 Automated | `feat:alerts.bale`, `feat:alerts.sms`, `feat:platform.outbox`, `feat:platform.periodic-tasks` |  | `feat:leads.auto-reply`, `feat:leads.follow-up-automation`, `feat:engine.workflow` (not offered) |
| T6 AI-Powered | `feat:assistant.chat`, `feat:assistant.changesets`, `feat:assistant.edit-scope`, `feat:assistant.observability`, `feat:privacy.ai-redaction`, `feat:wallet.ai-metering`, `feat:bale.owner-chat`, `feat:provider.avalai`, `feat:provider.ai-failover`, `feat:knowledge.agent-search` | `feat:assistant.history`, `feat:assistant.media-input` (#297, #359), `feat:assistant.content-engine` (#361), `feat:provider.local-model` |  |
| T7 Agentic | `feat:engine.runs` (idle), `feat:engine.budgets` (idle), `feat:engine.approvals` (idle), `feat:engine.autonomy` (idle), `feat:wallet.short-alert` |  | `feat:engine.multi-agent` |
| T8 Autonomous |  | `feat:engine.goals` (#326) |  |

Counts: 88 available · 25 coming · 11 vision (claim status read from `data/business/features.csv` when this file was generated; the registry wins on any difference).

Notes: `feat:cad.editor` is built but an optional build feature, off by default and in production: list it, do not sell it. `feat:licenses.catalogue` is the mojavez licence catalogue, not a way to show an office's own licences (that is a page with blocks, `art:0059`). `feat:booking.online` would allow site-visit booking, but neither the engineering nor the professional pack includes `appointments`.

## 6. Readiness per dimension

| Dimension | Value | Why |
|---|---|---|
| Technical | built for T1–T2 and leads; designed for structured forms (#450) and invoices (#329); **none** for quotes and projects | registry |
| Testing | pages and forms production-proven on karbaft.ir; the engineering pack passes the every-pack test (`crates/server/tests/demo_packs.rs`) | PR #360 |
| Commercial | **unavailable** (FD-47); the first real business of `VISION.md` is the obvious `pilot` | FD-47 |
| Geographic | `geo:ir` supported | |
| Localisation | `fa` native; the pack's vocabulary (UTM, separation, supervision) is in place | pack |
| Demo | **prototype**: the pack exists and applies; no public demo site is linked from karbaft.ir (only dental, salon, mobile shop and handicrafts are) | `sites/karbaft.ir/pack.json` |
| Pricing | **hypothesis** | no input |

## 7. Modules and packs

| Unit | Kind | Evidence |
|---|---|---|
| `core`, `leads`, `crm` | kernel and modules | exist |
| `knowledge` | module | exists (dashboard only, text sources) |
| `cad` | module | exists, optional build feature, off by default |
| `pack:engineering` | pack | exists: 6 pages (home, services, projects, about, contact, privacy), 1 post (UTM maps), no seed records, form titled «درخواست بازدید یا برآورد» with the standard fields; header CTA «درخواست بازدید» |
| `pack:professional` | pack | exists, and is also an engineering office in content (hero «دفتر خدمات مهندسی», surveying services): an overlap to resolve (§17) |

## 8. Agents and workflows

| Id | Role | Status |
|---|---|---|
| `wf:lead-to-customer` | inquiry → qualification → visit → quote | manual today; qualification fields coming (#450) |
| `wf:quote-to-cash` | quote → deposit → staged billing | vision: no quote feature, invoices designed (#329), payment links proposed |
| `wf:contract-to-renewal` | maintenance contracts | vision |
| `wf:knowledge-to-action` | lessons learned into the next quote | partly: knowledge sources built; no project link |
| `agent:engineering.proposals` | drafts scope, assumptions, exclusions | vision |
| `agent:engineering.standards` | looks up regulations with sources | coming in the plan; would rest on `feat:knowledge.agent-search` (built) and engine roles (#326) |
| `agent:projects.reporter`, `agent:projects.risk`, `agent:projects.field-notes` | project updates and risk | coming in the plan, but `feat:projects.jobs` is unavailable: these should be vision (§17) |

## 9. Landing page content (Persian, `page:sol.engineering-office`)

**Hero**
- عنوان: «سایت دفتر نقشه‌برداری و خدمات مهندسی»
- زیرعنوان: «خدمات، مجوزها و نمونه‌کارهای دفترتان را روشن نشان دهید تا مشتری پیش از تماس به شما اعتماد کند، و درخواست بازدید یا برآورد را در یک فهرست بگیرید.»
- دکمه‌ها: «درخواست مشاوره» · «درخواست قیمت»

**Sections**
1. **خدمات و نمونه‌کارها.** صفحهٔ خدمات (نقشهٔ UTM، تفکیک و افراز، طراحی و نظارت) و صفحهٔ نمونه‌کار با تصویر هر پروژه. (`feat:site.blocks`, `feat:media.image-variants`)
2. **پیدا شدن در جست‌وجو.** نقشهٔ سایت، عنوان صفحه‌ها و نوشته‌های وبلاگ دربارهٔ پرسش‌های رایج مشتری‌ها، مثل «نقشهٔ UTM چیست». (`feat:seo.sitemap`, `feat:seo.page-title`, `feat:blog.posts`)
3. **درخواست بازدید یا برآورد.** فرم با نام، شماره و توضیح؛ هر درخواست با رضایت مشتری ثبت می‌شود و خبرش در بله یا با پیامک به شما می‌رسد. (`feat:forms.lead-form`, `feat:leads.inbox`, `feat:leads.owner-alert`)
4. **پیگیری مشتری‌ها.** فهرست مشتری‌ها و فرصت‌ها با مرحلهٔ هر کدام و کارهای پیگیری امروز. (`feat:crm.records`, `feat:crm.pipeline`, `feat:crm.follow-ups-today`)
5. **به‌زودی.** فرم چندمرحله‌ای با محل ملک، متراژ، مهلت و بارگذاری عکس سند (#450).

Not on the page: quotes, proposals, project tracking, CAD, GIS, AI proposal agents (none are available).

**FAQ**
- *مشتری می‌تواند عکس سند یا کروکی بفرستد؟* هنوز نه؛ فرم با بارگذاری فایل به‌زودی می‌آید. فعلاً مشتری توضیح می‌نویسد و شما تماس می‌گیرید.
- *مجوزهای دفتر را کجا نشان دهم؟* در صفحهٔ «دربارهٔ ما» با تصویر پروانه و توضیح هر صلاحیت.
- *سایت را خودم ویرایش می‌کنم؟* بله، در داشبورد، یا با گفتن به دستیار داشبورد و تأیید پیش‌نمایش.
- *قیمت؟* درخواست قیمت بدهید؛ بستگی به صفحه‌ها و خدماتی دارد که لازم دارید.

**CTA:** «با ما دربارهٔ سایت دفترتان صحبت کنید.» (consult first: there is no public demo yet)

## 10. Pricing

| Book | Applies | Charge lines |
|---|---|---|
| 1 Platform | yes | recurring: `prod:site.dynamic` · `pending` |
| 2 Modules | yes | recurring: `prod:module.crm` · `pending`; `prod:module.knowledge` · `pending`; `prod:module.cad` not offered; `prod:module.projects` not offered |
| 3 Services | yes | one-time: setup (`prod:services.setup`) · `pending`; one-time: portfolio content and photos · `pending` |
| 4 AI | yes | consumption: assistant from the wallet · `pending` |
| 5 Automation | no | nothing to run beyond alerts |
| 6 Infrastructure | yes | recurring: `prod:hosting` · `pending` |
| 7 Markets | yes | third-party: owner-alert SMS (`prod:sms`) · `pending`; IRR |

Assumptions: `asm:server-price-v`, `asm:sites-per-server`, `asm:ai-cost-per-message` (existing). Proposed: `asm:setup-hours-engineering`, `asm:portfolio-items-per-office`, `asm:leads-per-office-month`.

## 11. Demo specification

| Item | Value |
|---|---|
| Demo id | `demo:engineering` (proposed; no public site exists) |
| Built from | `pack:engineering`, PR #360 |
| Screens | home (hero, two card rows, FAQ, form), services, projects, about, contact, privacy, the UTM post |
| Synthetic data | sample office name and city via pack variables; sample projects as cards; no seed records |
| Reset | as #262 (planned) |
| Not shown | quote, project tracking, CAD, uploads (not built), the admin (#263) |

## 12. Localisation needs

`fa` only. Technical Persian terms (UTM, تفکیک، افراز، نظارت) must be checked by a surveyor. Arabic for Iraqi firms (`art:0195`) is vision.

## 13. Conversion path

`art:0054` (found locally) → `art:0053` (office website) → `page:sol.engineering-office` → «درخواست مشاوره» lead → founder consult (the demo is the pack previewed privately, `feat:site.private-preview`) → onboarding checklist. When #450 lands: `art:0057` / `art:0368` → demo with the structured form.

## 14. Related articles

Plan rows whose `solution` is `sol:engineering-office` (25):

- `art:0053` A surveying office website: from sample projects to quote requests (available, T1/T2/T3, demo)
- `art:0054` How clients find a surveying office in search and on maps (available, T1/T2, read-next)
- `art:0056` Building supervisors: answering client questions before the contract on one page (available, T2, read-next)
- `art:0057` An engineering quote request form that collects enough information (coming, T3, demo)
- `art:0058` Tracking projects in an engineering office: when you need software for it (coming, T4, consult)
- `art:0059` Showing engineering licences and qualifications on your office website (available, T2, demo)
- `art:0060` Small-town engineering offices competing online with provincial capitals (available, T1/T2, read-next)
- `art:0061` AI-drafted engineering proposals, with a human signing off (vision, T6/T7, read-next)
- `art:0064` Building contractors: a website that earns a stranger's trust (available, T1/T2, read-next)
- `art:0160` Drone surveying services: sample outputs and a project request form (available, T2/T3, quote)
- `art:0195` Surveying firms in Iraq: presenting equipment and projects in Arabic (vision, T1/T2/T3, demo)
- `art:0305` A project agent that writes weekly status updates for clients (coming, T4/T7, demo)
- `art:0306` Spotting deadline risks early with a project agent (coming, T4/T7, demo)
- `art:0308` Turning surveying field notes into a tidy project file with an agent (coming, T4/T7, demo)
- `art:0309` A proposal agent for engineering offices: scope, assumptions and exclusions (vision, T6/T7, demo)
- `art:0310` Looking up building regulations and standards with an agent, and checking its sources (coming, T6/T7, read-next)
- `art:0368` Qualifying a surveying inquiry: location, plot size and deadline before the quote (coming, T2/T3/T4, demo)
- `art:0374` Preparing a surveying quote: site visit, scope, price and validity date (coming, T4/T5, demo)
- `art:0455` Maintenance contracts: scheduled visits and renewal quotes (coming, T4/T5, demo)
- `art:0467` Capturing lessons learned after each project and using them in the next quote (coming, T4/T6, read-next)
- `art:0748` A web GIS app for a surveying office: projects on a map (vision, T4, consult)
- `art:0749` Viewing CAD files in the browser for clients: real need or luxury? (vision, T4, read-next)
- `art:0752` Project management software for engineering offices and contractors (coming, T4, consult)
- `art:0853` Project-based businesses: from quote to staged delivery (coming, T3/T4, consult)
- `art:0854` Cash flow in project work: deposits and progress billing (coming, T4, read-next)

## 15. Evidence refs

`packs/engineering/pack.json`; `packs/professional/pack.json`; PR #360 (law office and engineering packs); `crates/modules/cad/` (PR #406, #455, #480); `crates/modules/knowledge/`; `VISION.md` lines 13 and 37; features-report §2 (engineering pack form fields).

## 16. Future engineering dependencies

#450 (multi-step forms with upload) · #329 (invoices) · #447 (large file sharing, deliverables) · #443 (knowledge library) · #439 (page SEO, LocalBusiness markup) · #196 (custom domains) · #262, #263 (demo fleet, explore mode) · a quote or proposal capability (**no issue exists**; `cap:quotes` is in the matrix, no feature) · projects (**no issue**; `feat:projects.jobs` unavailable).

## 17. What this pilot taught us about the schema

1. **A capability with no feature.** `cap:quotes` and `cap:projects` are in `docs/roadmap/matrix.csv`, but the registry has no quote row and only an unavailable projects row. The solution record needs a `capabilities_missing` list so a gap is visible without reading every feature.
2. **Plan claims ahead of the registry.** `art:0305`, `art:0306`, `art:0308` (project agents) are `coming` while `feat:projects.jobs` is unavailable with no issue. A validator rule: an article's claim cannot be higher than the best status of the features it depends on, which needs an `evidence` column in the plan.
3. **Two packs for one segment.** `pack:professional` is written as an engineering office, so it overlaps `pack:engineering` and leaves the freelancer pilot with no pack. A pack needs a `segment` field and a uniqueness rule.
4. **Optional build features.** `cad` is built but off in production: same lesson as pilot 01 (`build_feature`).
5. **Demo status needs its own registry.** Packs exist for engineering, restaurant and law office, but only four demos are linked. `demo:` needs a record (url, pack, build, reset, live or not).
