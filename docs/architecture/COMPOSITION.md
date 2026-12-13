# ground — Component model and composition (research)

> **Superseded where it conflicts by `ARCHITECTURE_BASELINE.md` (v1.0, approved FD-1).** Kept as the research record. Names are from before FD-33 (`ground` → `karb`).

> Research, not a plan. It does not change H0. Snapshot `feat/phase-s2-agent` @ `98834a9`.
> Tags: **[V]** verified in code · **[D]** documented · **[I]** inference · **[R]** recommendation · **[U]** unknown.

## 0. Answer in one paragraph

ground already has a composition grammar; it was never written down. **JSON Schema with `x-*` annotations is the shared type language.** Named registries (commands, entities, settings groups, blocks, capabilities, modules) are the components. The **connections are string names resolved through those registries.** What is inconsistent is *when* each connection is checked:
- at boot (capabilities, modules);
- at save (blocks);
- at use (the form's intake target);
- never (widgets, `x-labels`).

What is missing is a few declarations that make the dependency graph derivable, not new runtime machinery. The minimal grammar (§6) is:
- seven nouns;
- five binding kinds, one fewer than the reviewer's six, because a reference is a field type;
- one rule: every binding names a registered identifier, is validated when activated, and is re-checked under policy when executed.

---

## 1. Existing component model

### 1.1 Anatomy by component kind [V]
| Kind | Identity | Meaning (humans / agents) | Input contract | Output contract | Configuration | Dependencies | Permission | Version | Implementation |
|---|---|---|---|---|---|---|---|---|---|
| Entity | `TYPE` (`page`, `lead`) | `LABEL` (Persian) / — | JSON Schema from struct | same schema | none (runtime) | module | `<type>:read/write/intake` | — | struct + `check` + `on_created` |
| Command | `NAME` (`page.set_block`) | — / `DESCRIPTION` (English) | `Input: JsonSchema` | `Output: Serialize`, **not described** (`command.rs:120-121`) | none | implicit | `PERMISSION` + `AUTONOMY` | — | `execute` |
| Generated CRUD | `<type>.create…` | derived | entity schema | `{id, version}` | — | entity | derived | — | `entity/commands.rs` |
| Settings group | `GROUP` | label / — | schema | same | **the row is the configuration** | — | `settings:*` | int version per row | struct + consumers |
| Public block | `type_` (`hero`) | Persian `label` / — | props schema (`deny_unknown_fields`) | HTML | page props | template file | via page | — | `blocks/<t>.html` (overridable) |
| Dashboard widget | `x-widget` string | — | field schema | edited value | **chosen in Rust annotations** | — | — | — | `.svelte` + if-chain (`SchemaForm.svelte:44-100`) |
| Capability | seam name (`sms`, `ai`) | — | trait | trait | TOML (`[[ai]]`) | — | via commands | — | provider crate, contract suite |
| Module | `id` | `label` | — | — | enabled flag | `requires` (capabilities) | `modules:*` | `version`, `kernel` (**unused**) | crate |
| Agent tool | command name `.`→`__` | command description | input schema | **text** | — | command | via `list_for` | — | derived (`agent/tools.rs`) |
| Pack | `id` | — | pack JSON (`deny_unknown_fields`) | — | — | theme, brain, pages | CLI | `version` (**unused**) | `pack.rs` |

### 1.2 Observations
- **Shared vocabulary already exists:** name, label/description, JSON Schema, permission. Every kind uses some of it, and the API exposes most of it (`/v1/commands`, `/v1/modules`, `/v1/schema`) [V].
- **Meaning is split by audience.** Entities and blocks carry Persian labels for humans; commands carry English descriptions for agents. Neither carries both. An agent reading `/v1/modules` sees `"label": "سرنخ"` and no description [V].
- **Output contracts are typed in Rust but never published** (`type Output: Serialize`). This confirms the reviewer's point in §M8: the description should reference an output schema, which `schemars` can generate when `Output: JsonSchema`.
- **Versions exist only where nothing reads them** (module, pack) [V]. Components that change shape (entities, blocks, settings) have no contract version.
- **Configuration sometimes lives inside the implementation:** widgets are selected by `x-widget` in Rust source, so a business can't change a field's presentation without a release.
- **Don't force a universal trait.** The kinds differ in lifecycle (boot vs per-row vs per-request) and in executor (Rust vs Svelte vs minijinja). The common part is the *description format*, not behaviour [R].

---

## 2. Type system trace

### 2.1 How a field's type travels [V]
```
Rust struct field ──serde──► JSON in `data` TEXT column (SQLite has no field types)
      │
      └─schemars──► JSON Schema (+ x-label, x-widget, x-labels, x-blocks)
                      ├─► jsonschema validation on write (entity/mod.rs:138-158)
                      ├─► /v1/modules → SchemaForm.widgetFor (x-widget | enum | type) → widget
                      ├─► list_for → agent tool parameters ($schema/title stripped)
                      └─► (nothing) → capabilities: sms uses its own normalize_ir_mobile
```

### 2.2 Duplications and unchecked contracts [V]
| What | Where it lives | Problem |
|---|---|---|
| Phone | `sms.rs:31` normalizer; `leads::is_normal_mobile`; the form's call; the redaction scanner | 4 implementations of one meaning (Round 2 §C) |
| Widget vocabulary | TS `WIDGETS` list vs Rust `x-widget` strings | **Unchecked:** an unknown name silently renders as text (`SchemaForm.svelte:47-56`) |
| Enum labels | `x-labels` emitted in Rust | Never read: the dashboard shows `new/won/lost` |
| Error codes | Rust strings ↔ `messages.ts` Persian map | Matched by tests only |
| Block props | Rust props struct ↔ field names used in the minijinja template | Unchecked: a renamed prop renders empty |
| Dates | TS `Intl` persian calendar only | No server-side Jalali, so public pages and Bale messages differ |

### 2.3 Recommendation [R]
**The JSON Schema document is the type system; extend its vocabulary, not the languages.**
- `x-type` names a semantic type from a registry (`phone`, `money`, `date`, `ref`). Parameters are sibling keys: `x-currency: "IRR"`, `x-ref: "customer"`.
- The **Rust** semantic registry owns normalization and validation. The **TS** renderer registry owns presentation. Both are keyed by the same names.
- **Shared test vectors** (one JSON file of input → canonical → display) keep them honest without coupling the implementations.
- A **boot-time check** rejects any schema whose `x-type` or `x-widget` isn't registered. This turns today's silent fallback into a startup error.

**Disagreement with the reviewer:** `Money<IRR>` and `Reference<Customer>` as *generic types across layers* would need Rust newtypes, TS generics, schema conventions and an agent explanation, i.e. four encodings to keep in sync. One annotation (`x-type: money` + `x-currency`, `x-type: ref` + `x-ref`) checked at the validation boundary gives the same protection, including "a customer reference must not receive a product id", because the reference validator checks that the id exists in `x-ref`'s table.

---

## 3. Connections: what exists and how each is checked

| Connection | Exists as | Type-checked? | Validated when | Permission | Failure behaviour | Versioned? |
|---|---|---|---|---|---|---|
| A. Reference (field → entity) | **None.** The lead's `page` is a slug string; the form block's `target` is a type-name string | No | — | — | Dangling silently | No |
| B. Composition (op output → op input) | **Only inside changesets:** each queued op's `version` is filled from the simulated output of the previous op (`turn.rs` `chain_version`) | Hand-coded | At simulation | Each op re-checked at approval | Whole changeset refused if stale | No |
| C. Data binding (field → UI) | `SchemaForm.widgetFor` at runtime | Partially (JSON type) | **Never**: unknown widget → text | Route-level read check | Silent fallback | No |
| D. Action binding (UI → command) | CRUD routes + `runCommand` (one caller: BaleLink) | Server validates input | At execution | `Commands::run` ✓ | Problem JSON with pointers ✓ | No |
| E. Event binding (event → handler) | `Entity::on_created` (compile-time, in-tx) → outbox; `Bus` → `live.rs` only | Rust types | Compile time | Runs as the triggering actor | Outbox retries ✓; Bus lossy | No |
| F. Capability binding (contract → provider) | `Capabilities` fields per seam, ordered failover, contract suites | **Yes:** trait + contract tests | **Boot**: module `requires` checked by `caps.has` (`module.rs:332`) | via commands | Typed errors (Auth/Quota/Unavailable…) drive failover ✓ | No |
| G. Module dependency | `requires` = capability names; `provides` parsed, unused | Name only | Boot | — | Module disabled with a reason ✓ | `kernel` range **unused** |
| H. Public form → intake command | Block prop `target` resolved at submission (`forms.rs:230-248`) | No | **At visitor submission** | Visitor may run only `<target>.intake` ✓ | A page can publish a form pointing at a disabled or unknown target, and visitors get an error | No |

**Pattern:** F is the best-formed connection in the system: a named contract, implementations proved by a shared suite, checked at boot, with failure semantics that drive substitution. **It is the template for the rest.** H is the worst: configuration (page props) binds to a code name and is checked only when a stranger uses it. [R] Validate block bindings at save/approve. Logged as a follow-up for issue #13.

---

## 4. Definition, implementation, configuration

| Kind | Definition | Implementation | Configuration | Separated? |
|---|---|---|---|---|
| Public block | props schema | template (overridable) | page props | **Yes: the cleanest example** |
| Settings group | struct schema | consumers in code | the versioned row | Yes |
| Capability | trait + contract suite | provider crate | TOML (`[[ai]]` order) | Yes; configuration needs a restart |
| Entity | struct schema | `check`, hooks | — | No configuration surface (custom fields = H2) |
| Widget | implicit (TS union) | `.svelte` | `x-widget` **in Rust source** | **No**: configuration lives in code |
| Command | input schema + autonomy | `execute` | — | No parameters (e.g. limits are constants) |

**Where configuration ends and extension begins [R]:** configuration may only **choose among registered names and set declared parameters**:
- which renderer, which columns;
- which operation a button calls;
- which event triggers which registered handler, with what limits;
- the value of a policy parameter.

Introducing a **new name**, i.e. a type, renderer, operation, handler, capability or provider, is extension and needs a release. This is the same line as Round 2's "parameters and bindings, not formulas", now stated per component.

Authorized agents configure through the existing route: configuration documents are versioned settings-like rows, so an agent's change is a changeset (simulate → preview → approve). No new mechanism is needed, only new simulatable commands per configuration kind.

---

## 5. Dependency introspection

Most of the graph is derivable from existing registries [V/I]:

| Edge | Source today |
|---|---|
| module → entity, command | `ModuleRegistry`, `ModuleBuilder` |
| module → capability | `requires` |
| command → permission, autonomy | `Commands` |
| role → command (who can execute) | `list_for(actor)` per role |
| entity → intake fields | `INTAKE_FIELDS` |
| page → block types, form targets | data scan of `site_page.doc` |
| **command → entities it touches** | **missing** for hand-written commands (generated ones are known) |
| **command / hook → capabilities it uses** | **missing**: e.g. `lead.on_created → notify → messenger` is invisible |
| view → operation | n/a (no views yet) |

**Answerable today:**
- "which roles/agents can run X": yes;
- "what breaks if module M is removed": its entities and commands, plus pages whose forms target them; **not** hooks' capability use;
- "is a proposed page valid": yes, via simulation.

**[R] Two const declarations close the gap:**
- `Command::TOUCHES: &[&str]` (entity types) and `Command::USES: &[&str]` (capabilities), plus the same two on `Entity` for hooks;
- a `GET /v1/describe` that returns nodes and edges computed at request time.

No graph database or graph engine is needed. A test asserts that the declarations match reality: a `USES` that omits `messenger` fails when the fake messenger records a call.

---

## 6. Proposed minimal composition grammar [R]

**Nouns (registered, named):** Type · Entity · Operation (read | write) · Event · Capability · Renderer · Module.

**Bindings (five kinds):**
1. **field → Type**: `x-type` (+ parameters). *A reference is the type `ref` with `x-ref: <entity>`*, so the reviewer's connection A collapses into this one.
2. **renderer slot → read Operation**: a view's data source.
3. **UI action / handler step → write Operation**: action binding; also automation steps.
4. **Event → handler**: a durable cursor or due-job (Round 2 §H), naming a registered handler or a write operation with parameters.
5. **Operation → Capability**: declared `USES`; a provider is chosen by configuration order.

Plus a structural relation, **Module requires Capability | Module**, checked at boot.

**Rules:**
- R1 A binding names registered identifiers only, never table names, SQL, component paths or code.
- R2 Bindings are validated when **activated**: boot for code, save/approve for configuration. Activation of an invalid binding is impossible, not merely warned about.
- R3 Every execution re-checks policy and autonomy for the *executing* actor; a binding grants nothing.
- R4 Type compatibility is name equality of `x-type` (plus `x-ref` target). No subtyping or coercion.
- R5 Output-to-input wiring between operations exists only inside a changeset or an automation's fixed shape (query → for each → command). There is no free-form composition operator.
- R6 Configuration documents are versioned business state: changed by commands, event-logged, previewable.
- R7 Identifiers are stable. Labels change freely; `x-type`, entity `TYPE`, operation names and field keys don't, without a migration.

**Disagreement:** the reviewer's connection B (functional composition, `g∘f`) as a general mechanism. In practice it becomes a dataflow language, and R5 is enough for every scenario below. Revisit only when a real configuration can't be expressed as query → for each → command.

---

## 7. Composition experiments

Each table says what is **native Rust** (extension), **configuration** (owner/agent, no release) and **Svelte** (registered renderers).

### 7.1 Retail order workspace
| Layer | Content |
|---|---|
| Native | Entities `product`, `order`, `order_line`, `stock_move`. Commands `order.create`, `stock.reserve`, `order.cancel` (invariant: never negative stock; one transaction with the reservation). Read op `stock.low(threshold)` |
| Types | `money`(IRR), `quantity`(unit), `ref`(product, customer) |
| Config | Custom field `brand` on product; view `orders`: collection(source=`order.list`, columns=[number, customer, total, status]); action `order.cancel`; automation: `stock.low` daily → `notify.owner`, max 1/day; policy parameter `max_discount_percent` |
| Svelte | Collection, Detail, MoneyDisplay, QuantityInput, EntitySelect |
| Bindings | 1 (`total` → money), 2 (collection → `order.list`), 3 (cancel → `order.cancel`), 4 (`stock.low` schedule → `notify.owner`), 5 (`notify.owner` USES messenger) |

### 7.2 Clinic appointment workspace
| Layer | Content |
|---|---|
| Native | Entities `patient` (personal), `appointment`, `practitioner`. Command `appointment.book` (invariant: no overlap per practitioner; checked in-tx). Read op `availability(practitioner, day)`. Clinical notes stay outside H1–H2 (regulated) |
| Types | `interval`, `phone`, `ref`, privacy `personal` / `sensitive` |
| Config | Working hours (settings group), service durations, reminder offset (automation parameter: 24 h before → `sms.send` template) |
| Svelte | Calendar (needs a renderer that doesn't exist yet), Form, PhoneInput |
| Note | **Calendar** is the first renderer whose input isn't a flat collection. It needs the read op's output schema (intervals), which is why output contracts matter (§1.2) |

### 7.3 Construction project workspace
| Layer | Content |
|---|---|
| Native | Entities `project`, `task` (`ref` parent → hierarchy), `expense`. Commands `task.complete` (state transition with allowed-from list), `expense.approve` (`Ask`; approval threshold parameter). Read op `project.budget_status` (derived) |
| Types | `money`, `date`, `ref` (self-reference for hierarchy), enum with `x-labels` |
| Config | Task statuses as an enum list? **No**: a status is part of the state machine in Rust; only labels are configurable. View: kanban(source=`task.list`, group_by=`status`), action on drop → `task.transition` |
| Svelte | Kanban (new), Detail, Timeline (later) |
| Note | Kanban's drop is an action binding whose parameters come from the drop target. R5 allows it because it's a single operation, not composition |

**Reusable across the three:** Collection, Detail, Form, the semantic renderers; the `ref`/`money`/`date`/`phone` types; due-job automations with notify. **Native in each:** the invariants (stock, overlap, state transitions) and derived reads.

---

## 8. Open questions
1. Output contracts: generate from `Output: JsonSchema` (cheap) or hand-write for read ops with projection? (Leaning: generate; projection narrows it.)
2. Where do view and automation definitions live: settings groups keyed by name, or one `config_doc(kind, name, version, body)` table? (Leaning: one table, since settings groups are compile-time keys.)
3. Should `x-ref` enforce existence on write (an extra query per reference) or only on read?
4. Contract versions: is a module version bump enough, or does each entity schema need its own version for config compatibility checks?

## 9. Risks and counterarguments
- **Registry checks at boot can brick startup** after an upgrade removes a name that configuration still uses. Mitigation: config validation runs as an upgrade pre-check (Round 2's pre-upgrade backup) and disables the offending binding with a visible reason, as module enablement already does.
- **Annotation sprawl:** `x-*` keys grow without discipline. Mitigation: R2's boot check rejects unregistered keys too.
- **Over-declaration rot:** `TOUCHES`/`USES` drift from code. Mitigation: the fake-provider test in §5.
- **Counterargument to all of this:** with one business live, none of it is needed yet. Agreed: only §3-H (form target validation) is a present defect. The rest is a design target for H1–H2 that adds **no new runtime service**, only declarations, checks and one describe endpoint.

## 10. What this adds to the existing plan
- H1 (already planned): the semantic registry, renderer registry and operation description gain **output references**, **the boot check of `x-type`/`x-widget`**, and **shared test vectors**.
- H1 additions (small): `TOUCHES`/`USES` declarations; edges in `/v1/describe`.
- Issue #13 follow-up: validate form-block `target` at save/approve.
- H2: `ref` type, view and automation configuration documents under R1–R7.
- Not proposed: a universal component trait, a DSL, a graph engine, visual programming, or a workflow engine.
