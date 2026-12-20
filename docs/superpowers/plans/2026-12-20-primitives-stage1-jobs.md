# Primitives Stage 1: Jobs Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Background work becomes a kernel primitive: a module declares "run this command every N", the kernel keeps each job's state across restarts, and the two timers the server writes by hand for appointments and the CRM pulse run through it instead.

**Architecture:** A job is a schedule plus a command. The kernel (`crates/core/src/jobs.rs`) holds the declarations and one state row per job, and offers one pass, `run_due`. The server owns a single supervised dispatcher task that calls it. A job runs its command as the system actor with exactly the permissions it declared and the cause `job:<name>`.

**Tech Stack:** Rust 2024, sqlx on SQLite, tokio. No new dependency.

**Spec:** `docs/superpowers/plans/2026-12-20-ai-native-primitives.md` (primitive 1, Job; primitive 5, `Actor::job`), with `docs/PRIMITIVES.md` row 10 and `KERNEL.md`.
**Status:** approved by the founder on 2026-12-20; being built. **Issue:** #628.

## Global Constraints

- This is a kernel change: one pull request for the whole stage, with the founder's `core-change` label. The kernel enters with its two consumers in the same change.
- The kernel line limit (`CORE_LINE_BUDGET` in `crates/core/tests/architecture.rs`, now 27,100 with 27,078 used) rises by exactly the lines this stage adds. Task 7 sets the final number.
- Behaviour stays as today for both moved jobs: same command, same permissions (`appointment:system`, `crm:system`), same intervals (5 and 10 minutes), a first run at boot, a site or build without the module skipped quietly. Two intended differences: the event cause becomes `job:<name>` (it is empty today), and a restart no longer re-runs a job that is not yet due.
- A log line carries a job's name and numbers only. Never a string from a command's output.
- One server process per database (ADR 0020): no lease is needed; a job never overlaps itself because one dispatcher runs the pass.
- Modules use `karb_core::sdk` only (`crates/core/tests/sdk_boundary.rs`).
- `job.pause` and `job.list` are `Autonomy::Never`.
- Local runs: only the named test binaries. CI is the gate for the workspace.

## Review Focus

1. **A restart.** A job that is not yet due does not run again at boot. Test in Task 1.
2. **A long stop.** After a day of downtime a five-minute job runs once, not 288 times. Test in Task 1.
3. **One bad job.** A job that fails, or panics, does not stop the other jobs in the same pass, and is not retried before its next interval. Tests in Task 1.
4. **A module switched off while the server runs.** Its job is skipped quietly and counts as no failure. Test in Task 1; live check in Task 5.
5. **What reaches the log.** Strings and nested values in a command's output are never logged. Test in Task 1.

## File Structure

| File | Responsibility |
|---|---|
| `crates/core/migrations/0027_job_state.sql`, `FROZEN.sha256` (create, modify) | The state table |
| `crates/core/src/jobs.rs` (create) | `JobDecl`, `Jobs`, one pass, the two commands |
| `crates/core/src/auth.rs` (modify) | `Actor::job` |
| `crates/core/src/module.rs`, `sdk.rs`, `lib.rs` (modify) | `ModuleBuilder::job`, `ModuleRegistry::jobs`, exports |
| `crates/server/src/app.rs` (modify) | `AppState.jobs`, `spawn_jobs`; the two hand-written loops removed |
| `crates/modules/appointments/src/lib.rs`, `crates/modules/crm/src/lib.rs` (modify) | Each declares its job |
| `KERNEL.md`, `docs/PRIMITIVES.md`, `docs/adr/` (modify, create) | The records |

---

### Task 1: Job state and one pass

**Files:**
- Create: `crates/core/migrations/0027_job_state.sql`, `crates/core/src/jobs.rs`
- Modify: `crates/core/migrations/FROZEN.sha256` (the line `shasum -a 256 0027_job_state.sql` prints), `crates/core/src/lib.rs`, `crates/core/src/auth.rs`, `crates/core/tests/architecture.rs` (`CORE_LINE_BUDGET` to `27_500` for now), `crates/server/tests/kernel_invariants.rs` (`job_state` in `INFRASTRUCTURE`)
- Test: `crates/core/tests/jobs.rs` (create)

**Interfaces:**
- Produces:

```rust
// auth.rs
impl Actor {
    /// The kernel running a declared job: the system actor holding exactly `perms`.
    pub fn job(perms: &[&str]) -> Actor;   // sub and username "system", kind System
}

// jobs.rs
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct JobDecl {
    /// 1 to 64 of `a-z`, `0-9`, `_`, `.`; unique across the site.
    pub name: &'static str,
    /// Run with the input `{}`.
    pub command: &'static str,
    pub every: std::time::Duration,
    pub perms: &'static [&'static str],
}

#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct JobState {
    pub name: String,
    pub module: String,
    pub command: String,
    pub every_secs: i64,
    pub next_due_at: String,
    pub last_started_at: Option<String>,
    pub last_finished_at: Option<String>,
    /// "ok", "skipped", "panicked", or a `CommandError::code()`.
    pub last_outcome: Option<String>,
    pub failures: i64,
    pub paused: bool,
}

impl Jobs {
    /// Checks the declarations (names well-formed and unique, `every` at least one second,
    /// each command registered), writes a state row for each new job, due now, and
    /// removes rows of jobs no longer declared.
    pub async fn boot(pool: SqlitePool, clock: Arc<dyn Clock>, ids: Arc<dyn IdGen>,
        commands: Arc<Commands>, decls: Vec<(String, JobDecl)>) -> anyhow::Result<Jobs>;
    /// Runs every due, unpaused job once and returns how many ran.
    pub async fn run_due(&self) -> anyhow::Result<usize>;
    /// Time until the nearest unpaused job is due: at least 1 second, at most 60.
    pub async fn next_wait(&self) -> anyhow::Result<std::time::Duration>;
    pub async fn states(&self) -> anyhow::Result<Vec<JobState>>;
}

/// The top-level numbers of a command's output, for the log. Strings, booleans,
/// arrays and objects are dropped.
pub fn counts(output: &serde_json::Value) -> serde_json::Map<String, serde_json::Value>;
```

Rules of a pass, for each due job in name order:
1. Before the command runs, write `last_started_at = now` and `next_due_at = now + every`.
2. Run the command in its own task with `Ctx { actor: Actor::job(perms), cause: Some("job:<name>"), lang: None, clock, ids }` and the input `{}`.
3. Outcome: `Ok` is `ok`; `NotFound`, `ModuleDisabled` and `ModuleUnknown` are `skipped`; any other error is its `code()`; a panic is `panicked`. `ok` and `skipped` set `failures` to 0; the others add 1.
4. Log: on `ok` with a number above zero in `counts`, `info` with the job's name and the counts; on a failure, `warn` with the name and the outcome. Nothing else.

- [ ] **Step 1: Write the failing tests**

Each test opens a database with `karb_core::db::open`, registers a small test command, and uses a clock it can move.

```rust
#[tokio::test] async fn a_new_job_is_due_at_once_and_then_after_its_interval() {
    // boot; run_due() == 1; run_due() == 0; clock + 5 min; run_due() == 1; the command ran twice
}
#[tokio::test] async fn a_restart_does_not_rerun_a_job_that_is_not_due() {
    // run_due() == 1; boot a second Jobs on the same pool; run_due() == 0
}
#[tokio::test] async fn a_long_stop_runs_the_job_once() { /* clock + 24 h; run_due() == 1; run_due() == 0 */ }
#[tokio::test] async fn a_job_runs_as_the_system_with_its_permissions_and_its_cause() {
    // the command saw: actor.kind == System, actor.perms == ["test:system"], cause == Some("job:test.count"), input == {}
}
#[tokio::test] async fn a_failing_job_records_its_code_and_the_next_job_still_runs() {
    // jobs "a.fail" and "b.ok": run_due() == 2; a.last_outcome == the error's code, a.failures == 1; b.last_outcome == "ok"
}
#[tokio::test] async fn a_job_that_panics_is_recorded_and_waits_for_its_next_interval() {
    // run_due() == 2; a.last_outcome == "panicked"; run_due() == 0; b ran
}
#[tokio::test] async fn a_job_whose_module_is_off_is_skipped_and_counts_as_no_failure() {
    // the command returns ModuleDisabled -> last_outcome == "skipped", failures == 0
}
#[tokio::test] async fn a_paused_job_does_not_run() { /* UPDATE job_state SET paused = 1; run_due() == 0; next_wait ignores it */ }
#[tokio::test] async fn bad_declarations_stop_the_boot() {
    // two jobs named alike; a name "Bad Name"; every of 0 s; a command that is not registered: each boot is Err
}
#[tokio::test] async fn a_job_no_longer_declared_loses_its_row() { /* boot with [a, b], then boot with [a]: states() names == ["a"] */ }
#[tokio::test] async fn next_wait_is_between_one_and_sixty_seconds() {
    // due in 10 min -> 60 s; due in 20 s -> 20 s; overdue -> 1 s; no jobs -> 60 s
}
#[test] fn counts_keeps_top_level_numbers_only() {
    // counts(&json!({"drafted": 2, "name": "مریم", "ok": true, "inner": {"n": 1}, "list": [1]})) == {"drafted": 2}
}
```

- [ ] **Step 2: Run them and see them fail**

Run: `cargo test -p karb-core --test jobs`
Expected: does not compile, `karb_core::jobs` not found.

- [ ] **Step 3: Implement**

The table, exactly:

```sql
CREATE TABLE job_state (
    name             TEXT PRIMARY KEY,
    module           TEXT NOT NULL,
    command          TEXT NOT NULL,
    every_secs       INTEGER NOT NULL CHECK (every_secs >= 1),
    next_due_at      TEXT NOT NULL,
    last_started_at  TEXT,
    last_finished_at TEXT,
    last_outcome     TEXT,
    failures         INTEGER NOT NULL DEFAULT 0 CHECK (failures >= 0),
    paused           INTEGER NOT NULL DEFAULT 0 CHECK (paused IN (0, 1))
);
```

A job's run writes no event: the state row is bookkeeping, like outbox delivery.

- [ ] **Step 4: Run them and see them pass**

Run: `cargo test -p karb-core --test jobs --test frozen_migrations --test reserved_tables --test architecture`
Expected: all pass.

- [ ] **Step 5: Commit**

```bash
git add crates/core crates/server/tests/kernel_invariants.rs && git commit -m "feat(core): jobs, durable background work as a kernel primitive (#628)"
```

### Task 2: Modules declare jobs

**Files:**
- Modify: `crates/core/src/module.rs` (`ModuleBuilder`, `ModuleRegistry`), `crates/core/src/sdk.rs` (export `JobDecl`)
- Test: `crates/core/tests/module.rs`

**Interfaces:**
- Produces: `ModuleBuilder::job(&mut self, job: JobDecl)`; `ModuleRegistry::jobs(&self) -> Vec<(String, JobDecl)>`, each with its module's id, in module then declaration order, for every registered module whether or not it is switched on.

- [ ] **Step 1: Write the failing tests**

```rust
#[tokio::test] async fn a_module_declares_a_job_and_the_registry_lists_it() {
    // a test module calls m.job(JobDecl { name: "t.tick", command: "t.tick", every: 60 s, perms: &["t:system"] })
    // registry.jobs() == [("t".into(), that decl)]
}
#[tokio::test] async fn a_switched_off_module_still_lists_its_job() { /* set_enabled("t", false): registry.jobs().len() == 1 */ }
```

- [ ] **Step 2: Run and see them fail**

Run: `cargo test -p karb-core --test module`
Expected: no method `job` on `ModuleBuilder`.

- [ ] **Step 3: Implement** the builder method, the registry getter and the SDK export.

- [ ] **Step 4: Run and see them pass**

Run: `cargo test -p karb-core --test module --test sdk_boundary`
Expected: all pass.

- [ ] **Step 5: Commit**

```bash
git add crates/core && git commit -m "feat(core): a module can declare a job (#628)"
```

### Task 3: Pause and list

**Files:**
- Modify: `crates/core/src/jobs.rs`, `crates/server/src/app.rs` (register both beside `outbox::Retry`, near line 670), `crates/server/tests/kernel_invariants.rs` (`job.list` in `READS`)
- Test: `crates/core/tests/jobs.rs`

**Interfaces:**
- Produces two commands, both `Autonomy::Never`:
  - `job.pause`, permission `job:manage`, input `{name: String, on: bool}`, output `{"name", "paused"}`. Unknown name: `CommandError::NotFound`. Writes the event `job.paused` or `job.resumed` (entity type `job`, entity id the name, no values) in the same transaction.
  - `job.list`, permission `job:read`, input `{}`, output `{"items": [JobState]}`.

- [ ] **Step 1: Write the failing tests**

```rust
#[tokio::test] async fn pausing_stops_a_job_and_resuming_starts_it() { /* pause -> run_due() == 0; resume -> 1 */ }
#[tokio::test] async fn pausing_writes_one_event() { /* event_log has "job.paused" for entity ("job", "test.count") */ }
#[tokio::test] async fn an_unknown_job_is_not_found() { /* job.pause {name: "nope", on: true} -> Err(NotFound) */ }
#[tokio::test] async fn an_agent_can_neither_pause_nor_list() { /* both Err(Forbidden) for Actor::agent_for(owner) */ }
#[tokio::test] async fn list_shows_the_state_of_each_job() { /* items[0].name, .every_secs == 300, .last_outcome == "ok" */ }
```

- [ ] **Step 2: Run and see them fail**

Run: `cargo test -p karb-core --test jobs`
Expected: unknown command `job.pause`.

- [ ] **Step 3: Implement** both commands on the pool alone (they do not need `Jobs`).

- [ ] **Step 4: Run and see them pass**

Run: `cargo test -p karb-core --test jobs && cargo test -p karb-server --test h0_safety --test kernel_invariants`
Expected: all pass.

- [ ] **Step 5: Commit**

```bash
git add crates/core crates/server && git commit -m "feat(core): pause and list jobs (#628)"
```

### Task 4: The dispatcher

**Files:**
- Modify: `crates/server/src/app.rs` (`AppState.jobs: Arc<Jobs>`, built after the command registry; `spawn_jobs`)
- Test: `crates/server/tests/jobs.rs` (create)

**Interfaces:**
- Consumes: `Jobs::boot`, `run_due`, `next_wait` (Task 1); `ModuleRegistry::jobs` (Task 2).
- Produces: `AppState.jobs`. `fn spawn_jobs(state: &AppState)` starts one supervised task named `jobs`: run a pass, log a failed pass as a warning, sleep for `next_wait` (60 seconds if that fails), repeat. A broken declaration stops the boot with its message.

- [ ] **Step 1: Write the failing tests**

```rust
#[tokio::test] async fn the_server_boots_with_the_declared_jobs() { /* state.jobs.states() is Ok */ }
#[tokio::test] async fn readyz_lists_the_jobs_task() { /* the task board has "jobs" */ }
```

- [ ] **Step 2: Run and see them fail**

Run: `cargo test -p karb-server --test jobs`
Expected: no field `jobs` on `AppState`.

- [ ] **Step 3: Implement** the field, the boot call and `spawn_jobs`, called where the other loops are started (near line 587).

- [ ] **Step 4: Run and see them pass** (same command).

- [ ] **Step 5: Commit**

```bash
git add crates/server && git commit -m "feat(server): one dispatcher for jobs (#628)"
```

### Task 5: Appointments on a job

**Files:**
- Modify: `crates/modules/appointments/src/lib.rs` (declare the job), `crates/server/src/app.rs` (delete `spawn_appointments_due`, `APPOINTMENTS_DUE_EVERY` and the call)
- Test: `crates/modules/appointments/tests/` (the file that tests `run_due` today), `crates/server/tests/jobs.rs`

**Interfaces:**
- Produces: `JobDecl { name: "appointments.due", command: "appointment.run_due", every: 5 minutes, perms: &["appointment:system"] }`.

- [ ] **Step 1: Write the failing tests**

```rust
// module
#[tokio::test] async fn the_module_declares_its_due_job() { /* registry.jobs() contains ("appointments", the decl above) */ }
// server
#[tokio::test] async fn a_lapsed_hold_expires_through_the_job() {
    // make a hold that has lapsed; state.jobs.run_due(); the hold is gone;
    // job "appointments.due": last_outcome == "ok"; the event of the expiry has cause "job:appointments.due"
}
#[tokio::test] async fn with_appointments_switched_off_the_job_is_skipped() { /* last_outcome == "skipped", failures == 0 */ }
```

- [ ] **Step 2: Run and see them fail**

Run: `cargo test -p karb-module-appointments && cargo test -p karb-server --test jobs`
Expected: the declaration is missing.

- [ ] **Step 3: Implement** the declaration and remove the hand-written loop.

- [ ] **Step 4: Run and see them pass** (same command).

- [ ] **Step 5: Commit**

```bash
git add crates/modules/appointments crates/server && git commit -m "refactor(appointments): the due run is a declared job (#628)"
```

### Task 6: The CRM pulse on a job

**Files:**
- Modify: `crates/modules/crm/src/lib.rs` (declare the job), `crates/server/src/app.rs` (delete `spawn_crm_pulse`, `CRM_PULSE_EVERY` and the call)
- Test: `crates/modules/crm/tests/pulse.rs`, `crates/server/tests/jobs.rs`

**Interfaces:**
- Produces: `JobDecl { name: "crm.pulse", command: "crm.pulse.run", every: 10 minutes, perms: &["crm:system"] }`.

- [ ] **Step 1: Write the failing tests**

```rust
// module
#[tokio::test] async fn the_module_declares_its_pulse_job() { /* registry.jobs() contains ("crm", the decl above) */ }
// server
#[tokio::test] async fn a_due_follow_up_is_drafted_through_the_job() {
    // the fixture of crates/modules/crm/tests/pulse.rs with the pulse switched on; state.jobs.run_due();
    // one draft exists; job "crm.pulse": last_outcome == "ok"
}
#[test] fn the_server_names_neither_module_in_its_loops() {
    // crates/server/src/app.rs contains neither "crm.pulse.run" nor "appointment.run_due"
}
```

- [ ] **Step 2: Run and see them fail**

Run: `cargo test -p karb-module-crm --test pulse && cargo test -p karb-server --test jobs`
Expected: the declaration is missing; the source check fails.

- [ ] **Step 3: Implement** the declaration and remove the hand-written loop.

- [ ] **Step 4: Run and see them pass**

Run: `cargo test -p karb-module-crm && cargo test -p karb-server --test jobs --test crm_module`
Expected: all pass.

- [ ] **Step 5: Commit**

```bash
git add crates/modules/crm crates/server && git commit -m "refactor(crm): the pulse is a declared job (#628)"
```

### Task 7: Records and the line limit

**Files:**
- Create: `docs/adr/0031-jobs.md` (or the next free number)
- Modify: `KERNEL.md` (a row under Proposed), `docs/PRIMITIVES.md` (row 10), `docs/adr/README.md`, `crates/core/tests/architecture.rs` (the final limit)

- [ ] **Step 1: Set the limit to what was added.**

Run: `find crates/core/src -name '*.rs' | xargs cat | wc -l`
Set `CORE_LINE_BUDGET` to `27_100 + (that number − 27_078)`, and put both numbers in the pull request's description.

- [ ] **Step 2: Write the ADR.** Decision: a job is a schedule plus a command, declared in code by the kernel or a module; its state is one row; it runs as the system with declared permissions and the cause `job:<name>`; one dispatcher runs due jobs one after another, each in its own task. Consequences: a slow job delays the others in the same pass, so a five-second loop such as the outbox does not move onto jobs until the dispatcher runs jobs side by side; a job's run is not event-logged; the other ten background loops stay as they are and move one at a time.
- [ ] **Step 3: Add the ledger row** in `KERNEL.md` under Proposed: "Jobs: a module declares a command to run on an interval; the kernel keeps its state, pauses it and lists it", consumers `appointments` and `crm`, review by 2027-02-18. Change `docs/PRIMITIVES.md` row 10 from "planned" to "partial: recurring jobs; run-once and retry arrive with subscriptions".
- [ ] **Step 4: Run the kernel's own checks.**

Run: `cargo test -p karb-core --test architecture --test sdk_boundary --test frozen_migrations`
Expected: all pass.

- [ ] **Step 5: Commit**

```bash
git add docs KERNEL.md crates/core/tests/architecture.rs && git commit -m "docs: ADR for jobs, ledger row, primitives row 10; kernel limit set to the measured size (#628)"
```

---

## The live check (after deploy)

On karbaft.ir, signed in as the owner: `job.list` shows `appointments.due` and `crm.pulse` with a recent `last_outcome`; pausing `crm.pulse` stops new drafts and resuming brings them back; after a restart neither job runs before its next due time.

## Not in this stage

Run-once jobs (`jobs::at`) and retries, which arrive with subscriptions in stage 3. Moving the kernel's own loops and the engine tick. A dashboard screen for jobs.
