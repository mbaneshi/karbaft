# Pilot 01: dental clinic (`sol:dental-clinic`)

**Status:** draft pilot package, FD-54. Planning data only; nothing here is an offer (FD-47, FD-53). **Box:** 3 (the clinic's site) for every feature, 2 for demos and provisioning.
**Sources:** `data/business/features.csv` (the only source of feature claims), `docs/business/2026-12-18-commercial-ontology.md`, `docs/business/2026-12-18-product-tiers-proposal.md` §6, `packs/dental/pack.json`, #340, #393.
**Evidence labels:** exists (code + test) · partial · designed · planned · proposed.

## 1. Summary

A dental clinic in Iran gets a Persian site with services, dentists, an FAQ and a consent lead form, plus online booking (pick a service, a dentist and a free time), a day-before SMS reminder and a cancel link. This is the strongest pilot: the pack, the demo (`demo-dental.karbaft.ir`, linked from the karbaft.ir home page) and the booking module **exist**, and #393 (first outcome trial, fewer missed dental appointments) is the planned T8 path. Three things stop it from being sold today: FD-47 (plans stay drafts), the production build question (karbaft.ir runs `--features leads`, with no `appointments`; a paying clinic's build is unsettled, #325 dynamic build in provisioning), and the SMS line (Kavenegar answers "invalid sender" until the line is active, #319). The scope is administrative only: no medical records (`feat:health.clinical-records` is excluded).

## 2. Persona and problems

| Id | Who | Plan free text mapped here |
|---|---|---|
| `persona:clinic-owner` | the dentist who owns the clinic and decides on the site | clinic owner, dental clinic owner, dentist, business owner |
| `persona:clinic-receptionist` | the person on the phone who keeps the appointment book | clinic receptionist |
| `persona:clinic-manager` | the manager of a multi-dentist clinic or a small chain | clinic manager, practice manager, multi-dentist clinic manager, clinic group manager, office manager |

| Id | The problem in the customer's words | Reusable beyond dental? |
|---|---|---|
| `prob:visitors-dont-book` | "People visit our page and then call, or go elsewhere." | yes (A2) |
| `prob:missed-appointments` | "Patients forget their appointment and the chair stays empty." | yes (A2) |
| `prob:phone-booking-load` | "The receptionist spends the day on the phone giving times." | yes (A2) |
| `prob:scattered-inquiries` | "Inquiries come from Instagram, the phone and the site, and some get lost." | yes (all) |
| `prob:website-cost-unclear` | "I don't know what a clinic site should cost or include." | yes (all) |

## 3. Solution definition

| Field | Value |
|---|---|
| Id | `sol:dental-clinic` (existing; 49 plan rows point to it) |
| Segment | `fam:dental`, `ind:isic-8620`; archetype `arch:A2` (appointment-based) |
| Organisation | `org:smb` (one clinic); `org:multi-branch` is coming only (`feat:booking.multi-branch`, in development, no issue) |
| Markets | `geo:ir` only |
| Capabilities | `cap:site_seo`, `cap:forms_leads`, `cap:booking`, `cap:crm`, `cap:ai_assistant` |
| Goal | `goal:fewer-no-shows` (proposed id; metric `no_show_rate` from #393) |
| Boundary | administrative only; no diagnosis, treatment advice or patient records |

## 4. Applicable tiers

| Tier | Fits? | What it means for a clinic |
|---|---|---|
| T0 | yes | the public demo, a private preview from the pack |
| T1 | yes | clinic site, services, dentists, contact |
| T2 | yes | editable site, dental blog, lead inbox, analytics |
| T3 | yes | online booking, cancel link, receptionist bookings |
| T4 | partly | the lead list and a simple CRM; no patient record type (the CRM is B2B, built for Karbaft's own sales) |
| T5 | partly | reminders and owner alerts are built; follow-ups, recalls and the waitlist are not |
| T6 | partly | the dashboard assistant proposes page changes you approve; the visitor assistant is "later" (FD-47) |
| T7 | no sellable feature | engine built and idle; agents are vision |
| T8 | coming | #393, non-clinical administration only |

## 5. Feature entitlement matrix

Generated from `data/business/features.csv`. An entitlement for an offer will be a subset of the **available** column; nothing in the other columns may be granted or sold.

| Tier | available | coming | vision |
|---|---|---|---|
| T0 Community/Free | `feat:fleet.demo`, `feat:fleet.packs`, `feat:site.pack-apply`, `feat:site.private-preview`, `feat:onboarding.sample-content` | `feat:fleet.self-serve-trial` (#195), `feat:fleet.explore-mode` (#263), `feat:fleet.feature-gates` (#200) |  |
| T1 Static | `feat:site.pages`, `feat:site.blocks`, `feat:site.chrome`, `feat:site.auto-menu`, `feat:site.not-found`, `feat:theme.tokens`, `feat:theme.looks`, `feat:theme.logo-favicon`, `feat:text.rtl-font`, `feat:text.jalali-dates`, `feat:text.yeh-kaf`, `feat:text.zwnj`, `feat:seo.sitemap`, `feat:seo.robots`, `feat:seo.meta-description`, `feat:seo.page-title`, `feat:seo.canonical`, `feat:faq.block`, `feat:forms.lead-form`, `feat:forms.consent`, `feat:forms.anti-spam`, `feat:site.enamad-seal`, `feat:ops.backup`, `feat:ops.offsite-backup`, `feat:ops.restore`, `feat:deploy.cloud`, `feat:ops.deploy`, `feat:ops.health` | `feat:seo.per-page-meta` (#439), `feat:seo.jsonld-business` (#439), `feat:seo.faqpage` (#439), `feat:seo.open-graph` (#439), `feat:seo.verification-tags` (#439), `feat:site.redirects` (#438), `feat:deploy.custom-domain` (#196), `feat:media.svg` (#451) |  |
| T2 Dynamic | `feat:blog.posts`, `feat:blog.posts-block`, `feat:site.composer`, `feat:site.page-draft`, `feat:site.revisions`, `feat:media.uploads`, `feat:media.image-variants`, `feat:media.files-screen`, `feat:analytics.counting`, `feat:analytics.reports`, `feat:dashboard.overview`, `feat:dashboard.navigation`, `feat:dashboard.mobile`, `feat:leads.inbox`, `feat:leads.owner-alert`, `feat:leads.retention`, `feat:auth.password`, `feat:auth.phone-code`, `feat:onboarding.checklist`, `feat:onboarding.lessons`, `feat:editor.markdown`, `feat:editor.jalali-datetime`, `feat:lang.pages` | `feat:blog.excerpts-tags` (#449), `feat:forms.custom-fields` (#450), `feat:media.video` (#434), `feat:dashboard.app` (#342), `feat:ops.full-export` (#323), `feat:forms.file-upload` (#450), `feat:lang.posts` (#484) | `feat:site.scheduled-publish`, `feat:editor.paste-cleanup`, `feat:lang.form-labels` (not offered) |
| T3 Interactive | `feat:booking.online`, `feat:booking.sms-code`, `feat:booking.durations`, `feat:booking.providers`, `feat:booking.per-provider-schedule`, `feat:booking.provider-label`, `feat:booking.resources`, `feat:booking.staff-booking`, `feat:booking.reschedule`, `feat:booking.status`, `feat:booking.cancel-link`, `feat:booking.staff-approval`, `feat:booking.closures`, `feat:booking.timezone`, `feat:booking.questions`, `feat:booking.retention`, `feat:auth.end-users` | `feat:booking.payment`, `feat:booking.multi-branch`, `feat:booking.calendar-sync` (#341) | `feat:fleet.customer-portal` (not offered), `feat:deploy.onprem-cutoff-booking`, `feat:health.clinical-records` (excluded, never offered) |
| T4 Operational | `feat:crm.records`, `feat:crm.pipeline`, `feat:crm.follow-ups-today`, `feat:audit.event-log`, `feat:privacy.retention`, `feat:ops.table-export`, `feat:ops.data-browser`, `feat:auth.permissions` | `feat:inbox.unified` (#324) | `feat:auth.staff-roles`, `feat:leads.to-crm`, `feat:leads.assign`, `feat:crm.branches` |
| T5 Automated | `feat:booking.reminder-sms`, `feat:booking.confirmation-sms`, `feat:booking.owner-alert`, `feat:alerts.bale`, `feat:alerts.sms`, `feat:platform.outbox`, `feat:platform.periodic-tasks`, `feat:ops.outbox-failures`, `feat:provider.kavenegar`, `feat:provider.sms-failover`, `feat:provider.bale`, `feat:wallet.ledger`, `feat:wallet.topup`, `feat:wallet.screens` | `feat:sms.log` (#343), `feat:wallet.sms-metering` (#343), `feat:provider.sms-second-gateway` (#502) | `feat:wallet.low-balance-alert`, `feat:engine.workflow` (not offered), `feat:alerts.routing`, `feat:booking.waitlist`, `feat:leads.auto-reply`, `feat:leads.follow-up-automation` |
| T6 AI-Powered | `feat:assistant.chat`, `feat:assistant.changesets`, `feat:assistant.edit-scope`, `feat:assistant.observability`, `feat:privacy.ai-redaction`, `feat:wallet.ai-metering`, `feat:bale.owner-chat`, `feat:provider.avalai`, `feat:provider.ai-failover` | `feat:assistant.history`, `feat:assistant.media-input` (#297, #359), `feat:assistant.content-engine` (#361), `feat:provider.local-model` | `feat:assistant.visitor` (not offered) |
| T7 Agentic | `feat:engine.runs` (idle), `feat:engine.budgets` (idle), `feat:engine.approvals` (idle), `feat:engine.autonomy` (idle), `feat:wallet.short-alert` |  | `feat:engine.multi-agent` |
| T8 Autonomous |  | `feat:engine.goals` (#326), `feat:engine.outcome-trial` (#393) |  |

Counts: 109 available · 31 coming · 18 vision (claim status read from `data/business/features.csv` when this file was generated; the registry wins on any difference).

Notes: the booking rows (`feat:booking.online` and the other `booking.` rows) are **not in the production `leads` build**; they are tested on demo sites only. `feat:provider.kavenegar` is built but the karbaft.ir line is not active (#319). `feat:crm.records` is a B2B prospecting model with no patient record type.

## 6. Readiness per dimension

| Dimension | Value | Why |
|---|---|---|
| Technical | built (T1–T3, reminders); designed or planned (payment before booking, waitlist, goals) | registry rows above |
| Testing | production-proven for pages, blocks, blog, lead strip (karbaft.ir); **tested on a demo** for booking; no clinic uses booking | features-report §1 |
| Commercial | **unavailable** (FD-47: plans are drafts; the dental plans in `sites/karbaft.ir/pack.json` are not on sale). Next step: `pilot` with one clinic on the founder's go | FD-47 |
| Geographic | `geo:ir` supported for site, forms, booking (Iranian mobiles, Jalali calendar, Persian SMS); every other market unassessed | `feat:forms.intl-phone` unavailable |
| Localisation | `fa` native; `en`/`ar` pages possible but forms, booking and SMS stay Persian | `feat:lang.form-labels`, `feat:lang.messages` |
| Demo | **working** (`demo-dental.karbaft.ir`, public site only) | `sites/karbaft.ir/pack.json` |
| Pricing | **hypothesis** (pioneer dental prices in the karbaft.ir pack are drafts, FD-47) | tiers proposal §5 |

## 7. Modules and packs

| Unit | Kind | Evidence |
|---|---|---|
| `core` (pages, blocks, blog, forms, theme, wallet, assistant) | kernel | exists |
| `appointments` | module | exists (`crates/modules/appointments`, PR #211) |
| `leads` | module | exists |
| `faq` | module | exists (the FAQ block carries its own items; module wiring unconfirmed, features-report §3 Q3) |
| `crm` | module | exists, B2B model |
| `engine` | engine | exists, idle (#326) |
| `pack:dental` | pack | exists: 6 pages (home, `nobat` booking, services, about, contact, privacy), 1 post, seed of 1 location, 2 providers, 6 services, 8 provider-service links, 11 availability rules, booking settings |

## 8. Agents and workflows

| Id | Role here | Status |
|---|---|---|
| `wf:appointment-to-service` | booking → reminder → visit → status | **partly available**: booking, reminder, cancel and status are built; recall and follow-up are not |
| `wf:lead-to-customer` | consultation request → first visit | available as a manual process (lead inbox + staff booking) |
| `wf:goal-to-outcome` | the #393 no-show trial | coming (#393, #326) |
| `wf:owner-alerts` | booking and lead alerts | available to one chat and one number; routing to the receptionist is vision (`feat:alerts.routing`) |
| `wf:content-to-publication` | dental blog with review | available manually; the content engine is coming (#361) |
| `wf:knowledge-to-action`, `wf:hire-to-retire` | receptionist onboarding, shifts | vision / coming in the plan; no registry feature backs shifts |
| `agent:health-admin.no-show` | proposes extra reminders and reconfirm lists (#393 steps 2–3) | coming (#393) |
| `agent:health-admin.front-desk` | administrative front desk agent | vision |
| `agent:ops.scheduler` | fills cancelled slots | vision (`feat:booking.waitlist` proposed) |
| `agent:governance.clinic` | keeps every agent administrative | coming as policy; enforced by the engine's approvals (`feat:engine.approvals`) |

## 9. Landing page content (Persian, `page:sol.dental-clinic`)

Every sentence below is backed by an **available** row, or says «به‌زودی». No prices (FD-47). Booking claims are gated: the page may describe them because the demo shows them, but it may not go live as a sales page until the build question (#325) is settled.

**Hero**
- عنوان: «سایت کلینیک دندان‌پزشکی، با نوبت آنلاین و یادآوری پیامکی»
- زیرعنوان: «بیمار خودش خدمت، پزشک و ساعت خالی را انتخاب می‌کند. روز قبل از نوبت پیامک یادآوری می‌گیرد و اگر نتواند بیاید، با همان پیامک نوبتش را لغو می‌کند تا آن ساعت برای بیمار دیگری آزاد شود.»
- دکمه‌ها: «دیدن نمونهٔ کلینیک» (→ `demo-dental.karbaft.ir`) · «درخواست قیمت»

**Sections**
1. **نوبت آنلاین برای هر پزشک.** ساعت کاری هفتگی هر پزشک، روزهای تعطیل و مدت هر خدمت را تعیین می‌کنید؛ سایت فقط ساعت‌های واقعاً خالی را نشان می‌دهد. منشی هم می‌تواند تلفنی نوبت ثبت کند یا نوبتی را جابه‌جا کند. (`feat:booking.online`, `feat:booking.per-provider-schedule`, `feat:booking.staff-booking`, `feat:booking.reschedule`)
2. **یادآوری و لغو با پیامک.** پیامک ثبت نوبت با کد پیگیری، یادآوری روز قبل در ساعتی که شما تعیین می‌کنید، و پیوند لغو در مهلتی که خودتان می‌گذارید. (`feat:booking.confirmation-sms`, `feat:booking.reminder-sms`, `feat:booking.cancel-link`)
3. **همهٔ درخواست‌ها در یک فهرست.** فرم پیام سایت با رضایت ثبت‌شدهٔ بیمار، و خبر هر درخواست تازه در بله یا با پیامک. (`feat:forms.lead-form`, `feat:forms.consent`, `feat:leads.inbox`, `feat:leads.owner-alert`)
4. **سایت را با یک جمله تغییر دهید.** به دستیار داشبورد بگویید «ساعت کاری پنجشنبه را تا ۱۴ کن»؛ تغییر را آماده می‌کند، پیش‌نمایش را می‌بینید و تأیید می‌کنید. (`feat:assistant.chat`, `feat:assistant.changesets`)
5. **حریم خصوصی بیمار.** پرونده یا اطلاعات درمانی در سایت نگه داشته نمی‌شود؛ نوبت‌ها پس از مدت نگهداری پاک می‌شوند و داده‌های شخصی پیش از هر درخواست هوش مصنوعی حذف می‌شوند. (`feat:booking.retention`, `feat:privacy.ai-redaction`; `feat:health.clinical-records` excluded)
6. **به‌زودی.** دستیار هوشمندی که روی سایت به پرسش‌های بیمار جواب بدهد، فقط از اطلاعاتی که خود کلینیک تأیید کرده، و هر پرسش درمانی را به تماس با کلینیک بسپارد. (FD-47; `feat:assistant.visitor`)

**FAQ**
- *بیمار بدون تماس تلفنی نوبت می‌گیرد؟* بله. می‌توانید تعیین کنید نوبت‌ها پیش از قطعی شدن منتظر تأیید منشی بمانند.
- *اگر بیمار شمارهٔ اشتباه بدهد چه؟* می‌توانید ارسال کد پیامکی برای تأیید شماره را روشن کنید.
- *چند پزشک و چند یونیت را پشتیبانی می‌کند؟* چند پزشک با ساعت کاری جدا، و منابع مشترک مثل یونیت یا اتاق با ظرفیت مشخص.
- *پرونده و سابقهٔ درمان بیمار هم نگه می‌دارد؟* نه. کاربافت فقط کارهای اداری را انجام می‌دهد.
- *قیمت چقدر است؟* بستگی به خدماتی دارد که لازم دارید. درخواست قیمت بدهید تا با شما تماس بگیریم.

**CTA (end of page):** «نمونهٔ کلینیک را ببینید و درخواست قیمت بدهید.» Form: compact lead form with the consent tick (FD-44).

## 10. Pricing

No amounts. Every line is `pending`. Books from ontology §4:

| Book | Applies | Charge lines |
|---|---|---|
| 1 Platform and licensing | yes | recurring: site instance (`prod:site.dynamic`) · `pending` |
| 2 Modules and products | yes | recurring: booking per location (`prod:module.booking`) · `pending`; recurring: CRM (`prod:module.crm`) · `pending`; one-time: industry pack (`prod:pack.industry`) · `pending` |
| 3 Services | yes | one-time: setup D2 (`prod:services.setup`) · `pending`; one-time: content (no unit yet) · `pending`; recurring: support (`prod:support`) · `pending` |
| 4 AI | yes | consumption: dashboard assistant from the wallet (`prod:ai.assistant`) · `pending`; the visitor assistant is not priced (FD-47) |
| 5 Automation | yes | consumption: reminder runs are part of booking today; a separate `prod:automation.runs` line only once a rules engine exists |
| 6 Infrastructure | yes | recurring: hosting (`prod:hosting`) · `pending`; domain (no unit yet) · `pending` |
| 7 Markets | yes | third-party: SMS per message (`prod:sms`, Kavenegar) · `pending`; third-party: payment fee (`prod:payment`, Zibal) · `pending`; IRR storage, toman display |

Assumptions needed (`asm:`): existing `asm:server-price-v` (unknown), `asm:sites-per-server` (assumed 20), `asm:ai-cost-per-message` (measured 45 toman), `asm:setup-hours-dental-basic` (unknown). Proposed: `asm:sms-per-booking` (confirmation + reminder + any reschedule), `asm:bookings-per-clinic-month`, `asm:kavenegar-price-per-sms`, `asm:zibal-fee`, `asm:content-hours-clinic-site`, `asm:support-hours-clinic-month`. Note: SMS is not charged to the wallet today (`feat:wallet.sms-metering` coming, #343), so an SMS line cannot be metered per clinic yet.

## 11. Demo specification

| Item | Value |
|---|---|
| Demo id | `demo:dental` → `demo-dental.karbaft.ir` (exists, linked from the karbaft.ir home and `/demo`) |
| Built from | `pack:dental` on the demo build (`leads`, `appointments`, `shop`), PR #347; every pack applies on the demo build (`crates/server/tests/demo_packs.rs`) |
| Screens | home (notice, hero, cards, FAQ, form), `/nobat` booking (service → dentist → time → confirm), services, about, contact, privacy, one blog post |
| Synthetic data | a sample clinic name, 2 dentists, 6 services, weekly hours; a banner says it is a sample (#261 synthetic-only rule) |
| Side effects | SMS code off; nothing is sent; no SMS, payment or AI keys (#340 rules) |
| Reset | nightly re-seed is planned (#262); today a manual `karb-ctl restore` from a clean snapshot |
| Not shown | the admin (explore mode #263 not built; a "see the admin with us" lead instead), SMS reminders arriving, payment, the assistant, #393's trial |

## 12. Localisation needs

`fa` only for the target market. Dental vocabulary is already in the pack. If an `en`/`ar` page is ever made for medical tourists, forms, booking and SMS stay Persian (`feat:lang.form-labels`, `feat:lang.messages`) and foreign numbers are refused (`feat:forms.intl-phone`): do not plan it. Jalali dates and Persian digits are built.

## 13. Conversion path

`art:0001` / `art:0004` / `art:0413` (problem) → `art:0003` / `art:0734` (solution) → `page:sol.dental-clinic` → `demo:dental` (public site) → «درخواست قیمت» lead with consent (`feat:forms.lead-form`) → founder consult, with a per-prospect demo link from the CRM (`feat:crm.demo-from-lead`) → (after FD-47 lifts) offer `offer:dental-clinic.T3.ir` → onboarding: owner setup link (`feat:auth.setup-link`), first-run checklist (`feat:onboarding.checklist`), pack samples marked for review (`feat:onboarding.sample-content`).

## 14. Related articles

Plan rows whose `solution` is `sol:dental-clinic` (49):

- `art:0001` Why patients visit your dental website but never book (available, T1/T3, demo)
- `art:0002` What goes into the cost of a dental clinic website in Iran (available, T1/T2/T3, quote)
- `art:0003` Online booking for a dental practice: from phone calls to SMS reminders (available, T3/T5, demo)
- `art:0004` How dental clinics can reduce missed appointments (available, T3/T5, demo)
- `art:0005` A content checklist for a dental clinic website (available, T1/T2, read-next)
- `art:0006` Writing a dental blog patients find, without giving clinical advice (available, T2, read-next)
- `art:0007` Local SEO for dentists in Shiraz (available, T1/T2, demo)
- `art:0008` Keeping patient inquiries from Instagram, phone and the website in one list (available, T2/T4, demo)
- `art:0009` A multi-dentist clinic: a page and a schedule for each dentist (available, T2/T3, consult)
- `art:0010` A visitor assistant for a dental clinic: which questions it may answer (coming, T6, read-next)
- `art:0011` A dental lab website that takes orders from clinics in an orderly way (available, T1/T3, demo)
- `art:0012` A receptionist's day with the booking dashboard, from opening to close (available, T3/T4, read-next)
- `art:0151` Dental clinics in Yerevan serving Iranian visitors: Persian, Armenian and English (coming, T1/T2, consult)
- `art:0230` Governing AI in a clinic: administrative tasks only, no clinical decisions (coming, T7/T8, read-next)
- `art:0289` A scheduling agent that fills cancelled appointment slots (coming, T6/T7, demo)
- `art:0335` Administrative agents for a dental clinic: what they will do and never do (coming, T6/T7/T8, demo)
- `art:0336` Reducing missed dental appointments with a governed agent: the agent's role in the planned trial (coming, T6/T7/T8, demo)
- `art:0367` From a dental consultation request to a booked first visit (available, T2/T3/T4, demo)
- `art:0411` Assistant and receptionist shifts in a clinic tied to the booking calendar (coming, T4/T5, demo)
- `art:0412` How SMS appointment reminders work for a dental clinic (available, T3/T5, demo)
- `art:0413` Why patients miss dental appointments, and what a clinic can change (available, T3/T5, read-next)
- `art:0414` From online booking to the patient in the chair: the clinic workflow (available, T3/T5, demo)
- `art:0416` When to send an appointment reminder and what it should say (available, T3/T5, read-next)
- `art:0418` No-show policies and deposits: when to ask for money in advance (coming, T3/T5, consult)
- `art:0419` Filling cancellations from a waiting list automatically (coming, T3/T5, demo)
- `art:0420` After the visit: follow-up messages that bring patients back for the next check-up (coming, T3/T5, demo)
- `art:0421` Six-month check-up recalls for a dental clinic (coming, T3/T5, demo)
- `art:0426` Changing clinic hours for Ramadan and Muharram without losing bookings (available, T3/T5, read-next)
- `art:0427` Keeping online booking working during internet cutoffs with an on-premises server (vision, T3/T5, read-next)
- `art:0448` Who must review a dental blog post before it goes live (available, T2/T6, read-next)
- `art:0466` Using the knowledge library to onboard a new receptionist (vision, T4, read-next)
- `art:0470` Goal: fewer missed appointments. How a governed trial will measure it (coming, T8, demo)
- `art:0488` Sending booking alerts to the receptionist instead of the doctor (vision, T3/T5, read-next)
- `art:0522` Booking around the Jalali calendar and official holidays (available, T3, demo)
- `art:0542` Online booking for a clinic: from request to confirmation (available, T3, demo)
- `art:0543` Appointment reminder SMS: when to send and what to say (available, T3/T5, demo)
- `art:0544` Cutting missed appointments without phoning every client (available, T3/T5, demo)
- `art:0545` Setting working hours, breaks and capacity in the booking calendar (available, T3, read-next)
- `art:0546` Cancelling and moving appointments: a policy that works for both sides (available, T3, read-next)
- `art:0547` Booking for several practitioners in one calendar (available, T3, demo)
- `art:0597` A patient-facing assistant that stays administrative (coming, T6, read-next)
- `art:0601` Building a website for a dental clinic in Shiraz (available, T1/T2/T3, demo)
- `art:0733` What separates an online booking portal from a contact form (available, T3, demo)
- `art:0734` Online booking with SMS reminders to reduce forgotten appointments (available, T3/T5, demo)
- `art:0799` Clinic chains: central booking with per-branch reception (coming, T3/T4, consult)
- `art:0855` The appointment model: every empty slot is revenue you never get back (available, T3/T5, demo)
- `art:0910` A generic site-builder template or a dental clinic industry pack (available, T1/T2/T3, demo)
- `art:0927` Calendly or booking on your own site for an Iranian clinic (available, T3, demo)
- `art:0943` SMS through Kavenegar: service lines, message templates and booking reminders (available, T3/T5, demo)

## 15. Evidence refs

`packs/dental/pack.json`; PR #347 (dental demo pack); PR #350 ('see it working' section); PR #211 (clinic booking, via #393's text); PR #209 (dental landing and owner alerts); `crates/modules/appointments/`; `crates/server/tests/demo_packs.rs`; `sites/karbaft.ir/pack.json` (demo cards, dental plans as drafts, dental article); `data/business/features-report.md` §1–§3; FD-47.

## 16. Future engineering dependencies

| Issue | Why it matters here |
|---|---|
| #325 (dynamic build in provisioning) | a paying clinic needs a build with `appointments`; blocks any T3 sale |
| #319 (activate the SMS sender line, visitor sign-in and the Zibal merchant) | the Kavenegar line must be active before reminders reach patients |
| #343 (SMS log and metering) | SMS charged per clinic from the wallet |
| #200 (feature gates and tiers) | entitlements per offer |
| #262 (demo fleet, nightly reset), #263 (explore mode) | demo readiness |
| #393, #326 | the T8 no-show trial and the background agent; its engine prerequisite #382 (phase-A gaps) is closed, the scheduled trigger is not |
| #439 (page SEO and structured data) | per-page SEO, LocalBusiness and FAQPage markup for clinic pages |
| #450 (multi-step forms) | richer consultation requests |
| #195 (self-serve trial), #196 (custom domains) | self-serve and the clinic's own domain |

## 17. What this pilot taught us about the schema

1. **Commercial readiness depends on the build, and no field says so.** A feature can be `tested` and `available` while the production build does not carry its module. Add `build_feature` (the Cargo feature) to `features.csv`, and a `build` to each offer.
2. **A provider's operational state is not a feature state.** `feat:provider.kavenegar` is built, but the line is inactive. Add a per-market, per-provider activation record (geographic readiness needs it).
3. **Persona ids collapse well; problem ids are reusable across industries.** Five `prob:` ids here are A2-wide, not dental-specific. Keep `prob:` ids industry-neutral and let the solution pick them.
4. **Goals need an id.** #393's `no_show_rate` is a `goal:` with a metric. The ontology names `goal:` but no registry; add `goals.csv` with the metric and its source.
5. **Excluded features belong on the page as a promise** ("we do not keep medical records"). The registry has `excluded`; the landing template should list exclusions explicitly.
6. **`coming` without an issue.** `feat:booking.payment` and `feat:booking.multi-branch` are `coming` with no issue, which the ontology's mapping (§2) does not allow. Either file issues or demote them.
