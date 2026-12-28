# Primitives catalog

> **Corrected on 2026-12-27:** rows 11, 13, 16 and 17.
>
> Statuses checked against the code on 2026-12-25 (rows 3, 5, 7, 9, 10, 12, 14, 18 and the adapters); the others were last refreshed on 2026-12-07 against the Architecture Baseline v1.0 (`docs/architecture/ARCHITECTURE_BASELINE.md`), which governs build order. The row-based order below is historical (superseded by the platform spec).

A **primitive** is a capability almost every app needs, built once and reused: commands, identity, content, media, messages and so on. This file lists the primitives we expect to need, what state each is in, and which real consumers prove it. The kernel's admission ledger is [`KERNEL.md`](../KERNEL.md). This catalog is the map, and the ledger is the record.

The risk isn't choosing the wrong primitives: the set most apps need is well known. The risk is making them **too general too early**. Every rule below guards against that.

## Rules

1. **Two to enter, three to freeze.** A primitive enters the kernel at its **second** real consumer, with status `proposed`: it is shared code, but its interface may still change. It becomes `admitted` (frozen) only when a **third** consumer uses it without changing the interface. With one consumer, it stays inside that module as a `candidate`.
2. **Review date.** A `proposed` primitive carries a review date 60 days after it entered. If no third consumer has appeared by then, decide again whether it belongs in the kernel at all.
3. **Contract tests.** Every primitive with more than one implementation (for example Kavenegar and a second SMS gateway) has one test suite that every implementation must pass.
4. **Finish a row before starting the next.** Nothing from row 2 starts until row 1 runs a real business end to end (see [Build order](#build-order)).

Statuses: `done` (built and in use), `partial` (some of it built), `planned (row N)`, `—` (not scheduled).

## Layer 1: kernel (data and behavior)

| # | Primitive | Status | Proof consumers (first two) | Needed by |
|---|---|---|---|---|
| 1 | Command + event log + audit | done (M1) | site settings; content (row 1) | everything |
| 2 | Schema registry + SchemaForm | done (M1); the `x-` vocabulary is one table checked at boot (#670) | site settings; content types (row 1) | everything |
| 3 | Identity: user, membership, role, Policy, **phone OTP login** | done: password, session, deny-by-default Policy, roles for colleagues, sign-in by a phone code (`otp`, `phone_signin`) | dashboard login; OTP login over the outbox | everything |
| 4 | Revision / changeset + approval (for the agent) | partial: settings revisions; agent changesets with preview and approve (S2); atomic changesets in H1; one kernel proposal store with one inbox, engine approvals on it ([ADR 0037](adr/0037-proposals-and-the-inbox.md)); pages and the theme keep every saved version, with history, open, revert and keep in the dashboard ([ADR 0043](adr/0043-documents.md)) | agent drafts (row 2); content revisions UI | every app with an agent |
| 5 | Content: Markdown document, page, slug, SEO meta | partial: pages with typed blocks and blog posts (S1); pages are read as a tree of nodes (#670); menu and sitemap built; titles, descriptions and structured data per address in the `seo` module | project site; surveying office site | sites, blogs, catalogs |
| 6 | Media / blob: storage and image resizing | done: file storage with quotas, share links, retention and image variants, local disk or an S3-compatible bucket (#90) | post images; page images | everything |
| 7 | **Party + activity timeline** | partial: contacts, businesses and an activity timeline live in the `crm` module, not in the kernel | leads from intake; messages sent by the outbox | CRM, clinics, sales, support |
| 8 | **Intake**: public form → record + source + spam protection | partial: thin intake with rate limit and per-entity retention (S1); no ALTCHA; retention sweep in H0-4 | surveying office request form; project site contact form | every business that wants customers |
| 9 | **Outbox**: messages (SMS, Bale, email) with templates, retry and consent | partial: Bale and SMS with retry, backoff and a page of failed messages; a sent text is asked about until it arrives (#607); no e-mail | OTP codes; lead auto-reply | follow-up, OTP, appointment reminders |
| 10 | **Scheduler / jobs**: delayed work, cron, retry | partial: recurring jobs in three lanes; run-once jobs with retry, progress and stop ([ADR 0042](adr/0042-jobs-once-lanes-progress.md)); subscriptions to events ([ADR 0049](adr/0049-subscription.md)) | the appointments due run, holds and reminders; the CRM pulse; the outbox, payment reconcile and wallet holds | follow-up, scheduled publishing |
| 11 | Workflow: trigger → condition → action (or agent) → approval | partial: the engine runs workflows kept as data, each off until a person turns it on ([ADR 0051](adr/0051-runs-with-an-owner.md), proposed) | lead follow-up; content approval | automation |
| 12 | Agent runtime: tools = Commands, business brain, MCP | partial: business brain, chat panel, tools from Commands (S2); an MCP door behind the optional `mcp` feature, not in production builds; engine approvals run on the kernel's proposal store ([ADR 0037](adr/0037-proposals-and-the-inbox.md)); the chat assistant's `Ask` call for a record type that opts in becomes a proposal with a dry-run preview in the inbox; engine-level `Ask` default in H0-1 | lead replies; content drafts | the product's core |
| 13 | Metrics / reports: metric definitions and read models | partial: visitor statistics and the CRM funnel exist as features; there are no shared metric definitions | analytics plugin (replaces Umami); lead funnel | every dashboard |
| 14 | Search: Persian full-text (SQLite FTS5 + normalization) | partial: `search_key` normalization; full-text search (FTS5) only in the `knowledge` module | content search; party search | everything |
| 15 | Payment intent | done: wallet top-up and plan purchase through a gateway, verified server-side, with a reconcile pass (C4, #92) | paid appointments; store checkout | stores, paid bookings, invoices |
| 16 | Module registry + feature flags | partial: module registry with per-site enablement (Phase E); module-qualified names not built (ADR 0022; FD-58 moved them from H1 to before the first clinic on `appointments`) | turning modules on per site | enabling modules on demand |
| 17 | Export / backup | partial: consistent backups with 30-day rotation (H0-6); `karb home export` writes a site's definition as text files, without personal data; a full export with data is not built ([ADR 0017](adr/0017-export.md), amended) | site backup; data export on request | everything |
| 18 | **Connections + metering**: per-site provider accounts (ours by default, bring-your-own optional), secrets, usage caps | partial: a prepaid wallet and a usage page meter what a site spends; no Connections page yet (#199) ([ADR 0019](adr/0019-platform-services-and-provider-accounts.md)) | OTP over our SMS account; demo sites with capped use | every site that sends, pays or calls AI |

## Layer 2: Iranian adapters (each behind a trait)

Only capabilities, where a site could swap one provider for another, get a trait. Channels (Torob, Divar ads), lead sources (Divar chat) and display blocks (Enamad) don't; see [ADR 0023](adr/0023-integration-taxonomy.md). Every vendor, of every kind, is listed in [`roadmap/integrations.csv`](roadmap/integrations.csv).

| Seam | Providers | Status |
|---|---|---|
| SMS | Kavenegar + `smsgate` (a phone-based gateway with a daily cap, already running on our servers) | Kavenegar, `smsgate` and Melli Payamak adapters built, behind the capability trait and its contract suite, with failover |
| Messengers | Bale, Eitaa | Bale adapter with outbox delivery and chat linking (S1); Eitaa —. Telegram rejected (FD-17a) |
| Payments | Zibal, Zarinpal, Sepal | Zibal and Zarinpal adapters built (wallet top-up, plan purchase); no shop order is paid through a gateway yet; Sepal — |
| AI | AvalAI, local model | AvalAI through the OpenAI-compatible adapter (S2); local model untested (H1) |
| File storage and CDN | Arvan Object Storage (S3-compatible), local disk | both adapters built (#90); CDN — |
| Tax | Moadian (national e-invoicing) | later |

## Platform services

What a client gets from us instead of buying Supabase, an SMS panel or an AI account. Each one is configured per site on the **Connections** page ([ADR 0019](adr/0019-platform-services-and-provider-accounts.md)) and appears in the demos as soon as it works.

| Service | Built from | When |
|---|---|---|
| Data and login (our "Supabase") | the kernel: 1, 3 and the `/v1` API | partly done |
| File storage | 6 and the Arvan Object Storage adapter | built |
| SMS | 9 + the SMS adapters + 18 | row 1b |
| Bale bot | new-lead message in 1a; conversations on 9 in 1b | 1a, 1b |
| AI (AvalAI, local model) | 12 + the AI adapter; personal data redacted before every call | row 2 |
| Payments (Zibal) | 15 + the payment adapters | built for wallet top-up and plan purchase |
| Social publishing | 9 + 10 (scheduled posts) | after row 1b, when a consumer asks |
| Demo provisioning: pick an industry, get a code by SMS, get your own demo site that expires | 3 (OTP) + 16 + a supervisor that creates and removes sites | after row 1b |
| Backup, managed database, local inference | platform services | backup built (H0-6); the rest later |

**Scrapers and lead engines** are not platform services. They are userland tools that use the `/v1` API.

## Layer 3: modular UI (Svelte)

- **Foundation:** design tokens and themes, the RTL shell, a Jalali calendar and date picker, money display (toman over stored rial).
- **Dashboard:** SchemaForm (done), the Connections page, List/DataTable, kanban, calendar, timeline and feed, metric cards and charts, **the agent approval inbox**, a chat panel with the agent.
- **Public site:** a block renderer (hero, text, gallery, form, call to action, FAQ, map, reviews) and a Markdown editor.

## Build order

> **Superseded 2026-12-06** by the platform spec's phases E → S → W ([spec](superpowers/specs/2026-12-06-platform-design.md)). This catalog stays the reference list of primitives; the rows below are kept for history.

Each row has a **proof consumer**: the business that runs completely on that row. A row is finished only when that business is live.

| Row | Primitives | Proof: what runs completely |
|---|---|---|
| **0** (done) | 1, 2 | — (M1 walking skeleton) |
| **1a** go-live | 5, 6 + menu + sitemap; thin 8 and 7; lead list; one new-lead notification | **the surveying office**: site live, leads arriving |
| **1b** after go-live | 3 (OTP), 9, 10, full 7 (timeline) + public blocks | **an A1 or A2 business that wants a site and leads**, fully |
| **2** | 4, 11, 12, 13, 14 + approval inbox | the same businesses, **with an agent that replies and follows up** |
| **3** | 15 + booking, store, finance and tax modules | A2 with paid appointments, A3 and A6 sales |

Row 1 is the set almost **every** business app needs, so it is general and has real consumers at the same time.

### Row 1a: the go-live scope (deadline 2027-01-03)

Only this is due by the deadline. Each piece is the narrowest version the surveying office uses.

- **Content:** pages and posts with **Markdown as the canonical stored form**, slugs and SEO meta.
- **Media:** upload and resize images.
- **Menu** and **`sitemap.xml`**.
- **Thin intake:** a public form → a Party record with its source, plus simple anti-spam (honeypot and rate limit).
- **Lead list** in the dashboard.
- **New-lead notification: one Bale message per lead.** One bot; its token lives in the environment, never in the repo. The message carries name, phone, service, source and a link to the lead in the dashboard. **Save the lead first, notify after:** if Bale fails, log it and show a warning on that lead in the lead list. A lead is never lost because a notification failed. No email in row 1a, no templates, no retries.

**Deadline:** by **2027-01-03** the surveying office site runs on `karb` and has recorded **one real lead**. If not, cut row 1a in half.

### Row 1b: after go-live

The outbox (templates, retry, consent), phone OTP login, the scheduler, the full activity timeline and the public block renderer. They start only after row 1a is live, and they replace row 1a's shortcuts (the notification moves onto the outbox).

## History

- 2026-12-06: catalog created. Row 1 replaces the earlier milestones M2–M5 and is split into 1a (go-live scope, due 2027-01-03) and 1b (after go-live). The kernel rule changed from "three consumers to enter" to "two to enter, three to freeze", with a 60-day review date. Moving the owner's own sites onto `karb` is parked ([ADR 0018](adr/0018-own-infra-cost.md)).
- 2026-12-06 (later): our own sites join as proof consumers when their modules fit (ADR 0018, amended), with sample customer 7 next after the surveying office. Added platform services and primitive 18, Connections + metering ([ADR 0019](adr/0019-platform-services-and-provider-accounts.md)). The second SMS gateway is `smsgate`.
