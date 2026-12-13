# Phase E: the engine — implementation plan

> **Status: executed, merged in #9.** The checkboxes below were not ticked during execution; the merged PR is the record. Names are from before FD-33 (`ground` → `karb`).

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** a module declares its entities, settings, commands and required capabilities once. The engine then generates the storage, the `/v1` API, the dashboard screens, the permissions, the event-log entries and the agent tool definitions. Proven by a `faq` module that touches no kernel and no dashboard file.

**Architecture:**
- An `Entity` trait (built on the `schemars` derive the settings registry already uses) plus a `Module` trait with an embedded `module.toml`.
- A `ModuleRegistry` that turns each declaration into tables, generic CRUD Commands, and schema-driven dashboard pages.
- Capabilities (adapters) are traits with a shared contract-test harness.
- Agent tools are the command list in OpenAI function-calling format.

**Tech Stack:** Rust 2024 (axum 0.8, sqlx 0.9 SQLite, schemars 1, jsonschema), SvelteKit SPA (Svelte 5 runes, vitest), pnpm.

**Spec:** `docs/superpowers/specs/2026-12-06-platform-design.md` (sections "The engine", "Adapters", "Build order"; Phase E is cut-list item 1).

## Global Constraints

- **Timebox:** Phase E done by **2026-12-07**. On overrun, cut from the bottom of the task list into Phase S; never extend.
- **Exit test:** adding the `faq` module changes **no file under `crates/core/`, `crates/server/` or `web/dashboard/`**. The only changes allowed outside `crates/modules/faq/` are:
  - one line in `crates/modules/all/src/lib.rs` (the module list);
  - one line in the root `Cargo.toml` workspace members.
- **Gates:**
  - every Command goes through `Commands::run` (Policy → agent autonomy → input → execute);
  - every write appends to `event_log` inside the same `BEGIN IMMEDIATE` transaction (ADR 0005);
  - Policy is deny-by-default, with permissions named `type:action`.
- **Data rules:**
  - ids are UUIDv7 from `ctx.ids`, times come from `ctx.clock` (ADR 0001/0002);
  - every string is normalized with `normalize_on_save` before storing (ADR 0004);
  - migrations are additive only (ADR 0012);
  - entity tables are named `<module>_<type>` (ADR 0009 rule 1).
- **API contract:**
  - errors are problem+json with stable codes (ADR 0007);
  - new codes are `entity.not_found`, `entity.conflict`, `module.disabled` and `module.unknown`;
  - existing codes are unchanged.
- **Dashboard:** Persian UI copy, RTL, every user-visible string goes through `messages.ts`, and the dashboard calls only `/v1`.
- **No new runtime dependency** that loads from a foreign host. No new crate for the derive: `Entity` is a trait over `#[derive(JsonSchema)]`, not a proc macro (that's the builder's call the spec allows; a proc macro is deferred).
- **Gate command:** `just check` (pnpm check + test, cargo fmt, clippy `-D warnings`, cargo test) must pass at every commit.

## Review Focus

1. **A disabled module's commands and API return 404 `module.disabled`.** Its data stays in the table (ADR 0009 rule 10). Tested in Task 3.
2. **Optimistic locking on entity updates:** a stale `version` returns 409 `entity.conflict` with `current_version`, and nothing is written. Tested in Task 2.
3. **An agent actor calling an `Ask` command through `/v1/commands/{name}` gets 403 `command.needs_approval`,** and nothing is written. Tested in Task 1.
4. **Persian input with Arabic ي/ك is normalized on create and update,** and a list `q=` search with either form finds it. Tested in Task 2.
5. **A module whose required capability has no provider** starts as disabled with the reason `capability.missing:<cap>`, and the server still boots. Tested in Task 3.

---

### Task 1: Dynamic commands, descriptions, and the run endpoint

**Files:**
- Modify: `crates/core/src/command.rs`
- Modify: `crates/core/src/settings/commands.rs` (add a description)
- Modify: `crates/server/src/api/commands.rs`
- Test: `crates/core/src/command.rs` (unit tests module), `crates/server/tests/commands_api.rs` (new)

**Interfaces:**
- Produces:
  - `pub trait ErasedCommand: Send + Sync` — the current private `DynCommand`, made public and renamed, plus `fn description(&self) -> &str`.
  - `Commands::register_erased(&mut self, cmd: Box<dyn ErasedCommand>)`, which panics on a duplicate.
  - `Command` gains `const DESCRIPTION: &'static str` (English, one line, for agents).
  - `Commands::list()` items gain `"description"`.
  - `POST /v1/commands/{name}` with a JSON body = the input → 200 with the output JSON, or problem+json.
  - `Commands::list_for(&self, actor: &Actor) -> Value` returns only the commands whose permission the actor holds, excluding `Never` for agents.

- [ ] **Step 1: Write failing tests**
  - `erased_command_registers_and_runs`: a hand-written `ErasedCommand` named `test.echo` is registered with `register_erased`, and `run` returns its input.
  - `list_for_hides_unpermitted_and_never_commands`: an actor with `settings:read` only sees nothing; an agent actor with `*:*` doesn't see a `Never` command.
  - `post_command_runs_settings_update` (server): log in as admin, then `POST /v1/commands/settings.update` with `{"group":"site","value":{...valid},"version":0}` → 200 `{"version":1}`.
  - `post_command_unknown_is_404`: `POST /v1/commands/nope` → 404, code `command.not_found`.
  - `agent_ask_command_needs_approval` (Review Focus 3):
    - Register a test `Ask` command.
    - An agent session (create a user with `kind='agent'` via SQL in the test) posts it → 403 `command.needs_approval`.
    - `event_log` row count is unchanged.
- [ ] **Step 2: Run** `cargo test -p ground-core command && cargo test -p ground-server --test commands_api`. Expected: FAIL (no `register_erased`, no route).
- [ ] **Step 3: Implement.**
  - Rename `DynCommand` → `pub trait ErasedCommand` and add `description()`. The blanket impl for `C: Command` returns `C::DESCRIPTION`.
  - `UpdateSettings::DESCRIPTION = "Update one settings group (optimistic lock by version)."`
  - Add the route in `api/commands.rs`, reusing the `Ctx` construction from `api/settings.rs::put_group`.
- [ ] **Step 4: Run** the step 2 tests, then `just check`. Expected: PASS.
- [ ] **Step 5: Commit** `feat(core): erased commands, descriptions, POST /v1/commands/{name}`.

### Task 2: Entities — trait, store and generated CRUD commands

**Files:**
- Create: `crates/core/src/entity/mod.rs` (the trait, `EntityDef`, and `EntityStore`)
- Create: `crates/core/src/entity/commands.rs`
- Modify: `crates/core/src/lib.rs` (`pub mod entity;`)
- Modify: `crates/core/src/command.rs`:
  - add `CommandError::EntityNotFound`, code `entity.not_found`, status 404;
  - add `CommandError::EntityConflict { current }`, code `entity.conflict`, status 409.
- Modify: `crates/server/src/problem.rs` (map the two new errors; the conflict carries `current_version`)
- Test: `crates/core/tests/entity.rs` (new)

**Interfaces:**
- Produces:
  - The trait:
    ```rust
    pub trait Entity: Serialize + DeserializeOwned + JsonSchema + Send + Sync + 'static {
        const TYPE: &'static str;          // e.g. "faq_item"; table = "<module>_<TYPE>" is built by the registry
        const LABEL: &'static str;         // Persian singular
        const LABEL_PLURAL: &'static str;  // Persian plural, used in nav
        const TITLE_FIELD: &'static str;   // field shown in lists and used for search_key
    }
    ```
  - `pub struct EntityDef { pub module: String, pub type_: String, pub table: String, pub label, pub label_plural, pub title_field: String, pub schema: Value, validator, typed_check }`.
  - `EntityDef::of::<E: Entity>(module: &str) -> EntityDef`.
  - `EntityStore::new(pool) ` with these methods:
    - `ensure_table(&self, def: &EntityDef) -> anyhow::Result<()>`, which runs `CREATE TABLE IF NOT EXISTS <table> (id TEXT PRIMARY KEY, data TEXT NOT NULL, version INTEGER NOT NULL, search_key TEXT NOT NULL, created_at TEXT NOT NULL, updated_at TEXT NOT NULL, created_by TEXT, updated_by TEXT)` plus an index on `updated_at`;
    - `list(def, q: Option<&str>, after: Option<&str>, limit: u32) -> {items:[{id,version,data,updated_at}], next: Option<String>}`, newest first, cursor = id;
    - `get(def, id)`;
    - `pub(crate) create / update / delete(ctx, def, ...)`.
  - The generated commands, as an `ErasedCommand` per entity and operation:
    - `<type>.create` takes `{data}` → `{id, version:1}`;
    - `<type>.update` takes `{id, data, version}` → `{version}`;
    - `<type>.delete` takes `{id, version}` → `{}`;
    - permissions are `<type>:write`; autonomy is `Auto` for create and update and `Ask` for delete;
    - descriptions are generated in English from the label.
  - `pub fn crud_commands(def: Arc<EntityDef>, store: EntityStore) -> Vec<Box<dyn ErasedCommand>>`.
  - Event log entries: `entity_type = <type>`, `event = <type>.created|updated|deleted`, with before/after = data, written in the same IMMEDIATE transaction (copy the pattern from `SettingsStore::put`).
  - The input schema of create and update embeds the entity's JSON Schema under `data`.

- [ ] **Step 1: Write failing tests** in `crates/core/tests/entity.rs`, using a test entity `Note { title: String, body: String }` and a tempdir DB:
  - `create_get_list_roundtrip`: create returns version 1; get returns the data; list contains it.
  - `update_with_stale_version_conflicts` (Review Focus 2): update with version 1 twice → the second returns `EntityConflict { current: 2 }`, and the row stays at version 2.
  - `invalid_data_is_field_errors`: missing `title` → `CommandError::Invalid` with pointer `/data/title` or `""` and code `required`.
  - `persian_is_normalized_and_searchable` (Review Focus 4):
    - create with title `"كتاب علي"`;
    - the stored title is `"کتاب علی"`;
    - `list(q="کتاب")` and `list(q="كتاب")` both find it.
  - `writes_event_log_and_chain_verifies`: after create, update and delete, `eventlog::verify` reports no bad seq, and there are 3 rows with `entity_type="note"`.
  - `delete_is_ask_for_agents`: run `note.delete` through `Commands` as an agent → `NeedsApproval`.
- [ ] **Step 2: Run** `cargo test -p ground-core --test entity`. Expected: FAIL (module missing).
- [ ] **Step 3: Implement** `entity/mod.rs` and `entity/commands.rs`.
  - Validation reuses the settings approach: a `jsonschema` validator, `keyword_code`, and `typed_check`. Move `keyword_code` and `normalize_strings` to `pub(crate)` in a shared place (`crates/core/src/validate.rs`) and use them from both.
  - `search_key` is `text::search_key(data[TITLE_FIELD])`.
- [ ] **Step 4: Run** the tests and `just check`. Expected: PASS.
- [ ] **Step 5: Commit** `feat(core): entities with generated CRUD commands`.

### Task 3: Modules — manifest, registry, enable/disable, capability check

**Files:**
- Create: `crates/core/src/module.rs`
- Create: `crates/core/migrations/0004_modules.sql` (`site_modules(module TEXT PRIMARY KEY, enabled INTEGER NOT NULL, reason TEXT, updated_at TEXT NOT NULL)`)
- Modify: `crates/core/src/lib.rs`
- Modify: `crates/core/src/command.rs`:
  - `CommandError::ModuleDisabled`, code `module.disabled`;
  - `CommandError::ModuleUnknown`, code `module.unknown`;
  - `CommandError::CapabilityMissing(String)`, code `capability.missing`.
- Modify: `crates/server/src/problem.rs` (status 404, 404 and 409 respectively)
- Test: `crates/core/tests/module.rs` (new)

**Interfaces:**
- Consumes: Task 2's `EntityDef::of`, `EntityStore`, `crud_commands`; Task 1's `register_erased`; `settings::Registry::register`.
- Produces:
  - The trait:
    ```rust
    pub struct Manifest { pub id: String, pub version: String, pub label: String, pub kernel: String, pub requires: Vec<String>, pub provides: Vec<String> }
    pub trait Module: Send + Sync {
        fn manifest(&self) -> &'static str;              // include_str!("../module.toml")
        fn register(&self, m: &mut ModuleBuilder);      // declare entities, settings, commands
    }
    ```
  - `ModuleBuilder` methods: `entity::<E: Entity>()`, `settings::<G: SettingsGroup>()`, `command<C: Command + 'static>(cmd)`.
  - `ModuleRegistry::build(modules: Vec<Box<dyn Module>>, pool, settings_registry: &mut Registry, commands: &mut Commands, caps: &Capabilities) -> anyhow::Result<ModuleRegistry>`:
    - parses each manifest (`id` must match `^[a-z][a-z0-9_]*$`);
    - creates entity tables via `ensure_table`;
    - registers CRUD and module commands **wrapped by an enablement guard** (see below);
    - registers settings groups.
  - **The enablement guard:** a wrapper `ErasedCommand` that checks `ModuleRegistry::is_enabled(id)` and returns `CommandError::ModuleDisabled` (code `module.disabled`, 404) before delegating.
  - **Enablement at boot:**
    - a module with no row in `site_modules` is inserted as enabled, unless a capability in `requires` is missing from `caps`;
    - a missing capability stores `enabled=0, reason="capability.missing:<cap>"`;
    - `site_modules` is cached in an `ArcSwap` or `RwLock` and reloaded on change.
  - The built-in command `modules.set_enabled {module, enabled}`, with permission `modules:write`, autonomy `Ask`. It writes `site_modules` and the event log, and is refused with `module.unknown` for an unknown id or `capability.missing` when enabling one that lacks a provider.
  - Read methods:
    - `ModuleRegistry::list() -> Value`, which returns `[{id, version, label, enabled, reason, entities:[{type,label,label_plural,title_field,schema}], settings:[group]}]`;
    - `entity(type) -> Option<Arc<EntityDef>>`;
    - `is_enabled(id) -> bool`.

- [ ] **Step 1: Write failing tests** (a test module `notes` with a `module.toml` string literal and the `Note` entity):
  - `build_registers_tables_and_commands`: after `build`, `commands.list()` contains `note.create|update|delete`, and the table `notes_note` exists.
  - `disabled_module_commands_return_module_disabled` (Review Focus 1):
    - `modules.set_enabled {notes,false}` → then `note.create` returns `ModuleDisabled`;
    - the previously created rows are still in `notes_note`.
  - `missing_capability_disables_at_boot` (Review Focus 5): the manifest has `requires = ["sms"]` and the caps are empty → `list()` shows `enabled:false, reason:"capability.missing:sms"`, and `build` returns Ok.
  - `bad_manifest_id_fails_build`: `id = "Bad-Id"` → `build` returns Err mentioning the id.
- [ ] **Step 2: Run** `cargo test -p ground-core --test module`. Expected: FAIL.
- [ ] **Step 3: Implement** `module.rs` and the migration. `Capabilities` comes from Task 4. Until Task 4 lands, use a minimal `pub struct Capabilities { names: BTreeSet<String> }` with `has(&str)` in `module.rs`, and move it to `capability.rs` in Task 4.
- [ ] **Step 4: Run** the tests and `just check`. Expected: PASS.
- [ ] **Step 5: Commit** `feat(core): module manifest, registry, enablement guard`.

### Task 4: Capabilities — adapter seam and contract harness (with `sms` as the first seam)

**Files:**
- Create: `crates/core/src/capability/mod.rs` (`Capabilities` moves here)
- Create: `crates/core/src/capability/sms.rs`
- Create: `crates/core/src/capability/contract.rs` (`#[cfg(any(test, feature = "contract"))]`)
- Modify: `crates/core/Cargo.toml` (`[features] contract = []`)
- Modify: `crates/core/src/module.rs` (import `Capabilities` from here)
- Test: `crates/core/src/capability/sms.rs` (tests module)

**Interfaces:**
- Produces:
  - The trait:
    ```rust
    #[async_trait] pub trait SmsProvider: Send + Sync {
        fn id(&self) -> &'static str;                         // "fake", "kavenegar", "smsgate"
        async fn send(&self, to: &str, text: &str) -> Result<String, CapabilityError>; // provider message id
    }
    pub enum CapabilityError { InvalidRecipient, Unavailable(String), Quota, Other(anyhow::Error) }
    pub fn normalize_ir_mobile(s: &str) -> Option<String>;   // "+98912…", "0098912…", "912…", Persian digits → "0912xxxxxxx"
    pub struct FakeSms { pub sent: Mutex<Vec<(String,String)>> }  // test double, id "fake"
    pub struct Capabilities { sms: Vec<Arc<dyn SmsProvider>>, … } // builder: with_sms(p); has("sms"); sms() -> SmsSender
    pub struct SmsSender  // tries providers in order; normalizes the number first; first Ok wins; Unavailable falls through; InvalidRecipient stops
    ```
  - `contract::sms_contract(make: impl Fn() -> Arc<dyn SmsProvider>)`: one async suite that every provider must pass:
    - an invalid recipient returns `InvalidRecipient`;
    - a valid number returns a non-empty id;
    - the provider's `id()` is non-empty and stable.
- [ ] **Step 1: Write failing tests:**
  - `normalize_ir_mobile_cases` with exact pairs:
    - `"+989121234567"→"09121234567"`
    - `"00989121234567"→"09121234567"`
    - `"9121234567"→"09121234567"`
    - `"۰۹۱۲۱۲۳۴۵۶۷"→"09121234567"`
    - `"0212345678"→None`
    - `"0912"→None`
  - `fake_passes_contract`: `sms_contract(|| Arc::new(FakeSms::default()))`.
  - `sender_falls_through_unavailable`: the first provider is always `Unavailable`, the second is `FakeSms` → `send` is Ok and the fake recorded `("09121234567", text)`.
  - `sender_stops_on_invalid_recipient`.
- [ ] **Step 2: Run** `cargo test -p ground-core capability`. Expected: FAIL.
- [ ] **Step 3: Implement.** No real provider in Phase E. Kavenegar and `smsgate` are Phase S and must call `sms_contract` in their tests.
- [ ] **Step 4: Run** the tests and `just check`. Expected: PASS.
- [ ] **Step 5: Commit** `feat(core): capability seam, sms trait, contract harness`.

### Task 5: Server wiring — the module list crate, `/v1/modules`, `/v1/entities`

**Files:**
- Create: `crates/modules/all/Cargo.toml` (package `ground-modules`) and `crates/modules/all/src/lib.rs` with `pub fn all() -> Vec<Box<dyn ground_core::module::Module>> { vec![] }`
- Modify: root `Cargo.toml` (members `crates/modules/*`)
- Modify: `crates/server/Cargo.toml` (depends on `ground-modules`)
- Modify: `crates/server/src/app.rs`:
  - build `Capabilities` (empty in E) and `ModuleRegistry` from `ground_modules::all()`;
  - add `pub modules: Arc<ModuleRegistry>` and `pub entities: EntityStore` to `AppState`;
  - give `build_app` a test seam `build_app_with(config, modules: Vec<Box<dyn Module>>, caps: Capabilities)`, with `build_app` delegating to it.
- Create: `crates/server/src/api/modules.rs`, `crates/server/src/api/entities.rs`; modify `api/mod.rs`
- Test: `crates/server/tests/entities_api.rs` (new)

**Interfaces:**
- Produces these routes (all need a session):
  - `GET /v1/modules` → `ModuleRegistry::list()` filtered to modules the actor can read. A module is readable if the actor holds `<type>:read` for any of its entities, or `modules:read`.
  - `GET /v1/entities/{type}?q=&after=&limit=` → list (requires `<type>:read`, 404 `module.disabled` if disabled, 404 `entity.not_found` for an unknown type).
  - `GET /v1/entities/{type}/{id}` → `{id, version, data}`.
  - `POST /v1/entities/{type}` with body `{data}` → runs `<type>.create`.
  - `PUT /v1/entities/{type}/{id}` with body `{data, version}` → runs `<type>.update`.
  - `DELETE /v1/entities/{type}/{id}?version=` → runs `<type>.delete`.
  - The writes go through `Commands::run`, never the store directly.
- [ ] **Step 1: Write failing tests** using `build_app_with` and the in-test `notes` module:
  - `modules_list_shows_notes_with_schema`.
  - `crud_over_http`: create → get → update with the version → list `q=` → delete with the version → get gives 404 `entity.not_found`.
  - `stale_put_returns_409_with_current_version`.
  - `disabled_module_http_404_module_disabled`.
  - `unauthenticated_is_401`.
- [ ] **Step 2: Run** `cargo test -p ground-server --test entities_api`. Expected: FAIL.
- [ ] **Step 3: Implement.** Reuse `CurrentUser`, `Problem` and the `Ctx` construction.
- [ ] **Step 4: Run** the tests and `just check`. Expected: PASS.
- [ ] **Step 5: Commit** `feat(server): module registry wiring, /v1/modules and /v1/entities`.

### Task 6: Agent tools endpoint

**Files:**
- Create: `crates/server/src/api/agent.rs`; modify `api/mod.rs`
- Test: `crates/server/tests/agent_tools.rs` (new)

**Interfaces:**
- Consumes: Task 1's `Commands::list_for`.
- Produces: `GET /v1/agent/tools` → `{"tools":[{"type":"function","function":{"name":"<command name with '.' replaced by '__'>","description":"…","parameters":<input_schema>}}]}`, built from `list_for(actor)`.
  - A tool runs by `POST /v1/commands/{name}` with the original dotted name. The mapping is reversible: command names never contain `__` (assert this in `Commands::register*`).
  - The JSON Schema `$schema` and `title` keys are stripped from `parameters`, because AvalAI/OpenAI reject unknown top-level keys in some models. `definitions`/`$defs` are inlined or kept as `$defs`.
- [ ] **Step 1: Write failing tests:**
  - `tools_list_maps_command_names`: admin sees `settings__update` and `note__create`.
  - `tools_respect_policy`: a user with no perms gets `{"tools":[]}`.
  - `tool_parameters_have_no_schema_key`.
  - `register_rejects_double_underscore`: `#[should_panic]`.
- [ ] **Step 2: Run** `cargo test -p ground-server --test agent_tools`. Expected: FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run** the tests and `just check`. Expected: PASS.
- [ ] **Step 5: Commit** `feat(server): /v1/agent/tools from the command registry`.

### Task 7: Dashboard — module-driven nav and generic entity pages

**Files:**
- Modify: `web/dashboard/src/lib/api.ts` (`modules()`, `listEntities(type, {q, after})`, `getEntity`, `createEntity`, `updateEntity`, `deleteEntity`)
- Modify: `web/dashboard/src/lib/types.ts` (`ModuleInfo`, `EntityInfo`, `EntityRow`)
- Modify: `web/dashboard/src/routes/+layout.svelte` (nav = settings groups plus, per enabled module, one link per entity labelled `label_plural`)
- Create: `web/dashboard/src/routes/e/[type]/+page.svelte` (list: search box, table of `title_field` + Jalali `updated_at`, a "load more" cursor, a "new" button)
- Create: `web/dashboard/src/routes/e/[type]/[id]/+page.svelte` (`id = "new"` → create; otherwise edit with `SchemaForm`, the version, a delete with confirm, and the 409 message)
- Modify: `web/dashboard/src/lib/messages.ts` (codes `entity.not_found`, `entity.conflict`, `module.disabled`)
- Test: `web/dashboard/src/lib/api.test.ts`, `web/dashboard/src/lib/messages.test.ts`, `web/dashboard/src/routes/e/entity.test.ts` (new)

**Interfaces:**
- Consumes: the Task 5 routes and the `SchemaForm` props as they exist today (`schema`, `bind:value`, `errorCodes`, `busy`, `onsubmit`).
- Produces: no new widget. Unknown `x-widget` values fall back to `Text`, as `SchemaForm` already does.
- [ ] **Step 1: Write failing tests (vitest):**
  - `api.listEntities builds query`: `listEntities('note',{q:'کتاب',after:'x'})` fetches `/v1/entities/note?q=%DA%A9%D8%AA%D8%A7%D8%A8&after=x`.
  - `messages maps entity.conflict to Persian`: non-empty, and not the generic fallback.
  - `entity list renders labels from module info`: mock `modules()` and `listEntities()` → render the list page and see the `label_plural` heading and the row titles.
- [ ] **Step 2: Run** `pnpm -C web/dashboard test`. Expected: FAIL.
- [ ] **Step 3: Implement.** Jalali display uses the existing `Intl.DateTimeFormat('fa-IR-u-ca-persian')`; no new dependency.
- [ ] **Step 4: Run** `just check`. Expected: PASS.
- [ ] **Step 5: Commit** `feat(dashboard): module-driven nav and generic entity pages`.

### Task 8: The `faq` module and the exit test

**Files:**
- Create: `crates/modules/faq/Cargo.toml` (package `ground-module-faq`, Apache-2.0, depends on `ground-core`, `serde`, `schemars`)
- Create: `crates/modules/faq/module.toml`:
  ```toml
  id = "faq"
  version = "0.1.0"
  label = "پرسش‌های متداول"
  kernel = ">=0.0.1"
  requires = []
  provides = ["faq"]
  ```
- Create: `crates/modules/faq/src/lib.rs`:
  - `FaqItem { question: String (x-label "پرسش", minLength 1, maxLength 300), answer: String (x-label "پاسخ", x-widget "text"), position: i64 (x-label "ترتیب"), published: bool (x-label "منتشر شود") }`;
  - `TYPE="faq_item"`, `TITLE_FIELD="question"`;
  - `pub struct Faq; impl Module`.
- Modify: `crates/modules/all/src/lib.rs` (one line: `Box::new(ground_module_faq::Faq)`), and the root `Cargo.toml` members if not globbed.
- Test: `crates/server/tests/faq_module.rs` (new). It uses `build_app` (the real module list), so it proves the wiring without test seams.

- [ ] **Step 1: Write failing tests:**
  - `faq_appears_in_modules`: `GET /v1/modules` contains id `faq`, with the entity `faq_item` labelled `پرسش‌های متداول`.
  - `faq_crud_and_tools`: create an item over HTTP → it lists; `GET /v1/agent/tools` contains `faq_item__create`; `event_log` has `faq_item.created`.
- [ ] **Step 2: Run** `cargo test -p ground-server --test faq_module`. Expected: FAIL.
- [ ] **Step 3: Implement** the crate and add the one line.
- [ ] **Step 4: Exit check.** Run `git diff --name-only <commit before Task 8>..HEAD`. Expected: only `crates/modules/faq/**`, `crates/modules/all/src/lib.rs`, `crates/server/tests/faq_module.rs`, `Cargo.toml` and `Cargo.lock`. Then run `just check`, which must PASS. Then do a manual run:
  1. `just serve`, then log in;
  2. the nav shows "پرسش‌های متداول";
  3. create an item, edit it, and get a conflict from a second tab.
- [ ] **Step 5: Commit** `feat(modules): faq — the engine exit test`. Then update `KERNEL.md` Candidates with: entity store, module registry, capability seam, erased commands (each with its consumers so far).
