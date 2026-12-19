# Universal Module Architecture (v0)

**Date:** 2026-12-18 · **Status:** draft for the founder, part of #520 (opportunity program tracking). Planning only: no code, schema or config changes. **Box:** all three (the document names a box per module).
**Registries:** `data/platform/*.csv` (see [`data/platform/README.md`](../../data/platform/README.md)).
**Governed by:** `PRINCIPLES.md`, `KERNEL.md`, ADR 0005, 0006, 0009 (with the FD-1 amendment), 0016, 0022, 0023, 0024, 0025, 0026, 0027; FD-22, FD-24/33, FD-41, FD-42/43, FD-47, FD-52, FD-53. Where this document and an ADR disagree, the ADR wins and the point is listed in §13.
**Labels:** **exists** (code + test) · **partial** · **designed** (spec) · **planned** (issue) · **proposed** (new here).

## 0. Summary

- The repository already has a working module system. A module is a compile-time crate with a `module.toml`, one `Module::register`, entities that become tables, generated and custom Commands with a permission and an autonomy level, and optional public pages, page blocks, app mounts and side tables (`crates/core/src/module.rs`, `crates/core/src/sdk.rs`). Nothing new is needed to *describe* a module; the manifest needs the fields ADR 0009 already promised.
- **9 module crates plus the built-in `site` module exist:** site, faq, leads, crm, knowledge, appointments, shop, licenses, cad, fleet. Together they own 28 entity types (plus side tables) and 34 custom Commands (plus generated CRUD), tested by about 360 tests inside the module crates, server tests and the kernel invariant suite.
- **Modules do not talk to each other today.** No module subscribes to another's events; the only cross-module link is `fleet_customer_site.business → crm_business` (`x-ref`). Leads and CRM are separate lists. Cross-module workflows are therefore almost all **proposed**: the event-handling seam ADR 0009 describes is the first missing piece of the architecture.
- The founder's 24 families hold up. Five are added from the repository: platform operations (fleet), reference data (licenses), files and transfer, engineering and spatial, learning and education.
- Composition already works at small scale: 8 packs in `packs/` turn on 1–3 modules each. A solution = modules × pack × geography × business model × tier, as data, never a fork.

## 1. Vocabulary

Each term is mapped to what the repository already calls it. "Code name" is the identifier or file to look at.

| Term | Meaning here | What the repo calls it (code name) | Status |
|---|---|---|---|
| **Kernel** | The shared, industry-free core every site runs | `crates/core` (`karb_core`); `KERNEL.md` ledger; only `core::sdk` is visible to modules | exists |
| **Shared platform service** | A kernel or platform function many modules use and none owns | kernel subsystems (`auth`, `policy`, `eventlog`, `outbox`, `notify`, `storage`, `wallet`, `plans`…) and separate crates (`engine`, `hub`, `agent`) | exists; `data/platform/shared-services.csv` |
| **Module** | An independent functional domain compiled into the binary, enabled per site | a *karb*: `crates/modules/<id>` with `module.toml` + `impl Module` (`docs/guides/new-karb.md`); per-site switch `modules.set_enabled` (table `site_modules`) | exists |
| **Submodule** | A slice of a module that is switched or sold separately but shares its crate and entities | not in code; the commerce spec's slices (1a catalogue, later orders) are the nearest | proposed (`mod:<parent>.<name>`) |
| **Entity** | A record type a module owns | `impl Entity` (`TYPE`, `LABEL`, `INTAKE_FIELDS`, `RETENTION_DAYS`); table `<module>_<type>`; side tables via `ModuleBuilder::setup` | exists |
| **Capability** | (a) Business sense: a family of functionality (booking). (b) Code sense: a provider seam (sms, ai, messenger, payments) | (a) `cap:` rows in `docs/roadmap/matrix.csv`; (b) `crates/core/src/capability`, and the `requires`/`provides` names in `module.toml` | exists; **name clash, see §13** |
| **Feature** | One verifiable function | `feat:` rows in `data/business/features.csv` (243, with evidence); in code, the Cargo `features` in `crates/modules/all/Cargo.toml` are **build switches, not features** | exists |
| **Command** | The only way to change state, for people and agents | `trait Command` (`NAME`, `PERMISSION`, `AUTONOMY`, `VISITOR`), generated `<type>.create|update|delete|intake|erase`; `/v1/commands` | exists (ADR 0006) |
| **Query** | A read with no side effect | entity lists and gets (`/v1/entities/{type}`, `Db::read`), read-only Commands (`knowledge.search`, `appointment.day`, `shop.catalogue`), public page loaders (`Read`) | exists; not a separate type |
| **Event** | A fact recorded after a change | hash-chained `event_log` rows (`<type>.created|updated|deleted|erased|purged`, with the Command that caused them, e.g. `lead.created` by `lead.intake`; custom `Audit { event }`); in-process `Bus` | exists (ADR 0005); cross-module handling not built |
| **Policy** | The rule that allows or refuses an action | `trait Policy` / `RolePolicy` (`collection:action`, deny by default); `Autonomy` (auto, ask, never) per Command; engine risk tiers R0–R3 (`crates/engine/src/policy.rs`) | exists |
| **Skill** | A versioned procedure an agent can use | `AgentDef.skills` in `crates/engine/src/config.rs`, **not enforced** ("no skill loader reads it yet"); `skill:` in the commercial ontology | partial |
| **Workflow** | A process across modules | `wf:` ids in the content plan; in code only fixed system tasks (`appointment.run_due`, retention, outbox) and changesets; generic workflow is PRIMITIVES row 11 | planned |
| **Agent** | An operator with tools, permissions, budget and authority | the site assistant (`crates/core/src/agent`, tools = Commands, `__` naming); engine roles (`AgentDef`) with tool allow-lists | exists (assistant); partial (engine, idle) |
| **Integration** | A connection to an outside system | five kinds in ADR 0023 (capability, channel, source, display, userland); `crates/providers/*`; `docs/roadmap/integrations.csv` | exists |
| **Pack** | A configuration that seeds a site: modules, theme, brain, pages, posts, seed data | `packs/<id>/pack.json` (`modules`, `theme`, `brain`, `site`, `chrome`, `pages`, `posts`, `seed`); `karb pack apply` | exists (8 packs) |
| **Solution** | A definition of what a segment needs | `sol:` (commercial ontology §1); not in code | proposed; `data/platform/compositions.csv` |
| **Product** | Something sellable on its own | `prod:` in `data/business/pricing/units.csv` | proposed |
| **Tier** | Capability maturity, T0–T8 | FD-53; not in code | decided (FD-53) |
| **Entitlement** | What an offer switches on, with quotas | end users: `plans.rs` (`entitlement` table, `entitlements_for`, quota keys); sites: #200 (feature gates and tiers) | partial |

Rules carried from the ADRs, not changed here: a module extends the kernel and never modifies it (ADR 0009); modules never declare hard dependencies on other modules and may handle another's events optionally (ADR 0009 amendment a); only the owning module mutates its entities (K8); identifiers become module-qualified (ADR 0022, K14); the agent is an operator using the same Commands (ADR 0016).

## 2. Verified inventory

### 2.1 Modules that exist

| Module | Family | Box | Entities | Custom Commands (autonomy) | Events | Public / UI | Tests | Build |
|---|---|---|---|---|---|---|---|---|
| `site` (in core) | 01 | 3 | `page`, `post` | `page.set_block`, `page.add_block` (ask); changesets | generated | public renderer, blocks, `/blog`; dashboard pages | `crates/core/tests/site*.rs`, `crates/server/tests/public_site.rs` | always |
| `faq` | 06 | 3 | `faq_item` | none | generated | FAQ block; generic `/e/[type]` screen | `crates/server/tests/faq_module.rs` (none in crate) | always |
| `leads` | 05 | 3 | `lead` (intake, 730 d) | none (`lead.intake` visitor, generated) | generated (`lead.created` by `lead.intake`) | form route `POST /f/{slug}/{block}`; `/e/lead` | 12 | feature `leads` (production) |
| `crm` | 05 | 3 | `crm_business`, `crm_contact`, `crm_opportunity`, `crm_activity`, `crm_growth_asset`, `crm_outreach_draft`, `crm_outreach_settings` + guard tables | 12: `crm.log_activity`, `crm.opportunity.attach_demo` (ask); `crm.demo_link.open` (never, visitor); `crm.outreach.draft|check|reconcile` (auto), `reject|log_reply` (ask), `approve|mark_sent|erase|settings_set` (never) | generated | `/d/{tag}` demo links; dashboard `routes/crm` (funnel, queue, import) | 99 | always |
| `knowledge` | 16 | 3 | `kb_source` + FTS5 `knowledge_chunk` | `knowledge.search` (auto) | `knowledge.searched` | `/e/kb_source` | 31 | always |
| `appointments` | 07 | 3 | `location`, `service`, `provider`, `provider_service`, `resource_pool`, `resource_unit`, `service_requirement`, `availability_rule`, `availability_override`, `booking` (730 d), `booking_settings` + hold and occupancy tables | 10: `find_slots` (auto, visitor); `hold`, `confirm`, `cancel_by_link` (never, visitor); `book`, `reschedule`, `set_status` (ask); `day` (auto); `run_due`, `release_hold` (never, system) | generated, `booking.code_missed` | `/b/…` pages in `crates/server/src/booking.rs`; dashboard `routes/appointments` | 135 | feature `appointments` |
| `shop` | 04 | 3 | `shop_product`, `shop_category`, `shop_request` (intake, 730 d) | `shop.catalogue`, `shop.product`, `shop.product.check` (ask) | `shop_catalogue.read`, generated | `/products`, `/products/{slug}`, block `shop_products` | 37 | feature `shop` |
| `licenses` | 26 | 3 | none: six side tables `licenses_*` | `licenses.import`, `licenses.derive` (never) | `licenses_license.imported|derived` | `/licenses`, `/licenses/{id}` | 33 | feature `licenses` |
| `cad` | 28 | 3 | none | none | none | app mount `/cad` for signed-in end users (ADR 0027) | `crates/server/tests/app_mounts.rs` | feature `cad`, off |
| `fleet` | 25 | 2 | `fleet_customer_site` (x-ref `crm_business`), `fleet_site_request` (365 d) + `fleet_host_report` | `fleet.site.request|accept|suspend|resume` (ask) | generated | dashboard `routes/fleet`; jobs and poller in `crates/server/src/fleet` | 15 + `crates/server/tests/fleet*.rs` | always |

Settings: **no module registers a settings group** (`ModuleBuilder::settings` is unused by modules). Module settings are singleton entities (`booking_settings`, `crm_outreach_settings`). Event consumers: **none across modules** (the in-process `Bus` serves live config reload and the server's live updates, `crates/server/src/live.rs`). Dependencies between crates: `fleet` has `crm` only as a dev-dependency, but its entity references `crm_business`.

Full list with evidence: `data/platform/modules.csv` (`status = exists|partial`), commands: `data/platform/module-permissions.csv`, entities: `data/platform/entity-ownership.csv`.

### 2.2 Kernel and shared services

33 rows in `data/platform/shared-services.csv`. In short:

| Area | Exists | Partial | Missing |
|---|---|---|---|
| Identity and access | operators, end users, phone codes, setup link | roles (one role set, no staff-role screen) | organisations, branches, delegated access |
| Data | entity store, `x-ref`, revisions, retention, Persian text, language layer, translations | search (FTS5 only in `knowledge`), export (table CSV) | Party, Item, Document+Lines, RecRef (ADR 0009 timing: with the first business module) |
| Change control | Commands, Policy, autonomy, event log, audit, changesets | engine approvals (idle) | event handlers across modules, workflow, scheduler beyond fixed tasks |
| Effects | outbox (sms, bale), owner notify, providers (sms, ai, messenger, payments, blob) | | envelope (designed) |
| Money | wallet, payment intents, plans for end users | currency (IRR only) | site entitlements (#200), invoices, books |
| Surface | public pages, module blocks, app mounts, theme, analytics (bazdid) | | customer portal (#198, on hold) |
| Operations | backups, off-site, health, status, supervised tasks, host agent, hub | observability | server dashboard (#378, on hold) |

### 2.3 Engine and dashboard
- **Engine** (`crates/engine`): durable runs, journal, budgets, credit, approvals where the approver executes (ADR 0025), risk tiers R0–R3 mapped from autonomy (`auto` → R0, `ask` → R3). Roles name allowed tools; `skills`, `max_turns`, `per_run_usd` and node placement are declared but not enforced in phase A. No production run today (#326).
- **Dashboard** (`web/dashboard`): bespoke screens for `appointments`, `crm`, `fleet`; every other entity gets a generated screen at `/e/[type]` from its JSON Schema (`x-label`, `x-section`, `x-icon`). Menu sections come from `x-section` (`content`, `audience`, `booking`, `money`…).

## 3. Taxonomy: 29 module families

24 from the founder's hypothesis, 5 added because existing or designed code fits none of them. `data/platform/module-families.csv`.

| # | Family | Existing | Designed / planned | Proposed |
|---|---|---|---|---|
| 01 | Website and CMS | site | redirects | |
| 02 | Digital experience | (end users in kernel) | intake (multistep forms), members (#448), portal (#198) | surveys |
| 03 | Marketing | | content-engine (#361) | campaigns, channels, reputation |
| 04 | Commerce | shop | shop.orders, subscriptions (kernel plans) | pos |
| 05 | Customer relationships | leads, crm | | loyalty |
| 06 | Customer service | faq | | helpdesk |
| 07 | Scheduling | appointments | | appointments.classes, roster, dental-chart |
| 08 | Projects | | | quotes, projects, field-service, timesheets, legal-matters |
| 09 | Finance | (wallet, payments in kernel) | invoices, books (#329), expenses (#334) | cheques, payment-links |
| 10 | HR | | | staff, payroll, recruiting |
| 11 | Procurement | | | purchasing |
| 12 | Inventory | | inventory (#329) | |
| 13 | Logistics | | | shipping |
| 14 | Manufacturing | | | production |
| 15 | Assets (equipment) | | | equipment |
| 16 | Knowledge | knowledge | library (#443) | |
| 17 | Communication | (outbox, hub) | inbox (#324) | |
| 18 | BI | (bazdid in server) | | reports |
| 19 | Governance | (audit, changesets, daftar in kernel) | | compliance |
| 20 | Strategy | | goals (#326) | |
| 21 | Workflow automation | (fixed tasks) | workflows (PRIMITIVES rows 10–11) | |
| 22 | AI intelligence | (assistant in kernel) | doc-intake (#359) | |
| 23 | Agentic workforce | engine (partial) | | agents (configuration) |
| 24 | Market intelligence | | (registries, FD-54) | market-intel (runtime parked) |
| **25** | **Platform operations** (box 2) | fleet | provisioning (#201), entitlements (#200) | |
| **26** | **Reference data and directories** | licenses | | property-listings |
| **27** | **Files and transfer** | (storage in kernel) | assets, transfer (#447) | |
| **28** | **Engineering and spatial** | cad | | gis, survey-calc, boq |
| **29** | **Learning and education** | | | lms |

Families 19–24 are mostly **kernel or engine services**, not box-3 modules. Governance, workflow, AI and agents must stay shared mechanisms (PRINCIPLES 3 and 8): a module may *contribute* to them (Commands, events, roles), never re-implement them.

## 4. Specialist modules

`data/platform/specialist-modules.csv`. Rule: a specialist module is created only when a general module plus a pack cannot hold the need **and** a named consumer exists (KERNEL.md, ADR 0023 rule 8).

| Need | Answer | Regulatory note |
|---|---|---|
| GIS | specialist (`gis`) | coordinate systems; no foreign map tiles at runtime |
| CAD | specialist, exists (`cad`) | the module never stamps or signs drawings |
| BIM | specialist, later | heavy formats; check RAM per site first |
| Construction BOQ | specialist (`boq`) | official price lists are yearly reference data |
| Clinical records | **excluded** | `feat:health.clinical-records`: never offer or imply |
| Dental charts | specialist, administrative only; **founder decision** | any diagnostic field falls under the exclusion |
| LMS | specialist (`lms`) on classes + members | minors' data; certificates follow the licensing body |
| Agriculture | pack | FD-42: catalogue + request form first |
| Real estate | general + small specialist (`property-listings`) | licence numbers; Divar official API only |
| Hospitality | pack (appointments + shop) | guest registration with authorities out of scope |
| Restaurant | pack, exists (`pack:restaurant`) | tables = appointment resources; Moadian on sales |
| Legal matters | specialist (`legal-matters`) | privilege: no AI on case content without redaction and consent; no legal advice |
| Insurance | general modules | administrative only |
| Labs | excluded for clinical results; pack for test-request intake | as clinical |
| Energy, telecom, research | general modules | sector data out of scope |
| Government | not a target today | later horizon (VISION) |
| Nonprofit | pack | donation receipts |
| Media | general modules | press licence; copyright on assets |

## 5. Module specification standard

Seed: today's `module.toml` (`id`, `version`, `label`, `kernel`, `requires`, `provides`; `Manifest` with `deny_unknown_fields`). ADR 0009 already lists what the manifest must grow into: tables, emitted and handled events, commands, UI routes and blocks, permissions, and (FD-1 amendment d) an `sdk` range in place of `kernel`. The standard below is that list plus the planning fields. **Machine-checkable fields are derived from code at boot** (the registry already knows entities, commands, pages, blocks, mounts); the manifest should only *declare* what code cannot show, so the two can be compared by a test instead of drifting.

| Field | Where it lives | Today |
|---|---|---|
| `id`, `version`, `label` | `module.toml` | exists |
| `sdk` range (replaces `kernel`) | `module.toml` | ADR 0009 (d), not done |
| `requires` / `provides` capabilities | `module.toml` | exists (checked at boot, `CapabilityMissing`) |
| `family` (`mfam:`), `box` | `module.toml` (proposed) | here |
| `entities` (type, intake, retention, personal fields) | derived from `register` | exists in code |
| `commands` (name, permission, autonomy, visitor) | derived | exists in code |
| `queries` (read Commands, page loaders) | derived | exists in code |
| `events.emits` / `events.handles` | `module.toml` (handles), derived (emits) | ADR 0009; handlers not built |
| `references` (`x-ref` targets in other modules) | derived | exists in code; must be shown, §10 |
| `settings` (singleton entities or groups) | derived | exists |
| `public` (pages, blocks, app mounts, templates) | derived | exists |
| `ui` (dashboard section, bespoke screens) | derived from `x-section` / routes | partial |
| `integrations` (ADR 0023 kinds) | `module.toml` (proposed) | here |
| `features` (`feat:`), `capabilities` (`cap:`), `tiers` | registries, not the manifest | `data/platform/modules.csv` |
| `entitlement_key` | `module.toml` (proposed) | #200 |
| `personal_data` and `retention` summary | derived | exists per entity |
| `tests` (conformance suite passed) | CI | §11 |

Planning-only fields (products, prices, solutions) stay in `data/` and never enter the manifest: a manifest that names a price would break FD-47 and the three-box rule.

## 6. Maturity per module

Seven levels, mapped onto FD-53 tiers. T0 (community/free) is a distribution channel, not a maturity level, so it has no level. Not every module gets every level (`n/a` in the registry).

| Level | Name | Tier | Test |
|---|---|---|---|
| L0 | manual | T1–T2 | the owner records it in the dashboard |
| L1 | interactive | T3 | a visitor or customer acts on it (form, booking, request) |
| L2 | operational | T4 | it runs a business process (statuses, pipeline, stock) |
| L3 | automated | T5 | the system acts on a rule or timer without a person |
| L4 | AI-powered | T6 | AI drafts or understands; a person decides |
| L5 | agentic | T7 | an agent runs Commands within autonomy and budget |
| L6 | governed autonomous | T8 | goal-driven, with approvals, audit, rollback and escalation |

Where existing modules stand (`data/platform/module-maturity.csv`, 17 modules × 7 levels): `appointments` reaches L3 (reminders, `run_due`); `crm` reaches L4 partially (agent drafts outreach with `auto`, approval is `never` for agents); `site` reaches L3 (scheduled publishing) and L4 partially (assistant changesets); `knowledge` reaches L4 (agent search); nothing reaches L5 in production, because the engine is idle.

## 7. Composition rules

A **solution instance** is a versioned record, not code:

```
solution = modules (enabled, with versions)
         × pack (theme, brain, pages, posts, seed, module settings)
         × geography pack (currency, tax, calendar, providers, legal texts)   [proposed]
         × language packs (lang:)                                              [language layer exists]
         × business model (bm:) → which workflows are switched on
         × tier per capability (T0–T8) → which levels are switched on
         × entitlements (ent:) → what the gate allows (#200)
         × infrastructure profile (cloud | onprem, RAM, backups)              [#201 site specification]
```

Rules:
1. **No fork per industry or customer.** A new industry is a pack, a new market is a geography pack, a new need is a module. A customer-specific need that fits none is custom work (`prod:services.custom`) on a module, merged for everyone or declined.
2. **Packs only seed.** `karb pack apply` adds what is missing (dry run first); the dashboard owns the state after that. A pack names modules that exist; it never carries code.
3. **A module is enabled only if its required capabilities exist** (boot check, today) and **its entitlement allows it** (#200, planned).
4. **Every composition names its box** per module (FD-24). Box-2 modules (fleet, provisioning, entitlements, portal) never run inside a customer's database except karbaft.ir's own.
5. **Dependencies are soft.** A module may read another's entity through an `x-ref` and handle its events; it never writes another's tables (K8). A missing module degrades a feature; it never stops the site (ADR 0023 rule 5).
6. **Geography is data.** Tax rules, calendars and providers are rows (ADR 0009 rule 7), so `geo:ir` is the first geography pack, not a fork (FD-52: global planning, Iran first for validation).
7. **Reproducible.** The composition (modules, versions, pack id and version, settings) must be exportable and re-applied to a fresh site; this is the base of demos and one-click delivery. Export that writes state back is planned for H1.

## 8. Example compositions

`data/platform/compositions.csv` holds all 33 `sol:` ids used in `data/` and `docs/`. The seven requested:

| Example | Solution | Available now | Needed later | Pack |
|---|---|---|---|---|
| Dental clinic | `sol:dental-clinic` | site, leads, appointments, faq | crm (patients as parties), invoices, inbox; dental chart only if administrative | `pack:dental` |
| Surveying office | `sol:engineering-office` | site, leads | cad (exists, off), gis, survey-calc, projects, quotes, boq | `pack:engineering` |
| Retailer | `sol:retail-shop` | site, shop, leads | shop.orders, inventory, pos, invoices, channels (Torob) | `pack:mobile-shop`, `pack:handicrafts` |
| Restaurant | `sol:restaurant-cafe` | site, shop (menu), appointments (tables), leads | shop.orders, pos, inventory | `pack:restaurant` |
| Professional services | `sol:consulting` / `sol:professional-site` | site, leads, faq, appointments | crm, quotes, projects, invoices | `pack:professional` |
| Manufacturer | `sol:manufacturing-workshop` | site, shop, leads | production, inventory, purchasing, invoices | none yet |
| Standalone AI product | `sol:ai-workforce` | (assistant in kernel) | agents, knowledge, workflows; FD-47: not sold | none |

## 9. Cross-module workflows

`data/platform/module-workflows.csv`: 26 workflows, 94 steps; every `wf:` id the content plan uses is present. Agents use module Commands only: each step names the Command a person or agent would run, and the autonomy level decides whether an agent may run it.

| Workflow | Participating modules | Key Commands → events | Status |
|---|---|---|---|
| lead-to-customer | leads → notify → crm | `lead.intake` → `lead.created`; `crm_contact.create`; `crm.outreach.draft` → `approve` (human) → `mark_sent` | partial: hand-off from lead to CRM is manual |
| quote-to-cash | crm → quotes → invoices → payment-links → books | `quote.send`; `invoice.issue` → `invoice.issued`; payment verify | proposed |
| order-to-delivery | shop → shop.orders → inventory → shipping → invoices | `shop_request.intake` today; `order.place` → stock movement | partial |
| procure-to-pay | purchasing → inventory → invoices → books | `purchase_order.approve` → `stock.receive` | proposed |
| hire-to-retire | recruiting → staff → roster → payroll | `application.intake` → `employee.create` → `payslip.run` (never for agents) | proposed |
| record-to-report | invoices → books → reports → export | posting rules over events | proposed |
| appointment-to-service | appointments → notify → appointments → invoices | `find_slots` (auto) → `hold` → `confirm` → `run_due` → `set_status` | exists up to invoicing |
| plan-to-produce | shop.orders → production → inventory | `work_order.create` → stock consume and produce | proposed |
| project-to-delivery | quotes → projects → field-service → timesheets → invoices | `quote.accept` → `project.create` | proposed |
| incident-to-resolution | inbox → helpdesk → knowledge | `ticket.open` → `knowledge.search` (auto) → `ticket.resolve` | proposed |
| content-to-publication | content-engine → changesets → site → channels | changeset `approve` (never for agents) → `post.updated` | partial |
| knowledge-to-action | knowledge → assistant → changesets | `knowledge.search` → proposed Command → approve | exists |
| strategy-to-execution | goals → projects → reports | `goal.create` → `project.create` | proposed |
| goal-to-outcome | goals → engine → appointments → goals | first trial #393 (fewer missed dental appointments) | planned |

**What every proposed workflow needs first:** a way for one module to react to another's event without a hard dependency (ADR 0009 amendment a). Today the only "reaction" is a module calling `notify::owner` inside its own transaction. Until the seam exists, workflows run as a person (or an agent through Commands) doing each step.

## 10. Overlaps and conflicts

| # | Overlap | Today | Recommendation |
|---|---|---|---|
| 1 | **leads vs crm** | two separate lists; a lead never becomes a contact (`feat:leads.to-crm` proposed) | keep `leads` as the public intake (it owns `lead`, retention and consent); `crm` handles `lead.intake` and creates a contact through its own Command. Party (kernel, ADR 0009) is the shared identity later |
| 2 | **fleet in a customer instance** | `fleet` is compiled into every binary and lives in karbaft.ir's box-3 database (FD-24 "today") | keep it enabled only on karbaft.ir; mark it box 2 in the manifest; disable by default on customer sites; central Postgres later |
| 3 | **fleet → crm** | `fleet_customer_site.business` is an `x-ref` to `crm_business` | allowed as a soft reference, but declare it in the manifest; deleting a CRM business with a live site is already refused (`entity.referenced`) |
| 4 | **intake vs leads** | multistep form spec (#450) adds a form module | intake extends leads (same entity, more fields) rather than a second intake path |
| 5 | **shop vs inventory vs invoices** | commerce spec puts orders, stock and simple books inside `shop` (#329) | keep one crate for slice 1b; split stock into `inventory` and documents into `invoices` once a non-shop consumer (production, purchasing, clinic invoice) exists (rule of two) |
| 6 | **"asset"** | `crm_growth_asset` (sales material), the designed `assets` file module, and fixed assets (family 15) | name fixed assets `equipment`; keep `assets` for files; consider `crm_sales_asset` |
| 7 | **appointments provider vs staff** | `provider` is a bookable person, not an employee | `staff` (proposed) owns the employee; `provider` may reference it |
| 8 | **plans in the kernel** | end-user plans, purchases and entitlements live in `crates/core/src/plans.rs`, one consumer | keep in the kernel (wallet and payment intent share its transaction); do not reuse it for site entitlements (#200), which come from the control room |
| 9 | **server code that names modules** | `/b/` booking pages (`crates/server/src/booking.rs`), demo links (`demo_link.rs`), fleet jobs (`crates/server/src/fleet`) | move behind module seams (public pages, blocks) as they are touched; ADR 0026's goal |
| 10 | **"capability" means two things** | `cap:` (business) and `Capabilities` / `requires` (provider seams) | keep both, always qualified: "business capability `cap:`" vs "provider capability" |
| 11 | **Cargo features vs entitlements** | the only module switches are build features and `modules.set_enabled` | build features decide what *can* exist in a binary; entitlements (#200) decide what a site *may* use; `set_enabled` is the owner's choice inside that |
| 12 | **content engine naming** | `agentic/tools.csv` says `mod:content`; here `mod:content-engine` | pick one id before either registry is merged |

## 11. Entity ownership conflicts

`data/platform/entity-ownership.csv` (53 rows: 28 existing entity types, kernel table groups, and proposed shared entities).

| Conflict | Detail | Proposed resolution |
|---|---|---|
| **Unqualified generic names** | appointments owns `location`, `service`, `provider`, `booking`, `availability_rule`…; a duplicate type is a boot error today | ADR 0022 renaming (`appointments.service`) before `/v1` is frozen; until then no other module may take these names |
| **Person records in four places** | `lead`, `crm_contact`, `shop_request`, `booking` (and `end_user`) each hold a name and phone | Party enters the kernel with the first business module (ADR 0009 timing); each module keeps its record and references the party |
| **Business records** | `crm_business` (prospects) vs `fleet_customer_site` (customers) | the site is a fleet record that points at a CRM business; no copy |
| **Documents** | invoices, quotes and purchase orders all need lines and snapshots | Document + Lines kernel primitive at the second consumer (ADR 0009 rule 6) |
| **Stock** | `shop_product.in_stock` is a yes/no flag; #329 adds movements | movements owned by one module (inventory), shop reads the derived balance |
| **Consent** | a field on `lead`; outreach has its own seal tables | a consent record per party and channel (compliance), referenced by campaigns and outreach |

## 12. Roadmap recommendation (dependency groups)

This **does not replace FD-42 or FD-43**. It says what depends on what, so whichever rung FD-42 is on can pick the next group without rework. No group starts without its own spec, issue and founder go.

| Group | Contents | Unlocks | Fits FD-42 rung |
|---|---|---|---|
| G0 Contracts | manifest fields of §5 derived and checked in CI; module-qualified names (ADR 0022); `x-ref` dependencies shown | every later group; a module catalogue page | clean up and stabilise |
| G1 Gates | site entitlements (#200), spec-driven provisioning (#201) | one-click delivery of standard configurations | automated provisioning |
| G2 Event seam | a module handles another's events (ADR 0009 amendment a), idempotent, logged | lead → CRM, order → stock, invoice → books; all workflows | clean up (kernel change, `core-change`) |
| G3 Shared business entities | Party + timeline, then Item, Document + Lines, RecRef (at their second consumer) | CRM, invoices, inbox, staff without duplicates | packs (first business module) |
| G4 Money documents | invoices, simple books, payment links, Moadian connector (#329, #330) | quote-to-cash, record-to-report | packs |
| G5 Operations | inventory, purchasing, projects, quotes | retail, manufacturing, professional compositions | packs |
| G6 Automation | scheduler (row 10), workflow (row 11) | T5 for every module | after G2 |
| G7 Agents | engine roles per module, skills enforced, goals (#326, #393) | T7–T8 | AI (last in FD-42) |

## 13. Conflicts with existing rules, and how this document handles them

| Rule | Conflict | Handling |
|---|---|---|
| ADR 0009 amendment (a): no hard dependencies between modules | `fleet` references `crm_business` | treated as a soft reference to be declared; founder decision D3 |
| ADR 0009 (d): `sdk` range replaces `kernel` | every `module.toml` still has `kernel = ">=0.0.1"` | listed in G0 |
| ADR 0022 / K14: qualified ids before `/v1` freezes | appointments' unqualified types | listed in G0 |
| KERNEL.md: two consumers to enter | Party, Item, Document, event seam would enter the kernel | each waits for its second real consumer; none is proposed for admission here |
| FD-47: nothing unbuilt is sold | registries list proposed modules and products | every proposed row is `proposed`; `module-commercial.csv` is not a price list |
| FD-41: build in-house | specialist modules (BIM, GIS) could tempt third-party products | all are karb modules or nothing |

## 14. Future (not now)

### 14.1 Module SDK specification (future only)
What a module author would get, building on `core::sdk` and the SDK boundary test (`crates/core/tests/sdk_boundary.rs`):
- the manifest of §5 with boot-time comparison against `register`;
- `ModuleBuilder::handles(event, handler)` for G2, with idempotency and the K1 audit rule;
- declared extension points (ADR 0009 amendment c: namespaced extension tables, append-only UI contributions);
- a module catalogue entry (FD-27) per bespoke screen;
- versioned migrations per module (ADR 0012) and a disable-hides-never-deletes guarantee (ADR 0009 rule 10).
Compile-time crates stay the only plugin form (WASM parked).

### 14.2 Testing standard for modules
Built from what already exists:

| Check | Exists today | Standard |
|---|---|---|
| SDK boundary: imports only `karb_core::sdk` | `crates/core/tests/sdk_boundary.rs` | required |
| Kernel invariants (K1 atomic audit, K6 no personal values in events, K3 commands only) over every registered Command | `crates/server/tests/kernel_invariants.rs`, `crates/core/tests/event_privacy.rs` | every new Command is picked up automatically; required |
| Architecture ratchets | `crates/core/tests/architecture.rs` (F20–F22) | required |
| Module unit tests on a throwaway site | `testkit::TestSite` (feature `testkit`) | at least one per Command and per intake path |
| Public pages, blocks, mounts | `crates/core/tests/{public_pages,module_blocks}.rs`, `crates/server/tests/{module_pages,app_mounts}.rs` | required where used |
| Reserved names and prefixes | `crates/core/tests/reserved_tables.rs`, `crates/server/tests/reserved_module_prefixes.rs` | required |
| Retention and erasure | `crates/core/tests/retention.rs`, `crates/server/tests/appointments_retention.rs` | required for personal data |
| Build matrix | Cargo features per module; `crates/modules/all/tests/features.rs` | each module on and off |
| UI conformance (FD-27): brands × modes × widths × motion, behaviour parity | ui catalog spec; `web/dashboard/src/lib/components/catalog.ts` | required for bespoke screens |
| Proposed: manifest-vs-code check; agent parity (every human action reachable as a Command with a stated autonomy); pack apply dry-run on every pack naming the module | — | add in G0 |

`faq` and `cad` have no tests in their crates today; they rely on server tests.

## 15. Founder decisions needed

| # | Decision | Recommendation |
|---|---|---|
| D1 | Accept the 29 families (24 + 5) and the `mod:`, `mfam:`, `svc:` id prefixes | accept |
| D2 | The module specification standard (§5): manifest declares, code derives, CI compares | accept; schedule in G0 |
| D3 | Cross-module references: allow declared soft `x-ref` (fleet → crm) or forbid them | allow, declared in the manifest |
| D4 | The event seam (G2) as the next kernel change after the current rung | accept in principle; needs its own spec and `core-change` |
| D5 | leads vs crm: crm handles `lead.intake` events | accept |
| D6 | Split `inventory` and `invoices` out of `shop` at the second consumer | accept |
| D7 | Dental chart: administrative only, or excluded with clinical records | decide |
| D8 | Fleet off by default on customer sites (box 2 only on karbaft.ir) | accept |
| D9 | Name of the content engine module (`content` or `content-engine`) | pick one |
| D10 | Whether "submodule" becomes a sellable/switchable unit (entitlement key) | yes, through #200 |

## 16. For PARKING.md (not edited here)

- Module SDK with event handlers and extension points (§14.1).
- Geography packs as a first-class pack type.
- BIM module.
- Runtime market-intelligence module (already parked under FD-54).
- Module catalogue page generated from manifests.
