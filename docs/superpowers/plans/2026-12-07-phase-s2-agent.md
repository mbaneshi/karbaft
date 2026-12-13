# Phase S2: the agent — business brain, chat panel, changesets with preview and approve, through AvalAI — Implementation Plan

> **Status: executed, merged in #11.** The checkboxes below were not ticked during execution; the merged PR is the record. Names are from before FD-33 (`ground` → `karb`).

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** The owner types "change the headline to … and add a contact form under the services" in the dashboard chat panel; the agent reads the business brain, proposes a changeset; the owner previews it at a private URL, approves it, and the public site updates. The demo's step 3–4.

**Architecture:** This is item 3 of the Phase S cut list. It has five parts:
- **The `ai` capability** (`crates/core/src/capability/ai.rs`):
  - a trait with failover, like `messenger`;
  - a **redactor** that every call must pass through, so no provider sees a phone number, email or card number;
  - one OpenAI-compatible provider crate that serves AvalAI and the local model.
- **The business brain:** a kernel settings group, so it gets versions, a dashboard screen and seeding from packs for free.
- **Two new site commands**, `page.set_block` and `page.add_block`, built on pure functions. The changeset preview reuses those functions, so the preview is exactly what approval will do.
- **Changesets:** a kernel table plus `changeset.approve` / `changeset.reject` commands. In S2 every write the agent asks for is queued into a changeset, never run directly.
- **The agent loop:** a bounded tool-calling turn, plus a chat panel route in the dashboard.

**Tech Stack:** Rust 2024, axum 0.8, sqlx/SQLite, minijinja 3, schemars 1, reqwest 0.12 with rustls (already in from Bale), regex (already in), SvelteKit 2 / Svelte 5, vitest.

**Spec:** `docs/superpowers/specs/2026-12-06-platform-design.md`. Relevant parts:
- §3 Editing: changesets;
- §5 Adapters (`ai.complete(messages, tools)`, redaction, gateway);
- §7 The agent;
- Build order cut-list item 3 and north-star steps 3–4.

Earlier plans: `docs/superpowers/plans/2026-12-06-phase-e-engine.md` and `docs/superpowers/plans/2026-12-06-phase-s1-site-leads.md`. This branch is stacked on `feat/phase-s1-site` (PR #10).

## Rulings (made while planning; check these)

Each ruling ends with what it costs if it's wrong.

- **S2-R1. No gateway in S2.** The site calls AvalAI directly with a key from its own config (the spec's bring-your-own path). The provider gateway (§5) belongs to the control plane, which arrives with S3/S5. The gateway will speak the same OpenAI-compatible protocol, so switching is a config change (`api_base` plus the site token). *If wrong:* the provider crate stays as it is, and only where the key lives changes.
- **S2-R2. All agent writes in a chat turn go into a changeset.** That holds even for commands whose autonomy is `Auto`. Per-skill autonomy needs skills, and skills are Phase W. *If wrong:* one branch in the agent loop.
- **S2-R3. Approval runs the queued commands one by one through `Commands::run`, as the approving human.** Every op is first simulated against the current state; a stale or invalid op rejects the whole changeset before anything is applied. Only a write landing between the simulation and the run can leave it partly applied (status `partial`). *If wrong:* a transaction-threaded `Commands::run` is needed later.
- **S2-R4. Conversations are stored in `agent_message`, which can be deleted.** The event log gets one `agent.turn` entry per turn, holding metadata only and never text, because the event log can't be edited and the personal-data purge is parked (S1 R1-b). The spec's "recorded on the Party timeline" waits for Party (Phase W). *If wrong:* a backfill from `agent_message` once Party exists.
- **S2-R5. Redaction replaces mobile numbers, emails and 16-digit card numbers with numbered placeholders,** for example `[PHONE_1]`. The redactor restores the placeholders in the model's reply and in its tool-call arguments. That way a business phone the owner asks to put on a page reaches the page, but never reaches the provider. 10-digit national ids are **not** redacted, because they can't be told apart from rial prices. *If wrong:* one more pattern.
- **S2-R6. Only the dashboard chat panel is built.** Owner-to-agent chat over Bale is parked in PARKING until after Phase S. The cut-list item names the chat panel only. *If wrong:* about one task's work in S-later or W.
- **S2-R7. The agent acts as `Actor::agent_for(user)`:** kind `Agent`, `sub = "agent:<user sub>"`, and the user's permissions minus `changeset:*`. *If wrong:* one constructor.

## Global Constraints

- Iranian providers only at runtime: AvalAI (online) plus a local model (OpenAI-compatible). Both sit behind the `ai` capability trait, and one contract suite applies to every provider.
- **Personal data is redacted before every `ai` call.** The only way to reach a provider is `AiSender::complete`, and it always redacts. Providers aren't reachable from outside `Capabilities`.
- The AI key is a secret. It is never logged, never shown by `Debug`, and never echoed in a config error (the same pattern as `BaleConfig`).
- Every write goes through `Commands::run`, or through an engine transaction that appends to `event_log` inside the same `BEGIN IMMEDIATE` (ADR 0005). The `agent_message` rows are the one exception (S2-R4).
- An agent never runs an `Ask` or `Never` command and never approves a changeset: `changeset.approve` and `changeset.reject` are `Autonomy::Never`.
- The preview is private: it needs a session with `page:read`, it is served with `X-Robots-Tag: noindex` and `Cache-Control: no-store`, and it carries a visible Persian banner, `پیش‌نمایش — هنوز منتشر نشده`.
- Persian-first: ZWNJ (U+200C) is preserved byte-for-byte through redaction, the agent's tool arguments and the save; the dashboard is RTL.
- New problem codes, with the HTTP status for each:
  - `changeset.not_found` (404);
  - `changeset.decided` (409, already applied or rejected);
  - `changeset.stale` (409);
  - `agent.unavailable` (503, every ai provider failed);
  - `capability.missing` (existing; returned when no `[[ai]]` is configured).

  New field-error codes: `block.not_found`, `block.taken`, `block.type`.
- No module declares a settings group; `brain` is a kernel group.
- Licenses: `crates/core`, `crates/server` and `crates/providers/*` are AGPL-3.0.
- Gate: `just check` passes at every commit.

## Review Focus

1. **The owner's message contains a phone or email**, for example "add our number ۰۹۱۲ ۳۴۵ ۶۷۸۹ to the footer". The request the provider receives contains `[PHONE_1]` and no digits of it. The queued op holds the real number, ZWNJs intact. Owned by Tasks 1 and 6.
2. **The page changed after the changeset was proposed**, because a human edited it. Approval returns `changeset.stale`, applies nothing, and the changeset stays `proposed`. Owned by Task 5.
3. **The model misbehaves** in one of four ways:
   - it calls an unknown tool;
   - it passes arguments that aren't JSON;
   - it names a block id that doesn't exist;
   - it loops on tool calls.

   The first three return a tool error to the model and the turn continues. A loop ends after 6 model calls with a reply and whatever was queued. None of these is a 500. Owned by Task 6.
4. **AvalAI is down or the key is rejected:**
   - with the local model configured, the turn fails over to it;
   - with no other provider, the user gets `agent.unavailable` in Persian and nothing is queued.

   Owned by Tasks 1, 2 and 6.
5. **A non-owner session** cannot approve:
   - a user without `changeset:approve` gets `auth.forbidden`;
   - an agent actor is refused by autonomy;
   - opening a preview without a session gets 401.

   Owned by Task 5.

---

### Task 1: The `ai` capability, the redactor, the fake and the contract suite

**Files:**
- Create: `crates/core/src/capability/ai.rs`, `crates/core/src/capability/redact.rs`
- Modify: `crates/core/src/capability/mod.rs` (field `ai: Vec<Arc<dyn AiProvider>>`, `with_ai`, `has("ai")`, `ai()`, Debug lists the ids), `crates/core/src/capability/contract.rs` (`ai_suite`)
- Test: unit tests in both new files

**Interfaces:**
- Produces, in `ai.rs`:
  - `pub enum Role { System, User, Assistant, Tool }`, serde lowercase.
  - `pub struct ToolCall { pub id: String, pub name: String, pub arguments: String }`. `arguments` is the raw string the model sent; it may not be JSON.
  - `pub struct Message { pub role: Role, pub content: String, pub tool_calls: Vec<ToolCall>, pub tool_call_id: Option<String> }`, with the constructors `Message::system/user/assistant(text)` and `Message::tool(call_id, text)`.
  - `pub struct ToolSpec { pub name: String, pub description: String, pub parameters: Value }`.
  - `pub struct AiRequest { pub messages: Vec<Message>, pub tools: Vec<ToolSpec> }`.
  - `pub struct AiResponse { pub content: String, pub tool_calls: Vec<ToolCall> }`.
  - The provider trait:
    ```rust
    #[async_trait] pub trait AiProvider: Send + Sync {
        fn id(&self) -> &str;
        async fn complete(&self, req: &AiRequest) -> Result<AiResponse, CapabilityError>;
    }
    ```
  - `pub struct AiSender` with `pub async fn complete(&self, req: AiRequest, r: &mut Redactor) -> Result<AiResponse, CapabilityError>`. It redacts every message `content` and every `tool_calls[].arguments` before any provider sees them, and restores both in the response. Failover works as in `MessengerSender`: `Unavailable`, `Quota` and `Auth` fall through to the next provider, anything else stops. With no provider configured it returns `Unavailable("no ai provider configured")`.
  - `pub struct FakeAi { pub script: Mutex<VecDeque<Result<AiResponse, CapabilityError>>>, pub seen: Mutex<Vec<AiRequest>> }`. It records every request it receives; once the script is empty it returns `AiResponse { content: "باشه.", tool_calls: [] }`.
- Produces, in `redact.rs`: `pub struct Redactor` (`Default`), with:
  - `pub fn redact(&mut self, s: &str) -> String`. Within one `Redactor` the same value always gets the same placeholder.
  - `pub fn restore(&self, s: &str) -> String`.

  Patterns:
  - Iranian mobiles in Latin, Persian or Arabic digits, with optional `+98` / `0098` / `0` and spaces or dashes between digits. `normalize_ir_mobile` decides whether a candidate is a mobile number.
  - Emails.
  - 16 digits in groups of 4, separated by space or dash or not at all.

  Placeholders are `[PHONE_n]`, `[EMAIL_n]` and `[CARD_n]`, numbered from 1 per kind.
- Produces, in `contract.rs`: `pub async fn ai_suite(p: &dyn AiProvider)`. The provider must already be pointed at a mock that follows the suite's script (see Task 2). The suite asserts:
  - a plain request returns non-empty content;
  - a request with one tool returns that tool's call with the expected `arguments`.

- [ ] **Step 1: Write the failing tests**
  - `redact_mobile_all_digit_forms`: `"تماس: ۰۹۱۲ ۳۴۵ ۶۷۸۹ یا +98 912-345-6789"` → `"تماس: [PHONE_1] یا [PHONE_1]"`. Both forms normalize to the same number, so they share one placeholder.
  - `redact_email_and_card`: `"a.b@x.ir 6037-9911-2233-4455"` → `"[EMAIL_1] [CARD_1]"`.
  - `redact_leaves_prices_and_zwnj`: `"قیمت ۱۵۰۰۰۰۰۰۰۰ ریال می‌شود"` is unchanged, byte-for-byte.
  - `restore_roundtrip`: `restore(redact(x)) == x` for each input above.
  - `sender_redacts_before_provider_and_restores_after`:
    - the user message contains `09123456789`;
    - FakeAi is scripted to return a tool call with `arguments = "{\"phone\":\"[PHONE_1]\"}"`;
    - assert `seen[0]` contains no `09123456789`;
    - assert the returned arguments contain `09123456789`.
  - `sender_fails_over_on_unavailable_and_auth`: provider A returns `Auth`, provider B answers; the result comes from B. With every provider down, the result is `Unavailable`.
  - `sender_stops_on_other`: A returns `Other("bad request")`, so B is never called.
  - `capabilities_has_ai_only_with_provider`: `Capabilities::new(["ai"]).has("ai") == false`; with a provider added, it is `true`.

- [ ] **Step 2: Run `cargo test -p ground-core capability::` and confirm the tests fail to compile**

- [ ] **Step 3: Implement it.** Scan for card numbers before phones, so no digit run is caught twice. Phone candidate regex: digit runs of 10 to 14 characters in any of the three digit sets, with optional `+`, spaces and dashes inside. Keep only the ones `normalize_ir_mobile` accepts.

- [ ] **Step 4: Run `cargo test -p ground-core` and confirm everything passes; then run `just check`**

- [ ] **Step 5: Commit**: `feat(core): ai capability with mandatory redaction`

---

### Task 2: The OpenAI-compatible provider (AvalAI and the local model) and `[[ai]]` config

**Files:**
- Create: `crates/providers/openai_compat/{Cargo.toml,src/lib.rs,tests/contract.rs}` (AGPL-3.0)
- Modify: `crates/core/src/config.rs` (`ai: Vec<AiConfig>`), `crates/server/src/app.rs` (`capabilities` adds each `[[ai]]` in order), `crates/server/Cargo.toml`, `site.toml.example`, `deploy/README.md`

**Interfaces:**
- Consumes: `AiProvider`, `AiRequest`, `AiResponse`, `CapabilityError` and `ai_suite`, from Task 1.
- Produces: `OpenAiCompat::new(id: String, api_base: url::Url, token: Option<String>, model: String, timeout: Duration) -> anyhow::Result<OpenAiCompat>`.
  - It calls `POST {api_base}/chat/completions` with Bearer auth when a token is set.
  - Body: `{model, messages, tools?}`, with tools in OpenAI `function` form.
  - It parses `choices[0].message.{content, tool_calls[].{id, function.{name, arguments}}}`.
  - It maps errors:
    - 401 or 403 → `Auth`;
    - 429 → `Quota`;
    - 5xx, a timeout or a connection failure → `Unavailable`;
    - any other non-2xx → `Other(<status only>)`.
  - It never puts the body or the token in an error. `Debug` hides the token.
- Produces: `[[ai]]` in the config, as `AiConfig { id: String, api_base: Url, model: String, token: Option<String>, timeout_secs: u64 = 60 }`. It is hand-deserialized like `BaleConfig`: an unknown key is named, but no value is ever quoted. Order is failover order. The example config shows:
  - `id = "avalai"`, `api_base = "https://api.avalai.ir/v1"`, with the token coming from the secrets file;
  - `id = "local"`, `api_base = "http://127.0.0.1:8080/v1"`, with no token.

- [ ] **Step 1: Write the failing tests**
  - In `tests/contract.rs`:
    - start an axum mock on `127.0.0.1:0` that answers `/chat/completions` per the `ai_suite` script, and run `ai_suite`;
    - `maps_401_to_auth`, `maps_429_to_quota`, `maps_500_and_timeout_to_unavailable`: the timeout case uses `timeout = 200ms` against a mock that sleeps for 1 second;
    - `request_has_bearer_and_model`: the mock records the headers and body; assert `authorization == "Bearer t"` and `body.model == "m"`;
    - `local_without_token_sends_no_auth_header`.
  - In `config.rs` tests:
    - `ai_config_error_never_echoes_token`: a bad `[[ai]]` entry whose `token = "sk-SECRET"` sits next to an unknown key; the error string doesn't contain `SECRET`;
    - `ai_order_preserved`.

- [ ] **Step 2: Run `cargo test -p ground-provider-openai-compat` and confirm the tests fail**

- [ ] **Step 3: Implement it.** Use a reqwest client with rustls and the per-provider timeout. Add the crate to the workspace members; `crates/providers/*` is already a glob.

- [ ] **Step 4: Run the tests and `just check`; confirm they pass**

- [ ] **Step 5: Commit**: `feat(providers): OpenAI-compatible ai provider for AvalAI and local models`

---

### Task 3: The business brain (`brain` settings group, seeded from the pack)

**Files:**
- Create: `crates/core/src/agent/brain.rs` (with `crates/core/src/agent/mod.rs`)
- Modify: the kernel group registration (next to `theme`), `crates/server/src/pack.rs`, `packs/professional/pack.json`, `crates/server/tests/` (the pack test)

**Interfaces:**
- Produces: `pub struct Brain` (`SettingsGroup`, `GROUP = "brain"`, `LABEL = "شناخت کسب‌وکار"`, `deny_unknown_fields`, `Default` = all empty). Its fields, each with a Persian `x-label`:
  - `name: String` (max 120);
  - `industry: String` (max 60);
  - `services: Vec<Service { name: String, price: Option<String>, note: Option<String> }>` (max 30);
  - `area: String`;
  - `hours: String`;
  - `tone: String` (max 200);
  - `audience: String`;
  - `faqs: Vec<Faq { q: String, a: String }>` (max 30).
- Produces: `pub fn brain_prompt(b: &Brain) -> String`. It is a compact Persian block listing the non-empty fields only. An all-empty brain gives `""`.
- Produces: an optional `"brain"` object in the pack. `pack apply` writes it through `settings.update` only while the group has never been written; that is the same rule as `theme`, and the dry run reports it the same way.

- [ ] **Step 1: Write the failing tests**
  - `brain_prompt_skips_empty_fields`: a brain with only `name` and one service gives a string that contains both and contains no `ساعت`.
  - `brain_rejects_31_services`: the settings validation fails with code `maxItems`.
  - The pack test `pack_seeds_brain_once`:
    - apply the pack and assert `brain.name` is the pack's value;
    - change it through `settings.update`, apply again, and assert it is unchanged.

- [ ] **Step 2: Run them and confirm they fail**
- [ ] **Step 3: Implement it.** The professional pack gets a brain for a generic engineering and surveying office. Use no real business name (a project rule); reuse the services already on the pack's home page.
- [ ] **Step 4: Run `just check` and confirm it passes**
- [ ] **Step 5: Commit**: `feat: business brain settings group, seeded from packs`

---

### Task 4: Block-level page edits (`page.set_block`, `page.add_block`)

**Files:**
- Create: `crates/core/src/site/edit.rs`
- Modify: `crates/core/src/site/mod.rs` (register the two commands in `SiteModule`)
- Test: `crates/core/tests/site_edit.rs`

**Interfaces:**
- Produces two pure functions. Both validate the result with the same block validators `Page::check` uses, and on failure return `FieldErrors`, with pointers relative to the input.
  - `pub fn set_block(page: &Page, block_id: &str, props: &Value) -> Result<Page, FieldErrors>`. It shallow-merges `props` into the block's props; a `null` value removes the key. Errors: `/block_id` with `block.not_found`; `/props/...` with the block schema's codes.
  - `pub fn add_block(page: &Page, after: Option<&str>, block: &Block) -> Result<Page, FieldErrors>`. With `after = Some(id)` it inserts a **new section** holding the block directly after the section that contains `id`. With `None` it appends a new last section. Errors: `/after` with `block.not_found`; `/block/id` with `block.taken` (or the existing `block.id` charset code); `/block/type` with `block.type`.
- Produces two commands. Both have permission `page:write` and `Autonomy::Auto`. Each loads the page, calls the pure function and stores the result through the same path as `page.update`, using the optimistic lock on `version`. An agent never reaches them directly (S2-R2).
  - `page.set_block`, with input `{page_id, version, block_id, props}`.
  - `page.add_block`, with input `{page_id, version, after: Option<String>, block: Block}`.

  Both return `{id, version}`.

- [ ] **Step 1: Write the failing tests**
  - `set_block_changes_hero_title`: `set_block(home, "hero", {"title":"عنوان تازه"})`; the hero title is now `عنوان تازه`, and its `cta_href` is unchanged.
  - `set_block_unknown_id`: the error is `{"/block_id": "block.not_found"}`.
  - `set_block_rejects_javascript_href`: `{"cta_href":"javascript:alert(1)"}` fails at `/props/cta_href`.
  - `add_form_after_services`: `add_block(home, Some("services"), form{id:"contact2"})`; the section right after the one holding `services` contains exactly `[contact2]`.
  - `add_block_duplicate_id`: the error is `/block/id` with `block.taken`.
  - `set_block_command_conflict`: a stale `version` gives `entity.conflict`.
  - `set_block_event_logged`: one `page.updated` row, whose actor is the caller.

- [ ] **Step 2: Run them and confirm they fail**
- [ ] **Step 3: Implement it**
- [ ] **Step 4: Run `just check` and confirm it passes**
- [ ] **Step 5: Commit**: `feat(site): block-level page edit commands`

---

### Task 5: Changesets: store, simulate, preview, approve and reject

**Files:**
- Create: `crates/core/migrations/0008_agent.sql`, `crates/core/src/changeset.rs`, `crates/server/src/api/changesets.rs`
- Modify: `crates/core/src/lib.rs`, the kernel command registration, `crates/server/src/api/mod.rs`, `crates/server/src/problem.rs` (the new codes), `crates/server/src/public.rs` (`render_page` gains `preview: bool`, which adds the banner and the headers)
- Test: `crates/core/tests/changeset.rs`, `crates/server/tests/changesets_api.rs`

**Interfaces:**
- Migration `0008_agent.sql` creates two tables:
  - `changeset(id TEXT PK, status TEXT CHECK IN ('proposed','applied','rejected','partial'), summary TEXT, ops TEXT /*JSON*/, base TEXT /*JSON {page_id: version}*/, proposed_by TEXT, conversation_id TEXT NULL, created_at TEXT, decided_at TEXT NULL, decided_by TEXT NULL, result TEXT NULL)`;
  - `agent_message(conversation_id TEXT, seq INTEGER, role TEXT, content TEXT /*JSON Message*/, at TEXT, PRIMARY KEY(conversation_id, seq))`, used by Task 6.
- Produces: `pub struct Op { pub command: String, pub input: Value }`.
- Produces `pub struct Changesets { pool, entities, commands-free }` with three methods:
  - `pub async fn simulate(&self, ops: &[Op]) -> Result<Simulation, FieldErrorsAt>`.
    - It replays the page ops in order against the stored pages: `page.set_block` and `page.add_block` through the Task 4 pure functions, and `page.update` / `page.create` take `input.data`.
    - Any other command is checked only against its input schema.
    - `Simulation { pages: Vec<PageChange { page_id, slug, base_version, before: Option<Page>, after: Page }> }`.
    - `FieldErrorsAt { op: usize, errors: FieldErrors }`.
  - `pub async fn propose(&self, ctx: &Ctx, summary: &str, ops: Vec<Op>, conversation_id: Option<&str>) -> Result<String, CommandError>`. It simulates, stores the row with `base` taken from the simulation, and appends `changeset.proposed` (after = `{id, summary, ops}`), all in one `BEGIN IMMEDIATE`.
  - `pub async fn get(&self, id) -> Option<ChangesetView>`, plus `list(status)`. A `ChangesetView` contains the row plus `changes: Vec<PageChange>`, freshly simulated; for applied or rejected changesets that field is empty.
- Produces two commands:
  - `changeset.approve` `{id}`: permission `changeset:approve`, `Autonomy::Never`. Steps, in order:
    1. the row must be `proposed`, else `changeset.decided`;
    2. re-simulate it; any page whose current version ≠ `base` gives `changeset.stale` with nothing applied;
    3. run each op through `Commands::run` with the **approver's** ctx; on the first error, set `partial` and record `result = {applied: n, error: code}`;
    4. otherwise set `applied` and append `changeset.applied` (actor: the approver; after: `{id, proposed_by, results}`).
  - `changeset.reject` `{id}`: permission `changeset:approve`, `Autonomy::Never`, appends `changeset.rejected`.
- HTTP:
  - `GET /v1/changesets?status=proposed` and `GET /v1/changesets/{id}`, both needing `changeset:read`;
  - `POST /v1/changesets/{id}/approve` and `POST /v1/changesets/{id}/reject`, which go through `Commands::run`;
  - `GET /v1/changesets/{id}/preview/{page_id}`, which needs a session with `page:read`, returns the `render_page` HTML of `after` with `preview = true`, and gives 404 `changeset.not_found` when the page isn't in the changeset.
- The owner role holds `changeset:*` (`*:*` already matches).

- [ ] **Step 1: Write the failing tests**
  - `propose_then_approve_applies_and_logs`:
    - propose `[page.set_block hero title]` as an agent and assert the status is `proposed`;
    - approve it as a human and assert the page title changed, the status is `applied`, the event log reads `changeset.proposed` (agent) → `page.updated` (human) → `changeset.applied` (human), and `verify` passes.
  - `approve_stale_applies_nothing`: propose, then make a human `page.update`, then approve; the result is `changeset.stale`, the page still holds the human's edit, and the changeset is still `proposed`.
  - `approve_twice_is_decided`: a second approve gives `changeset.decided`.
  - `agent_cannot_approve`: an agent actor holding `*:*` gets `Forbidden` (Never).
  - `propose_rejects_invalid_op`: `set_block` with an unknown block gives `FieldErrorsAt { op: 0, "/block_id": "block.not_found" }`, and no row is written.
  - `simulate_chains_ops_on_same_page`: `add_block` then `set_block` on the new block both succeed in simulation.
  - Server:
    - `preview_renders_after_with_banner_and_noindex`: the body contains the new title and `پیش‌نمایش — هنوز منتشر نشده`; the header `x-robots-tag: noindex` is present; the public `/` still shows the old title.
    - `preview_requires_session`: the response is 401.
    - `reader_cannot_approve`: a user with only `page:read` and `changeset:read` gets 403 `auth.forbidden`.

- [ ] **Step 2: Run them and confirm they fail**
- [ ] **Step 3: Implement it**
- [ ] **Step 4: Run `just check` and confirm it passes**
- [ ] **Step 5: Commit**: `feat: changesets with simulation, private preview, approve and reject`

---

### Task 6: The agent turn and `POST /v1/agent/chat`

**Files:**
- Modify: `crates/core/src/agent/mod.rs`; create `crates/core/src/agent/turn.rs`
- Modify: `crates/core/src/auth.rs` (`Actor::agent_for`), `crates/server/src/api/agent.rs` (chat and conversation routes; `/agent/tools` unchanged)
- Test: `crates/core/tests/agent_turn.rs`, `crates/server/tests/agent_api.rs`

**Interfaces:**
- Consumes: `AiSender`/`Redactor` (Task 1), `brain_prompt` (Task 3), `Changesets::simulate` / `propose` (Task 5), and `Commands::list_for`.
- Produces: `Actor::agent_for(user: &Actor) -> Actor` (S2-R7).
- Produces the turn function:
  ```rust
  pub async fn run_turn(deps: &AgentDeps, ctx: &Ctx /* agent actor */, conversation_id: Option<&str>, text: &str) -> Result<TurnOutcome, AgentError>
  ```
  - `AgentDeps { pool, ai: AiSender, commands: Arc<Commands>, changesets: Changesets, settings: Arc<SettingsStore>, entities: EntityStore }`.
  - `TurnOutcome { conversation_id: String, reply: String, changeset_id: Option<String> }`.
  - `AgentError` is `Unavailable` (→ `agent.unavailable`), `Missing` (→ `capability.missing`), or `Other`.
- Algorithm (the behaviour the tests pin down):
  1. Load the conversation's prior messages (or start a new id). Build the system message from a fixed English instruction block plus `brain_prompt`. The instructions say:
     - always reply in Persian;
     - edit only through the tools;
     - read a page before editing it;
     - every edit is queued for the owner's approval.
  2. Tools offered:
     - three read tools that run immediately under the agent's permissions: `read__pages` (slug, title, id, version), `read__page` `{id}` (the full page), `read__brain`;
     - every command in `list_for(agent)`, named as in `/agent/tools`.
  3. Loop at most **6** model calls, using one `Redactor` for the whole turn:
     - a read tool runs and its JSON result goes back;
     - a command tool parses its arguments; non-JSON returns the tool error `"arguments must be a JSON object"`, and an unknown name returns `"unknown tool"`;
     - otherwise the op is appended to the draft, and `simulate(draft)` runs. On error the op is popped and the errors go back as the tool result; on success the result is `"queued for owner approval"`.
     - A reply with no tool calls ends the loop.
  4. If the draft isn't empty, `propose(summary = the final reply truncated to 200 chars, ops = draft, conversation_id)`.
  5. Store the user, assistant and tool messages in `agent_message`; they are **restored**, i.e. unredacted, because they're the owner's own data (S2-R4). Append one `agent.turn` event with after = `{conversation_id, model_calls, tool_calls, changeset_id}` and no text.
  6. After 6 calls without a final reply, the reply is `«کار را تا همین‌جا آماده کردم؛ پیشنهاد را بررسی کنید.»` and the turn proposes whatever was queued.
- HTTP:
  - `POST /v1/agent/chat` with `{conversation_id?, text (1..=2000 chars)}` → `{conversation_id, reply, changeset_id?}`. It needs a session with `agent:chat`; the owner already matches `*:*`.
  - `GET /v1/agent/conversations/{id}` → `{messages: [{role, content}]}`, with tool messages left out.
- Messages are serialized per conversation: a second concurrent chat on the same conversation waits.

- [ ] **Step 1: Write the failing tests** (FakeAi everywhere)
  - `turn_queues_edit_as_changeset_not_applied`:
    - FakeAi is scripted: `read__page{home}` → `page__set_block{hero title}` → the final text `«تیتر را عوض کردم.»`;
    - the outcome has a `changeset_id`; the stored page is unchanged; the changeset view shows the new title in `after`.
  - `turn_includes_brain_and_tools`: `seen[0].messages[0]` contains the brain's `name`; the tools include `read__page` and `page__set_block`, and not `changeset__approve`.
  - `turn_redacts_owner_phone`: the user text contains `۰۹۱۲۳۴۵۶۷۸۹`; no `seen` request contains `912` in any digit set; the queued op holds `09123456789` when FakeAi echoes `[PHONE_1]` back in its args.
  - `bad_tool_calls_return_errors_and_continue`: an unknown tool, non-JSON args and a `block.not_found` op each produce a `Tool` message carrying the error, and the turn still ends with the scripted final reply.
  - `loop_capped_at_six_calls`: FakeAi always returns a tool call; `seen.len() == 6` and the reply is the fixed Persian line.
  - `ai_unavailable_returns_error_and_queues_nothing`: the result is `AgentError::Unavailable`, with no changeset row.
  - `turn_event_has_no_text`: the `agent.turn` event's `after` has no `text` or `content` key.
  - Server:
    - `chat_requires_session` (401);
    - `chat_without_ai_is_capability_missing` (`capability.missing`);
    - `chat_roundtrip_returns_reply_and_changeset`.

- [ ] **Step 2: Run them and confirm they fail**
- [ ] **Step 3: Implement it**
- [ ] **Step 4: Run `just check` and confirm it passes**
- [ ] **Step 5: Commit**: `feat: agent turn with read tools, queued edits and redaction`

---

### Task 7: The dashboard chat panel and the changeset card

**Files:**
- Create: `web/dashboard/src/routes/agent/+page.svelte`, `web/dashboard/src/lib/ChangesetCard.svelte`, `web/dashboard/src/lib/ChangesetCard.test.ts`, `web/dashboard/src/routes/agent/agent.test.ts`
- Modify: `web/dashboard/src/lib/api.ts`, `web/dashboard/src/lib/types.ts`, `web/dashboard/src/lib/messages.ts` (+ test), `web/dashboard/src/routes/+layout.svelte` (a nav link `دستیار`)

**Interfaces:**
- Consumes: the HTTP routes from Tasks 5 and 6.
- Produces, in `api.ts`: `chat(text, conversationId?)`, `conversation(id)`, `changesets(status?)`, `changeset(id)`, `approveChangeset(id)`, `rejectChangeset(id)`, and `previewUrl(id, pageId)`, which returns a string.
- The `/agent` page has three parts:
  - **The message list.** User messages sit at the start side, replies at the end side, and text is in `dir="auto"` bubbles. The conversation id is kept in `sessionStorage` so a reload keeps the thread.
  - **The input.** It is a textarea with a `ارسال` button. Enter sends, and Shift+Enter makes a new line. While a turn runs, the input is disabled and `در حال فکر کردن…` is shown.
  - **A `ChangesetCard`** for the turn's `changeset_id`, and one for every other `proposed` changeset, listed above the input.

  `ChangesetCard` shows:
  - the summary;
  - for each page, its title and slug, plus a block-level diff list: changed props shown as `قبل` / `بعد` lines, and added blocks marked `افزوده`;
  - a `پیش‌نمایش` link that opens the preview in a new tab;
  - the buttons `تأیید و انتشار` and `رد`.

  After approval the card shows `منتشر شد` with a link to the public page. If the answer is `changeset.stale`, the card shows the Persian message and keeps the buttons.
- `messages.ts` gains Persian text for:
  - `changeset.not_found`;
  - `changeset.decided`;
  - `changeset.stale` («صفحه پس از این پیشنهاد تغییر کرده است؛ دوباره از دستیار بخواهید.»);
  - `agent.unavailable` («دستیار هوش مصنوعی فعلاً در دسترس نیست.»);
  - `block.not_found`, `block.taken` and `block.type`.

- [ ] **Step 1: Write the failing tests** (vitest)
  - `ChangesetCard renders before/after for a changed hero title`.
  - `approve calls api and shows published state`.
  - `stale shows Persian message and keeps buttons`.
  - `agent page sends on Enter, not on Shift+Enter`.
  - `agent page restores conversation from sessionStorage`.
  - `messages has Persian for all S2 codes`.
- [ ] **Step 2: Run `pnpm -C web/dashboard test` and confirm the tests fail**
- [ ] **Step 3: Implement it**
- [ ] **Step 4: Run `just check` and confirm it passes**
- [ ] **Step 5: Commit**: `feat(dashboard): agent chat panel with changeset preview and approve`

---

### Task 8: The S2 exit test, docs and parking

**Files:**
- Create: `crates/server/tests/s2_exit.rs`
- Modify: `KERNEL.md` (candidates: `ai` capability, Changeset, Redactor; one consumer each so far), `PARKING.md` (Bale owner chat S2-R6, per-skill autonomy S2-R2, the Party timeline for conversations S2-R4, the provider gateway S2-R1, transaction-threaded changeset apply S2-R3), `deploy/README.md` (`[[ai]]` and where the key goes)

- [ ] **Step 1: Write `north_star_agent`**, using FakeAi through `build_app_with`. It walks the demo's steps 3 and 4:
  1. Apply the professional pack.
  2. Log in as the owner.
  3. `POST /v1/agent/chat` with «تیتر را به "نقشه‌برداری دقیق در تهران" تغییر بده و زیر خدمات یک فرم تماس اضافه کن». FakeAi is scripted to call `read__page`, then `page__set_block`, then `page__add_block`, then reply.
  4. Assert the reply is in Persian and the `changeset_id` is set.
  5. `GET` the preview: it contains the new headline and a `<form`.
  6. `GET /`: still the old headline.
  7. Approve it.
  8. `GET /`: the new headline and the new form are there.
  9. `POST /f/home/<new form id>` creates a lead. This ties the new form to the S1 path.
  10. Check the event log: `agent.turn` (agent) → `changeset.proposed` (agent) → `page.updated` ×2 (human) → `changeset.applied` (human), and `verify` is ok.
  11. No FakeAi request contains the owner's phone.
- [ ] **Step 2: Run it; it fails until all of Tasks 1–7 are in, so fix only wiring gaps here**
- [ ] **Step 3: Update the docs**
- [ ] **Step 4: Run `just check` and confirm it passes**
- [ ] **Step 5: Commit**: `test: S2 exit — agent proposes, owner previews and approves`

---

## Not in S2 (and where it goes)
- The provider gateway, metering and caps: S5 (S2-R1).
- Owner chat over Bale: after Phase S (S2-R6).
- Skills as data, and autonomy per skill: Phase W.
- The built-in MCP server: Phase W, because `/v1/agent/tools` already exposes the same tool list.
- A real AvalAI smoke test needs a key; run it by hand before go-live, like the Bale check in S1.
