# Foundation audit, part A: data and governance (2026-12-18)

Scope: 16 primitives (Identity, Actor, Organization, Entity, Relationship, Command, Query, Event, Policy, Permission, Approval, State, Audit, Version, Lifecycle, Isolation), audited against `origin/dev` at `356b01c`. Everything here is planning only. It authorises no runtime change.

Data: `data/platform/foundation/primitives-a.csv` (16 rows), `invariants.csv` (34 invariants), `reversibility.csv` (16 decisions). Labels: **fact** means seen in code, a test or an ADR; **hypothesis** means likely but not proven; **recommendation** is a proposal. Gap ids refer to `data/platform/gaps.csv`.

## 1. What is fundamentally correct (fact): keep it

- **One command path.** `Commands::run` and `authorize` (`crates/core/src/command.rs`) run in a fixed order: not-found, then deny-by-default policy (before the input is parsed), then autonomy for agents and visitors. Four tests enforce it: F1 (`h0_safety.rs`), K1/F3 atomic audit, the cause test and F4 (no provider calls), all in `crates/server/tests/kernel_invariants.rs`. This is the asset every other primitive should route through.
- **An append-only, hash-chained event log with no personal values** (`eventlog.rs`, migrations 0003 and 0009, `event_privacy.rs`). New columns join the hash only when they are non-null, so old rows keep verifying.
- **Agents are bounded in code.** `Actor::agent_for` takes the owner's permissions and drops `changeset:*`. An engine role gets the owner's ceiling ∩ its tools (`engine/src/identity.rs`). Every approve command is `Never` for agents, and `decide` refuses any actor that is not human (`approval/decide.rs:69`). The approver executes the action and must hold its permission (ADR 0025).
- **Isolation by construction.** One process and one SQLite per business (ADR 0020), plus K15 same-origin. Operators and site members are kept apart (`end_user.rs`: an end-user token can never become an Actor).
- **The entity store.** It uses UUIDv7 ids from `Ctx`, schema validation, optimistic versions, `x-ref` with a delete guard, retention and erasure, all in one place.
- **Guardrails that run:** frozen kernel migrations (`frozen_migrations.rs`, `upgrade_fixture.rs`), F20, F21, F22, the SDK boundary test and the generated `SYSTEM_MAP.md`.

## 2. What is fundamentally missing

| Missing | Primitive | Evidence |
|---|---|---|
| A contract for integration events. Today there is only an audit log that holds field names, not values, and a lossy in-memory `Bus` (a closed enum with a capacity of 256, used only by `server/src/live.rs`). | Event | `events.rs`; gap:kernel.event-seam |
| Version rules for entity data: no schema version and no evolution test | Version, Entity | `entity/mod.rs:153-155` (undeclared keys are dropped) |
| Module-qualified identifiers | Entity, Permission | ADR 0022 is not built. Two naming styles coexist: bare `booking` and self-prefixed `crm_business`, which becomes the table `crm_crm_business` |
| Party, meaning one person across many records | Identity | gap:entity.party |
| Approval routing, requester ≠ approver, amount limits | Approval, Policy | `ListInput {}` (`approval.rs:421`) |
| Staff roles, invitations, suspension | Permission, Lifecycle | only `admin` `*:*` is seeded (`0001_init.sql:60`); no suspend path |
| An owner principal for engine runs, and an "on behalf of" record | Actor | `server/src/engine.rs:211`; gap:agents.owner-identity |
| A single read path for agents | Query | gap:kernel.read-commands (#387, read-only business-context tools for the AI) |
| An organization or branch dimension | Organization | ADR 0024 §5: definition only, which is correct for now |

## 3. Implemented but disconnected

- **Three approval stores:** changesets (`core/src/changeset.rs`), engine approvals (`crates/engine`) and the outreach queue (`crm/src/outreach.rs`). The dashboard has screens for changesets and the CRM queue. A grep found no screen for engine approvals (**hypothesis**: they are reachable only through `/v1/commands`).
- **The engine.** It is built and tested, but its owner is `Actor::system()`, which holds no permissions, so it is offered no tools.
- **The event Bus.** It has one consumer, live reload. No module reacts to another module's events.
- **The module manifest.** `module.toml` declares `kernel = ">=0.0.1"`, but the parsed `Manifest.kernel` is never checked (`module.rs:55-62`). All nine modules are at version `0.1.0`.
- **A contradiction in writing.** ADR 0005 and 0009 say "a module switched on late can rebuild the past from the event log". Since K6 (H0-2/H0-3), payloads hold field names, not values, so that replay is impossible. **Recommendation:** amend ADR 0009 rule 5 and the replay sentence. Replay has to come from the owner's current state through its read operation, or from a future integration stream.
- **A stale registry row.** `gap:kernel.changeset-transaction` ("approval runs commands one by one") is out of date: `changeset.rs:866-930` applies every op and the status in one transaction, which is the atomic approval in the F20 note.

## 4. Unsafe or insufficiently governed

1. **(hypothesis, strong) Booking status bypass.** The generated `booking.update` uses the same `booking:write` permission as `appointment.set_status` (SYSTEM_MAP lines 32 and 42). `Booking::check` validates spans and buffers only (`model.rs:662-690`). So a person, or an approved agent step, can move a booking to any status without the `allowed_next` table (`staff.rs:29-38`). The occupancy hook still prevents double booking. This matters for the dental pilot.
2. **The System actor is not allow-listed (K16, unbuilt).** System contexts are built ad hoc with permissions (`app.rs:406-411`, `booking.rs:422-427`). The System kind skips the autonomy gate.
3. **Actor strings have two grammars.** `agent:<user sub>` (assistant) and `agent:<role>` (engine) both appear, and the role form loses the person the agent acts for. Readers parse these strings with `substr(e.actor, 7)` (`entity/mod.rs:459`), and the strings are hashed into the log for good.
4. **Modules can issue raw SQL.** `Tx::conn()` is a raw connection. The CRM module reads the kernel `outbox` table (`crm/src/outreach.rs:970`). Fleet points at another module's entity (`x-ref = "crm_business"`, `fleet/src/lib.rs:55`), and F22 does not see that, because it checks only Cargo dependencies.
5. **Nothing guards against a second process on one database.** The approval and changeset decision locks are in-process only (ADR 0025).
6. **Demo side effects.** There is a rule that demos send nothing, but no mechanism was found (gap:demos.side-effects).
7. Already registered: #234 (which commands may never be agent tools; approved results reach the model), #235 (R3 means two things), and send caps that are not enforced.

## 5. Expensive to change later (from `reversibility.csv`)

The one-way decisions are the hashed actor strings, entity type, event and permission names, command semantics, tenant isolation and entity ids. The first two are the urgent ones. The first dental customer runs on `appointments`, whose bare names (`booking`, `service`, `provider`, `location`, `booking:write`) will enter that customer's hash-chained log and role rows. After that they can only be aliased, never renamed. Entity JSON evolution is also costly. With no values in the log, a field dropped by a later release cannot be recovered except from a backup.

## 6. What can safely stay temporary

- One admin role, for a one-person clinic.
- Three approval stores, as long as the first commercial loop is manual.
- No organization column.
- No RecRef and no many-to-many relationships.
- The lossy Bus, used only for live reload.
- The unsigned log head, if it is copied with each backup.
- No module-removal flow and no idempotency key until the first retrying external client.
- Hard delete without tombstones, since ids are UUIDv7 and history keeps them.

## 7. Kernel boundary map

| In the kernel today, and correctly | In the kernel today, and it should move out when next touched (ADR 0024) | Should enter the kernel, but only at its second consumer | Should not enter the kernel |
|---|---|---|---|
| Command, Policy trait, Actor, Ctx, entity store, event log, module registry, SDK, auth, migrations, end users | `site` (FD-3, after the first paying customer); wallet, plans and payment business rules (a commerce shared service) | Party, the integration-event delivery, RecRef, read commands, a state-machine declaration | Approval routing, which belongs in the engine crate and shared policy data; engine approvals and outreach; staff-role definitions, which are pack and config data; organization positions |

Budget, as **fact**: F20 allows 26,900 lines and `crates/core/src` has 26,858, which leaves 42. Every minimum-viable-foundation item below is designed for 0 kernel lines unless it says otherwise.

## 8. Module contract map

| Modules may | Modules may not | Today | ADR 0009 target |
|---|---|---|---|
| Declare entities, settings, commands, public pages, blocks and app mounts through `ModuleBuilder`. Write their own entities through `Db::write`. Use `<module>_` side tables. Read their own data. | Write another module's tables or kernel tables. Depend on another module's crate (except under F22). Call providers from a command (K5). Import anything outside `karb_core::sdk`. | The rules are kept, partly by test and partly by convention. Modules talk through shared kernel services (`notify::owner`, the outbox), not through each other. The only cross-module links are the fleet → crm `x-ref` and a test-only crate edge. | Optional event handlers on each other's events; cross-module changes only through the owner's commands; extensions in the extender's own table; qualified ids; an `sdk` range checked at boot |

**Recommendation:** add two test-only fitness functions now: SQL table access by modules, and cross-module `x-ref` targets. Each gets an allow-list in the style of F22.

## 9. Migration and compatibility strategy

1. **Names are permanent (recommendation for ADR 0022).** The canonical id is `<module>.<type>`, derived from `EntityDef` (`module`, `type_`), with no storage change. Every string already stored stays as an alias forever. Tables are never renamed. A snapshot test fails when a type, command, permission or error code is removed.
2. **Versioned commands.** An added input field is optional, and a breaking change gets a new command name. When the first external client arrives, add an optional envelope with `idempotency_key` and `request_id`. Never put the version in the name until a breaking change actually exists.
3. **Versioned integration events (new ADR, FD-56 (1)).** Events are named `<module>.<type>.<verb>` and carry `v`. The payload holds ids and changed field names only, so K6 holds, and consumers read values through the owner's read command. Events are written in the business transaction to a durable table, outbox-style, and delivered at least once with consumer offsets. `event_log` stays the audit record and is never reused as the integration stream.
4. **Freezing `/v1`.** Freeze after qualified-id aliases and `/v1/describe` exist, and before the first external client. Until then the API stays additive under ADR 0007.
5. **Data migrations (ADR 0012).** Kernel migrations are already frozen. Extend the rule to entity JSON (additive, with serde defaults) and enforce it with a schema snapshot. Add a module migration ledger (`module`, `version`, `applied_at`) at the first module change that is not additive. Check the `sdk` range at boot.
6. **Adapters.** The storage form never changes for a rename: a resolver maps aliases to canonical names at the edges (API, agent tools, config). That is about 40–80 kernel lines and needs a founder ruling on the budget.

## 10. Minimum viable foundation, part A

| # | Item | Gate | Size | Kernel lines |
|---|---|---|---|---|
| A1 | Snapshot of entity types, commands, permissions, autonomy and error codes; a removal fails (inv:stored-names-permanent, F6) | before first customer | S | 0 (test) |
| A2 | ADR 0022 amendment: stored names are permanent aliases, canonical ids are derived (decision only) | before first customer | S | 0 now; about 40–80 for the resolver later |
| A3 | Entity-schema evolution test (inv:entity-schema-additive) | before first customer | S | 0 (test) |
| A4 | Verify the `booking.update` status bypass; if it is real, refuse status changes there in the module | before first customer | S | 0 (module) |
| A5 | Demo and preview sites record messages but never send them (gap:demos.side-effects); check per-site storage separation | before first customer | S–M | 0–30 (the outbox lives in the kernel; prefer a server-side or config gate) |
| A6 | Off-site copy of the log head with each customer backup | before first customer | S | 0 (ops) |
| A7 | One actor-string grammar plus a real owner principal for engine runs | before automation | M | about 10–20 (nullable `on_behalf` column, 0009 pattern), or 0 with a grammar inside `sub` |
| A8 | K16 System allow-list as a registry test | before automation | S | 0 (test) |
| A9 | One approval inbox in the dashboard; routing to the delegating owner; requester ≠ approver for money-class commands | before automation | M–L | 0 (engine, server, dashboard) |
| A10 | Generated read commands with masking, admitted one by one to the F1 list (#387) | before automation | M | about 40–60 (entity commands) |
| A11 | Integration-event ADR (decision); build it at the first real cross-module handler | ADR before automation, build before scaling | S, then L | 0 now; about 150–300 for the build, which needs a budget ruling or a home outside the kernel |
| A12 | Single-process lock on the site database | before automation | S | 0 (server) |
| A13 | Fitness functions for module SQL access and cross-module `x-ref` targets | incremental | S | 0 (tests) |
| A14 | A seeded non-admin role and its assignment, if pilot 01 has staff who sign in; invite and suspend later | conditional, before first customer; otherwise before scaling | S–M | 0–20 |

**Reconciliation.**

- **FD-42/43:** A1–A6 belong to "clean up and stabilise" and the onboarding gate. None of them reorders the lanes, and AI items (A7–A11) stay after provisioning.
- **FD-52:** the qualified-name and money rules are global-by-design choices that cost nothing now.
- **FD-53:** EUR price books need money stored as `{amount, currency}` before a second currency is stored (inv:money-integer-rial-with-currency, `rev:money-representation`).
- **FD-54/55:** nothing here lets an agent publish, price or approve, and A7–A9 are the preconditions FD-55's conditions imply.
- **Release governance:** kernel-line items need the `core-change` label (F23), and A2, A11 and A14 need founder decisions.
