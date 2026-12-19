# Feature-availability registry: report (v0, 2026-12-18)

**Status:** draft, part of #520 (opportunity program tracking), workstream W4. Planning data only: the engine does not read these files.
**Files:** `data/business/features.csv` (the registry), this report, and claim and note fixes in the 11 files of `data/business/content-plan/`.
**Method:** each row was checked against the code on this branch (based on `origin/dev`), its tests, merged PR titles in the exported GitHub data, the specs in `docs/superpowers/specs/` and open issues. `built` was used only where both the code and a test or merged PR were seen. `tested` means a demo or drill site ran it (the dental, salon, law-office, restaurant, mobile-shop and handicrafts demos of #340, or the H0 drills). `production-proven` was used only where karbaft.ir is shown in the repo to run it. Anything I could not settle got the lower status, with the reason in `notes`.

**Rule for every page, article and price list:** claim only `available` rows. A `coming` row may be explained with its issue linked and never sold (FD-47). A `vision` row is a direction only. `unavailable` and `excluded` rows get claim status `vision` so the derived scale stays three values, but they are not directions: an `excluded` row (clinical records) is never offered, and an `unavailable` row is said plainly as "Karbaft does not do this".

## 1. Counts

243 features.

| Maturity | Rows | Claim status |
|---|---|---|
| production-proven | 15 | available |
| tested | 11 | available |
| built | 128 | available |
| in-development | 3 | coming |
| planned | 30 | coming |
| designed | 11 | coming |
| proposed | 28 | vision |
| unavailable | 16 | vision (said as "not offered") |
| excluded | 1 | vision (never offered) |

Claim status: 154 available, 44 coming, 45 vision.

By tier (a feature can sit in several tiers):

| Tier | Available | Coming | Vision | Reading |
|---|---|---|---|---|
| T0 Free / Sandbox | 11 | 3 | 0 | demos through «ساخت دمو» are tested; self-serve trial (#195) and explore mode (#263) are not built |
| T1 Static | 39 | 10 | 2 | sellable now: pages, blocks, sitemap, robots, Persian text, theme. Missing: per-page SEO, JSON-LD beyond products, FAQPage, Open Graph, redirects (#438, #439) |
| T2 Dynamic | 63 | 14 | 13 | sellable now: blog, lead forms, dashboard, analytics, ar/en pages. Missing: custom form fields and uploads (#450), posts in a second language (#484), full export (#323), staff roles |
| T3 Interactive | 33 | 7 | 11 | booking is tested on demos; catalogue and request form are tested. No online checkout, payment links, customer portal, class seats or payment-before-booking |
| T4 Operational | 18 | 7 | 12 | CRM, leads, knowledge, licences are built, but the CRM is a B2B prospecting tool made for Karbaft's own sales and there are no staff roles. Invoices and stock designed (#329); Moadian, ledger, payroll, projects unavailable |
| T5 Automated | 18 | 4 | 10 | booking reminders, owner alerts, outbox and periodic tasks are built; no rules engine, auto-reply, campaigns or SMS metering |
| T6 AI-Powered | 14 | 5 | 1 | dashboard assistant with changesets is built, but it edits pages and blocks only; no visitor assistant |
| T7 Agentic | 6 | 1 | 1 | engine runs, budgets, approvals are built and idle (no production role, #326) |
| T8 Autonomous | 0 | 2 | 1 | goals (#326) and the first outcome trial (#393) are planned |

**What can be sold today (T0 to T8 summary):** T1 and T2 in full within their limits; T3 booking and catalogue-with-request-form on customer sites (they need the `appointments` and `shop` build features, which the production `leads` build of karbaft.ir does not carry); T4 only as "leads and a simple CRM"; T5 only as "booking reminders and owner alerts"; T6 only as "the dashboard assistant proposes page changes you approve". T7 and T8 have no sellable feature.

**Production-proven, the short list (karbaft.ir):** pages, block catalogue, header and footer, blog, sitemap, robots, theme tokens, RTL with vendored font, the consent lead strip with its anti-spam, daily backups, deploy and rollback, health checks, cloud deployment. Nothing in booking, shop, CRM or AI is production-proven: no paying customer uses them yet.

## 2. Specific checks

| Question | Finding | Registry rows |
|---|---|---|
| Per-dentist schedules | **Built and demoed.** Weekly hours per provider with validity dates, per-provider closures, per-provider service durations; seeded in the dental and salon packs. Edited as records, not on a calendar grid. Plan row art:0009 moved coming → available. | feat:booking.per-provider-schedule, feat:booking.providers |
| File upload in request forms | **Not built.** The lead and shop forms take name, Iranian mobile and message; booking takes text answers. Designed in the multi-step form spec, #450. | feat:forms.file-upload |
| Draft and preview | **Partly.** A page can stay unpublished; the editor previews the form as typed beside it (#416); revisions restore. A published page has no separate draft copy: saving changes it live. Posts have no rendered preview (the markdown "preview" tab shows raw text). No scheduled publishing: `published_at` only sorts and shows a date. | feat:site.page-draft, feat:site.composer, feat:site.scheduled-publish |
| Editor tables | **Markdown pipe tables only** (pulldown-cmark with tables on). No table editor, no toolbar, no WYSIWYG. | feat:editor.tables, feat:editor.markdown |
| FAQPage markup | **Not emitted.** The FAQ block renders plain `dl` or `details`. Only Product JSON-LD exists (shop). FAQPage is part of NC-15, #439. | feat:seo.faqpage, feat:seo.jsonld-product |
| Low-balance wallet alerts | **No threshold warning.** The engine tells the owner `WalletShort` only when an engine run finds the wallet short (once in 24 h, and the engine is idle). The balance watch is about Karbaft's AI provider account and never reaches the owner. SMS is not charged to the wallet at all (the outbox never calls the wallet), so reminders do not stop when the wallet is empty. | feat:wallet.short-alert, feat:wallet.low-balance-alert, feat:wallet.sms-metering |
| Export scope | One table at a time as CSV from the data browser (owner permission, audited, personal fields masked unless revealed), and a visitor's own data (`/u/account/export`). No full-site export, no media in exports; full export is ADR 0017 / #323. | feat:ops.table-export, feat:ops.full-export |
| Booking outside clinics (salon, consultants) | The engine is generic: providers, services, durations, resources (chairs, tables), a per-site provider word and question (#370). Demos exist for salon, law office and restaurant tables. Consultants: in-person, phone or online label, but no video link, no visitor-time-zone display and only Iranian mobiles. SMS texts still read clinic-like. Counselling and tutoring packs are open (#383, #384). | feat:booking.provider-label, feat:booking.resources, feat:booking.location-mode |
| Time zones | Each location has a time zone; slots, day boundaries and reminders use it. Visitors always see the location's time; no conversion. Plan row art:0928 (consultant with foreign clients) moved to vision. | feat:booking.timezone |
| Routing a lead to a person | **Not built.** A lead has no assignee; owner alerts go to one Bale chat and one phone per site. | feat:leads.assign, feat:alerts.routing |
| Staff-only knowledge | Knowledge sources live only in the dashboard (nothing public), so they are internal by nature. But every dashboard user has the `admin` role: there is no "staff can read the knowledge base but not the CRM". The public knowledge library is designed (#443). | feat:knowledge.sources, feat:auth.staff-roles |
| Roles and permissions | The kernel checks permissions per record type and command, but only `admin` (`*:*`) is seeded, there is no screen to create roles or invite staff, and extra users are added by CLI. Tests use ad-hoc roles. Customer-facing roles are `proposed`. | feat:auth.permissions, feat:auth.staff-roles |
| Backup and restore | Daily rotated `VACUUM INTO` backups with a timer (production on karbaft.ir), encrypted nightly off-site copy (#186), tested restore (H0-6, H0 drills). All operator-run: the owner cannot back up, download or restore from the dashboard. | feat:ops.backup, feat:ops.offsite-backup, feat:ops.restore |
| Phone SMS gateway | `smsgate` is built (#339): Android app on a SIM over a private network, daily cap 20, 2 s timeout, cooldown, silent-gateway alarm. It is the founder's phone for the control room; the first real demo's SMS failed (#356). Plan row art:0945 moved coming → available as a described option, not as a customer default. | feat:provider.smsgate, feat:alerts.gateway-alarm |
| Second SMS gateway | Failover across providers is built; Kavenegar and smsgate are the two adapters. A second commercial gateway (Melli Payamak) is #502, planned. Kavenegar on karbaft.ir answers "invalid sender": the line is not active yet (#319). | feat:provider.sms-failover, feat:provider.sms-second-gateway, feat:provider.kavenegar |
| Local model | The OpenAI-compatible adapter can point at llama.cpp, Ollama or vLLM, but no local server was tested, configured or drilled (CLAUDE.md: "not yet verified"). `in-development`, coming. | feat:provider.local-model |
| WordPress import | **Not built.** #314 is a research issue with no build acceptance; matrix row `wp_import` only. Marked `proposed`, so the WXR import articles moved coming → vision. Redirects (needed for any move) are designed, #438. | feat:ops.wordpress-import, feat:site.redirects |
| Assistant editing SEO fields | **No.** The assistant may queue only `page.create`, `page.update`, `page.add_block` and `page.set_block`. There are no per-page SEO fields, and the site-wide description comes from the tagline, a setting the assistant cannot change. It can change a page's title, which is the `<title>`. art:0213 moved to coming (#439, #387). | feat:assistant.edit-scope |
| Changeset history in the dashboard | The API lists changesets by status, but the dashboard loads only `proposed` ones. Applied changes show in page revisions with their author. `in-development`; art:0214 moved to coming. | feat:assistant.history, feat:site.revisions |
| Salon pack uses appointments | **Yes.** `packs/salon/pack.json` lists `appointments` and `leads`, seeds 3 stylists, 6 services (40 to 180 minutes), per-stylist hours and a booking page. | feat:fleet.packs, feat:booking.durations |
| Engineering pack's form fields | Only the standard lead form: name, mobile, message (titled «درخواست بازدید یا برآورد»). No location, plot size or deadline fields. The pack has no booking. art:0368 moved to coming. | feat:fleet.packs, feat:forms.custom-fields |
| Bulk catalogue price edits | **Not built.** Prices are edited one product at a time; `karb data import` runs only `<module>.import` commands and the shop has none. art:0450 moved to vision. | feat:shop.bulk-price-edit |
| On-prem booking during cutoffs | **Unverified.** `deploy.sh onprem` exists, but no install on a real mini PC is recorded, the production `leads` build has no booking, and SMS needs a reachable gateway. No drill combines them. art:0427 and art:0755 moved to vision. | feat:deploy.onprem, feat:deploy.onprem-cutoff-booking |
| ISO 3166-2 codes in `05-countries.csv` | All 21 Iranian-province rows match the current ISO 3166-2:IR scheme: Fars IR-07 (art:0601 to 0606), Tehran IR-23 (0607 to 0610), Isfahan IR-10 (0611 to 0613), Razavi Khorasan IR-09 (0614 to 0616), East Azarbaijan IR-03 (0617 to 0619), Khuzestan IR-06 (0620, 0621). **Checked from my own knowledge, without web access.** The "verify before merge" notes now say so. | (none) |

Two more findings that changed many rows:

- **Forms accept only Iranian mobiles** (`normalize_ir_mobile` is the only phone format stored) and **form labels are written in Persian in the templates**, so an `/en` or `/ar` page shows «نام» and «تلفن». Any article that promises lead capture or booking from foreign numbers or in Arabic or English is false today. 31 plan rows for the UAE, Qatar, Oman, Iraq, the UK, Canada, Türkiye, Brazil and foreign clients moved to vision.
- **The shop's catalogue blocks and product pages cannot be published in a second language yet** (release notes v0.18.10), so "an English or Arabic catalogue" is coming, not available (art:0090, 0130, 0675).

## 3. Open questions I could not settle from the repo

1. **Which build do customer sites run?** Production builds `--features leads` (no booking, no shop). Demo sites clearly run booking and shop. Before any T3 sale, confirm which feature set provisioning (#325) gives a paying customer's site.
2. **Is anything on karbaft.ir used by a real visitor besides the landing form?** I marked owner alerts, analytics, sign-in and the assistant `built`, not `production-proven`, for lack of repo evidence. The founder can promote rows he knows are live.
3. **Is the FAQ module wired to the FAQ block?** The block carries its own items; I did not find the FAQ records feeding it.
4. **Is arvan-box an ArvanCloud machine?** Its name and FD-38 suggest it, but the repo does not say. art:0952 (hosting on ArvanCloud) now names arvan-box and the dedicated server instead.
5. **Multi-branch booking:** the `location` record exists but the module calls itself "one clinic per site". Needs a decision and a test before art:0799 can move.
6. **Claim status for `unavailable` and `excluded` rows:** I used `vision` to keep the three-value scale. If the founder prefers, add a fourth value (`none`) so "never" is not read as "later".
7. **Many plan rows use `cap:page_builder` for portfolio and event pages** (15 available rows). Blocks cover those pages, so I left them available, but the capability should probably be `cap:site_seo`; `page_builder` in the matrix means a free-form builder, which is unavailable.
8. **Rows left as `coming` with no issue:** art:0070 relies on the tutoring pack #384; art:0922 (ERP suites) is coming without a specific feature. Others without a backing issue moved to vision.
9. **The "about 45 toman per message" figure** in art:0211 has no source in the repo.
10. **Seasonal hours:** availability rules carry validity dates the slot engine honours, so art:0426 (Ramadan and Muharram hours) moved to available. Confirm on a demo before publishing.

## 4. Plan rows changed

284 rows changed. 248 are every row whose notes contained "verify", "confirm" or "registry": their notes now start with `checked 2026-12-18: <feat ids>`. Checks of outside facts (law, competitors, operator rules) were kept and reworded as "re-check … at writing time", and texts such as "not legal advice" were kept. 36 more rows came from the scan of `available` rows and gained the same stamp. 115 claim statuses changed: 44 coming → vision, 38 available → vision, 22 available → coming, 11 coming → available. The 169 rows that only got the stamp keep their claim status and are not listed below.

| id | Title | Old → new | Reason |
|---|---|---|---|
| art:0009 | A multi-dentist clinic: a page and a schedule for each dentist | coming → available | per-dentist weekly hours and closures are built and seeded in the dental and salon packs (feat:booking.per-provider-schedule tested; feat:booking.providers tested; feat:site.pages production-proven) |
| art:0044 | A multi-lawyer firm: lawyer profiles and routing inquiries | coming → vision | lawyer profiles are a team block; routing an inquiry to one lawyer is not built (feat:leads.assign proposed; feat:site.blocks production-proven) |
| art:0057 | An engineering quote request form that collects enough information | available → coming | the lead form has fixed fields (#450) (feat:forms.custom-fields designed) |
| art:0078 | Catering: a quote request form that captures the event details | available → coming | the lead form has fixed fields (#450) (feat:forms.custom-fields designed) |
| art:0089 | Mobile shops and Torob: keeping your product feed up to date | coming → vision | Torob feed not built and not planned (feat:provider.torob proposed) |
| art:0090 | Selling Isfahan handicrafts to foreign visitors with an English site | available → coming | pages translate, but the shop's catalogue blocks and product pages cannot be published in a second language yet (language layer design) (feat:lang.pages built; feat:shop.catalogue tested) |
| art:0093 | Pottery workshops: classes and sales on one site | available → coming | group classes with seats are not built (#384) (feat:booking.class-capacity proposed) |
| art:0109 | Moving companies: a removal quote form with the details you need | available → coming | the lead form has fixed fields (#450) (feat:forms.custom-fields designed) |
| art:0119 | Charities: a transparent donation page and reports to donors | coming → vision | donation payments are not built or planned (feat:payments.link proposed) |
| art:0122 | A dental clinic in Dubai: one bilingual Arabic and English site | available → vision | forms and booking refuse non-Iranian numbers and show Persian labels (feat:forms.intl-phone unavailable; feat:lang.form-labels unavailable) |
| art:0123 | An Iranian-owned trading company in Dubai: Persian, Arabic and English site | available → vision | forms and booking refuse non-Iranian numbers and show Persian labels (feat:forms.intl-phone unavailable; feat:lang.form-labels unavailable) |
| art:0125 | Business setup consultants in Dubai: capturing and following free-zone inquiries | available → vision | forms and booking refuse non-Iranian numbers and show Persian labels (feat:forms.intl-phone unavailable; feat:lang.form-labels unavailable) |
| art:0126 | Tutoring centres in Doha: handling parent inquiries in Arabic and English | available → vision | forms and booking refuse non-Iranian numbers and show Persian labels (feat:forms.intl-phone unavailable; feat:lang.form-labels unavailable) |
| art:0127 | Restaurant menus in Saudi Arabia: calorie display and disclosure rules | available → vision | no free-form page builder (cap page_builder); Saudi market not available; foreign lane rules apply (ADR 0029) (feat:site.composer built; feat:lang.pages built) |
| art:0130 | A Persian grocery in Toronto: an online catalogue for the community | available → coming | pages translate, but the shop's catalogue blocks and product pages cannot be published in a second language yet (language layer design) (feat:lang.pages built; feat:shop.catalogue tested) |
| art:0131 | An Iranian restaurant in London: an English and Persian menu that explains the food | available → vision | forms and booking refuse non-Iranian numbers and show Persian labels (feat:forms.intl-phone unavailable; feat:lang.form-labels unavailable) |
| art:0135 | Istanbul agents with Iranian buyers: listings in Persian, Turkish and English | available → vision | Turkish pages and numbers are not supported (feat:lang.other unavailable; feat:forms.intl-phone unavailable) |
| art:0136 | Mashhad pilgrimage tours for Iraqi visitors: an Arabic site and requests | available → vision | requests from foreign numbers are refused (feat:forms.intl-phone unavailable) |
| art:0142 | Solar installers: a quote form that captures roof and power use details | available → coming | the lead form has fixed fields (name, mobile, message): roof and power-use fields need #450; no savings promises (feat:forms.custom-fields designed) |
| art:0144 | Translation agencies: a multilingual site and per-word quote requests | available → coming | multilingual pages are built; per-word quotes need a file upload (#450) (feat:forms.file-upload designed; feat:forms.custom-fields designed; feat:lang.pages built) |
| art:0147 | Vet clinics in the UAE: an Arabic and English site for pet owners | available → vision | forms and booking refuse non-Iranian numbers and show Persian labels (feat:forms.intl-phone unavailable; feat:lang.form-labels unavailable) |
| art:0149 | Medical tourism facilitators: patient inquiry forms and follow-up to travel day | available → vision | requests from foreign numbers are refused (feat:forms.intl-phone unavailable) |
| art:0150 | Hair transplant clinics in Türkiye: following up inquiries without pressure selling | available → vision | Turkish pages and numbers are not supported (feat:lang.other unavailable; feat:forms.intl-phone unavailable) |
| art:0154 | Carpet and kilim exporters: handling sample requests and wholesale buyer inquiries | available → vision | requests from foreign numbers are refused (feat:forms.intl-phone unavailable) |
| art:0158 | Iranian pistachio and dried fruit trade in Dubai: a catalogue for regional buyers | available → vision | forms and booking refuse non-Iranian numbers and show Persian labels (feat:forms.intl-phone unavailable; feat:lang.form-labels unavailable) |
| art:0164 | Wedding planners in the UAE: an Arabic and English site with a budget form | available → vision | forms and booking refuse non-Iranian numbers and show Persian labels (feat:forms.intl-phone unavailable; feat:lang.form-labels unavailable) |
| art:0166 | Home bakers in the UAE: home business licences and an order site | available → vision | UAE numbers are refused by the order form; market availability not established; foreign lane rules apply (ADR 0029) (feat:forms.intl-phone unavailable; feat:lang.form-labels unavailable) |
| art:0167 | Teaching Persian to diaspora children: a teacher site and online class booking | available → vision | requests from foreign numbers are refused (feat:forms.intl-phone unavailable) |
| art:0176 | Freight forwarders between Iran, the UAE and China: shipping quote forms and follow-up | available → vision | forms and booking refuse non-Iranian numbers and show Persian labels (feat:forms.intl-phone unavailable; feat:lang.form-labels unavailable) |
| art:0180 | Cleaning companies in the UAE: a request form with size and service type | available → vision | forms and booking refuse non-Iranian numbers and show Persian labels (feat:forms.intl-phone unavailable; feat:lang.form-labels unavailable) |
| art:0181 | Iranian handymen in Canada: a bilingual site for local and Iranian clients | available → vision | forms and booking refuse non-Iranian numbers and show Persian labels (feat:forms.intl-phone unavailable; feat:lang.form-labels unavailable) |
| art:0182 | Interior designers: before-and-after portfolios and a project brief form | available → coming | a project brief form needs custom fields (#450) (feat:forms.custom-fields designed; feat:site.blocks production-proven) |
| art:0190 | Yoga and meditation studios: class timetables and spot booking | available → coming | class seats per slot are not built (tutoring and class booking pack #384) (feat:booking.class-capacity proposed) |
| art:0191 | Spas in Oman: an Arabic and English site with separate ladies' and men's sections | available → vision | forms and booking refuse non-Iranian numbers and show Persian labels (feat:forms.intl-phone unavailable; feat:lang.form-labels unavailable) |
| art:0195 | Surveying firms in Iraq: presenting equipment and projects in Arabic | available → vision | forms and booking refuse non-Iranian numbers and show Persian labels (feat:forms.intl-phone unavailable; feat:lang.form-labels unavailable) |
| art:0199 | Nurseries in the UAE: parent tours and registration for the school year | available → vision | forms and booking refuse non-Iranian numbers and show Persian labels (feat:forms.intl-phone unavailable; feat:lang.form-labels unavailable) |
| art:0200 | Accelerators and innovation centres: team applications and review tracking | available → coming | the lead form has fixed fields (#450) (feat:forms.custom-fields designed) |
| art:0213 | Improving a page's Persian SEO title and description with the dashboard assistant | available → coming | the assistant can change a page title but there is no per-page description field (#439, #387) (feat:assistant.edit-scope built; feat:seo.per-page-meta planned) |
| art:0214 | The approval trail: seeing what the assistant changed and who approved it | available → coming | the dashboard lists only proposed changesets; page revisions show who applied a change (feat:assistant.history in-development; feat:site.revisions built) |
| art:0241 | Why AI and SMS are paid from a prepaid wallet, not a fixed fee | available → coming | AI is charged to the wallet; SMS is not yet (#343) (feat:wallet.ai-metering built; feat:wallet.sms-metering planned) |
| art:0368 | Qualifying a surveying inquiry: location, plot size and deadline before the quote | available → coming | the engineering pack's form has only name, mobile and message (#450) (feat:forms.custom-fields designed; feat:fleet.packs tested) |
| art:0372 | Capturing bilingual leads for a Dubai business site | available → vision | UAE numbers are refused and form labels stay Persian (feat:forms.intl-phone unavailable; feat:lang.form-labels unavailable; feat:lang.pages built) |
| art:0398 | Purchase invoices and Moadian: what the buyer needs to check | coming → vision | Moadian integration is an open question (#330), not planned work (feat:tax.moadian unavailable) |
| art:0409 | Monthly payroll and insurance list submission: a repeatable routine | coming → vision | feat:hr.payroll is unavailable |
| art:0426 | Changing clinic hours for Ramadan and Muharram without losing bookings | coming → available | seasonal hours are date-limited rules and closures typed by hand; existing bookings are not moved (feat:booking.closures built; feat:booking.per-provider-schedule tested) |
| art:0427 | Keeping online booking working during internet cutoffs with an on-premises server | available → vision | on-prem install is built but booking during a cutoff was never drilled (feat:deploy.onprem-cutoff-booking proposed; feat:deploy.onprem built) |
| art:0429 | Knowing your site is down before customers tell you | coming → vision | no downtime alert for owners is built or planned (feat:alerts.site-down proposed) |
| art:0447 | Moving from WordPress: import, check redirects, publish | coming → vision | WXR import is research only (#314) (feat:ops.wordpress-import proposed; feat:site.redirects designed) |
| art:0450 | Updating prices across your catalogue when the dollar jumps | coming → vision | prices are edited one product at a time (feat:shop.bulk-price-edit proposed) |
| art:0466 | Using the knowledge library to onboard a new receptionist | available → vision | knowledge sources are dashboard-only and every dashboard user is admin: no receptionist access level (feat:knowledge.sources built; feat:auth.staff-roles proposed) |
| art:0479 | Reading the Persian search queries that bring visitors | available → vision | Karbaft shows referring sites, not search queries (feat:analytics.search-queries proposed) |
| art:0488 | Sending booking alerts to the receptionist instead of the doctor | coming → vision | one owner target per site (feat:alerts.routing proposed) |
| art:0492 | Promotional SMS versus service SMS: the difference that matters | coming → vision | feat:sms.campaigns is proposed |
| art:0495 | Consent for marketing messages to customers in the UAE | coming → vision | feat:sms.campaigns is proposed |
| art:0518 | Structured data for a local business: address, hours and phone in results | available → coming | feat:seo.jsonld-business; feat:seo.jsonld-product (only product JSON-LD is emitted; LocalBusiness is #439) |
| art:0524 | Monthly reports by Jalali month | coming → vision | feat:analytics.reports (one Jalali month can be picked as a range; no month-by-month report and no issue tracks one) |
| art:0531 | Which fields to ask for in a consultation request form | available → coming | the lead form has fixed fields (#450) (feat:forms.custom-fields designed) |
| art:0541 | Who should see customer records: staff access in a CRM | available → vision | feat:auth.staff-roles; feat:ops.data-browser (personal fields are masked, but there are no staff roles) |
| art:0563 | Bulk SMS campaigns: the rules and common mistakes | coming → vision | feat:sms.campaigns; feat:crm.outreach (CRM outreach is one-to-one, not campaigns); no legal advice on advertising SMS rules |
| art:0564 | A prepaid wallet: paying for AI and SMS by use | available → coming | AI is charged to the wallet; SMS is not yet (#343) (feat:wallet.ai-metering built; feat:wallet.sms-metering planned) |
| art:0565 | Topping up before the balance runs out: avoiding stopped reminders | available → coming | feat:wallet.sms-metering; feat:wallet.low-balance-alert; feat:wallet.topup (reminders do not use the wallet today; no low-balance warning) |
| art:0580 | Roles for receptionist, manager and owner | available → vision | feat:auth.staff-roles; feat:auth.permissions (only the admin role exists) |
| art:0587 | The Moadian e-invoicing system: who it affects and what it asks of a small business | coming → vision | feat:tax.moadian is unavailable |
| art:0650 | French on business websites in Quebec as a topic | available → vision | French pages are not supported (fa, ar, en only) (feat:lang.other unavailable) |
| art:0652 | UK GDPR and the contact form: collecting only what you need | available → vision | UK numbers are refused and form labels are Persian (feat:forms.intl-phone unavailable; feat:lang.form-labels unavailable) |
| art:0662 | Data protection in the UAE as a website topic | available → vision | UAE numbers are refused and form labels are Persian (feat:forms.intl-phone unavailable; feat:lang.form-labels unavailable) |
| art:0675 | Iraqi traders buying from Iran: an Arabic catalogue they can use | available → coming | pages translate, but the shop's catalogue blocks and product pages cannot be published in a second language yet (language layer design) (feat:lang.pages built; feat:shop.catalogue tested) |
| art:0680 | Türkiye's data protection law (KVKK) as a website topic | available → vision | Turkish pages and numbers are not supported (feat:forms.intl-phone unavailable; feat:lang.other unavailable) |
| art:0699 | Brazil: LGPD as a website topic | available → vision | Portuguese pages and Brazilian numbers are not supported (feat:forms.intl-phone unavailable; feat:lang.other unavailable) |
| art:0714 | An internal knowledge base so know-how doesn't live in one head | coming → available | knowledge sources are dashboard-only (not public); every dashboard user is admin, no per-staff access (feat:knowledge.sources built; feat:auth.staff-roles proposed) |
| art:0723 | Launching an online store with a payment gateway: a pre-launch checklist | coming → vision | feat:shop.checkout is unavailable |
| art:0724 | Do you need an e-trust seal (Enamad) for a shop site? | coming → available | the footer shows an eNamad seal the shop obtained; no checkout (FD-42) (feat:site.enamad-seal built) |
| art:0727 | An RFQ form for workshops and manufacturers: which fields you need | available → coming | the lead form has fixed fields (#450) (feat:forms.custom-fields designed) |
| art:0750 | A progressive web app or a native app for a small business | coming → vision | no PWA; the owner app is planned (#342) (feat:dashboard.pwa proposed; feat:dashboard.app planned) |
| art:0755 | Business software that keeps working during internet cutoffs | available → vision | on-prem is built but working through a cutoff was never drilled (feat:deploy.onprem-cutoff-booking proposed) |
| art:0770 | A website for a Dubai business run by a Persian-speaking owner | available → vision | forms and booking refuse non-Iranian numbers and show Persian labels (feat:forms.intl-phone unavailable; feat:lang.form-labels unavailable) |
| art:0783 | An independent consultant with foreign clients: an English site and meeting requests | available → vision | requests from foreign numbers are refused (feat:forms.intl-phone unavailable) |
| art:0790 | Roles and permissions in a twenty-person company | coming → vision | feat:auth.staff-roles is proposed |
| art:0794 | Several branches: one shared CRM or a separate book per branch | coming → vision | feat:crm.branches is proposed |
| art:0805 | Online donations for a charity: gateway, receipts and trust | coming → vision | feat:payments.link is proposed |
| art:0831 | Promotional SMS and consent: opt-in and unsubscribe | coming → vision | feat:sms.campaigns is proposed |
| art:0833 | Getting the finance desk ready for e-invoicing | coming → vision | feat:tax.moadian is unavailable |
| art:0836 | Onboarding new staff with an internal knowledge base | coming → vision | no staff access level (feat:knowledge.sources built; feat:auth.staff-roles proposed) |
| art:0846 | The one-person IT desk: backups, updates and site security | coming → available | Karbaft runs backups, off-site copies and upgrades; the owner does not (feat:ops.backup production-proven; feat:ops.offsite-backup built; feat:ops.restore tested; feat:ops.deploy production-proven) |
| art:0862 | Repairs and home services: scheduled visits or urgent calls | coming → vision | no travel time, service area or visit address handling (feat:booking.online tested; feat:booking.location-mode built) |
| art:0885 | Pay-per-use: SMS, AI and other variable services | available → coming | AI is charged to the wallet; SMS is not yet (#343) (feat:wallet.ai-metering built; feat:wallet.sms-metering planned) |
| art:0896 | Crowdfunding and patronage for artists and creators | coming → vision | feat:payments.link is proposed |
| art:0911 | Shopify, WooCommerce or Karbaft: which for which kind of seller | coming → vision | feat:shop.checkout is unavailable |
| art:0912 | WooCommerce for a small Iranian shop: what you end up maintaining yourself | coming → vision | feat:shop.checkout is unavailable; feat:shop.catalogue is tested |
| art:0913 | Shopify for a Dubai shop, or a local platform | coming → vision | feat:shop.checkout is unavailable |
| art:0914 | Shopfa, Sazito or Karbaft for an online shop | coming → vision | feat:shop.checkout is unavailable |
| art:0915 | Mixin or Vitrin for Instagram sellers, and where Karbaft fits | coming → vision | feat:shop.checkout is unavailable; feat:shop.request-form is tested |
| art:0925 | n8n, Zapier or automation built into the platform | coming → vision | feat:engine.workflow is unavailable; feat:leads.auto-reply is proposed |
| art:0928 | Calendly for a consultant with foreign clients, or a booking page on your own domain | available → vision | foreign clients' numbers are refused and times show in the consultant's zone only (feat:booking.timezone built; feat:forms.intl-phone unavailable) |
| art:0931 | Salla, Zid or Karbaft for a business in Saudi Arabia | coming → vision | feat:shop.checkout is unavailable |
| art:0932 | Arabic store builders for a Persian-speaking trader in Dubai | coming → vision | feat:shop.checkout is unavailable |
| art:0933 | ikas or Karbaft for a small business in Türkiye | coming → vision | feat:shop.checkout is unavailable |
| art:0945 | An Android phone as an SMS gateway: when it makes sense and when it does not | coming → available | feat:provider.smsgate (built, daily cap, reliability limits in #356); re-check operator rules on sending from a SIM |
| art:0947 | A Bale bot for your business: answers, bookings and follow-up | coming → vision | the Bale bot serves the owner only; no visitor answers (FD-47) (feat:assistant.visitor unavailable; feat:bale.owner-chat built) |
| art:0951 | Personal data and AI: removing sensitive details before a model call | coming → available | feat:privacy.ai-redaction; no legal advice |
| art:0953 | A CDN for an Iranian site: when you need one | coming → vision | feat:provider.cdn (not built or planned) |
| art:0954 | Object storage for images and large files | coming → available | feat:provider.s3; feat:media.uploads |
| art:0955 | An S3-compatible adapter: changing storage providers without lock-in | coming → available | feat:provider.s3; feat:provider.local-disk |
| art:0956 | Moadian e-invoicing in Karbaft: what is coming | coming → vision | feat:tax.moadian is unavailable |
| art:0957 | Signing keys and the tax memory ID: getting ready before connecting | coming → vision | feat:tax.moadian is unavailable |
| art:0958 | Neshan and maps: getting found on the map and guiding customers in | coming → vision | feat:provider.neshan is proposed |
| art:0959 | A map on your contact page: Neshan, Balad or a foreign map | coming → vision | feat:provider.neshan (no map block); re-check map provider terms |
| art:0960 | Torob: listing your shop's products in price comparison | coming → vision | feat:provider.torob is proposed |
| art:0961 | Divar through the official API only, never bots or scraping | coming → vision | feat:provider.divar is proposed |
| art:0962 | Importing from WordPress with a WXR file: posts, pages and images | coming → vision | feat:ops.wordpress-import (research only, #314) |
| art:0963 | Backups of your site and data: what, where and how often | coming → available | feat:ops.backup; feat:ops.offsite-backup (run by Karbaft, not from the dashboard) |
| art:0964 | Restoring after a failure: test your backup before you need it | coming → available | feat:ops.restore (operator procedure, tested in the H0 drills) |
| art:0967 | Syncing the local and cloud copies once the internet returns | coming → vision | feat:deploy.sync (not built or planned) |
| art:0998 | Forms and SMS messages in the customer's language | coming → vision | feat:lang.messages; feat:lang.form-labels (form labels and SMS stay Persian) |
| art:0999 | Names, addresses and phone numbers in multilingual forms | available → vision | feat:forms.intl-phone; feat:lang.form-labels (only +98 mobiles are accepted; +971 is refused; labels are Persian) |
