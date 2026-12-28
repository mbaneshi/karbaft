# Karbaft platform: an AI-first site and business builder on `ground` — design

Status: **approved by the owner 2026-12-06; partly superseded** (ADR 0023 replaces its `maps` seam; FD-37 and FD-42 replace its phase order; FD-33 renamed `ground` to `karb`) · Supersedes the row-based build order in [`docs/PRIMITIVES.md`](../../PRIMITIVES.md) and the surveying-office deadline (see [What this changes](#what-this-changes)).

> **Amended 2026-12-07 by the Architecture Baseline v1.0** (`docs/architecture/ARCHITECTURE_BASELINE.md`; founder decisions in `docs/architecture/reviews/2026-12-07-fable/FOUNDER_DECISIONS.md`):
> - **Brand (FD-12):** the customer brand is **Karbaft** (`karbaft.ir`, `*.karbaft.ir`), replacing Houshkar as a brand only. The Houshkar lead engine and the existing `houshkar.ir` app keep their names. `ground` remains the engine.
> - **Phase S timebox (FD-16):** items 4, 6 and 7 of the cut list below (SMS-code login, demo provisioning and the host agent, the Connections page and metering, the wildcard certificate and `smsgate` failover) missed the date and **moved to Phase W**. Item 5 (export/import) is an H1 target (baseline §9).
> - **Operations (FD-4/5/6, ADR 0020):** the control plane, host agent and self-service demos are deferred until five paying customers; the first customers are provisioned by script. Instances run as systemd units behind **Caddy**, not Traefik. Until the same-origin check (H0-11) lands, each customer gets its own domain.
> - **Before any customer:** the H0 safety phase (baseline §14).

## Intent

A platform in the class of **Wix and Squarespace**: a non-technical owner gets a working site for their business, picks the features their kind of business needs, and runs their customers through it. Three things make ours different:

- **AI-first.** The owner mostly edits and operates the site **by talking to an agent**, in the dashboard or on Bale ("add a booking page", "change the prices", "reply to yesterday's leads"). The agent proposes changes and the owner approves them. A visual block editor is the fallback for fine-tuning.
- **Iranian infrastructure end to end.**
  - Providers: AvalAI and a local model, Kavenegar and `smsgate`, Zibal, Arvan, Bale, and Moadian (the national e-invoicing system).
  - Persian, RTL and Jalali dates everywhere.
  - No foreign runtime dependency in anything a visitor loads.
- **Customizable, maintainable and portable.** Every feature is a module wired by one engine. Every site is a directory that can be exported, moved, or run on a mini PC in the shop.

The customer brand is **Karbaft** (`karbaft.ir`, sites and demos under `*.karbaft.ir`; renamed from Houshkar on 2026-12-07). Our own operations run under **aiautobiz** ([ADR 0018](../../adr/0018-own-infra-cost.md), amended).

## Why

- The owner runs about twenty apps today across `build-host`, the operations `host` and Arvan. Each one is glued to Supabase, an SMS panel, Umami or a bot **by hand**, with its own code for the same features. Every new client or feature repeats that work.
- One engine that wires modules, providers and the agent once turns each new site into **configuration plus content**, and each new feature into **one module**.
- **Wix and Squarespace don't serve Iran.** They depend on foreign payments, foreign hosting and foreign AI, have no Jalali dates or Moadian, and lock the customer in.
- The local alternatives (WordPress plus plugins, or custom builds) are neither AI-native nor maintainable at scale.

## Goals

1. **One engine:** a module declares its data, settings, commands, blocks, events, jobs and required providers in **one place**. Everything else (API, dashboard screens, permissions, history, agent tools, editor blocks, export, demo data) is generated or wired automatically.
2. **The agent operates the site** through the same Commands as a person, with preview, approval and undo.
3. **Providers are swappable** behind capability interfaces (adapters), configured per site on the Connections page, metered and capped ([ADR 0019](../../adr/0019-platform-services-and-provider-accounts.md)).
4. **The platform layer:**
   - provisioning sites on `*.karbaft.ir` and custom domains
   - starter packs per industry
   - self-service demos (an SMS code → your own demo site, which expires)
   - accounts, metering and billing
5. **Portability:** every site runs the same binary in `cloud` or `onprem` mode, and exports to a bundle that imports elsewhere with nothing lost.
6. **Maintainability:** one wiring path, contract tests per seam, additive migrations, and rolling updates across all sites.

## Non-goals (for now)

- A pixel-free-form canvas like Wix's. Ours is **sections and blocks** on a design-token theme, the Squarespace model, which is far easier for the agent to edit reliably.
- Runtime plugin installation by third parties (WASM stays parked). Modules are compile-time crates; the module *registry* is still data, so sites switch modules on and off at runtime.
- Languages other than Persian in the UI. The content model must not block adding them later.
- Full accounting/ERP (Horizon 2). Commerce here means catalog, cart, Zibal payment and invoices with Moadian export later.

## Anti-goals (failure even if it "works")

- **Per-site custom code.** If a site needs code that no other site can use, the engine failed. Fix the engine or the module, never the site.
- **The agent writing code or SQL**, or acting outside Commands. It stays on the customization ladder: settings → blocks/layout → data schema ([ADR 0016](../../adr/0016-agent-operator.md)).
- **Lock-in:** a site that can't be exported and run elsewhere.
- **A heavy runtime:** RAM per site creeping past the budget in `docs/metrics.md` (about 12 MB idle today; the alarm is 50 MB).
- **Foreign dependencies** in anything a visitor's browser loads.

## Constraints (carried from the project rules)

- Iranian providers only at runtime, each behind an adapter so a second provider can be added for failover.
- One binary; SQLite per site; `cloud` and `onprem` from the same build.
- Persian-first: RTL UI, Jalali dates, ZWNJ preserved.
- Personal data: retention rule, audit on export, redaction before any AI call.
- Manifests seed, the dashboard owns: `apply manifest` is idempotent with a diff preview; `export manifest` writes state back.
- License: kernel/server AGPL-3.0; module SDK and themes Apache-2.0.
- Every locked ADR (0001–0019) still holds **except where [What this changes](#what-this-changes) says otherwise**: the row ordering in ADR 0019 and `docs/PRIMITIVES.md`, the surveying-office deadline, and "one wave at a time / row 2 waits for row 1" in the project rules are replaced by phases E → S → W.

## The architecture: nine layers

| # | Layer | What it is | Exists today |
|---|---|---|---|
| 1 | **Engine** | kernel: Ctx, Commands + Policy, event log, settings registry, event bus, module registry | most of it (M1) |
| 2 | **Site model** | pages as section/block trees, posts in Markdown, media, menus, theme tokens; everything versioned | no |
| 3 | **Editing** | agent conversation (primary), block editor (fallback), both producing **changesets** | no |
| 4 | **Modules** | forms and leads, blog, booking, store, analytics, …: each a crate with one manifest | no |
| 5 | **Adapters** | capability seams: `sms`, `messenger`, `ai`, `payment`, `storage`, `maps`, `tax` | no |
| 6 | **Business ops** | Party + timeline, outbox, scheduler, workflows | no |
| 7 | **Agent** | business brain, skills as data, tools = Commands, built-in MCP server, model via the `ai` adapter | no |
| 8 | **Platform** | the control plane: accounts, sites, provisioning, domains, starter packs, demos, metering, billing | no |
| 9 | **Portability** | export/import bundle, `cloud`/`onprem`, offline-tolerant operation | partial: one binary, Docker image |

### 1. The engine: one declaration, everything wired

A module is a Rust crate with **one manifest**: `module.toml` plus a derive on its types. ADR 0009 already defined the manifest's fields; this spec makes it the single wiring path. From the declaration the engine produces:

| Declared once | Generated / wired by the engine |
|---|---|
| a data type (`#[derive(Entity)]`, fields with Persian labels and widgets) | table (prefixed), additive migration, `/v1` CRUD, JSON Schema, dashboard List/Form/Detail, search key, export, permissions `type:action` |
| a settings group | settings screen, validation, live reload, manifest seed/export |
| a Command | Policy check, event-log entry, `/v1` endpoint, **agent tool** with schema, MCP tool, changeset support |
| a block (schema + template + optional Svelte island) | editor palette entry, agent-editable props, public SSR rendering |
| emitted/handled events | workflow triggers, timeline entries, metric definitions |
| a job | scheduler entry with retry |
| a required capability (`sms`, `payment`, …) | Connections entry; startup check; the module is disabled with a clear reason if the capability isn't connected |
| demo data | seeded into demo sites and starter packs |

**Exit test for the engine:** adding a module (for example `faq`) touches **no kernel file and no dashboard file**. Its admin screens, API, agent tools and editor block all appear.

### 2. Site model

- **Page = an ordered tree of sections; a section holds blocks.** A block is `{type, props (JSON validated by the block's schema), children?}`.
  - Stored as JSON per page revision.
  - Rendered server-side with minijinja, with Svelte islands for interactive blocks (form, booking widget, cart).
  - Pages work without JavaScript.
- **Posts and long text are Markdown,** the canonical stored form, and pass the mixed Persian/English/ZWNJ editor test from the wave-0 spec.
- **Theme = design tokens** (palette, type scale, spacing, radius) plus section layouts. Swapping themes never touches content.
- **Everything is versioned:** each save makes a revision, and any revision can be previewed and restored.

### 3. Editing: changesets

Every edit, by a person or the agent, is a **changeset**: a set of Commands with a preview and a diff.

- A person's edit in the block editor applies at once and can be undone.
- An agent's changeset waits for approval, unless the owner gave that skill autonomy ([ADR 0006](../../adr/0006-commands.md) autonomy levels).
- **Preview:** a changeset renders the affected pages at a private preview URL before it's applied.

### 4. Modules

The first modules come from what every small business needs. They are built to **two real consumers** each, per the kernel rule:

- **pages + blog**
- **forms → leads** (intake, Party, lead list)
- **analytics** (replaces Umami)
- **booking**
- **store**
- **reviews / FAQ / gallery** (blocks)

Starter packs are bundles of modules, blocks, a theme and demo content per industry. **The first pack is professional services** (the owner's call): pages, blog, contact form → lead → Bale. Booking comes first in Phase W, right after payments. The industry list starts from the one sample customer 7's sign-up form already collects: retail, food, appointments, repair, workshop, wholesale, professional, education, online, other.

### 5. Adapters

- A capability is a Rust trait with **one contract test suite** that every provider must pass. Examples:
  - `sms.send(to, template, vars)`
  - `ai.complete(messages, tools)`
  - `payment.create_intent / verify`
- Providers:

  | Capability | Providers |
  |---|---|
  | `sms` | Kavenegar, `smsgate` |
  | `messenger` | Bale |
  | `ai` | AvalAI, local model (OpenAI-compatible) |
  | `payment` | Zibal |
  | `storage` | local disk, Arvan Object Storage |

- Failover is ordered per site.
- Accounts are ours by default and bring-your-own is optional. Every call is metered and capped ([ADR 0019](../../adr/0019-platform-services-and-provider-accounts.md)).
- **Where our keys live: a provider gateway on the control plane.** A site on our accounts never holds our Kavenegar or AvalAI keys.
  - The site's adapter calls the gateway with the site's own token. The gateway holds the keys, enforces the cap and records the meter, so billing adds up in one place.
  - **Bring-your-own keys** stay in the site's own secret store, and the site calls the provider directly. It's metered locally for the owner's own view.
  - **An `onprem` site on our accounts** goes through the gateway when online. During a cutoff:
    - the outbox queues SMS;
    - the `ai` capability falls back to the local model;
    - payments degrade to "pay on site".
- Personal data is redacted before every `ai` call.

### 6. Business ops

**Party** (a person or company, with a phone), its **activity timeline**, the **outbox** (SMS/Bale messages with templates, retry and consent), the **scheduler**, and **workflows** (trigger → condition → action, or the agent → approval). These are the primitives in `docs/PRIMITIVES.md` rows 7–11. The catalog stays as the reference list.

### 7. The agent

- **Reads the business brain first:** a structured, versioned profile of the business (services, prices, area, hours, tone, FAQs, audience).
- **Acts only through Commands**, exposed as tools. It sees only the tools its role's Policy allows.
- **Skills as data:** repeatable workflows with a trigger, steps and approval points, for example "new lead → reply within 5 minutes → follow up after 2 days".
- **Two surfaces:** a chat panel in the dashboard, and Bale.
  - **One platform Bale bot (ours)** carries owner notifications and the owner's chat with their agent. The owner links it by sending the bot a one-time code shown in their dashboard; that works in a demo too. Messages are routed to the right site by the linked chat id.
  - **A per-site visitor bot** (visitors talk to the business's own bot and become Parties) needs the business's own bot token: it's bring-your-own, and it comes in Phase W.
- **Every conversation is recorded** on the Party timeline. Model calls go through the `ai` adapter with redaction.
- **The built-in MCP server** exposes the same tools to outside agents, under the same Policy.

### 8. Platform (the control plane)

The control plane is **itself a `ground` instance** with platform modules. That way the platform dogfoods (= uses itself) the engine. Its modules:

- `accounts`
- `sites`
- `provision`
- `domains`
- `starter_packs`
- `demos`
- `metering`
- `billing`

It runs under our operations (aiautobiz, on the operations `host`). It drives a small **host agent** on each hosting server: the site `host` first, and `build-host` for staging. The host agent creates, upgrades, backs up and removes site instances.

- **Tenancy: one process per site,** supervised by the host agent. A site is a data directory (SQLite + media + secrets file) plus a port, behind Traefik.
  - At about 12 MB per site, 100 sites fit in about 1.2 GB.
  - Isolation and portability are trivial.
  - A multi-tenant single process stays possible later, because the per-site data layout doesn't change.
- **Domains:** `<name>.karbaft.ir` immediately. A custom domain once its DNS points to us (HTTP-01 certificate).
  - The wildcard certificate for `*.karbaft.ir` uses a DNS-01 challenge against **Arvan DNS**.
  - The proxy is the **existing Traefik on the site `host`** (file provider, one router file per site). The Caddy example in `deploy/` stays for standalone and `onprem` installs.
- **Getting from sign-up into your own site:** the control plane verifies the phone by SMS code, then redirects to the new site with a **signed, single-use, 60-second login token**. The site checks it against the control plane's public key and creates or links a local user with that phone. Users stay per instance (ADR 0014); the token is only a handoff, not shared identity.
- **Demos:**
  1. Pick an industry.
  2. Enter a mobile number and get an SMS code. Login is the phone number plus that code; no password is ever sent by SMS.
  3. Get your own `try-<id>.karbaft.ir` site, seeded from the starter pack.
  4. It expires after 7 days unless converted to a real site.
  5. It runs on our provider accounts with tight caps.

### 9. Portability

- **Export bundle:** the site's data directory, plus the manifest export, plus a version stamp. `ground import` on any machine (cloud or a mini PC) brings the site up identically. Secrets are re-entered or carried in an encrypted file under a separate key ([ADR 0017](../../adr/0017-export.md)).
- **`onprem` mode** keeps working through internet cutoffs:
  - the local model replaces AvalAI;
  - the outbox queues SMS until the network returns;
  - payments degrade to "pay on site".

## Build order: engine, then a thin slice through every layer, then widen

The slice proves the whole stack end to end with each layer at its simplest. The north-star demo is its acceptance test.

**Phase E: Engine.**
- Entity derive + `module.toml` + module registry.
- The generated dashboard for entities.
- Commands exposed as agent tools.
- The adapter trait pattern with contract tests.
- Connections + metering.
- Exit: the `faq` module test above.

**Phase S: the thin slice.**
1. Site model: pages with sections and blocks, a theme with tokens, revisions.
2. Modules: pages + blog, forms → leads.
3. Adapters: `sms` (Kavenegar + `smsgate`), `messenger` (Bale), `ai` (AvalAI), `storage` (local).
4. The agent: business brain, chat panel, changesets with preview and approve.
5. Platform: provisioning on the site `host` via the host agent, `*.karbaft.ir`, one starter pack, demos by SMS code.
6. Export/import.

**North-star demo (Phase S acceptance):**
1. A visitor on `karbaft.ir` picks "professional services" (lawyer, engineer, consultant, surveyor) and enters their mobile number.
2. They get an SMS code and land in their own demo site, seeded from the starter pack.
3. They type "change the headline to … and add a contact form under the services" in the chat panel.
4. The agent produces a changeset. The visitor previews and approves it, and the public site updates.
5. A form submission creates a lead, which appears in the lead list and arrives as a Bale message.
6. `ground export` of that site, imported on another machine, serves the same site with the same lead.
7. Every step is recorded in the event log, and RAM per site stays in budget.

**Timebox (the owner's call, 2026-12-06):** Phase E by **2026-12-07**, Phase S by **2026-12-08**. Nothing is extended. Whatever isn't passing on the date moves to Phase W, cut from the bottom of this list (the top is kept longest):
1. Engine: module manifest + derive, the generated dashboard, Commands as agent tools.
2. Site model + the pages/blog module + forms → leads + the Bale new-lead message (platform bot).
3. Agent: business brain, chat panel, changesets with preview and approve, via AvalAI through the provider gateway.
4. SMS-code login (Kavenegar) + demo provisioning on the site `host` (host agent, `try-<id>.karbaft.ir`, the sign-up handoff token).
5. Export/import.
6. Connections page + metering caps.
7. The wildcard certificate (until then, one HTTP-01 certificate per demo subdomain), and `smsgate` failover.

**Phase W: widen.** Booking, store + Zibal, analytics (retire Umami), reviews/gallery/FAQ blocks, the visual block editor, the outbox and scheduler in full, workflows and skills, custom domains, billing.

**Our own sites** move as each is fully covered:
- aiautobiz.ir and the small content sites first (brochure pages, Markdown blog);
- then sample customer 7 and sample customer 1;
- **houshkar.ir after payments and credits land:** today it's a paid app (SMS sign-up → Zibal → credit ledger → AvalAI caption), not just a page;
- then booking, sample customer 10 and webcad.

The inventory's strongest signals:
- **phone + SMS-code login** (7 apps) and **Supabase for login, data and storage** (6) are covered by Phase S;
- **Zibal** (5) and **credits/usage limits** (3) come first in Phase W.

The feature inventory of today's apps is a **checklist**, not the roadmap. A site moves when its checklist is covered, and its old stack is switched off after sign-off.

## What this changes

- **This spec supersedes** the project rule "one wave at a time; row 2 waits for row 1", the row ordering in ADR 0019 and `docs/PRIMITIVES.md`, and the 2027-01-03 deadline. `.claude/CLAUDE.md`, ADR 0019 and `docs/PRIMITIVES.md` get updated in the same PR once this is approved.
- **Wave 0's unfinished milestones fold in:**
  - runtime minijinja themes → Phase S (site model);
  - the plugin hook set → Phase E (the module manifest replaces it);
  - the analytics plugin → Phase W.
- **ADR 0016's 60-day stop rule** is replaced by the Phase S timebox and cut order.

- **Removed:** the surveying-office deadline (2027-01-03) and "row 1a = the surveying office". The office becomes a client when Phase S is done.
- **`docs/PRIMITIVES.md`** stays the primitive catalog. Its build order (rows) is replaced by phases E → S → W.
- **ADR 0018's ordering** becomes: our own sites move when covered, houshkar.ir and aiautobiz.ir first.
- **New ADRs to write when this is approved:**
  - the site model (sections/blocks/tokens)
  - changesets as the only edit path
  - tenancy (one process per site, the host agent)
  - the control plane as a `ground` instance
- The kernel rule "two consumers to enter" still holds. In Phase E the consumers are the platform's own modules (`sites`, `faq`, forms) and our own sites.

## Approaches considered

| Question | Options | Chosen | Why |
|---|---|---|---|
| Who edits | (1) owner in a visual editor, agent assists; (2) **agent by conversation, editor as fallback** | 2 (owner, 2026-12-06) | Where we can beat Wix; natural for a Persian shop owner; blocks plus changesets keep agent edits safe |
| Engine wiring | (a) **compile-time modules: manifest + derive**, with runtime switch-on and user fields as JSON; (b) modules fully as runtime data (a schema builder); (c) WASM plugins | a | (b) loses type safety and makes migrations, permissions and export fragile; (c) is parked until third parties exist. (a) keeps one binary and still lets owners add fields (ADR 0010) |
| Tenancy | (i) **one process per site + host agent**; (ii) one multi-tenant process | i | Isolation, per-site upgrades and portability for free at ~12 MB per site; (ii) stays possible without data changes |
| Page model | free canvas (Wix) vs **sections + blocks + tokens** (Squarespace) | sections + blocks | Responsive by construction, and reliably editable by an agent *(lifted, 28 December 2026, FD-80)* |

## Decided by the owner

- A Wix/Squarespace-class platform, AI-first, on Iranian infrastructure, customizable, maintainable, portable, with one engine wiring everything.
- The agent edits by conversation, with the editor as fallback.
- The first starter pack is professional services; booking waits for Phase W.
- Timebox: Phase E by 2026-12-07, Phase S by 2026-12-08, cutting from the bottom of the priority list.
- Build `ground`'s platform first. The surveying office is no longer first.
- Platform services are built on our stack; provider accounts are ours by default, with bring-your-own optional (ADR 0019).
- Server roles: the operations `host` runs our operations (aiautobiz), the site `host` hosts sites, `build-host` is the lab.
- Karbaft (`karbaft.ir`) is the customer brand (renamed from houshkar.ir on 2026-12-07; the `houshkar.ir` app keeps its name). Sample customer 7 serves client sign-ups (sample customer 7 PR #88).

## Calls made by Claude (check these)

- Sections + blocks + design tokens, not a free canvas.

> *lifted, 28 December 2026, FD-80: this default is no longer a refusal; the rule is now "allowed, with measuring" (FD-80, `docs/architecture/reviews/2026-12-07-fable/FOUNDER_DECISIONS.md`). The text above stays as written.*
- One process per site, with a host agent on each server; the control plane is itself a `ground` instance on the operations `host`.
- Demos expire after 7 days; login is the phone number plus an SMS code.
- Our provider keys sit in a gateway on the control plane; sites on our accounts call through it.
- One platform Bale bot for owners; per-site visitor bots are bring-your-own, in Phase W.
- Sign-up → site handoff by a signed single-use token; users stay per site.
- Wildcard certificate by DNS-01 on Arvan DNS; Traefik on the site `host` is the proxy.
- The north-star demo above is Phase S's acceptance test.
- aiautobiz.ir and the small content sites move first; houshkar.ir waits for payments and credits.

## Left to the builder

- The derive macro's exact syntax.
- The block JSON shape beyond `{type, props, children}`.
- The editor library for the fallback block editor.
- How the host agent talks to the control plane (it must be authenticated and over the tailnet).
- The format of the export bundle (it must be one file, versioned, and verifiable).

## Open questions for the owner

1. **Pricing:** what a client pays (monthly per site? per module? metered SMS and AI on top?). Billing can be built without it, but the platform can't sell.
2. **The local model:** which one, and on which machine, for `onprem` and for cutoffs. Phase S only needs AvalAI.
3. **The control plane's home:** the spec puts it on the operations `host`, which has about 2.3 GB of free RAM. If that `host`'s current apps stay long, it may need to start on the site `host`.
