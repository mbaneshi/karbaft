# Engine phase B, step 1: the approver executes — Implementation Plan

> **Status: executed, merged in #227.** The checkboxes below were not ticked during execution; the merged PR is the record.

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Make an engine-approved action actually happen: the approved command runs as the approving person, at the moment of approval, and the kernel's autonomy rules become a floor under the engine's risk tiers.

**Architecture:**
- The engine keeps its own approval table. `engine.approval.decide` stops being a status flip: on approve it runs the command through the command registry **as the human approver**, with the step's effect key as the event cause, then stores the result. This is what the kernel's `changeset.approve` already does for page edits.
- The runner never executes an approval-gated step. When the run resumes it finishes the step from the stored result.
- Each command's kernel autonomy (`Auto`, `Ask`, `Never`) is read from the registry and applied as a floor: at config load and again in the gate.
- Engine tables get a version row and ordered migration steps, because this plan adds columns to a table that phase A already created.

**Tech Stack:** Rust 2024; tokio, sqlx (SQLite), serde, chrono, thiserror, anyhow, async-trait. No new dependencies.

**Spec:**
- `docs/superpowers/specs/2026-12-13-engine-approval-model-rfc.md` (decided 2026-12-13; §6 is this plan's outline, §7 the decisions).
- the engine spec (2026-12-13, kept outside this repository; its decisions are summarised in ADR 0025) (§5.1, §5.6, decision D-7).

**Where:**
- Code goes in this repository, on branch `feat/engine-approver-executes` off `dev`, in a worktree `.worktrees/engine-approver-executes/` (copy `.sid-identity` and `.envrc`, then `direnv allow .`).
- Task 8 goes on its own branch `feat/knowledge-search-auto` off `dev`, in its own worktree, as its own pull request.
- A fresh worktree cannot build `karb-server` until the dashboard output exists: run `pnpm -C web/dashboard install --frozen-lockfile && pnpm -C web/dashboard build` in the worktree first. Do not copy the build from another checkout.
- Land by pull request only. Never push, and never apply a label, without the founder.
- The repository is public: no local paths, strategy or customer detail in commit messages or pull request text.

## Global Constraints

- **Kernel untouched.** Nothing under `crates/core/` changes. No migration under `crates/core/migrations/` is added or changed.
- **Engine schema.** `karb_engine::schema::SETUP` is the frozen version-1 baseline and is never edited again. Every later change is a numbered step in `MIGRATIONS`.
- **The approver executes.** No engine code path may run an approval-gated tool through `Commands::run` with an agent actor. The only place such a command runs is `ApprovalStore::decide`, under the approving human's `Ctx`.
- **Effect key.** The command runs with `ctx.cause = "engine:<run_id>:<step_no>"` (`karb_engine::effect_key`). An effect counts as applied when an event with that cause exists.
- **Kernel autonomy floor:**

  | Kernel autonomy | Config tier | At config load | In the gate |
  |---|---|---|---|
  | not a registered command | any | error | `Deny` |
  | `Never` | R4 | ok | `Deny` |
  | `Never` | R0–R3 | error | `Deny` |
  | `Ask` | R4 | ok | `Deny` |
  | `Ask` | R3 | ok | `NeedsApproval` |
  | `Ask` | R0–R2 | error | `NeedsApproval` |
  | `Auto` | R4 | ok | `Deny` |
  | `Auto` | R3 | ok | `NeedsApproval` |
  | `Auto` | R0–R2 | ok | `Run` |

- **Defaults:** approvals expire after `approval_ttl_hours = 24` (new field in `budgets.toml`, serde-defaulted, must be above zero). `max_pending_approvals = 20` is unchanged.
- **Events never hold content.** `engine_approval.*` events carry the tool name, run id, content hash, status and decider. Never the tool input, the result or the summary text.
- **Logs never hold content.** Log an error's `code()`, never its text, and never a model-supplied value.
- **Time:** inject time through `Ctx.clock` / `Arc<dyn Clock>`; store it as `karb_core::clock::to_db` text. No `Utc::now()` in `crates/engine`, in `src/` or in tests.
- **Error codes** for a refused decision are `CommandError::Invalid(FieldErrors::root(code, message))` with these exact codes: `approval.decided`, `approval.expired`, `approval.stale`, `approval.legacy`, and `approval.held` (added by the final review's fix wave: approving is refused while a kill switch covers the run).
- **Commits:** conventional commit messages, ending with the attribution trailer of the session that runs this plan. One commit per task step 5 unless the task says otherwise.
- **Tests:** `cargo test -p karb-engine` before each engine commit; `cargo fmt` and `cargo clippy --all-targets -- -D warnings` for every touched crate; `cargo test --workspace --no-fail-fast` before the pull request.

## Review Focus

1. **Two people approve the same action at the same moment.** The command must run once; the second decision is refused with `approval.decided`. Owned by Task 3: `two_simultaneous_approvals_run_the_command_once`.
2. **The server dies after the command committed but before the approval was marked.** Approving again must not run the command a second time. Owned by Task 3: `crash_after_commit_before_mark_does_not_rerun`.
3. **The approved command fails** (invalid input, or the approver lacks the command's permission). The approval stays pending, nothing is half-applied, and the approver gets the command's error. Owned by Task 3: `failing_command_leaves_the_approval_pending`; and Task 6: `an_approver_without_the_permission_cannot_approve_it`.
4. **The run is no longer waiting when the decision arrives** (it ended, or went over budget). The decision is refused with `approval.stale` and the command does not run. Owned by Task 3: `approval_for_a_run_not_parked_on_it_is_refused`.
5. **A database that already has the phase A tables,** including an approval row created before this change. Boot must migrate it without losing the row; the old row can be rejected but never approved. Owned by Task 1: `phase_a_database_is_migrated_and_keeps_its_rows`; and Task 3: `phase_a_row_without_a_step_can_only_be_rejected`.

---

### Task 1: Versioned engine schema, and the approval columns

**Files:**
- Modify: `crates/engine/src/schema.rs`
- Test: `crates/engine/tests/schema.rs` (new)

**Interfaces:**
- Produces:
  - `pub const SETUP: &str` — unchanged, with a doc comment: "Version 1 baseline. Never edit; add a step to `MIGRATIONS`."
  - `pub const MIGRATIONS: &[(i64, &str)]` — ordered by version. This task adds version 2: three `ALTER TABLE engine_approval ADD COLUMN` statements for `step_no INTEGER`, `result TEXT`, `expires_at TEXT`.
  - Table `engine_schema_version (version INTEGER NOT NULL)`, holding exactly one row.
  - `pub async fn setup(pool: &SqlitePool) -> anyhow::Result<()>` — runs `SETUP`, reads the version (no row means 1), then applies every step with a higher version, each in its own `BEGIN IMMEDIATE` transaction together with the version update.
  - `pub async fn version(pool: &SqlitePool) -> anyhow::Result<i64>`.

- [ ] **Step 1: Write failing tests:**
  - `fresh_database_ends_at_the_latest_version`: after `setup`, `version` equals the last entry of `MIGRATIONS`, and `engine_approval` has columns `step_no`, `result`, `expires_at` (read them with `PRAGMA table_info`).
  - `phase_a_database_is_migrated_and_keeps_its_rows` (Review Focus 5): run only `SETUP`, insert one pending `engine_approval` row, then call `setup`. The row is still there with its original values, its three new columns are NULL, and `version` is 2.
  - `setup_twice_changes_nothing`: a second `setup` leaves `version` and the row count unchanged and returns `Ok`.
- [ ] **Step 2: Run** `cargo test -p karb-engine --test schema`. Expected: FAIL (no `MIGRATIONS`, no `version`).
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run** `cargo test -p karb-engine`. Expected: PASS.
- [ ] **Step 5: Commit** `feat(engine): versioned schema steps; approvals gain step, result and expiry`.

### Task 2: Approvals record their step and expire

**Files:**
- Modify: `crates/engine/src/approval.rs`, `crates/engine/src/park.rs`, `crates/engine/src/config.rs`, `crates/engine/src/runner.rs`, `crates/server/src/engine.rs`
- Test: `crates/engine/tests/policy.rs`, `crates/engine/tests/phase_a_exit.rs`

**Interfaces:**
- Consumes: the three new columns (Task 1).
- Produces:
  - `Budgets.approval_ttl_hours: u32`, serde default 24; config validation rejects 0 with the existing `ConfigError::Zero`.
  - `ApprovalStore::with_ttl(self, ttl: chrono::Duration) -> ApprovalStore` (builder; the default is 24 hours, so every existing `ApprovalStore::new(pool, clock, max_pending)` call keeps working).
  - `ApprovalStore::request(&self, ctx: &Ctx, run: &RunId, step_no: i64, tool: &str, input: &Value, summary: &str, provenance: Provenance) -> anyhow::Result<String>` — one new parameter, `step_no`. It stores `step_no` and `expires_at = now + ttl`. The existing idempotency lookup now matches on run id, step number and content hash.
  - `ApprovalStatus::Expired` in `park.rs` (the enum gains one variant).
  - `ApprovalStore::status(&self, id: &str)` stays read-only: a `pending` row whose `expires_at` is at or before now is reported as `Expired`. A row with a NULL `expires_at` never expires.
  - `ApprovalStore::expire(&self, ctx: &Ctx, id: &str) -> anyhow::Result<()>` — sets such a row's status to `expired` and writes one `engine_approval.expired` event (tool, run id, content hash, status). Calling it again, or on a row that is not pending and past its expiry, changes nothing. It exists because `status` has no `Ctx` to write an event with.
  - `PendingApproval` gains `step_no: Option<i64>` and `expires_at: Option<String>`; `pending()` does not list rows past their expiry.
  - Runner: `request_approval` passes the step number it already holds; a resumed run whose approval is `Expired` calls `expire`, fails the step with the new constant `EXPIRED = "approval.expired"`, and the model is told the approval expired.
  - Server wiring passes `cfg.budgets.approval_ttl_hours` through `with_ttl` (one line in `crates/server/src/engine.rs`).

- [ ] **Step 1: Write failing tests:**
  - In `policy.rs`:
    - `request_records_its_step_and_expiry`: with the clock at T, the stored row has the given `step_no` and `expires_at` equal to `to_db(T + 24h)`.
    - `pending_approval_expires_after_its_ttl`: `status` is `Pending` at T + 23 h 59 min and `Expired` at T + 24 h. After two `expire` calls the row's status is `expired` and exactly one `engine_approval.expired` event exists; `expire` on a row that is not yet due changes nothing.
    - Update `same_pending_request_is_not_duplicated` for the new parameter, and add: the same content under a different `step_no` creates a second approval.
  - In `phase_a_exit.rs`: `expired_approval_fails_the_step_and_tells_the_model`: a run parks on an approval; the clock moves 24 hours; the scheduler ticks; the runner works the run. The tool step is `failed` with error kind `approval.expired`, the tool's command ran zero times, and the next model request contains a tool result that says the approval expired.
- [ ] **Step 2: Run** `cargo test -p karb-engine --test policy` and `--test phase_a_exit`. Expected: FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run** `cargo test -p karb-engine`. Expected: PASS.
- [ ] **Step 5: Commit** `feat(engine): approvals record their step and expire after 24 hours`.

### Task 3: The approver executes

**Files:**
- Modify: `crates/engine/src/approval.rs`, `crates/engine/src/identity.rs`, `crates/engine/src/lib.rs`
- Test: `crates/engine/tests/approval_exec.rs` (new), `crates/engine/tests/phase_a_exit.rs` (harness only)

**Interfaces:**
- Consumes: `effect_key`, `effect_applied` (`journal.rs`); `ApprovalStore::expire` (Task 2); `Commands::run`, `Commands::list` (core).
- Produces:
  - `pub fn tool_autonomy(commands: &Commands) -> BTreeMap<String, Autonomy>` in `identity.rs`, built from `Commands::list()` (the `autonomy` field is `"auto"`, `"ask"` or `"never"`). Task 5 uses it too.
  - `ApprovalStore::bind(&self, commands: &Arc<Commands>)` — a late-bound weak handle to the registry, the same pattern as `Changesets::bind` in `crates/core/src/changeset.rs`. It stores `tool_autonomy(commands)` beside the handle. Clones of a store share the handle and the lock below.
  - `ApprovalStore::decide(&self, ctx: &Ctx, id: &str, approve: bool) -> Result<Value, CommandError>` — the return type changes from `()` to the JSON `{"id", "status"}` plus `"result"` when approved. The `engine.approval.decide` command returns it.
  - `ApprovalStore::result(&self, id: &str) -> anyhow::Result<Option<Value>>` — the stored command output of an approved approval.
- **`decide`, in this order:**
  1. A non-human actor: `Forbidden` (as today).
  2. Take the store's in-process lock (`tokio::sync::Mutex<()>`), so decisions run one at a time.
  3. Load the row. Unknown id: `NotFound`. Status not `pending`: `approval.decided`. Past `expires_at`: call `expire` and return `approval.expired`.
  4. Reject: mark `rejected`, write `engine_approval.decided`, return. Nothing runs.
  5. Approve, guards before running: a NULL `step_no` returns `approval.legacy`; the run must have `status = 'parked'` and `parked_on = 'approval:<id>'`, otherwise `approval.stale`; a tool that is not a registered command returns `NotFound`; a tool whose kernel autonomy is `Never` returns `Forbidden` with a reason that names no input.
  6. If an event with the step's effect key already exists, skip to step 8 with a null result.
  7. Run the command: `commands.run(&Ctx { cause: Some(effect_key), ..ctx.clone() }, tool, input)`. On an error, return that error; the row stays `pending`.
  8. In one `BEGIN IMMEDIATE` transaction: set `status = 'approved'`, `result`, `decided_at`, `decided_by` where the status is still `pending`, and write `engine_approval.decided`.
  - An unbound store returns `CommandError::Other` on approve; reject still works.

- [ ] **Step 1: Write failing tests** in `approval_exec.rs`, with three test-local commands: `test.write` (`Autonomy::Ask`, permission `test:write`, writes one `test_thing.created` event), `test.bad` (`Ask`, always returns `CommandError::Invalid`), `test.never` (`Never`). The harness creates a run, begins a tool step, requests an approval for it and parks the run on it.
  - `agent_actor_cannot_run_the_ask_command_directly`: `commands.run` with an agent `Ctx` holding `test:write` returns `NeedsApproval`.
  - `approve_runs_the_command_as_the_approver_with_the_step_cause`: after `decide(human, id, true)`, exactly one `test_thing.created` event exists; the event's actor is the human's `sub`, its actor kind is `human`, and its `cause` is `engine:<run_id>:<step_no>`. The approval's status is `approved` and `result(id)` equals the command's output.
  - `two_simultaneous_approvals_run_the_command_once` (Review Focus 1): `tokio::join!` of two `decide` calls. One returns `Ok`, the other `Invalid` with code `approval.decided`; one `test_thing.created` event exists.
  - `crash_after_commit_before_mark_does_not_rerun` (Review Focus 2): run `test.write` directly as the human with the step's effect key as cause, leaving the approval `pending`; then `decide`. It returns `Ok`, the status is `approved`, and still exactly one event exists.
  - `failing_command_leaves_the_approval_pending` (Review Focus 3): an approval for `test.bad`; `decide` returns the command's `Invalid` error; the status is `pending`; no `engine_approval.decided` event exists.
  - `approval_for_a_run_not_parked_on_it_is_refused` (Review Focus 4): move the run to `Done`; `decide` returns `approval.stale`; zero `test_thing.created` events.
  - `never_command_is_refused_even_when_approved`: an approval for `test.never` returns `Forbidden` and stays `pending`.
  - `expired_approval_cannot_be_approved`: past the TTL, `decide` returns `approval.expired` and the row's status is `expired`.
  - `already_decided_reports_approval_decided`: a second `decide` after a successful one.
  - `reject_runs_nothing`: status `rejected`, zero `test_thing.created` events, one `engine_approval.decided` event.
  - `phase_a_row_without_a_step_can_only_be_rejected` (Review Focus 5): a row inserted with a NULL `step_no`; approve returns `approval.legacy`; reject succeeds.
  - `decided_event_holds_no_content`: the `engine_approval.decided` event's `after` JSON has no key holding the input or the result.
- [ ] **Step 2: Run** `cargo test -p karb-engine --test approval_exec`. Expected: FAIL.
- [ ] **Step 3: Implement.** In `phase_a_exit.rs`, bind the harness's store to its registry; no assertion there changes in this task (after an approval the runner's `run_tool` finds the effect already applied).
- [ ] **Step 4: Run** `cargo test -p karb-engine`. Expected: PASS.
- [ ] **Step 5: Commit** `feat(engine): an approved command runs as the approver, at decision time`.

### Task 4: The runner never executes an approved step

**Files:**
- Modify: `crates/engine/src/runner.rs`
- Test: `crates/engine/tests/phase_a_exit.rs`

**Interfaces:**
- Consumes: `ApprovalStore::result`, `ApprovalStatus::Expired` (Tasks 2, 3).
- Produces: `Runner::resume_approval` with these outcomes and no call to `execute` or `run_tool`:
  - `Approved`, and `check_unchanged(id, command, &input)` is true: finish the step with `{"result": <stored result>}`; when the stored result is null, with the existing "already done" note.
  - `Approved` but the content differs: fail the step with `CHANGED`.
  - `Rejected`: `REJECTED`. `Expired`: `EXPIRED`. `Pending`: park again.

- [ ] **Step 1: Change the exit tests first** (they must fail before the runner changes):
  - `test.send` becomes `Autonomy::Ask` and records, per call, the kind of the actor that ran it.
  - `r3_tool_parks_then_runs_once_after_human_approval`: additionally asserts that `test.send` ran exactly once, that the recorded actor kind is `Human`, and that the model's next request holds a tool result equal to the command's output.
  - `crash_mid_run_resumes_without_duplicate_effect` moves to a directly-run tool: add a test-local `test.record` (`Autonomy::Auto`, tier R2, writes one event, panics once after its commit) to the test config's tools and tiers. The assertions are unchanged: one event after a second runner reclaims the run.
  - New: `approved_step_is_finished_without_calling_the_command_again`: after approval, drop the first runner before it works the run, move the clock 61 seconds, and let a second runner claim it. `test.send` ran exactly once in total and the step is `finished`.
- [ ] **Step 2: Run** `cargo test -p karb-engine --test phase_a_exit`. Expected: FAIL (the model receives the "already done" note, not the command's output).
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run** `cargo test -p karb-engine`. Expected: PASS.
- [ ] **Step 5: Commit** `feat(engine): the runner finishes approved steps from the stored result`.

### Task 5: Kernel autonomy is a floor under the risk tiers

**Files:**
- Modify: `crates/engine/src/policy.rs`, `crates/engine/src/config.rs`, `crates/engine/src/runner.rs`, `crates/engine/src/lib.rs`, `crates/server/src/engine.rs`
- Test: `crates/engine/tests/policy.rs`, `crates/server/tests/engine_boot.rs`

**Interfaces:**
- Consumes: `tool_autonomy` (Task 3).
- Produces:
  - `pub fn gate(cfg: &EngineConfig, role: &str, tool: &str, floor: Option<Autonomy>) -> GateDecision` — one new parameter. `None` means the tool is not a registered command. The outcomes are the "In the gate" column of the Global Constraints table; the existing allow-list and tier rules still apply first.
  - `pub fn check_against_registry(cfg: &EngineConfig, autonomy: &BTreeMap<String, Autonomy>) -> Result<(), ConfigError>` in `policy.rs`, checking every tool of every agent against the "At config load" column.
  - `ConfigError::UnknownTool { role: String, tool: String }` ("config: role `{role}` uses tool `{tool}`, which is not a registered command") and `ConfigError::TierBelowKernel { tool: String, kernel: &'static str }` ("config: tool `{tool}` is `{kernel}` in the kernel; its tier is too low").
  - Runner: computes `tool_autonomy` once in `Runner::new`, passes the floor to `gate`, and never offers a model a tool whose gate decision is `Deny`.
  - Server: `spawn_engine` calls `check_against_registry` against `state.commands` before starting the tick. On an error it logs the error and does not start the tick; the server still boots.

- [ ] **Step 1: Write failing tests:**
  - In `policy.rs`: `gate_applies_the_kernel_floor` — one case per row of the Global Constraints table, asserting the "In the gate" outcome; `registry_check_follows_the_table` — one case per row, asserting `Ok`, `UnknownTool` or `TierBelowKernel`.
  - In `engine_boot.rs`: change the valid config to name a real command (`knowledge.search`, tier R3); add `engine_naming_an_unregistered_tool_does_not_start` and `engine_tiering_a_never_command_below_r4_does_not_start` (`outbox.retry` at R3): in both the server boots, the `engine.*` commands are registered, and `engine-tick` is not started.
- [ ] **Step 2: Run** `cargo test -p karb-engine --test policy` and `cargo test -p karb-server --test engine_boot`. Expected: FAIL.
- [ ] **Step 3: Implement.** Update the existing `gate` call sites and tests for the new parameter.
- [ ] **Step 4: Run** `cargo test -p karb-engine` and `cargo test -p karb-server`. Expected: PASS.
- [ ] **Step 5: Commit** `feat(engine): kernel autonomy is a floor under the risk tiers`.

### Task 6: Real commands through the server

**Files:**
- Modify: `crates/server/src/engine.rs`, `crates/server/src/app.rs` (bind the engine's approval store to the registry right after `Arc::new(commands)`, beside the existing `changesets.bind(&commands)`; this happens at every boot, with or without an engine config)
- Test: `crates/server/tests/engine_approval.rs` (new)

**Interfaces:**
- Consumes: everything above; `build_app(Config::minimal(dir))` and the `AppState` fields `pool`, `clock`, `ids`, `commands`; the owner `Ctx` shape used in `crates/server/tests/kernel_invariants.rs` (`sub: "owner-1"`, `perms: ["*:*"]`, `ActorKind::Human`).
- Produces: `EngineBoot::bind(&self, commands: &Arc<Commands>)`.

- [ ] **Step 1: Write failing tests.** The harness boots a real app in a temp directory, creates a run with `RunStore`, begins a tool step with `Journal`, requests an approval with an `ApprovalStore` over `state.pool`, and parks the run on it. Decisions go through `state.commands.run(&ctx, "engine.approval.decide", json!({"id": id, "approve": true}))`.
  - `approving_a_real_ask_command_creates_the_record_as_the_owner`: an approval for `faq_item.create`, with the input shape that `sample("faq_item", …)` in `kernel_invariants.rs` uses. After the owner approves, an `event_log` row exists with entity type `faq_item`, actor `owner-1`, actor kind `human` and `cause = engine:<run_id>:<step_no>`.
  - `the_agent_actor_is_refused_the_same_command`: `state.commands.run` with an agent `Ctx` holding `*:*` returns `NeedsApproval` for `faq_item.create`.
  - `an_approver_without_the_permission_cannot_approve_it` (Review Focus 3): a human holding only `engine:approve` gets `Forbidden`; the approval is still `pending`; no `faq_item` event exists.
  - `erase_cannot_be_approved`: an approval for `lead.erase` returns `Forbidden`; no `lead` event exists.
- [ ] **Step 2: Run** `cargo test -p karb-server --test engine_approval`. Expected: FAIL (the store is not bound at boot).
- [ ] **Step 3: Implement** the binding.
- [ ] **Step 4: Run** `cargo test -p karb-server`. Expected: PASS.
- [ ] **Step 5: Commit** `feat(server): engine approvals run real commands as the approver`.

### Task 7: Every command's events carry the caller's cause

**Files:**
- Test: `crates/server/tests/kernel_invariants.rs`

**Interfaces:**
- Consumes: the file's existing helpers `world`, `prepare`, `command_names`, `snapshot`, `changed_tables`, `is_business`.
- Produces: `const KNOWN_CAUSE_GAPS: [&str; N]`, starting empty, with a doc comment: "Commands whose events do not carry the caller's cause. The engine cannot prove such a command ran once, so none of these may be offered to an agent."

- [ ] **Step 1: Write the tests:**
  - `k1_every_change_carries_the_callers_cause`: for each registered command not in `KNOWN_CAUSE_GAPS`, run it in a fresh world as the owner with `cause: Some(format!("probe:{name}"))`. When any business table changed, assert `event_log` holds at least one row with that cause.
  - `known_cause_gaps_are_still_gaps`: each listed command still fails the property, so the list cannot go stale.
- [ ] **Step 2: Run** `cargo test -p karb-server --test kernel_invariants k1_every_change`. Expected: PASS, or a list of failing commands.
- [ ] **Step 3: If commands fail,** add each to `KNOWN_CAUSE_GAPS` with a one-line reason, re-run until both tests pass, and report DONE_WITH_CONCERNS naming every entry. Do not change kernel code to make one pass. Each entry is a kernel issue for the founder and goes in the pull request description.
- [ ] **Step 4: Run** `cargo test -p karb-server --test kernel_invariants`. Expected: PASS.
- [ ] **Step 5: Commit** `test(server): every command's events carry the caller's cause`.

### Task 8 (own branch and pull request): `knowledge.search` becomes `Auto`

This changes the kernel's reviewed allowlist of what an agent may do unattended, so the founder reviews it on its own.

**Files:**
- Modify: `crates/modules/knowledge/src/lib.rs` (`Search::AUTONOMY` and its doc comment), `crates/server/tests/h0_safety.rs` (`agent_auto_allowed`)
- Test: `crates/server/tests/h0_safety.rs`

**Interfaces:**
- Produces: `knowledge.search` with `Autonomy::Auto`; `agent_auto_allowed` returns true for the exact name `knowledge.search`, with a comment stating why it is safe: it reads only, the search is audited without the query text, and its results are untrusted data.

- [ ] **Step 1: Write failing tests** in `h0_safety.rs`:
  - `agent_with_kb_read_can_search`: an agent `Ctx` holding only `kb_source:read` runs `knowledge.search` with a minimal valid input and gets `Ok`.
  - `agent_without_kb_read_cannot_search`: an agent holding no permission gets `Forbidden`.
- [ ] **Step 2: Run** `cargo test -p karb-server --test h0_safety`. Expected: FAIL (`NeedsApproval`).
- [ ] **Step 3: Implement** both edits.
- [ ] **Step 4: Run** `cargo test --workspace --no-fail-fast`. Expected: PASS, including `f1_agent_default_deny_over_every_command` and `kernel_invariants`.
- [ ] **Step 5: Commit** `feat(knowledge): agents may search the knowledge base without approval`. Open its pull request separately. If its `label` check fails, the founder applies the label.

---

## Spec coverage

| RFC item | Task |
|---|---|
| §6.1 Schema evolution for engine tables | 1 |
| §6.2 `step_no`, `result`, `expires_at` on approvals | 1, 2 |
| §6.3 `decide(approve)` executes; Q1 | 3 |
| §6.4 The runner stops executing approved steps; Q1 | 4 |
| §6.5 Autonomy floor; Q2 | 5 |
| §6.6 Tests with real commands | 6 |
| §6.7 Kernel-wide cause test | 7 |
| §6.8 Reads; Q3 (first command) | 8 |
| Q6 Approvals expire after 24 hours | 2, 3 |

**Not in this plan, by decision or by scope:**
- Edited input on approve (Q4): built with the Bale approval card.
- Core changesets for page and theme edits by engine roles (Q5): later.
- Entity read commands (the rest of Q3): they need a design of their own, in the "ask on Bale" step.
- From the phase A final review, for the next step: the real owner identity, who started a run, cancelling a run, ending runs that keep erroring, the cost model and billing, and enforcing one worker per database.
- An index on `event_log.cause`: a kernel migration, which is frozen.
