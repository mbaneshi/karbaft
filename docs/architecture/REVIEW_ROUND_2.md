# ground — Architecture Review, Round 2

> **Historical (2026-12-07).** Superseded where it conflicts by `ARCHITECTURE_BASELINE.md` (v1.0, approved FD-1); statements about gaps describe the code at that snapshot, many since closed. Names are from before FD-33 (`ground` → `karb`).

> Response to the external reviewer's Round 1 critique of `AUDIT.md`.
> Snapshot: `feat/phase-s2-agent` @ `98834a9` (PR #11 open), `dev` = `main` = `v0.1.0` @ `0acdcad`. Date: 2026-12-07.
> Read-only: no application code was changed.
> **Amended** the same day after the reviewer's response: see §M (decisions and amendments) and §N (H0 checklist). Sections A–L are kept as written, with superseded points marked **[amended §M]**.
> Tags: **[V]** verified in code · **[D]** documented only · **[I]** inference · **[R]** recommendation · **[U]** unknown / needs the product owner.
> Effort is in focused engineer-days (one developer working with coding agents), including tests.

---

## 0. Summary of positions

| # | Topic | Position | Agrees with reviewer? |
|---|---|---|---|
| A | Kernel invariants | 6 testable invariants; 3 real violations, all small | Yes, and sharpened |
| B | Query | Approach 1 (entity reads as generated read operations) + a shared *description* struct from approach 3. No Query trait yet | Partly: no output schemas, no `Operation` trait |
| C | Semantic types | Schema annotation `x-type` is the contract, one core registry implements it; newtypes optional sugar. Only `phone` now | Yes, narrower list |
| D | Agent authorization | Close the gap with **data, not mechanism**: default autonomy for writes becomes `Ask`. Add a proposer∩approver permission check and an event `cause` | Yes; adds a privilege-escalation finding |
| D | Changeset atomicity | All simulatable ops are local → one transaction. Rule: commands never call external services; side effects only via outbox. No compensation engine | **Disagree** that compensation is needed now |
| E | Retention vs immutable log | **Deleting a lead does not erase it.** PII is in `event_log.after`, hash-chained and trigger-protected, plus `outbox.body`. This is a **launch blocker**: it must be fixed before the first real lead | Yes, and raised to P0-before-first-lead |
| F | Runtime configurability | Custom fields cannot go in `data` (the typed round-trip strips unknown keys). Build an `extra` column + field-definition table when a CRM consumer needs it; entity types stay compile-time | Yes; disagree on L1-before-L2 |
| G | Design system | Field renderer registry + list columns from schema. Don't share tokens between admin and public yet | **Disagree** on shared tokens |
| H | Automation | Keep hooks + outbox. For time-based triggers, generalize the outbox into a due-job queue; for reactions, cursor-based handlers over `event_log`. No workflow engine | Yes |
| I | Launch | Real blockers: PII/retention, agent default-deny, backup, and media/menu/sitemap (scope decision) | Mostly; export is not a blocker |

---

## A. Kernel boundaries and invariants

### A.1 Every raw write outside the stores [V]
Found with a grep for `INSERT|UPDATE|DELETE` in non-test Rust:

| Write | Where | Category | Verdict |
|---|---|---|---|
| Entity rows + event | `entity/mod.rs:341,393,441` | Business state | ✓ The reference path |
| Settings row + revision + event | `settings/mod.rs:180-217` | Business config | ✓ (via `settings.update`) |
| Module enable flag | `module.rs:353` (boot reconcile), `:502` (`modules.set_enabled`) | Business config | ✓ via command; boot reconcile is infrastructure |
| Changeset row/status | `changeset.rs:306,651` | Governance state | ✓ in `BEGIN IMMEDIATE` + event (`changeset.proposed/applied/partial/rejected`) |
| **Notify settings written by `notify::link`** | `notify.rs:212-226` | **Business config** | ✗ **Violation**: bypasses `SettingsStore` validation; runs from the background poller, no command |
| Link codes | `notify.rs:93-189` | Infrastructure (ephemeral secret) | ✓ legitimately outside the event log (the code is a secret) |
| **User + role creation** | `auth.rs:261-268` | **Business state (who can act)** | ✗ **Violation**: no event row; only reachable from CLI |
| Sessions | `auth.rs:234,338` | Infrastructure | ✓ |
| Outbox rows | `outbox.rs:46` (enqueue, in caller's tx) | Side-effect intent | ✓ enqueue is part of the business tx |
| Outbox delivery state | `outbox.rs:96-161` | Infrastructure | ✓ deliberately unlogged (ruling S1-R2) |
| Agent messages | `agent/turn.rs:494` | Conversation (personal-ish) | ✓ deliberately unlogged (S2-R4) — but see E |
| Event log | `eventlog.rs:128` | Audit | ✓ only via `append` |

**Third violation (semantic, not a raw write)** [V]: `changeset.approve` applies ops one transaction each (`changeset.rs:699-719`), so a governed unit can end `partial`.

### A.2 What is central vs per-command [V]
- **Central in `Commands::run`** (`command.rs:204-237`): lookup, policy check, autonomy by actor kind.
- **Central in `EntityStore`**: validation, transaction, optimistic version, event append, hook in same tx (`entity/mod.rs:324-372`).
- **Left to each command**: anything a hand-written command does (`settings.update`, `notify.link_code`, `modules.set_enabled`, `changeset.*`, `page.set_block/add_block`). Each currently does the right thing by convention.
- **External side effects**: no command calls a provider directly [V: grep of command impls]. Lead creation enqueues a Bale message in-tx (`leads/src/lib.rs:70-77` → `notify::owner`). The agent turn calls the AI provider, but it is not a command.

### A.3 Proposed kernel invariants [R]
Each has a test that can be written today.

| ID | Invariant | Test |
|---|---|---|
| K1 | Every business-state mutation (entities, settings, module flags, users/roles, changesets) runs through a command and is **completely** audited in the **same** transaction (one or more events) **[amended §M]** | For each mutating command: every changed row is covered by an event; inject a failure after the write → logical state, events and outbox all unchanged |
| K2 | Infrastructure writes (sessions, link codes, outbox delivery, agent messages) never change business state | Behavioural tests per infrastructure path; a source grep for SQL writes on unclassified tables is a **supplementary** guard only **[amended §M]** |
| K3 | Commands never call external services; external effects are outbox rows enqueued in the command's transaction | Fake providers record calls; run every command; assert zero provider calls |
| K4 | An Agent actor cannot mutate state except through an approved changeset or a command whose autonomy is `Auto` | Agent ctx × every registered mutating command → only `Auto` ones succeed |
| K5 | Approval executes under the approver's identity and is checked against **both** the approver and the proposing principal | Low-privilege user's agent proposes an op the user lacks → admin approval is refused |
| K6 | Personal data leaves the entity row only in classified, erasable form | After the retention purge, a search of all tables for the lead's phone finds nothing |

K1 and K2 make the "infrastructure vs business" line the reviewer asked for explicit and enforceable. **Effort:** tests 1 day; fixing `notify::link` (`SettingsStore::put_in(tx)`) 0.5 day; user/role events 0.5 day.

---

## B. Query architecture

### B.1 Evidence [V]
- Reads today: `EntityStore::list/get` (`entity/mod.rs:276-321`), `SettingsStore::get`, raw SQL in `public.rs`/`pack.rs`.
- Permission checks for reads are hand-rolled in 3 routes (`api/entities.rs`, `api/settings.rs`, `api/modules.rs`).
- The agent has 3 hand-written read tools (`agent/turn.rs:196-328`).
- Generated CRUD commands already exist per entity (`entity/commands.rs`), so "generate operations from an `EntityDef`" is an established pattern.

### B.2 Options

| | 1. Permission-aware entity reads | 2. Query trait + registry | 3. Shared description, separate execution |
|---|---|---|---|
| Change | Generate `<type>.list` / `<type>.get` read operations per entity, like CRUD; a `ListSpec{filter: eq on declared fields, sort, limit, cursor, fields}` on `EntityStore` | New `trait Query`, `Queries` registry, routes, tool mapping | `OperationInfo{name, kind: Read\|Write, description, input_schema, permission, autonomy, exposure}` produced by both registries |
| Effort | 2–3 d | 4–6 d | +1 d on top of 1 or 2 |
| Reuse | `EntityStore::list/get`, CRUD generator, `list_for` | Command registry patterns | `command_tools` |
| Permissions | `<type>:read` checked in one place | Per query | n/a (descriptive) |
| Agent discovery | Tools generated from read ops | Same | One list for reads + writes |
| REST | Existing `/v1/entities` routes call the same function | New routes | `/v1/describe` |
| Filter/projection | Simple, declared fields only | Arbitrary | n/a |
| Field-level exposure | Per-field `x-exposure` from semantic types (C) | Same | Shown in description |
| Runtime custom fields | Works if `extra` fields are declared (F) | Same | Same |
| Risk | Can't express `business.summary`-style aggregates | Second registry with one consumer: premature | Low |

### B.3 Recommendation [R]
**Option 1 + the description struct from option 3.** No `Query` trait until a non-entity query (an aggregate such as `business.summary`) has two consumers. When that happens, it becomes a hand-written read operation in the same registry.

**Sensitive records stay hidden by default.** Add `Entity::AGENT_READ: AgentRead = None | Fields(&[...]) | All`, defaulting to `None`. Pages and posts become `All`. Leads stay `None`. Even with `All`, fields classified `personal` (C) are redacted before reaching the model.

**Counterargument:** the reviewer wants output schemas for queries. For entity reads the output *is* the entity schema, already published. Adding output schemas now duplicates it.

**Acceptance tests:**
- an agent lists posts and gets them; it cannot list leads (`command.not_found`, not `forbidden`, so leads don't leak as a capability);
- a human without `lead:read` gets 403 through both REST and the operation;
- `fields=["title"]` returns only titles;
- the 3 hand-written read tools are deleted with no test change in `agent_turn.rs` beyond tool names.

**Depends on:** C (exposure classification) for field-level redaction.

---

## C. Semantic field types (phone first)

### C.1 Evidence: phone logic exists in four places today [V]
1. `capability/sms.rs:31` `normalize_ir_mobile`: the canonical normalizer (Persian/Arabic digits, +98, separators).
2. `server/src/forms.rs:294`: the form calls it before intake.
3. `modules/leads/src/lib.rs:45-48` `is_normal_mobile`: a **separate** check of the canonical shape in `Lead::check`. A dashboard edit typed as `+98 912…` is rejected, not normalized, because normalization lives only in the form [I from the code path].
4. `capability/redact.rs:185`: redaction scans free text and reuses the normalizer.

### C.2 Separate four concepts [R]
| Concept | Example for phone | Lives in |
|---|---|---|
| Semantic type | `x-type: "phone"` | Schema annotation (the contract) |
| Storage type | canonical string `09xxxxxxxxx` in the JSON | Entity row |
| Presentation widget | `x-widget: "tel"`, or a table cell with a `tel:` link | Dashboard renderer registry (G) |
| Privacy class | `x-privacy: "personal"` (defaulted from the type, overridable) | Schema annotation; drives exposure (B), events (E), redaction |

### C.3 Smallest implementation [R]
- `core/src/semantic.rs` with a registry of `SemanticType{ name, normalize: fn(&str) -> Result<String, Code>, privacy: Privacy, describe: &str }`. Only `phone` is registered, and its normalizer is `normalize_ir_mobile`, moved here.
- `EntityDef::validate` (`entity/mod.rs:138`) walks the schema's `x-type` fields once at boot (precomputed pointer list), then normalizes those values before schema validation. **One normalizer serves form, dashboard, API and agent.** `is_normal_mobile` and the form's own call are deleted.
- Agent descriptions: the tool schema keeps `x-type`; `command_tools` appends "(Iranian mobile, any digit style)" from `describe`.
- Redaction: with `x-privacy: personal`, the value is replaced *by field* before any model call, in addition to the regex scan of free text (which stays for chat text).
- Dashboard: SchemaForm maps `x-type → widget` when `x-widget` is absent.

**Annotation vs Rust newtype.** A `Phone(String)` newtype gives compile-time safety, and its `JsonSchema` impl can emit `x-type: phone` and its `Deserialize` can normalize. But runtime custom fields (F) have no Rust type, so **the annotation must be the contract** and the registry the single implementation. A newtype may be added later as sugar that emits the annotation; it must not carry its own validation.

**Only `phone` now.** `money` arrives with the first invoice (ADR 0003 already decides integer rial). `date` with Jalali display follows ADR 0002. The others wait for a consumer.

**Effort:** 2 days.

**Acceptance tests:**
- `+۹۸ ۹۱۲ ۳۴۵ ۶۷۸۹` saved from the dashboard is stored as `09123456789`;
- the form and the API produce identical stored values;
- `grep is_normal_mobile` returns nothing;
- an agent read of an entity exposing a `personal` field shows `[PHONE_1]`.

**Risk:** normalizing before validation changes error pointers for existing tests (low).

---

## D. Agent authorization and changesets

### D.1 Evidence [V]
- Generated `create`/`update` and the `page.*` commands are `Autonomy::Auto` (`entity/commands.rs:~108-114`, `site/edit.rs:177,193`). An Agent actor reaching `Commands::run` would write directly. Only `run_turn` builds Agent contexts, and it only simulates.
- Approval replays each op through `Commands::run` with the **approver's** ctx (`changeset.rs:699-701`). Policy and autonomy are re-checked at execution ✓. Stale base versions are rejected (`:691`) ✓.
- Op events carry only the approver as actor. The proposer appears only in the `changeset.applied` event's payload (`:713, :729`). There is no per-event link to the changeset.
- At proposal time, the toolbox is filtered by the agent actor's permissions (`turn.rs:220-233`). **At approval, only the approver is checked.** A low-privilege user's agent can therefore get an admin to execute ops that user couldn't run [I, today moot because only the `admin` role exists].

### D.2 Design [R]
1. **Close the gap with data:** the default autonomy of generated `create`/`update` becomes `Ask` (`delete` is already `Ask`); `page.*` becomes `Ask`. An entity may opt into `Auto` explicitly. `Commands::run` then already returns `command.needs_approval` for an agent. Simulation keeps its explicit allowlist (`SIMULATED_COMMANDS`), so it accepts these `Ask` commands. Humans are unaffected (autonomy only gates Agent and Visitor).
   - *Why not "agents never write" in the engine:* I agree with the reviewer. Future business agents should run `Auto` commands, e.g. "create an internal draft". The invariant is K4: an agent cannot bypass autonomy and policy.
2. **Proposer ∩ approver:** store the proposing principal (the user behind the agent, already in `proposed_by`). At approval, require `policy.check(proposer_principal, perm)` as well as the approver's.
3. **Record both:** add `cause` (changeset id) to `Ctx` and an event column. Each applied op's event then reads "actor = approver, cause = changeset X proposed by agent:Y". This column changes the hash input, so bundle it with the chain-format change in E (one migration).
4. **Atomicity:** every simulatable op is a local DB write. Give `EntityStore` `create_in/update_in/delete_in(&mut SqliteConnection, …)`; `create` already threads its tx into the `on_created` hook, so this is a split, not a rewrite. Add `Commands::run_in(tx, …)` for commands that declare `TRANSACTIONAL = true`. Approve then runs all ops plus the status update in **one** `BEGIN IMMEDIATE`. `partial` disappears.
5. **External effects:** by K3 they are outbox rows inside that same transaction, delivered after commit, at-least-once, with idempotency key = outbox id. The reviewer's invoice/inventory/payment/confirmation example is therefore atomic for the first three local writes, and the confirmation is reliably sent afterwards.
   - **Where I disagree:** compensation is only needed when a command needs a *synchronous* external result inside the unit, e.g. charging a card. That arrives with payments (Zibal) and should be designed then, as a two-step state machine on the payment entity, not a general saga engine.

**Effort:** (1) 0.5 day; (2) 0.5 day; (3) 1 day, with E; (4) 2 days.

**Acceptance tests:**
- an agent ctx running `page.update` gets `command.needs_approval`;
- a 3-op changeset whose third op fails leaves logical state, events and outbox unchanged and the changeset `proposed` **[amended §M]**, with no `partial` status in the schema;
- each op event has `cause`;
- the low-privilege proposer case is refused (K5);
- an approval after a concurrent human edit returns `changeset.stale`.

**Depends on:** E for the event column.

---

## E. Retention, privacy and event history

### E.1 Where a lead's personal data lives [V unless marked]
| Place | Contains | Erasable today? |
|---|---|---|
| `leads_lead.data` | name, phone, message, page | Yes (delete command; no purge job) |
| `event_log.after` (create) and `before`/`after` (updates, delete) | **full lead JSON**, `eventlog.rs:108-145`, `entity/mod.rs:358-367` | **No**: the triggers forbid UPDATE/DELETE (migration 0003), and `before`/`after` are inputs to the hash chain, so erasure breaks `audit verify` |
| Revisions UI | reads `event_log` | same as above |
| `revisions` table | settings only, not leads | n/a |
| `outbox.body` | `owner_text`: name, phone, message in plaintext (`leads/src/lib.rs:50-60`) | No purge; rows stay after `sent` |
| Bale chat (external) | same message | Out of our control: must be stated in the privacy notice [R] |
| Logs | no payload logging found (form logs no visitor input) | ✓ |
| `agent_message` | the owner's chat text; leads are not readable by the agent | No retention; low risk |
| Exports | not built | n/a |
| Backups | full copies of all of the above | Depends on rotation [U] |

**Answer: no.** Deleting a lead today leaves its name, phone and message in the immutable event log and in the outbox, indefinitely.

### E.2 Options
| Option | How | Audit integrity | Effort |
|---|---|---|---|
| a. Crypto-shredding | Encrypt personal fields in event payloads with a per-record key; delete the key at retention (the unused `key_file` config could hold the master key) | Chain intact over ciphertext | 3–4 d; key management risk |
| b. Digest chain | Chain hashes `sha256(payload)` instead of the payload; payloads move to an erasable side table; `verify` reports "erased" rows as valid | Chain intact; erased payloads reported, not hidden | 2–3 d + chain-format migration |
| c. Classified payloads | For fields with `x-privacy: personal` (C), events record **that** the field changed, with no value and no digest **[amended §M: digest dropped]**; the row is the only copy. Purge = delete the row | Chain untouched; history shows "phone changed", not the value | 1.5–2 d |
| d. Purge row only | What the docs imply | — | **Insufficient** |

### E.3 Recommendation [R]
Choose **c**: it reuses C, needs no crypto and no chain-format change for personal data. Add a retention sweep:
- delete rows past `RETENTION_DAYS`, logging an event `lead.purged` with no payload;
- null `outbox.body` once a row is `sent` or `failed`;
- delete `agent_message` older than N days (an owner decision).

Run it daily from a supervised background task.

**Timing makes this a launch blocker.** There is no production lead data yet [U: confirm]. Under c, events written *before* the fix keep personal data forever. Under b, fixing later means rewriting a production chain. Changing the event format is cheap only **before the first real lead**, which is exactly the go-live acceptance criterion ("has recorded one real lead", `docs/roadmap/README.md:43`).

**Counterargument:** losing values from history means "restore an old version" can't bring back a deleted phone number. That is acceptable, and arguably correct, for personal data.

**Effort:** ~3 days including the sweep.

**Acceptance test (K6):** create a lead, edit its phone, run the sweep past its retention date. A search for the phone across every table returns nothing, and `audit verify` stays OK.

**Depends on:** C (classification); D(3) if the `cause` column is bundled into the same migration.

---

## F. Runtime configurability

### F.1 Mapping [V]
| Level | Today |
|---|---|
| L0 Content | Pages, posts, blocks, records, settings values: **yes** |
| L1 Presentation | Theme tokens (4), template override from disk: **partial**. No columns, layouts or form arrangement |
| L2 Structure | **None** |
| L3 Behavior | **None** (hooks are Rust) |
| L4 Execution | Compile-time crates (by design) |

### F.2 Key evidence for ADR 0010 [V]
`EntityDef::validate` runs a **typed round-trip** (`entity/mod.rs:147`, `canonical`). Serde ignores unknown keys by default, so **any custom field stored in `data` would be silently dropped on save.** ADR 0010's "JSON column on that table" must therefore be a *separate* `extra` column, not `data`.

### F.3 Options
| Option | Verdict |
|---|---|
| Custom fields inside `data` | ✗ conflicts with the typed round-trip |
| **`extra` JSON column + `custom_field(entity, key, x-type, label, required, indexed)` table** | ✓ The runtime schema is merged into the published entity schema at read time, so dashboard, API and agent discover the fields automatically. Validated with jsonschema plus the semantic registry (C). Export = include `extra`. Permissions = inherit the entity's, plus `x-privacy` |
| Generated columns for indexed custom fields | ✓ as an add-on: SQLite allows `ALTER TABLE … ADD COLUMN … GENERATED ALWAYS AS (json_extract(extra,'$.k')) VIRTUAL` + index; no table rebuild |
| EAV metadata/value tables | ✗ ADR 0010 rejects it, rightly |
| Fully runtime entity types | ✗ for now: needs runtime validation, hooks and checks without Rust, i.e. L3 by the back door |

### F.4 Recommendation [R]
Nothing in F before launch. Build the `extra` column when the first CRM-type consumer asks for a field (estimate 4–5 d). Entity types, hooks, checks and accounting logic stay compile-time.

**Disagreement:** the reviewer puts L1 before limited L2. With the evidence above, limited L2 (custom fields) is *cheaper* than L1 (configurable views need components that don't exist yet, see G). Order them by consumer demand, not by level.

---

## G. Design system evolution

**Evidence [V]:**
- one `SchemaForm` with an if-chain dispatch over 8 widgets;
- the list view shows title + Jalali date only;
- `x-labels` is emitted but ignored;
- no `@media` anywhere;
- separate admin (5) and public (4) token sets.

**Minimal steps [R], in order:**
1. **Renderer registry** keyed by `x-widget`, then `x-type`, then JSON type, with two modes: `edit` and `display`. This replaces the if-chain. Display renderers give Jalali dates, Persian digits, `tel:` links, enum labels from `x-labels`, and (later) toman. 1.5 d.
2. **List columns from schema:** `x-list: true` on fields (default: the title field + `updated_at`), rendered with display renderers; sort on declared fields via B's `ListSpec`. 1 d.
3. **Responsive shell:** collapse the nav below ~48rem and make tables scroll; add a skip link and focus-visible styles. 1 d.
4. **Later, with a consumer:** a view definition `{query, columns, filters, actions → command names}` stored as a settings group (so it is versioned and agent-editable through changesets). This is where an agent "builds a dashboard".

**Shared with minijinja:** the *contracts* (semantic types, the formatting rules for Jalali/Persian digits/toman, block schemas) should be one Rust formatting module exposed to templates as filters. Svelte keeps its own implementation, with **shared test vectors** (a JSON file of input → expected output) that both test suites read.

**Disagreement:** I would **not** unify admin and public design tokens now. The public theme is the business's brand and the dashboard is our tool. Sharing creates coupling with no current consumer.

---

## H. Events and automation

| | 1. Hooks + outbox (today) | 2. Durable event-triggered handlers | 3. Workflow engine |
|---|---|---|---|
| New lead → owner notified | ✓ done: `on_created` enqueues in-tx, so the notification is never lost and never sent for a rolled-back lead [V] | Possible; adds nothing here | Overkill |
| Overdue invoice → reminder | ✗ no time trigger | Needs a scheduler too | ✓ but costly |

**Minimum semantics for the invoice case [R]:**
- **Due jobs:** the outbox already has lease, backoff, attempts and at-least-once delivery [V]. Generalize it to `job(kind, due_at, payload)` with internal handlers alongside external channels. "Check invoice X on its due date" is one row enqueued in the invoice's create transaction. The handler re-reads state (idempotent: an already-paid invoice is a no-op) and enqueues the SMS with key `reminder:<invoice>:<n>`.
- **Reactions (when needed):** handlers consume `event_log` by `seq` cursor. Each handler stores its cursor **in the same transaction as its effects**, so local effects are exactly-once and crash-safe; external effects go through the outbox (K3). Recursion is bounded by a `cause` depth (D3), e.g. at most 3.
- The **retention sweep** (E) is the first consumer of a periodic job, so the due-job queue might land with E rather than wait for invoices. Effort: 2 d.
- **Supervision:** background tasks restart on panic with backoff. 0.5 d.

**Recommendation:** stay on option 1. Add due jobs when retention or invoices need them, and cursor handlers when a second reaction consumer appears. No workflow engine.

---

## I. Launch reconciliation (go-live 2027-01-03)

The go-live criterion [D: `docs/roadmap/README.md:43`]: the first business's site runs on `ground` and has recorded one real lead. Documented row 1a scope: content, media, menu, sitemap, thin intake, lead list, one Bale message per lead.

| Item | Class | Status |
|---|---|---|
| PII out of the immutable log + retention sweep (E) | **Production blocker** (before the first real lead) | Not built |
| Agent default-deny (D1) | **Production blocker** (security; S2 merges with it) | Not built |
| Online backup + tested restore (`VACUUM INTO`) | **Production blocker** (real data) | Not built |
| Background task supervision | Production blocker (light) | Not built |
| Media (images), menu | **Documented commitment** (row 1a) | Not built: needs owner confirmation |
| Sitemap | Documented commitment; cheap (0.5 d) | Not built |
| Export (ADR 0017) | Documented, but not needed for one lead; backup covers recovery | Defer to W |
| Kavenegar SMS, OTP login, payments | Row 1b / later | Not blockers |
| Changeset atomicity, Query, semantic `phone` | Kernel improvements | P1 |
| Custom fields, views, jobs, reactions | Platform | P2 |
| Runtime entities, workflow engine, autonomous agents, marketplace | Future | P3 |

---

## J. PR sequence (each independently reviewable)

| # | PR | Effort | Depends on | Acceptance |
|---|---|---|---|---|
| 1 | Agent default-deny: generated create/update + `page.*` → `Ask`; simulation allowlist unchanged | 0.5 d | — | K4 test; S2 exit test still green |
| 2 | Kernel invariant tests K1–K3 + fix `notify::link` (`put_in(tx)`) + user/role events | 2 d | — | K1–K3 |
| 3 | Semantic `phone`: `x-type`, `x-privacy`, core registry, single normalizer, dashboard widget | 2 d | — | C tests |
| 4 | Personal fields omitted from event payloads (changed-field list only) + `cause` column **[amended §M]** | 2 d | 3 | E/K6 partial, D3 |
| 5 | Retention sweep + outbox body nulling + supervised periodic task | 1.5 d | 4 | K6 end-to-end |
| 6 | `ground backup` (`VACUUM INTO`) + restore runbook + restore test | 1 d | — | Restore round-trip test |
| 7 | Atomic changeset apply (`*_in(tx)`, `run_in`) + proposer∩approver check | 2.5 d | 1 | D tests; `partial` removed |
| 8 | Sitemap (+ media and menu if confirmed) | 0.5 d (+3–5 d) | owner | — |
| 9 | Entity reads as operations + `AGENT_READ` + `/v1/describe`; delete hand-written read tools | 3 d | 3 | B tests |
| 10 | Renderer registry, list columns, responsive shell | 3.5 d | 3 | vitest + manual mobile check |
| 11 | Docs reconciliation: PRIMITIVES status, waves ↔ phases map, KERNEL promotions | 0.5 d | — | — |

PRs 1–6 (≈9 d) before go-live; then 7–8; 9–11 after. PR #11 (S2) should merge first, with PR 1 immediately after (or folded into #11).

---

## K. Decisions that need the product owner

1. **Is any real (non-demo) data in a `ground` database today?** If not, E can change the event format freely. [U]
2. **Go-live scope:** are media upload and menus must-haves for the first business's site, or can they slip with the "cut row 1a in half" rule?
3. **Retention policy:** is 730 days a legal requirement or our default? Is erasure on request needed (a visitor asks to be forgotten)? What retention applies to agent chats and to backups?
4. **The reviewer's four product questions** (what ground becomes; who customizes; deployment model; agent autonomy). The code supports any answer for the next ~3 weeks. Question 4 matters first: if agents should act autonomously soon, PR 1's `Ask` default needs an explicit per-command `Auto` list instead.
5. **Is the external Bale message acceptable** as an unrecallable copy of personal data? (Privacy-notice wording.)

---

## L. Where I disagree with the reviewer (summary)
1. **Compensation/sagas are not needed now** (D5): local atomicity plus outbox-only side effects covers every current and near-term case. Design compensation with payments, per entity.
2. **No query output schemas, no `Operation` trait** (B): the entity schema is the output, and a description struct gives uniform discovery without a second abstraction.
3. **L2 before L1** where a consumer asks (F): custom fields are cheaper than configurable views.
4. **No shared admin/public tokens yet** (G).
5. **Retention is more urgent than the reviewer framed it** (E): it must land before the first real lead, not just "before launch", because the log is immutable.
6. **The semantic-type list should be one item long** (C): `phone` now, `money` with invoices.
7. **Seven primitives is fine, with one caveat:** Capability is closer to runtime infrastructure (Layer 1) than a domain primitive, since businesses never define capabilities, only modules do. I'd keep it in the list for discoverability but expect it to change least.

---

## M. Decisions and amendments after the reviewer's response

The reviewer accepted A–L, with the amendments below. I have checked each one against the code, and the evidence column notes where it changes the plan.

| # | Amendment | Accepted? | Evidence / effect |
|---|---|---|---|
| M1 | **No salted digests of personal values.** Events for personal fields record only *which* fields changed | **Yes.** A digest of an 11-digit mobile number is brute-forceable in seconds, even with a stored salt | Simplifies PR 4: no salt handling |
| M2 | **Free text is personal by default.** | **Yes.** `Lead.message` (2000 chars) and `Lead.name` are personal [V `leads/src/lib.rs:29-36`] | For leads, only `page` and `status` keep values in events. `x-privacy` defaults: `phone`, `name`, free text → `personal`; slug/status/enum → `none` |
| M3 | **Audit log ≠ revision store** | **Yes in principle; build only half now.** Evidence: entity revisions and restore are *derived from* `event_log.after` [V `entity/mod.rs:219-255`]. After M1, lead revisions show "phone changed" and can't restore the old phone. Pages and posts (no personal fields) keep full restore from the log | **Disagree on timing:** a separate erasable revision table has no consumer before CRM. For H0, the log remains the revision source for non-personal fields; the split comes with CRM (H2) |
| M4 | **Physical erasure:** WAL, free pages, backups, external copies | **Yes; this is new evidence.** The database runs WAL with **no `secure_delete`** and no `auto_vacuum` [V `db.rs:13-20`]. Deleted rows stay in free pages and in the WAL until overwritten | Add `secure_delete = ON` to the connect options (SQLite zeroes freed content); run `wal_checkpoint(TRUNCATE)` after each purge. Backups via `VACUUM INTO` contain no free pages, but they do contain live data: retention promise = retention + backup rotation window, and that must be stated. **Bale:** the copy in the owner's chat is outside our control; state it in the privacy notice |
| M5 | Changeset payloads and agent messages | **Checked.** Changeset ops can only be page operations [V `changeset.rs:31-36`], and the agent cannot read leads. The residual is personal data the *owner* types into chat (`agent_message`, the 200-char changeset summary) | Retention for `agent_message` and decided changesets: an owner decision (§N, D3) |
| M6 | **No chain rewrite without owner approval** | **Yes, and M1 makes a rewrite unnecessary.** New events simply omit personal values; old events are untouched. The `cause` column joins the hash only when non-null, so existing rows verify unchanged | If any real data exists, its old events still hold personal data: the owner decides whether to keep them, or reset if they are demo-only |
| M7 | **"Complete erasure" claim:** acceptance tests must not say "search returns nothing" | **Yes.** K6 is restated: no personal value remains in any **live table or WAL after checkpoint**; backups and external copies are covered by documented rotation, not by a test | — |
| M8 | **Query stays a concept;** the description struct should describe outputs by reference | **Yes.** `OperationInfo.output = {entity: "page", projection?, redacted: [...], paginated: bool}` refers to the entity schema; no copy | Fine with B; no extra effort now |
| M9 | **K1 = complete atomic audit,** not "exactly one event"; rollback = logical equivalence; grep is supplementary | **Yes.** Applied in §A.3 and §D | — |
| M10 | **Permission ≠ autonomy ≠ business policy ≠ approval;** no privilege borrowing; the proposer∩approver intersection is the current default | **Yes** | Future delegation ("a salesperson requests a discount a manager grants") becomes an explicit approval request with its own permission, not a widened intersection |
| M11 | **Custom fields:** not before launch; when built, they are governed and versioned (adding a field is a command with an event) and the lifecycle table is answered first | **Yes** | Natural home for definitions: a settings-like versioned store, already validated, event-logged and editable through changesets |
| M12 | **Five layers:** Runtime / Modules / Packs / Configuration / Instance | **Yes as vocabulary.** The repo already has four: kernel crates, module crates, `packs/`, settings, plus the instance DB. What's missing is configuration export/import (CLAUDE.md "export manifest") | Recorded as the target model, nothing to build in H0 |
| M13 | **Horizons H0–H3 replace "PRs 1–11 in one run"** | **Yes.** Mapping: H0 = PRs 1–6 + supervision; H1 = 7, 9, 10, 11 + semantic renderers; H2 = custom fields, references, config export, due jobs; H3 = business modules | CRM as the first platform consumer after CMS: agree; it matches archetype A1 (professional services) already chosen |

**Remaining disagreements:** only M3 timing (separate revision store deferred to H2). Nothing else in the response is contradicted by the code.

---

## N. H0 checklist: production safety, before the first real lead

Scope is deliberately narrow. **No application code starts until the owner approves.**

### Owner decisions that gate H0
- [ ] **D1** Does any `ground` database hold real (non-demo) data? Decides whether old events need a decision (M6)
- [ ] **D2** Is the 730-day lead retention a legal/contractual requirement or our default? Is erasure on request needed now?
- [ ] **D3** Retention for agent chats, decided changesets and backups (proposal: chats 90 d, changesets 365 d, backups 30 d rotation)
- [ ] **D4** Go-live scope: media and menus must-have? (sitemap is 0.5 d either way)

### PRs (each one independently reviewable, in order)
| # | PR | Done when |
|---|---|---|
| H0-1 | **Agent default-deny:** generated create/update and `page.*` → `Ask`; simulation allowlist unchanged | Agent ctx running any of those → `command.needs_approval`; S2 exit test green; humans unaffected |
| H0-2 | **Privacy classification, safe by default (O2):** event payloads are an **allowlist**: `Entity::AUDIT_VALUES: &[&str]` (default empty = only changed field *names* are logged); `phone` semantic type + single normalizer (C) | A new entity with no annotation logs no values; Page/Post list their fields; lead fields are not listed; one phone normalizer; dashboard `+98…` input stored canonical |
| H0-3 | **Safe event payloads:** personal fields omitted from `before`/`after`, `changed` list recorded; `cause` column (hash-compatible, M6) | Lead create/update/delete events contain no name/phone/message; `audit verify` green on old and new rows; page revisions still restore |
| H0-4 | **Retention sweep + best-effort physical cleanup (O3, no forensic-erasure claim):** daily purge past `RETENTION_DAYS` (event `lead.purged`, no payload); null `outbox.body` once sent/failed; agent-message and changeset retention per D3; `secure_delete=ON`; `wal_checkpoint(TRUNCATE)` after purge | K6 (M7): no personal value of a purged lead in any live table or in the WAL after checkpoint |
| H0-5 | **Supervised background tasks:** restart on panic with backoff; the sweep runs as one of them | A panicking task restarts; a test proves the outbox worker survives a forced panic |
| H0-6 | **Backup + tested restore:** `ground backup <file>` via `VACUUM INTO`; restore runbook in `deploy/README.md`; rotation per D3 | Round-trip test: backup → fresh dir → `serve` → same pages, leads, and a green `audit verify` |
| H0-7 | **Kernel invariant tests K1–K5** + fix `notify::link` through `SettingsStore` + event-logged user/role creation | Tests as in §A.3 (amended) |
| H0-8 | **Privacy notice text** (Persian) covering retention, backups, and the Bale copy | Reviewed by the owner |

Effort ≈ 9–10 days. H0-1 can merge with or right after PR #11. H0-2 → H0-3 → H0-4 are sequential; H0-5, H0-6 and H0-7 are independent.

### Explicitly out of H0
Generated read operations, the operation description, atomic changesets, custom fields, views, due jobs, Kavenegar, payments, export.

---

## O. Owner decisions (2026-12-07) and follow-ups

### O1. Decisions received
- **Real data:** investigate first. Result in O4.
- **Retention:** 730 days is **our configurable default**, not a legal requirement. The reviewer recommends supporting erasure on request from the start. That is still an open owner decision; it would add a `lead.erase` command (≈1 d) to H0-4.
- **Go-live scope (media, menus):** **decide from the first client's needs**; sitemap stays cheap either way.
- **Housekeeping approved:** commit these documents on a docs branch; inspect the S2 notes before any deletion. **Not approved:** stopping the demo server (it stays up).

### O2. Privacy defaults to safe (reviewer concern 1): accepted
The classification is inverted. Instead of "omit fields marked personal" (a forgotten annotation leaks), event payloads carry **only allowlisted field values** (`AUDIT_VALUES`). Everything else is logged as a changed field name. `x-privacy` still drives redaction and exposure, but the event log no longer depends on it being complete.

### O3. No forensic-erasure promise (reviewer concern 2): accepted
`secure_delete` and WAL truncation reduce what a database file holds. They do not control filesystem snapshots, SSD wear-levelling, backups taken earlier, or copies in Bale. Docs and the privacy notice will say "deleted from the application and its database after N days; backups age out after M days". Acceptance tests check logical absence plus the checkpointed WAL, nothing stronger.

### O4. Database inventory (read-only; no values printed, nothing modified)
| Location | Environment | Build | Leads | Personal data in events / outbox | Intake reachable? | Classification |
|---|---|---|---|---|---|---|
| Staging server, live DB (staging container) | Staging | `9840d09` (healthz commit, before Phase E/S1): migrations 1–3 | No leads table | 0 events, no outbox | No form route in this build; port published only on a private-network (tailnet) address | **No visitor data.** Only the admin user (username + Argon2 hash) |
| Staging server-side backup and its nightly mirror on the developer machine | Staging backups | same | none | none | — | Same as above |
| Session scratch `demo/` (serves `:8090`) | Local demo | migrations 1–4 | none | none | Loopback only | Demo |
| Session scratch `smoke/` | Local test | migrations 1–4 | none | none | Not running | Demo |
| Session scratch `s1-smoke/` | Local test, created by the S1 smoke run on 2026-12-06 | migrations 1–7 | **1** (created by `visitor` via the form) | 1 lead event **with** payload; outbox empty | Not running | **Uncertain.** It was entered during testing, but the phone does not match an obviously synthetic pattern, so it is treated as potentially real per the owner's rule. Ephemeral scratch; deletion only with the owner's OK |

No other `ground.db` exists on this machine. No other deployment is known from local evidence (deploy scripts, launchd, ssh targets) [I]. **Conclusion:** no production event log contains visitor personal data, so H0-3 needs **no remediation of existing rows**. The reviewer's concern 3 is resolved by evidence, not assumed away. Before staging is upgraded to an S1+ build, H0-3 should already be in, otherwise staging starts accruing lead payloads.

### O5. Approved (2026-12-07): the architecture review is closed
- The amended Round 2 review is accepted, including the allowlisted event payloads (O2).
- 730 days is a configurable default, not a confirmed legal requirement.
- **Erasure on request joins H0:** a `lead.erase` command (permission `lead:erase`, `Ask` for agents) deletes the row, nulls its outbox bodies and logs `lead.erased` with no payload. It is added to H0-4.
- The separate revision store is deferred until a consumer needs it.
- The kernel is preserved; no new abstractions in H0.
- **Deployment gate (a release condition, not a reminder):** no build that accepts leads is deployed until privacy-safe event payloads (H0-3) are implemented and verified. `deploy/deploy.sh` enforces it: it refuses a tree that contains the leads module but not the H0-3 privacy test. Staging is not exposed publicly before the H0 checks pass.
- **Out of scope for H0:** CRM, ERP, workflow engine, configurable screens, a new plugin architecture.
- **Housekeeping:** S2 deferred findings are tracked in issue #13; the S2 notes and the uncertain smoke-test database were deleted; the demo server was stopped.
