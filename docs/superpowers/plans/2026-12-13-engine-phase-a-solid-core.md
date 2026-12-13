# Engine phase A: solid core — Implementation Plan

> **Status: executed, merged in #220.** The checkboxes below were not ticked during execution; the merged PR is the record.

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Build the durable, governed core that every later engine phase runs on, as a new `karb-engine` crate in the Karbaft workspace. It covers the run journal, park and resume, exactly-once effects, config, governance in the loop, and a hardened model gateway.

**Architecture:**
- A library crate, `crates/engine`, linked into each tenant's process (decision D26).
- It owns `engine_`-prefixed tables, created by idempotent DDL at boot, the same pattern modules use. The core migrations are frozen.
- Every side effect goes through `karb_core::command::Commands::run`.
- **Exactly-once:** every command call carries `Ctx.cause = "engine:<run_id>:<step_no>"`. Karbaft's kernel invariant K1 guarantees each write command logs an event in the same transaction, so after a crash, an `event_log` row with that `cause` proves the effect happened.
- **Gateway:** the gateway wraps each `AiProvider` in a retry-and-breaker decorator and picks an `AiSender` per task class. `AiSender` already redacts and fails over.

**Tech Stack:** Rust 2024; tokio, sqlx (SQLite), serde, toml, schemars + jsonschema, sha2, chrono + chrono-tz, thiserror, anyhow, async-trait, reqwest (provider crate only). All are already workspace dependencies.

**Spec:** the engine spec (2026-12-13, kept outside this repository; its decisions are summarised in ADR 0025) (§5.1, §5.6, §5.11, §6 model layer, §10 phase A). Requirement ids (R-nnn) refer to the requirements inventory kept with that spec.

**Where:**
- Code goes in this repository, on a feature branch off `dev` in a worktree (`.worktrees/engine-phase-a/`, with `.sid-identity` and `.envrc` copied).
- Land by PR only.
- Never push, or apply the `core-change` label, without the founder.

## Global Constraints

- **Placement:**
  - New crate `crates/engine`, package `karb-engine`, added to the workspace `members` in the root `Cargo.toml`.
  - Nothing goes under `crates/core/src` except Task 9. Core line budget: `CORE_LINE_BUDGET = 24_500`; it's at about 24,177 today.
  - Task 9 touches `crates/core/src`, so its PR needs the founder-applied `core-change` label (ADR 0024 F23). Agents never apply that label.
- **Schema:**
  - Tables are named `engine_*` and created with `CREATE TABLE IF NOT EXISTS` in `karb_engine::schema::SETUP`, run at boot.
  - No file under `crates/core/migrations/` is added or changed (frozen, `FROZEN.sha256`).
- **Time:**
  - Inject time through `Ctx.clock` / `Arc<dyn Clock>`; never call `Utc::now()` directly.
  - Store times as `karb_core::clock::to_db` text.
  - Budget days and months use the `Asia/Tehran` time zone.
- **Defaults** (spec §5.6, configurable in `budgets.toml`):

  | Setting | Default |
  |---|---|
  | Per run | `max_turns = 30`, `per_run_usd = 0.30` |
  | Per role | `per_role_day_usd = 2.0` |
  | Global | `global_day_usd = 6.0`, `global_month_usd = 120.0` |
  | Alerts | at 50, 80 and 100 % |
  | Founder attention | `max_pending_approvals = 20`, `max_sends_per_channel_day = 15` |
  | Breaker | opens after 3 consecutive failures, stays open 15 minutes |
  | Retries | ≤ 3 attempts per provider |
  | Balance runway | alert below 7 days |
  | Run lease | 60 seconds |
- **Money:** USD amounts are stored as integer micro-dollars (`i64`, 1 USD = 1_000_000). The rial amount is stored next to it when known.
- **Agents' actors** have `ActorKind::Agent`, `sub = "agent:<role>"`, and permissions = the role's allow-list ∩ `Actor::agent_for(owner)` permissions.
- **Untrusted input:** model output never chooses an idempotency key, a recipient or a risk tier.
- **No agent frameworks or vendor SDKs** (D21, D22). `rmcp` and `c2pa-rs` are allowed (D25) but not used in phase A.
- **Commits:**
  - Conventional commit messages, ending with `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`.
  - Run `cargo test -p karb-engine` before each commit, and the whole workspace's `cargo test` before the PR.

## Review Focus

1. **Two workers on one run.** A slow step outlives its 60 s lease, and a second worker claims the run. The first worker's later writes must be rejected (lease fencing), never interleaved. Owned by Task 2: `stale_lease_holder_cannot_append_step`.
2. **Config edited while a run is in flight.** The run keeps the config version it started with, and new runs get the new one. Owned by Task 4: `running_run_keeps_its_pinned_config`.
3. **Spend across Tehran midnight.** Daily budgets reset at 00:00 Asia/Tehran, not UTC. Owned by Task 6: `day_budget_resets_at_tehran_midnight`.
4. **A breaker in half-open state** lets exactly one probe through. Concurrent callers fail fast until the probe succeeds. Owned by Task 8: `half_open_allows_single_probe`.
5. **An approved action whose content was edited after approval.** The send is refused, because approval is bound to the content hash. Owned by Task 5: `approval_refused_when_content_hash_changes`.

---

### Task 1: Crate, schema and run store

**Files:**
- Modify: `Cargo.toml` (workspace `members` += `"crates/engine"`)
- Create: `crates/engine/Cargo.toml`, `crates/engine/src/lib.rs`, `crates/engine/src/schema.rs`, `crates/engine/src/run.rs`
- Test: `crates/engine/tests/run_store.rs`

**Interfaces:**
- Produces:
  - `schema::SETUP: &str` and `schema::setup(pool: &SqlitePool) -> anyhow::Result<()>`.
  - `RunId(String)`.
  - `enum RunStatus { Queued, Running, Parked, Waiting, Done, Failed, Cancelled, OverBudget }`, stored lowercase snake.
  - `struct NewRun { role: String, pack: String, config_hash: String, code_version: String, input: Value }`.
  - `struct Lease { run_id: RunId, worker: String, token: i64, expires_at: DateTime<Utc> }`.
  - `RunStore::new(pool: SqlitePool, clock: Arc<dyn Clock>)`, with these methods:
    - `create(&self, ctx: &Ctx, r: NewRun) -> anyhow::Result<RunId>`, which writes an `event_log` row (`entity_type "engine_run"`, `event "engine_run.created"`, no values);
    - `claim_due(&self, worker: &str, limit: i64) -> anyhow::Result<Vec<Lease>>`;
    - `renew(&self, l: &Lease) -> anyhow::Result<bool>`;
    - `set_status(&self, l: &Lease, s: RunStatus, wake_at: Option<DateTime<Utc>>, parked_on: Option<&str>) -> anyhow::Result<bool>`;
    - `get(&self, id: &RunId) -> anyhow::Result<Option<RunRow>>`.
- `engine_run` columns: `id, role, pack, config_hash, code_version, status, input, wake_at, parked_on, lease_worker, lease_token, lease_expires_at, max_turns, budget_usd_micros, spent_usd_micros, created_at, updated_at`. Index `(status, wake_at)`.
- **Leases:** a claim sets `lease_token = lease_token + 1` and expires after 60 s. `renew` and `set_status` succeed only while `lease_token` matches; that's the fencing.

- [ ] **Step 1: Write failing tests** in `tests/run_store.rs`, using a `FixedClock` and an in-memory pool with core migrations + `schema::setup`:
  - `create_then_claim_returns_queued_run`: one claim returns 1 lease and the status becomes `running`.
  - `claimed_run_is_not_claimed_twice`.
  - `expired_lease_is_reclaimable_with_higher_token`: advance the clock 61 s, claim again, `token` is 2.
  - `stale_lease_holder_cannot_append_step` (Review Focus 1): after the reclaim, `set_status(old_lease, Done, ..)` returns `false` and the status is unchanged.
  - `create_writes_engine_run_created_event`.
- [ ] **Step 2: Run** `cargo test -p karb-engine --test run_store`. Expected: FAIL (crate or items not found).
- [ ] **Step 3: Implement** the schema, `RunStore` and `RunStatus` per the Interfaces. Claim uses `UPDATE … WHERE id IN (SELECT id FROM engine_run WHERE (status='queued' OR (status IN ('waiting') AND wake_at <= ?) OR (status='running' AND lease_expires_at <= ?)) LIMIT ?) RETURNING …` inside `BEGIN IMMEDIATE`.
- [ ] **Step 4: Run** the same command. Expected: PASS.
- [ ] **Step 5: Commit** `feat(engine): karb-engine crate, engine_run table and leased run store`.

### Task 2: Step journal and exactly-once effects

**Files:**
- Create: `crates/engine/src/journal.rs`
- Modify: `crates/engine/src/schema.rs` (adds `engine_step`)
- Test: `crates/engine/tests/journal.rs`

**Interfaces:**
- Consumes: `Lease`, `RunStore` (Task 1).
- Produces:
  - `enum StepKind { Model, Tool, Wait, Handoff }`.
  - `struct StepRecord { run_id: RunId, step_no: i64, kind: StepKind, input_hash: String, provenance: Provenance, output: Option<Value>, status: StepStatus, cost_usd_micros: i64, attrs: Value }`.
  - `enum Provenance { Trusted, Internal, Untrusted }`.
  - `enum StepStatus { Started, Done, Failed }`.
  - `Journal::new(pool, clock)`, with these methods:
    - `begin(&self, l: &Lease, kind: StepKind, input: &Value, prov: Provenance) -> anyhow::Result<i64>`, returning `step_no`. It's fenced by the lease token. If the last step is `Started` with the same `input_hash`, it returns that step's number (resume).
    - `finish(&self, l: &Lease, step_no: i64, output: Value, cost_usd_micros: i64, attrs: Value) -> anyhow::Result<bool>`.
    - `steps(&self, id: &RunId) -> anyhow::Result<Vec<StepRecord>>`.
  - `effect_key(run: &RunId, step_no: i64) -> String`, which returns `"engine:<run>:<step_no>"`.
  - `async fn effect_applied(pool: &SqlitePool, key: &str) -> anyhow::Result<bool>`: `SELECT 1 FROM event_log WHERE cause = ? LIMIT 1`.
  - `async fn run_tool(cmds: &Commands, base: &Ctx, key: &str, name: &str, input: Value) -> Result<ToolOutcome, CommandError>`. It clones `base` with `cause = Some(key)`. If `effect_applied(key)` is already true it returns `ToolOutcome::AlreadyApplied` without running; otherwise `ToolOutcome::Ran(Value)`.
- `engine_step` columns: `run_id, step_no, kind, input_hash, provenance, output, status, cost_usd_micros, attrs, started_at, finished_at`, primary key `(run_id, step_no)`.
- `attrs` holds the OTel GenAI fields: `gen_ai.operation.name`, `gen_ai.request.model`, `gen_ai.usage.input_tokens`, `gen_ai.usage.output_tokens`, policy decision, approver. Never prompt or reply text.

- [ ] **Step 1: Write failing tests:**
  - `begin_finish_records_ordered_steps`.
  - `begin_after_crash_resumes_started_step_with_same_input`.
  - `tool_with_applied_effect_is_not_rerun`: register a test command that creates an entity. Call `run_tool` with key K; delete nothing; call `run_tool` again with K. The outcome is `AlreadyApplied`, and the entity count is 1.
  - `read_only_tool_reruns_harmlessly`.
  - `effect_key_is_not_derived_from_model_output`: the key depends only on `(run_id, step_no)`.
- [ ] **Step 2: Run** `cargo test -p karb-engine --test journal`. Expected: FAIL.
- [ ] **Step 3: Implement** per the Interfaces. `input_hash` is the sha256 hex of canonical JSON (keys sorted).
- [ ] **Step 4: Run** the same command. Expected: PASS.
- [ ] **Step 5: Commit** `feat(engine): step journal with lease fencing and exactly-once tool effects`.

### Task 3: Park, wake and resume

**Files:**
- Create: `crates/engine/src/park.rs`
- Test: `crates/engine/tests/park.rs`

**Interfaces:**
- Consumes: `RunStore`, `RunStatus` (Task 1).
- Produces: `enum ApprovalStatus { Pending, Approved, Rejected }` and `#[async_trait] trait ApprovalLookup: Send + Sync { async fn status(&self, id: &str) -> anyhow::Result<ApprovalStatus>; }`, both in `park.rs`. Task 5's `ApprovalStore` implements `ApprovalLookup`; Task 3's tests use an in-test fake.
- Also produces: `Scheduler::new(runs: RunStore, approvals: Arc<dyn ApprovalLookup>, clock)`, with `tick(&self) -> anyhow::Result<TickReport { woken: usize, resumed: usize }>`. It moves:
  - `waiting` runs with `wake_at <= now` to `queued`;
  - `parked` runs whose `parked_on = "approval:<id>"` is decided to `queued`.
- **Timing:** the server calls `tick` every minute and also on a `tokio::sync::Notify` whenever an approval is decided. Wiring into `crates/server` is Task 10.

- [ ] **Step 1: Write failing tests:**
  - `waiting_run_wakes_at_wake_at_not_before`.
  - `parked_run_stays_parked_until_approval_decided`.
  - `rejected_approval_resumes_run_with_rejection_visible`: the run is queued, and `get(run).parked_on` keeps the id so the runner can read the decision.
- [ ] **Step 2: Run** `cargo test -p karb-engine --test park`. Expected: FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run** the same command. Expected: PASS.
- [ ] **Step 5: Commit** `feat(engine): scheduler wakes timed runs and resumes runs parked on approvals`.

### Task 4: Config loader, hash, pinning and Rule-of-Two check

**Files:**
- Create: `crates/engine/src/config.rs`; fixtures `crates/engine/tests/fixtures/config/{agents/drafter.toml,agents/researcher.toml,routing.toml,budgets.toml,policy.toml,nodes.toml}`
- Modify: `crates/engine/src/schema.rs` (adds `engine_config_version(hash PRIMARY KEY, body, loaded_at)`)
- Test: `crates/engine/tests/config.rs`

**Interfaces:**
- Produces:
  - `EngineConfig { agents: BTreeMap<String, AgentDef>, routing: Routing, budgets: Budgets, policy: PolicyFile, nodes: Nodes }`. Every struct is `#[serde(deny_unknown_fields)]` and `JsonSchema`.
  - `AgentDef { role, model_class, skills: Vec<String>, tools: Vec<String>, max_turns: u32, per_run_usd: f64, node: String, reads_untrusted: bool, reads_sensitive: bool }`.
  - `Routing { classes: BTreeMap<String, BTreeMap<String, Vec<String>>> }`, meaning class → node → ordered provider ids.
  - `Budgets` holds the Global Constraints defaults.
  - `PolicyFile { tiers: BTreeMap<String, RiskTier>, outbound_tools: BTreeSet<String> }`.
  - `Nodes { this_node: String, roles: BTreeMap<String, Vec<String>> }`.
  - `load_dir(dir: &Path) -> Result<(EngineConfig, ConfigHash), ConfigError>`. `ConfigHash(String)` is the sha256 hex over the sorted relative paths and file bytes.
  - `ConfigError` messages name the file and field, and **never quote values** (secret-safety, as in `crates/core/src/config.rs`).
  - `ConfigStore::pin(&self, cfg_hash, body) -> anyhow::Result<()>` and `ConfigStore::get(&self, hash) -> anyhow::Result<Option<EngineConfig>>`.
- **Rule of Two:** a role fails to load if `reads_untrusted && reads_sensitive` and any of its `tools` is in `policy.outbound_tools`. The error is `ConfigError::RuleOfTwo { role }`.
- Every tool named by an agent must have a tier in `policy.tiers`, or the error is `ConfigError::UntieredTool { role, tool }`.

- [ ] **Step 1: Write failing tests:**
  - `loads_fixture_and_hash_is_stable`.
  - `hash_changes_when_any_file_changes`.
  - `unknown_field_is_rejected_without_quoting_value`: the error string doesn't contain the fixture's secret-looking value.
  - `rule_of_two_violation_rejected`.
  - `untiered_tool_rejected`.
  - `running_run_keeps_its_pinned_config` (Review Focus 2): pin A, start a run with A, load B. `ConfigStore::get(A)` still returns A's body.
- [ ] **Step 2: Run** `cargo test -p karb-engine --test config`. Expected: FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run** the same command. Expected: PASS.
- [ ] **Step 5: Commit** `feat(engine): declarative config loader with hash pinning and Rule-of-Two check`.

### Task 5: Risk tiers, role identities and approvals

**Files:**
- Create: `crates/engine/src/policy.rs`, `crates/engine/src/identity.rs`, `crates/engine/src/approval.rs`
- Modify: `crates/engine/src/schema.rs` (adds `engine_approval`)
- Test: `crates/engine/tests/policy.rs`

**Interfaces:**
- Consumes: `EngineConfig`, `PolicyFile` (Task 4); `run_tool` (Task 2).
- Produces:
  - `enum RiskTier { R0, R1, R2, R3, R4 }`.
  - `enum GateDecision { Run, NeedsApproval, Deny { reason: String } }`.
  - `fn gate(cfg: &EngineConfig, role: &str, tool: &str) -> GateDecision`:
    - not in the role's `tools`, or untiered → `Deny`;
    - `R4` → `Deny`;
    - `R3` → `NeedsApproval`;
    - `R0`–`R2` → `Run`.
  - `fn role_actor(owner: &Actor, cfg: &EngineConfig, role: &str) -> Actor`: `sub = "agent:<role>"`, `kind = Agent`, permissions = `agent_for(owner).perms` restricted to the permissions of the role's tools.
  - `ApprovalStore::new(pool, clock)`, with these methods:
    - `request(&self, ctx: &Ctx, run: &RunId, tool: &str, input: &Value, summary: &str, provenance: Provenance) -> anyhow::Result<String>`, returning the approval id and storing `content_hash = sha256(canonical(tool, input))`;
    - `decide(&self, ctx: &Ctx, id: &str, approve: bool) -> Result<(), CommandError>`, human actors only (`ActorKind::Human`), otherwise `Forbidden`;
    - `status(&self, id) -> anyhow::Result<ApprovalStatus>`, which implements Task 3's `ApprovalLookup` (`ApprovalStatus` comes from `park.rs`);
    - `check_unchanged(&self, id, tool, input) -> anyhow::Result<bool>`.
  - `request` fails with `ApprovalError::QueueFull` when `budgets.max_pending_approvals` (20) are pending.
- The engine commands `engine.approval.decide` and `engine.approval.list` are registered here: `Autonomy::Never` for agents, permission `engine:approve`.
- Each `request` and `decide` writes `event_log` rows `engine_approval.requested` / `engine_approval.decided`.

- [ ] **Step 1: Write failing tests:**
  - `r3_tool_needs_approval`.
  - `r4_tool_denied_for_agent`.
  - `tool_outside_role_allow_list_denied`.
  - `role_actor_never_gains_permissions_owner_lacks`.
  - `agent_cannot_decide_approval`.
  - `approval_refused_when_content_hash_changes` (Review Focus 5): request with input X; `check_unchanged(id, tool, X')` is false.
  - `twenty_first_pending_approval_is_refused`.
- [ ] **Step 2: Run** `cargo test -p karb-engine --test policy`. Expected: FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run** the same command. Expected: PASS.
- [ ] **Step 5: Commit** `feat(engine): risk tiers, per-role agent identities and content-bound approvals`.

### Task 6: Budgets and alerts

**Files:**
- Create: `crates/engine/src/budget.rs`, `crates/engine/src/alert.rs`
- Modify: `crates/engine/src/schema.rs` (adds `engine_spend(id, run_id, role, usd_micros, rial, at)`, `engine_alert_sent(window, kind, threshold)`, `engine_cap_raise(role_or_global, day, usd_micros, by)`)
- Test: `crates/engine/tests/budget.rs`

**Interfaces:**
- Consumes: `Budgets` (Task 4).
- Produces:
  - `enum BudgetDecision { Allow, Deny { scope: BudgetScope } }`.
  - `enum BudgetScope { Run, RoleDay, GlobalDay, GlobalMonth }`.
  - `BudgetGuard::new(pool, clock, budgets)`, with these methods:
    - `preflight(&self, run: &RunRow, role: &str, estimate_usd_micros: i64) -> anyhow::Result<BudgetDecision>`;
    - `record(&self, run: &RunId, role: &str, usd_micros: i64, rial: Option<i64>) -> anyhow::Result<()>`;
    - `raise_today(&self, ctx: &Ctx, scope_key: &str, usd_micros: i64) -> Result<(), CommandError>`, human only, logged as event `engine_budget.raised`, valid only for the current Tehran day.
  - `trait AlertSink: Send + Sync { async fn send(&self, a: Alert) }`, with `FakeAlertSink` (records alerts).
  - `enum Alert { Budget { scope: BudgetScope, percent: u8 }, BalanceRunway { days: f64 }, BreakerOpen { provider: String } }`.
- Alerts fire once per (window, kind, threshold) at 50, 80 and 100 %.

- [ ] **Step 1: Write failing tests:**
  - `run_budget_denies_when_estimate_exceeds_remaining`.
  - `global_day_cap_6_usd_denies_next_call`.
  - `day_budget_resets_at_tehran_midnight` (Review Focus 3): record $5.9 at 23:59 Asia/Tehran; at 00:01 Tehran, preflight of $0.2 is `Allow`.
  - `alerts_fire_once_at_50_80_100`.
  - `raise_today_expires_next_day`.
  - `agent_cannot_raise_cap`.
- [ ] **Step 2: Run** `cargo test -p karb-engine --test budget`. Expected: FAIL.
- [ ] **Step 3: Implement.** Windows use `chrono_tz::Asia::Tehran`.
- [ ] **Step 4: Run** the same command. Expected: PASS.
- [ ] **Step 5: Commit** `feat(engine): hard budgets per run, role-day, global day and month, with alerts`.

### Task 7: Kill switch

**Files:**
- Create: `crates/engine/src/control.rs`
- Modify: `crates/engine/src/schema.rs` (adds `engine_control(key PRIMARY KEY, value, set_by, set_at)`)
- Test: `crates/engine/tests/control.rs`

**Interfaces:**
- Produces:
  - `Control::new(pool)`, with `pause_role(&self, ctx, role, on: bool)`, `pause_agents(&self, ctx, on: bool)`, `hold_outbox(&self, ctx, on: bool)`, each `-> Result<(), CommandError>`, human only, each writing an event. Also `check(&self, role: &str, tier: RiskTier) -> anyhow::Result<ControlDecision>`.
  - `enum ControlDecision { Go, Stop { reason } }`.
- `hold_outbox` stops every R3 tool step run by the engine.
- **Limit, stated plainly:** sends queued directly in core's outbox by non-engine code aren't held in phase A. Holding them needs a core change, which is deferred and recorded in the PR description.
- Commands: `engine.pause_role`, `engine.pause_agents`, `engine.hold_outbox`; permission `engine:control`; `Autonomy::Never`.

- [ ] **Step 1: Write failing tests:**
  - `paused_role_stops_its_steps_only`.
  - `pause_agents_stops_every_role`.
  - `hold_outbox_stops_r3_but_not_r2`.
  - `agent_cannot_toggle_control`.
- [ ] **Step 2: Run** `cargo test -p karb-engine --test control`. Expected: FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run** the same command. Expected: PASS.
- [ ] **Step 5: Commit** `feat(engine): three-level kill switch`.

### Task 8: Gateway — routing, retries, circuit breaker

**Files:**
- Create: `crates/engine/src/gateway.rs`
- Modify: `crates/providers/openai_compat/src/lib.rs` (on HTTP 429/503 with a `Retry-After` of ≤ 10 s: sleep and retry once inside `complete`, otherwise map as today)
- Test: `crates/engine/tests/gateway.rs`, `crates/providers/openai_compat/tests/retry_after.rs`

**Interfaces:**
- Consumes: `Routing` (Task 4), `AlertSink` (Task 6), core `AiProvider`, `AiSender`, `CapabilityError`.
- Produces:
  - `Guarded::new(inner: Arc<dyn AiProvider>, clock, sink: Arc<dyn AlertSink>, jitter: Arc<dyn Fn(u32) -> Duration + Send + Sync>) -> Guarded`, which implements `AiProvider`.
    - Retries `Unavailable` and `Quota` up to 3 attempts, with `jitter(attempt)` backoff.
    - The breaker opens after 3 consecutive failed calls and stays open 15 minutes, failing fast with `Unavailable("breaker open")`; it sends `Alert::BreakerOpen` once when opening. Half-open lets one probe through.
    - `Auth` is never retried.
  - `Gateway::new(routing, node: &str, providers: BTreeMap<String, Arc<dyn AiProvider>>)`, with `sender_for(&self, class: &str) -> Option<AiSender>`, which builds an `AiSender` from the class's ordered, `Guarded` providers.

- [ ] **Step 1: Write failing tests** with core `FakeAi` scripted outcomes:
  - `retries_unavailable_then_succeeds`.
  - `auth_error_not_retried`.
  - `breaker_opens_after_three_failures_for_15_minutes`.
  - `half_open_allows_single_probe` (Review Focus 4): two concurrent calls after 15 min; one reaches the provider.
  - `class_routes_in_configured_order_and_fails_over`: provider 1 always 5xx, provider 2 answers.
  - `unknown_class_has_no_sender`.
  - In the provider crate, against a local `axum` stub: `retry_after_honoured_once`.
- [ ] **Step 2: Run** `cargo test -p karb-engine --test gateway` and `cargo test -p karb-provider-openai-compat --test retry_after` . Expected: FAIL.
- [ ] **Step 3: Implement.** Use a `tokio::sync::Mutex` for breaker state, so only one caller can probe.
- [ ] **Step 4: Run** both commands. Expected: PASS.
- [ ] **Step 5: Commit** `feat(engine): routed gateway with retries and per-provider circuit breaker`.

### Task 9 (core change, needs the founder's `core-change` label): structured output and fuller usage

**Files:**
- Modify: `crates/core/src/capability/ai.rs`. Add `#[serde(default)] pub response_format: Option<Value>` to `AiRequest`. Add `#[serde(default)] cached_tokens: i64, reasoning_tokens: i64, request_id: Option<String>` to `AiUsage`. Keep it under +30 lines.
- Modify: `crates/providers/openai_compat/src/lib.rs`. Send `response_format` when set. Parse `usage.prompt_tokens_details.cached_tokens`, `usage.completion_tokens_details.reasoning_tokens`, and the `avalai-request-id` (else `x-request-id`) header.
- Test: `crates/providers/openai_compat/tests/usage.rs`

**Interfaces:**
- Produces: `AiRequest.response_format` (JSON Schema `{"type":"json_schema", ...}` passthrough) and the extended `AiUsage`. Every existing constructor keeps compiling, because the new fields are defaulted.

- [ ] **Step 1: Write failing tests:**
  - `response_format_is_sent_when_set`: the stub server asserts the body.
  - `cached_and_reasoning_tokens_parsed`.
  - `avalai_request_id_header_captured`.
- [ ] **Step 2: Run** `cargo test -p karb-provider-openai-compat --test usage`. Expected: FAIL.
- [ ] **Step 3: Implement.** Check that the core line count stays under 24_500: `cargo test -p karb-core --test architecture`.
- [ ] **Step 4: Run** `cargo test --workspace`. Expected: PASS.
- [ ] **Step 5: Commit** `feat(core): structured output and fuller AI usage capture` on its own branch. Open its PR separately and ask the founder to apply `core-change`.

### Task 10: Runner — the loop that ties it together, plus balance runway

**Files:**
- Create: `crates/engine/src/runner.rs`, `crates/engine/src/credit.rs`, `crates/engine/src/commands.rs`
- Modify: `crates/server/src/app.rs`: the boot path that builds `Commands`, and the minute tick next to `wallet::release_expired` (around line 301). Call `karb_engine::schema::setup`, register the `engine.*` commands, and spawn `Runner::work_once` and `Scheduler::tick` on that tick.
- Modify: `crates/providers/openai_compat/src/lib.rs` (`pub async fn avalai_credit(&self) -> Result<Credit { remaining_irt: i64, exchange_rate: f64 }, CapabilityError>` calling `GET https://api.avalai.ir/user/v1/credit`)
- Test: `crates/engine/tests/phase_a_exit.rs`

**Interfaces:**
- Consumes: everything above.
- Produces:
  - `Runner::new(deps: EngineDeps)`, where `EngineDeps { runs, journal, approvals, budgets, control, gateway, commands: Arc<Commands>, configs: ConfigStore, owner: Actor, clock, sink }`.
  - `Runner::work_once(&self, worker: &str) -> anyhow::Result<usize>`. For each claimed lease, it:
    - loads the pinned config;
    - loops ≤ `max_turns`, and before every step runs `control.check`, then `budgets.preflight`, then `gate`;
    - makes model steps through `gateway.sender_for(agent.model_class)`;
    - makes tool steps through `run_tool` with `effect_key`;
    - on `NeedsApproval`, calls `approvals.request` and parks the run on `approval:<id>`;
    - on resume, re-runs the tool only if approved and `check_unchanged`;
    - ends with `Done`, `Failed`, `OverBudget` or `Cancelled`.
  - `credit::runway_days(spend_last_7d_usd_micros, remaining_irt, exchange_rate) -> f64`.
  - `credit::check(&self) -> anyhow::Result<()>` sends `Alert::BalanceRunway` when the runway is under 7 days. It's called daily from the tick.

- [ ] **Step 1: Write failing exit tests** (spec §10 phase A exit checks), with `FakeAi` and a test command `test.send` tiered R3 that writes an event:
  - `crash_mid_run_resumes_without_duplicate_effect`: run until the tool commits; drop the runner before `finish`; advance the clock 61 s; a new runner reclaims; `test.send` events = 1.
  - `over_budget_run_stops_with_over_budget_status`.
  - `pause_agents_stops_within_one_step`.
  - `provider_outage_fails_over_to_next_provider`.
  - `r3_tool_parks_then_runs_once_after_human_approval`.
  - `r3_tool_does_not_run_after_rejection`.
  - `runway_alert_below_7_days`.
- [ ] **Step 2: Run** `cargo test -p karb-engine --test phase_a_exit`. Expected: FAIL.
- [ ] **Step 3: Implement** `Runner`, `credit` and the server wiring.
- [ ] **Step 4: Run** `cargo test --workspace`. Expected: PASS, including core's `architecture`, `frozen_migrations` and `reserved_tables` tests.
- [ ] **Step 5: Commit** `feat(engine): runner loop with governance in every step; balance runway alert`.

---

## Spec coverage (phase A)

| Spec item (§10 phase A) | Task |
|---|---|
| Run journal, leases, park/resume, injected idempotency keys (R-140, R-141, R-142, R-152, R-156, R-157) | 1, 2, 3, 10 |
| Config loader: schema, hash, Rule-of-Two (R-148, R-149, R-202, R-271) | 4 |
| Governance: tiers, identities, budgets, kill switch, audit (R-203, R-204, R-205, R-206, R-207, R-208, R-209, R-214, R-219) | 5, 6, 7, 2 (audit attrs) |
| Gateway: routing, retries, breaker, structured output, balance alert (R-175, R-176, R-177, R-178, R-181, R-183) | 8, 9, 10 |
| Exit checks | 10 |

**Not in phase A, by design:** approval cards on Bale and Bale `/pause` commands (phase B surfaces, which call the commands built here); rate-limit tracking (R-184) and per-role OpenRouter keys (R-185), which come with the first OpenRouter deployment; the core outbox hold (needs a later core change).
