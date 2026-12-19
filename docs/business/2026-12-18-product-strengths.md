# Product strengths and competitive differentiation (2026-12-18)

**Question.** The founder says Karbaft can already serve many industries, is more mature than a dental website product, and has some capabilities beyond the market standard. This note checks that claim against code and competitors. It is research only and authorises no change.

**Basis.** Code at `origin/dev` `356b01c` (`/Users/macbookair/karbaft/dev-latest`); `data/business/features.csv` (243 rows); `data/platform/modules.csv`, `compositions.csv`; foundation audits A and B; `packs/*`; `docs/metrics.md`; `data/business/intelligence/competitor-features.csv` (12 competitors × 9 features, plus 6 rows added today: Payamgostar, Bitrix24 and Odoo on-prem, Odoo CRM, checkout and SMS).

**Verdict.** The claim mostly holds, with two qualifications.
- **True:** the product is much more than a dental website. It has 8 packs, 9 modules, booking with shared resources, a CRM, a shop catalogue, multilingual pages, a wallet and governed AI. Several foundations are rare among small-business builders, Iranian or global: the hash-chained audit log, approve-before-apply AI, one process per business, cookieless analytics with no foreign scripts, and cloud and on-prem from the same binary.
- **Qualification 1:** most of this is **built, not proven**. Only 15 of 243 features are production-proven, and all 15 are website or ops features on karbaft.ir. Booking and the shop are **not in the production binary**. Production builds `FEATURES=leads` (`deploy/deploy.sh:27`), and only the demo host runs `leads.appointments.shop`. No paying customer has run any module.
- **Qualification 2:** the strongest technical differences (audit, governance, durable agent runs) are invisible to a dentist. The ones a buyer feels (SMS reminders, payment) are blocked by operations, not by code: the Kavenegar line is inactive (#319), Zibal is sandbox only, and smsgate is one phone with a cap of 20 a day (#356).

## 1. Differentiators: class and evidence

Classes: **VD** verified differentiator (built and tested; competitors lack it or charge extra, with evidence). **VD\*** built and tested, but competitor absence is inferred from what their pages do not mention, not proven. **P** parity. **CNV** claimed, not verified. **GAP** competitors have it and Karbaft does not.

| # | Candidate | Class | Code / test evidence | Competitor comparison | Caveat |
|---|---|---|---|---|---|
| 1 | One binary + one SQLite per business; small footprint | **VD\*** (architecture), **CNV** for "17 MB" | ADR 0020; `docs/metrics.md` | Iranian builders are multi-tenant SaaS (Portal and Webzi pages describe shared cloud); not comparable per site | **The "~17 MB" figure is stale.** It was measured 2026-12-07 on a leads-less build. Current production v0.14.x shows **~32 MB RSS** (cgroup ~10 MB current, ~30 MB peak); the binary is 43.7 MB. Say "tens of MB per business", not 17. |
| 2 | Cloud and on-prem mini PC from one build | **CNV** (on-prem) / **P** vs CRM vendors | `feat:deploy.cloud` production-proven; `feat:deploy.onprem` built; `provider.local-disk` built | **No longer unique as a category.** Payamgostar ships an on-prem edition («استقرار نرم‌افزار بر روی سرور شخصی کارفرما», `cf:payamgostar-onprem`); Bitrix24 On-Premise from US$3,590/yr; Odoo self-host on the Custom plan. No Iranian *website/booking* builder found offering on-prem (VD\* in that segment). | No recorded install on a real mini PC, and no UPS guidance or cloud sync (`features.csv` limits). |
| 3 | Keeps working through international internet cutoffs | **CNV** | Design only: VISION.md:28, platform-design spec §206; ADR 0029 | Iranian SaaS on domestic data centres (Webzi, Arvan-hosted) would also survive an international cutoff | Never drilled. The AI path is AvalAI (a domestic gateway to foreign models, so likely down in a cutoff); the local model is in development with no tested server (`feat:provider.local-model`). Booking on on-prem during a cutoff is untested. |
| 4 | Persian-first: ZWNJ, Jalali, RTL, Persian search, yeh/kaf | **P** in Iran, **VD** vs global tools | `text.*`, `editor.jalali-datetime`; Persian-aware search key; vendored Vazirmatn | Every Iranian competitor is Persian and Jalali by default; Wix, Shopify and HubSpot are weak on Jalali | Advantage abroad (Persian diaspora, foreign lane), not at home. No automatic ZWNJ fixing. |
| 5 | No foreign runtime dependencies (vendored fonts, no foreign CDN or analytics) | **VD\*** | grep of `themes/` and `web/`: the only external URLs are the eNamad seal and an author link; no Google Fonts, CDN or GA | Not checked per competitor; many Iranian builders embed third-party scripts | Holds for public pages. Kavenegar, Zibal, Bale and Arvan are domestic, but AvalAI's upstream is foreign. |
| 6 | Self-hosted, cookie-free analytics | **VD\*** | `crates/server/src/bazdid/*` (daily-salted HMAC key, no cookie, DNT/GPC respected, server-side count works without JS); `tests/bazdid.rs`, `analytics.rs` | Umami Cloud sells this as a separate product (`cpt:umami`); Wix and Shopify ship their own analytics | Returning visitors are not recognised (by design); bots partly filtered. |
| 7 | Hash-chained, append-only audit log; every change through Commands + Policy | **VD** (engineering), invisible to buyers | `eventlog.rs`; `kernel_invariants.rs`; `h0_safety.rs`; audit A §1 | None of the 12 matrix competitors advertises a tamper-evident log on SMB plans | No owner-facing audit screen; booking status bypass (audit A §4.1); hashed actor strings are a one-way door. |
| 8 | AI changes are proposals a human approves (changesets, private preview) | **VD** | `core/src/changeset.rs` (atomic approval); `tests/changesets_api.rs`; `feat:assistant.changesets` | Portal, Wix, Shopify and HubSpot list AI tools; none found advertising approve-before-publish. Absence is not cited. | The assistant cannot edit posts, settings or menus (#387); there is no history screen yet. |
| 9 | Engine: durable runs, budgets, approvals | **built, idle** (not sellable) | `crates/engine`; `phase_a_exit.rs` crash-resume | Relevance AI and Lindy sell agent platforms | Nothing in production creates a run; owner is `Actor::system()` (audit B §3). Some config caps are accepted but not enforced. |
| 10 | Prepaid wallet with holds, an append-only ledger and engine caps | **VD\*** | `wallet.rs`, `tests/wallet_api.rs`, `wallet_topup.rs` | Competitors sell fixed plans plus SMS packs (Reservkade, Sazito) | Free mode until the first top-up means no limit (audit B §4); Zibal is sandbox only; SMS is not metered (#343). |
| 11 | Booking: providers, per-provider hours, **shared resources with capacity**, SMS confirmation, reminder, cancel link, staff reschedule, approval | **P** on core booking; **VD\*** on resources plus one platform | `crates/modules/appointments`; `tests/booking_flow.rs`, `booking_common`; `feat:booking.*` tested | Reservkade: booking, SMS, FA/EN/AR booking page and deposits (`cf:reservkade-*`); Webzi per-employee calendar; Calendly | **GAP:** no payment or deposit (Reservkade has it); no online reschedule by the visitor; one day-before reminder only; Persian SMS only. **Not in the production build.** |
| 12 | CRM with an outreach approval queue, do-not-contact, quiet hours, daily cap and recontact window | **VD** for governed outreach; **P/GAP** as a CRM | `crm/src/outreach.rs:170-215, 366`; `feat:crm.*` | Didar, Payamgostar, HubSpot, Zoho and Odoo are fuller CRMs | A B2B prospecting model built for Karbaft's own sales; not a customer CRM for a clinic. Safety exists only in CRM, not in the kernel outbox. |
| 13 | Shop catalogue with a request form and product JSON-LD | **P/GAP** | `crates/modules/shop`; `feat:shop.*` tested | Every store builder (Portal, Webzi, Sazito, Shopify, Salla, Odoo) has **checkout** (`cf:*-checkout` present) | No cart, payment or stock (FD-42 deliberate). Fine for request-to-buy trades; not a store. |
| 14 | Knowledge library (FTS), FAQ module | **P** | `crates/modules/knowledge`, `faq` | Common in helpdesk and CMS tools | The public library is designed only (#443); retrieval is not wired to the assistant (audit B §3). |
| 15 | Licences catalogue (rah-andaz) | **niche asset** | `crates/modules/licenses` | No comparable product found | A public reference catalogue, not a tool for a business's own licences. |
| 16 | CAD (`crates/modules/cad`) | **existing, disconnected** | 18-line app-mount module; the editor app is built **outside the repo** (ADR 0027); off by default and in production | Not comparable | Do not sell. |
| 17 | Eight industry packs + one-click demo provisioning through the host agent | **VD** (speed to demo) | `packs/*`; `feat:fleet.demo`, `fleet.packs` tested; `tests/fleet_jobs.rs`; `demo_packs.rs` | Builders offer templates; seeded industry data plus modules switched on together is less common | Operator only (self-serve is #195). Packs seed content; they are not industry software. |
| 18 | Data export and ownership | **CNV** as "full export" | `daftar/browse.rs:580` export of one table as CSV (audited, masked); `end_user.rs:395` visitor export of their own data | — | Not a full-site export (#323); files are not included; no owner backup download (#335). Claim "your data, in one SQLite file you can hold", not "one-click export". |
| 19 | Multilingual fa/ar/en pages with hreflang; posts in a second language | **P** | `feat:lang.*`; `tests/language_public.rs`; #484 | Webzi and Reservkade list multilingual; Shopify and Wix do too | Forms, SMS and the dashboard are Persian only; there are only 3 languages; search-engine behaviour is unverified. |
| 20 | Owner checklist and in-product lessons | **P** | `feat:onboarding.*` | Common | Persian only. |
| 21 | Phone-code sign-in | **P** | `phone_codes.rs`; `tests/phone_signin_api.rs` | Portal has SMS OTP sign-in (`cf:portal-sms`) | Iranian mobiles only. |
| 22 | SMS and AI provider failover, including the own-SIM gateway | **VD\*** | `capability/contract.rs`; `providers/*/tests/contract.rs`; `feat:provider.*-failover` | Competitors sell SMS packs on one provider | Primary line inactive (#319); smsgate is one phone, 20/day. The failover is real; the supply is not. |
| 23 | Other notable: transactional outbox; deploy by tag with smoke test and auto-rollback; encrypted off-site backup; tested restore; EXIF stripping; PII redaction before AI | **VD\*** (trust story) | `outbox.rs`; `deploy/karb-ctl`; `feat:ops.*` production-proven | Rarely stated by SMB builders | Off-site copy goes to a private Bale group; restore is an operator procedure. |

**Gaps against the market (GAP), all cited in the matrix:** online payment and checkout; booking deposits; custom form fields; per-page SEO fields (#439); visitor self-reschedule; a staff-roles screen; a public API with keys (Sazito, Didar, Shopify and Calendly have one); bulk SMS campaigns (Sazito, Reservkade); free domain bundling (Webzi, Sazito).

## 2. Industries servable today

The test for **ready now**: the pack plus the modules are tested and run on the demo binary, and nothing needs code. The gating condition for every row is the same: it runs on a `leads.appointments.shop` build (as on the demo host), and SMS has a working line.

| Industry | Pack | Modules | Class | Why |
|---|---|---|---|---|
| Dental / medical clinic (administrative) | dental | appointments, leads, faq | **Ready now** (configuration) | Booking flow tested; 29 seed rows. SMS supply blocks reminders at scale. Fix the booking status bypass before a real log fills. Clinical records are excluded. |
| Beauty salon | salon | appointments, leads | **Ready now** | Same engine; providers and resources fit chairs. SMS wording is clinic-worded (#385). |
| Law office / counselling | law-office | appointments, leads | **Ready now** for intake and appointments | Matters and deadlines need development (`mod:legal-matters`). |
| Restaurant / café (table reservation + menu) | restaurant | appointments (tables as resources), shop (menu), leads | **Needs configuration** | Works as reservation plus catalogue. No ordering or payment. Reminder wording is clinic-worded. |
| Mobile shop / handicrafts (catalogue + request to buy) | mobile-shop, handicrafts | shop, leads | **Needs configuration** | Request-form commerce only (FD-42). Not competitive with checkout stores. Handicrafts export needs shipping and payment, so development. |
| Professional / engineering office (brochure + leads) | professional, engineering | leads (+faq) | **Ready now** as a website | The engineering pack's lead form has no project fields; CAD, GIS and quotes need development. |
| Brochure site for any trade; multilingual site (fa/ar/en) | any | site, leads | **Ready now** | Production-proven on karbaft.ir. Forms keep Persian labels on /en and /ar. |
| Tutoring, fitness, events (classes with seats) | — | — | **Needs development** | `mod:appointments.classes` proposed (#384). |
| Retail with checkout, accounting, POS, invoices (Moadian) | — | — | **Needs development** | shop.orders, invoices and books are designed; Moadian is vision. |

So **six to seven verticals are servable now as "website + booking or catalogue + leads"**. None is servable as vertical *software* (records beyond booking). This supports "multi-industry business website with booking", not "business OS" yet.

## 3. Positioning implications

**Lead with, in sales (true, demonstrable, felt by the buyer):**
1. A working demo of *your* business in minutes, with booking on your site and in your own name (packs plus fleet demo).
2. Your data stays in Iran and in your hands: domestic providers, no foreign scripts, cookieless analytics, a daily off-site encrypted backup, and an option to run on your own machine.
3. Nothing changes without your approval: the AI proposes and you approve; every change is recorded and tamper-evident.
4. One platform for site, booking, leads and catalogue, with fa/ar/en public pages.

**Do not claim (yet):**
- "17 MB per site". Use "tens of MB" or "runs on a mini PC".
- "Works through internet cutoffs". Say "designed to"; it has not been drilled, and AI will not work.
- "Full data export". Today it is per-table CSV plus a visitor's own data.
- "Online payment", "store", "accounting", "CRM for your patients", "autonomous agents", "multilingual SMS or dashboard".
- "Only on-prem option in Iran". Payamgostar has one (CRM segment).
- CAD, the engine, and anything sellable from the wallet (FD-47: nothing on sale yet).

## 4. Gaps against the market that matter most (for the first loop)

1. **Reliable SMS supply** (#319 Kavenegar line, #356 smsgate). Every booking competitor sells SMS (`cf:reservkade-sms`, `cf:sazito-sms`); Karbaft's booking value depends on it.
2. **Payment**: Zibal is sandbox only; booking deposits are refused; there is no checkout. Reservkade sells deposits.
3. **Booking in a released build**: appointments is not in the production feature set. Customer sites need a release built with `leads.appointments` and a decision on which build customers get.
4. **Visitor self-reschedule and a configurable reminder** (Reservkade, Calendly).
5. **Per-page SEO and FAQ schema** (#439), since SEO is part of the pitch.
6. **Staff roles** (a receptionist is not the owner).

## 5. Risks to the claims

- **Cutoff resilience never drilled.** On-prem booking during a cutoff is untested; the AI path depends on foreign models through AvalAI; the local model has no tested setup.
- **On-prem never installed** on a real mini PC. Power, UPS, updates and backup routing off-site during a cutoff are all unknown.
- **Booking not production-proven**: tested in CI and on demos only; status bypass (audit A §4.1); duplicate SMS on provider timeout (no idempotency key, audit B §4).
- **Free-mode wallet**: an assistant switched on for a customer could spend Karbaft's AI credit with no cap.
- **Unenforced config caps** (`max_sends_per_channel_day`, and others) look like limits but are not.
- **One-way doors** (hashed actor strings, bare entity names) lock in with the first customer's log.
- **The RAM figure in `docs/metrics.md`** is cited in sales material as 17 MB. Current production is about double that.
- **Competitor absences** marked VD\* rest on what vendor pages leave out, not on a product test. Confirm before using them in public comparisons.

## Existing but unreleased / disconnected (summary)

- **Unreleased** (built and tested, not in the production build or not switched on): appointments, shop, CAD (off by default), fleet demo (operator only), Kavenegar (line inactive), Zibal (sandbox), plans catalogue (FD-47).
- **Disconnected** (built, nothing calls it): the engine (no production run, no owner principal); knowledge retrieval (not used by the assistant); engine approvals (no dashboard screen; hypothesis); skills config (not enforced); the event Bus (one consumer); the module manifest kernel range (never checked); three separate approval stores.
