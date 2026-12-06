# Primitives catalog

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
| 2 | Schema registry + SchemaForm | done (M1) | site settings; content types (row 1) | everything |
| 3 | Identity: user, membership, role, Policy, **phone OTP login** | partial: password, session, deny-by-default Policy, one `admin` role | dashboard login; OTP login over the outbox | everything |
| 4 | Revision / changeset + approval (for the agent) | partial: settings revisions only | agent drafts (row 2); content revisions UI | every app with an agent |
| 5 | Content: Markdown document, page, slug, SEO meta | planned (row 1) | project site; surveying office site | sites, blogs, catalogs |
| 6 | Media / blob: storage and image resizing | planned (row 1) | post images; page images | everything |
| 7 | **Party + activity timeline** | planned (row 1) | leads from intake; messages sent by the outbox | CRM, clinics, sales, support |
| 8 | **Intake**: public form → record + source + spam protection | planned (row 1) | surveying office request form; project site contact form | every business that wants customers |
| 9 | **Outbox**: messages (SMS, Bale, email) with templates, retry and consent | planned (row 1) | OTP codes; lead auto-reply | follow-up, OTP, appointment reminders |
| 10 | **Scheduler / jobs**: delayed work, cron, retry | planned (row 1) | scheduled publishing; lead follow-up reminder | follow-up, scheduled publishing |
| 11 | Workflow: trigger → condition → action (or agent) → approval | planned (row 2) | lead follow-up; content approval | automation |
| 12 | Agent runtime: tools = Commands, business brain, MCP | planned (row 2) | lead replies; content drafts | the product's core |
| 13 | Metrics / reports: metric definitions and read models | planned (row 2) | analytics plugin (replaces Umami); lead funnel | every dashboard |
| 14 | Search: Persian full-text (SQLite FTS5 + normalization) | partial: `search_key` normalization only | content search; party search | everything |
| 15 | Payment intent | planned (row 3) | paid appointments; store checkout | stores, paid bookings, invoices |
| 16 | Module registry + feature flags | partial: command and settings registries | turning modules on per site | enabling modules on demand |
| 17 | Export / backup | — ([ADR 0017](adr/0017-export.md)) | site backup; data export on request | everything |

## Layer 2: Iranian adapters (each behind a trait)

| Seam | Providers | Status |
|---|---|---|
| SMS | Kavenegar + a second gateway (to be named) | planned (row 1, for the outbox) |
| Messengers | Bale, Eitaa, Telegram | — |
| Payments | Zibal, Sepal, Zarinpal | planned (row 3) |
| AI | AvalAI, local model | planned (row 2) |
| Maps | Neshan, Balad | — |
| File storage and CDN | Arvan Object Storage (S3-compatible), local disk | planned (row 1, for media) |
| Tax | Moadian (national e-invoicing) | later |

## Layer 3: modular UI (Svelte)

- **Foundation:** design tokens and themes, the RTL shell, a Jalali calendar and date picker, money display (toman over stored rial).
- **Dashboard:** SchemaForm (done), List/DataTable, kanban, calendar, timeline and feed, metric cards and charts, **the agent approval inbox**, a chat panel with the agent.
- **Public site:** a block renderer (hero, text, gallery, form, call to action, FAQ, map, reviews) and a Markdown editor.

## Build order

Each row has a **proof consumer**: the business that runs completely on that row. A row is finished only when that business is live.

| Row | Primitives | Proof: what runs completely |
|---|---|---|
| **0** (done) | 1, 2 | — (M1 walking skeleton) |
| **1** | 3, 5, 6, 7, 8, 9, 10 + public blocks + List + timeline | **an A1 or A2 business that wants a site and leads.** First proof: the surveying office |
| **2** | 4, 11, 12, 13, 14 + approval inbox | the same businesses, **with an agent that replies and follows up** |
| **3** | 15 + booking, store, finance and tax modules | A2 with paid appointments, A3 and A6 sales |

Row 1 is the set almost **every** business app needs, so it is general and has real consumers at the same time.

**Deadline for row 1:** by **2027-01-03** the surveying office site runs on `ground` and has recorded **one real lead**. If not, cut row 1's scope in half.

## History

- 2026-12-06: catalog created. Row 1 replaces the earlier milestones M2–M5. The kernel rule changed from "three consumers to enter" to "two to enter, three to freeze", with a 60-day review date.
