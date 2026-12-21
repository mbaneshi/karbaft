# Jobs that run once, in lanes, with progress (primitives stage 3a) Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Extend the stage 1 job primitive so that work can be scheduled once at a set time with an input, runs side by side in named lanes, and reports progress and honours a stop request.

**Architecture:** Stage 1 (`crates/core/src/jobs.rs`, ADR 0031) keeps one row per declared every-N job and one dispatcher that runs due jobs one after another. This stage adds a second table for run-once jobs, gives every job a lane, and turns the one dispatcher into one worker per lane. A run-once job is written in the caller's own transaction, so it exists exactly when the caller's change exists. Progress and stop requests live on the run-once row and are reached from the running command through its cause.

**Tech Stack:** Rust (`crates/core`, `crates/server`, `crates/modules/appointments`), SQLite through sqlx, tokio.

**Issue:** #702 (under #628).

**Spec:** `docs/superpowers/plans/2026-12-20-ai-native-primitives.md` (primitive 1 "Job", Revision 1 change 3, Revision 3) and `docs/adr/0031-jobs.md`.

**Starts after** stage 1 (#677) has merged. Independent of stage 2 (#701): the two touch different files except `crates/server/src/app.rs` and `crates/core/tests/architecture.rs`, which are rebased.

## What exists today

Read on `feat/656-jobs`. Sixteen supervised tasks run in the server; fifteen are hand-written loops, one is the job dispatcher. Of the work this stage is for:

| Hand-written today | Where | What this stage gives it |
|---|---|---|
| Outbox: a 5-second loop, a lease column, a back-off array | `crates/server/src/app.rs` (`outbox`), `crates/core/src/outbox.rs` | an every-5-seconds job in its own lane |
| Payment reconcile: a 60-second loop of network calls | `crates/server/src/pay.rs` | an every-minute job in its own lane |
| Wallet hold expiry: a 60-second scan | `crates/server/src/app.rs` (`wallet-hold-expiry`), `crates/core/src/wallet.rs` | one run-once job per hold, at its expiry |
| Appointment hold expiry and reminder: a 5-minute scan of the booking records | `crates/modules/appointments/src/due.rs` | one run-once job per hold and per reminder |
| Engine runs wait with `wake_at` and a lease | `crates/engine` | not moved here (stage 4 and 6 decide) |
| Fleet provisioning: steps known only on the host | `crates/agent`, `deploy/karb-job-runner` | not moved here; the first consumer of progress is the render job of the studio slice |

Stage 1's ADR says what was left out: a slow job delays the others in the same pass; run-once jobs and retries; moving the other loops.

## Decisions

Written for the option in bold. Each can change before its task starts.

| # | Question | Options |
|---|---|---|
| S3a-1 | Lanes | **(a)** three lanes fixed in the kernel: `default`, `network` (calls to other services), `heavy` (rendering, file understanding); each lane runs one job at a time; lanes run side by side. (b) any module may name a lane. (c) a pool of N workers without names |
| S3a-2 | How much runs at once | **(a)** one job at a time per lane, so at most three at once. The `heavy` lane exists so one render never shares memory with another (the studio measured ffmpeg at 271 to 666 MB). (b) a configurable count per lane |
| S3a-3 | When a run-once job fails | **(a)** retried after 30 s, 2 min, 10 min, 1 h, then marked failed (five attempts in all); the declaring code may ask for fewer. (b) no retries |
| S3a-4 | A run cut short by a restart | **(a)** a run-once job holds a lease of 10 minutes (renewed when it reports progress); after a restart it runs again once the lease has lapsed, as an attempt. So a run-once command must be safe to run twice, as the outbox already is. (b) never run again |
| S3a-5 | Progress with no consumer in this stage | **(a)** built now, small (a count done, a total, a step name), with the studio's render job as its first consumer right after; the review date applies, as for subscriptions. (b) wait for the render job |
| S3a-6 | Moving live loops in this stage | **(a)** the outbox and payment reconcile move onto lanes; wallet hold expiry and appointment reminders move onto run-once jobs. Each move keeps its behaviour and its tests. (b) build the primitive only and move nothing |
| S3a-7 | Old run-once rows | **(a)** a row that finished more than 30 days ago is deleted by the retention sweep; its input may name a customer. (b) kept |

## Global Constraints

- **Exactly once with the caller's change.** A run-once job is inserted on the caller's transaction (`&mut SqliteConnection`), so it is committed exactly when the change that asked for it is, and never otherwise.
- **The same request twice is one job.** A run-once job carries a key; while one with the same key is pending or running, a second request with that key returns the first.
- **Runs as declared.** A job runs as `Actor::job(perms)`, the system actor holding exactly the permissions given at scheduling time, through the command registry. Its events carry the cause `job:<name>` for every-N jobs and `once:<id>` for run-once jobs.
- **Events and logs carry names, ids, keys and counts only.** Never a run-once job's input.
- **The kernel names no module.** Lane names are kernel words; no module's command is named in `crates/core`.
- **Migrations are frozen.** One new file with the next free number, and its line in `FROZEN.sha256`.
- **Kernel line limit (F20).** Set to the measured count in the last task.
- **Both build shapes pass:** default features, and `--no-default-features --features leads`; also bare `--no-default-features`.
- **One server process per database** (ADR 0020).
- **Shared laptop rules.** Every cargo command runs with `CARGO_BUILD_JOBS=3` and a private `CARGO_TARGET_DIR`.

## Review Focus

1. **A restart in the middle of a run-once job.** The job runs again after its lease lapses, counts an attempt, and does not run a third time. (Task 2: `a_run_cut_short_runs_again_once_after_its_lease`.)
2. **The caller's transaction rolls back.** No job is left behind. (Task 2: `a_job_scheduled_in_a_rolled_back_transaction_never_runs`.)
3. **A slow job in one lane.** A job in another lane still runs on time. (Task 1: `a_slow_job_does_not_hold_up_another_lane`.)
4. **A stop request on a running job.** The command sees it at its next progress report, stops, and the row ends `cancelled`, not `failed` and not retried. (Task 3: `a_stopped_job_ends_cancelled_and_is_not_retried`.)
5. **An appointment cancelled before its reminder.** The reminder job runs, finds nothing to remind, and sends nothing. (Task 5: `a_cancelled_booking_gets_no_reminder`.)

## File Structure

| File | Responsibility |
|---|---|
| `crates/core/migrations/00NN_job_once.sql` (create) | table `job_once`; column `lane` on `job_state` |
| `crates/core/src/jobs.rs` (modify) | `Lane`, `JobDecl.lane`, per-lane passes |
| `crates/core/src/jobs/once.rs` (create) | `Once`, `at`, claim, run, retry, lease |
| `crates/core/src/jobs/progress.rs` (create) | `progress`, `stop_requested`, `job.stop` |
| `crates/server/src/app.rs` (modify) | one worker per lane; the outbox, payment, wallet loops removed |
| `crates/core/src/wallet.rs` (modify) | a hold schedules its own expiry |
| `crates/modules/appointments/src/due.rs`, `hold.rs` (modify) | run-once expiry and reminder |
| `docs/adr/00NN-jobs-once-lanes-progress.md`, `KERNEL.md`, `docs/adr/0031-jobs.md` (one line) | the record |

---

### Task 1: Lanes

**Files:** `crates/core/src/jobs.rs`, the new migration (the `lane` column only; Task 2 adds the table to the same file), `crates/server/src/app.rs`; tests in `crates/core/tests/jobs.rs`, `crates/server/tests/jobs.rs`.

**Interfaces:**

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Lane { Default, Network, Heavy }
impl Lane { pub const ALL: [Lane; 3]; pub fn as_str(self) -> &'static str; }
pub struct JobDecl { /* as today */ pub lane: Lane }   // existing declarations use Lane::Default
impl Jobs {
    pub async fn run_due_in(&self, lane: Lane) -> anyhow::Result<usize>;     // replaces run_due for the dispatcher
    pub async fn next_wait_in(&self, lane: Lane) -> anyhow::Result<std::time::Duration>;
}
```

`run_due` stays as a call over every lane in turn (tests and the CLI use it). `job_state.lane TEXT NOT NULL DEFAULT 'default' CHECK (lane IN ('default','network','heavy'))`; `sync` writes it. The server spawns one supervised task per lane, named `jobs-default`, `jobs-network`, `jobs-heavy`, each looping `run_due_in` then `next_wait_in`, with stage 1's back-off after a failed pass.

- [ ] **Tests first:** `a_slow_job_does_not_hold_up_another_lane` (a job in `heavy` that waits on a gate; a due job in `default` finishes while the first is still waiting); `a_lane_runs_one_job_at_a_time` (two due jobs in one lane never overlap); `the_lane_is_kept_in_the_state_row`; server: `one_task_per_lane_is_started`. Run: fail.
- [ ] **Implement.** The claim rule of stage 1 is unchanged; a lane filter is added to its select.
- [ ] **Run** the stage 1 job tests and the new ones in both build shapes. Commit `feat(core): jobs run in three lanes side by side (#702)`.

### Task 2: Run-once jobs

**Files:** `crates/core/src/jobs/once.rs`, the migration, `crates/core/src/jobs.rs` (the lane passes take run-once rows too), `crates/core/src/sdk.rs`; tests in `crates/core/tests/jobs_once.rs`.

**Interfaces:**

```rust
pub struct Once<'a> {
    pub key: &'a str,                   // unique while pending or running
    pub command: &'a str,
    pub input: &'a serde_json::Value,
    pub perms: &'a [&'a str],
    pub at: chrono::DateTime<chrono::Utc>,
    pub lane: Lane,
    pub attempts: u8,                   // 1 to 5; default 5 (S3a-3)
}
/// On the caller's transaction. Returns the job id; the same key while one is pending or running returns that one's id.
pub async fn at(conn: &mut SqliteConnection, ctx: &Ctx, module: &str, once: Once<'_>) -> anyhow::Result<String>;
/// Cancels a pending job by key (a booking cancelled before its reminder). Running jobs are asked to stop (Task 3).
pub async fn cancel_key(conn: &mut SqliteConnection, ctx: &Ctx, module: &str, key: &str) -> anyhow::Result<bool>;
```

The table:

```sql
CREATE TABLE job_once (
    id TEXT PRIMARY KEY,
    module TEXT NOT NULL,
    key TEXT NOT NULL,
    command TEXT NOT NULL,
    input TEXT NOT NULL,
    perms TEXT NOT NULL,                 -- JSON array
    lane TEXT NOT NULL CHECK (lane IN ('default','network','heavy')),
    status TEXT NOT NULL CHECK (status IN ('pending','running','done','failed','cancelled')),
    run_at TEXT NOT NULL,
    attempts INTEGER NOT NULL DEFAULT 0,
    max_attempts INTEGER NOT NULL CHECK (max_attempts BETWEEN 1 AND 5),
    lease_until TEXT,
    stop_requested INTEGER NOT NULL DEFAULT 0 CHECK (stop_requested IN (0, 1)),
    progress TEXT,                       -- JSON {done, total, step}
    last_outcome TEXT,
    created_at TEXT NOT NULL,
    finished_at TEXT
);
CREATE INDEX job_once_due ON job_once (lane, status, run_at);
CREATE UNIQUE INDEX job_once_live_key ON job_once (module, key) WHERE status IN ('pending','running');
```

A lane pass takes due run-once rows (pending with `run_at <= now`, or running with `lease_until <= now`) oldest `run_at` first, claims each with a compare-and-set that sets `running`, `lease_until = now + 10 min` and `attempts + 1`, runs the command as `Actor::job(perms)` with cause `once:<id>` and the stored input, and records `done`, or on failure `pending` with `run_at` moved by the back-off of S3a-3, or `failed` when the attempts are used. A command that is unknown or whose module is off ends `failed` with outcome `skipped` and is not retried. `next_wait_in` considers both tables.

- [ ] **Tests first:** `a_job_runs_once_at_its_time_with_its_input`; `a_job_scheduled_in_a_rolled_back_transaction_never_runs`; `the_same_key_twice_is_one_job`; `a_finished_key_can_be_scheduled_again`; `a_failing_job_is_retried_with_back_off_then_marked_failed`; `a_run_cut_short_runs_again_once_after_its_lease`; `a_cancelled_key_does_not_run`; `the_job_runs_as_the_system_with_the_given_permissions_and_cause`; `no_event_or_log_carries_the_input`. Run: fail.
- [ ] **Implement**; export `Once`, `Lane`, `at`, `cancel_key` through `sdk.rs` (a module schedules its own jobs).
- [ ] **Run**, commit `feat(core): jobs that run once at a set time, written with the caller's change (#702)`.

### Task 3: Progress, stop, and seeing it

**Files:** `crates/core/src/jobs/progress.rs`, `crates/core/src/jobs.rs` (`job.list`); tests in `crates/core/tests/jobs_once.rs`.

**Interfaces:**

```rust
/// From inside a running run-once command (found through `ctx.cause`, `once:<id>`). Writes at most once a second;
/// renews the lease. Returns Stop when a person asked the job to stop. A call outside a run-once job does nothing.
pub async fn progress(pool: &SqlitePool, ctx: &Ctx, done: u64, total: Option<u64>, step: &str) -> anyhow::Result<Flow>;
pub enum Flow { Go, Stop }
// job.stop {id}: permission "job:manage", Autonomy::Never. A pending job becomes cancelled; a running one gets stop_requested.
// job.list gains the run-once jobs that are pending, running, or finished in the last 24 hours:
//   {id, module, key, command, lane, status, run_at, attempts, progress, last_outcome} — never the input.
```

A command that returns after seeing `Stop` ends its job `cancelled`, which is not retried.

- [ ] **Tests first:** `progress_is_recorded_and_renews_the_lease`; `progress_outside_a_job_does_nothing`; `a_stopped_job_ends_cancelled_and_is_not_retried`; `stopping_a_pending_job_cancels_it`; `the_list_shows_run_once_jobs_without_their_input`; `an_agent_can_neither_stop_nor_list`. Run: fail.
- [ ] **Implement.** Add `job.stop` to the kernel invariant lists the way stage 1 added `job.pause`.
- [ ] **Run**, commit `feat(core): a run-once job reports progress and can be stopped (#702)`.

### Task 4: The outbox, payment reconcile and wallet holds move

**Files:** `crates/server/src/app.rs`, `crates/server/src/pay.rs`, `crates/core/src/outbox.rs`, `crates/core/src/payment.rs`, `crates/core/src/wallet.rs`; tests in `crates/server/tests/jobs.rs`, the existing outbox, payment and wallet tests.

- The outbox loop becomes a kernel every-N job `outbox.send` (5 seconds, lane `network`) running a command that wraps `outbox::run_due`. The outbox's own lease and back-off stay: they are per message and already correct. Declared only when a channel is set up, as the loop is today.
- Payment reconcile becomes a kernel every-N job `payment.reconcile` (60 seconds, lane `network`), declared only when a payment provider is set.
- A wallet hold schedules a run-once job `wallet.hold.expire` with key `hold:<ref>` at its `expires_at`, on the hold's own transaction; capturing or releasing the hold cancels the key. The 60-second loop is removed. Holds already open at upgrade are released by one run of the old scan at boot, then the loop is gone.

- [ ] **Tests first:** `the_outbox_sends_through_its_job_in_the_network_lane`; `a_slow_gateway_does_not_hold_up_the_outbox` (payment reconcile blocked on a gate while the outbox job still sends); `a_hold_is_released_by_its_own_job_at_its_expiry`; `a_captured_hold_has_no_pending_job`; `holds_open_before_the_upgrade_are_released_at_boot`; `the_server_no_longer_runs_these_three_loops` (the task board names none of `outbox`, `payment-reconcile`, `wallet-hold-expiry`). Run: fail.
- [ ] **Implement.** The existing outbox, payment and wallet tests pass unchanged.
- [ ] **Run** in all three build shapes, commit `refactor(server): the outbox, payment reconcile and wallet hold expiry run as jobs (#702)`.

### Task 5: Appointment holds and reminders move

**Files:** `crates/modules/appointments/src/hold.rs`, `due.rs`, `lib.rs`; tests in `crates/modules/appointments/tests/`.

- Placing a hold schedules `appointment.hold.expire` with key `hold:<booking id>` at `hold_expires_at`; confirming or cancelling cancels the key.
- Confirming a booking schedules `appointment.remind` with key `remind:<booking id>` at the reminder time; cancelling or moving the booking cancels or reschedules it. The reminder command re-reads the booking and sends nothing when it is no longer confirmed or `reminded_at` is set (so a second run sends nothing).
- `appointment.run_due` stays as a daily safety job (once a day instead of every five minutes) that catches anything without a job, for bookings made before the upgrade.

- [ ] **Tests first:** `a_hold_expires_through_its_own_job`; `a_confirmed_booking_is_reminded_once_through_its_job`; `a_cancelled_booking_gets_no_reminder`; `a_moved_booking_is_reminded_at_its_new_time`; `a_reminder_run_twice_sends_once`; `bookings_from_before_the_upgrade_are_still_reminded`. Run: fail.
- [ ] **Implement.** The existing appointment tests pass unchanged.
- [ ] **Run**, commit `refactor(appointments): holds and reminders are run-once jobs (#702)`.

### Task 6: The record and the limit

- [ ] ADR `00NN-jobs-once-lanes-progress.md` in the form of ADR 0031 (Status, Context, Decision, Consequences, Reversal), what was built and decided; one amendment line on ADR 0031; `KERNEL.md` Jobs row updated (consumers: the five moved here); the retention sweep deletes finished `job_once` rows older than 30 days (S3a-7), with its test.
- [ ] Rebase on `dev`, measure, set `CORE_LINE_BUDGET` to exactly the measured count plus the margin `dev` uses, run the whole workspace in all three build shapes, open the pull request with the measured number, report its number to the release-agent session.

## What is not in this stage

- The engine's `wake_at` and its tick (stages 4 and 6 decide whether runs move onto jobs).
- Subscriptions to events (stage 3b).
- A dashboard screen for jobs; `job.list` serves one when it is wanted.
- Fleet provisioning steps on the control room.
- Moving the remaining loops (storage sweep, retention, audit check, Bale polling, analytics flushes, balance watch, the fleet poller); each can move later in one small change.

## Kernel lines

About +600: lanes about 120, run-once about 300, progress and stop about 120, the moves about 60 net (three loops leave `app.rs`, which is not kernel; the wallet change is kernel). Measured in Task 6.
