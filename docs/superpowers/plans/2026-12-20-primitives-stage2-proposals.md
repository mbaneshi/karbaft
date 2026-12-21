# Proposals and the inbox (primitives stage 2) Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** One kernel store for "a non-human wants to run a command that needs a person", one inbox that lists every decision waiting for the owner, and one door (`submit`) through which an agent's `Ask` call becomes a proposal with a preview.

**Architecture:** The engine's approval store moves into the kernel as `karb_core::proposal`, keeping its rules (the approver executes, content is pinned by a hash, a crash never runs a command twice) and losing its engine-only fields. The engine keeps a thin adapter and a guard. The inbox is a kernel read over sources: proposals, page changesets, and whatever a module declares (CRM drafts first). Part B adds `submit` and a dry run on commands, and the chat assistant proposes record changes through them.

**Tech Stack:** Rust (`crates/core`, `crates/engine`, `crates/server`, `crates/modules/crm`), SQLite through sqlx, SvelteKit dashboard (`web/dashboard`), the job dispatcher of stage 1.

**Issue:** #685 (under #628).

**Spec:** `docs/superpowers/plans/2026-12-20-ai-native-primitives.md` (primitive 3, Revision 1 change 1, Revision 2) and ADR 0025 (`docs/adr/0025-engine-approvals-approver-executes.md`). The UI lane's side of the seam: `2026-12-20-ui-primitives.md`, "Change hands approval to Proposal".

**Two pull requests.** Part A (tasks 1 to 9) is stage 2a; Part B (tasks 10 to 13) is stage 2b. Each is a kernel pull request and needs the founder's `core-change` label. Part A starts from `dev` after stage 1 (PR #677, jobs) has merged, because task 7 declares jobs. Part B starts after Part A and after the UI lane's stage 2b (`page.change`) has merged, because both touch `crates/core/src/agent/turn.rs`.

## What exists today

Read on `dev` at `459b293e`. Three stores hold "waiting for a person", each with its own rules:

| Store | Where | What waits | Decided by |
|---|---|---|---|
| Engine approvals | `crates/engine/src/approval.rs`, `approval/decide.rs`, table `engine_approval` | one tool call of a parked run | `engine.approval.decide` (no screen) |
| Page changesets | `crates/core/src/changeset.rs`, table `changeset` | a list of page ops from the chat assistant, with a preview | `changeset.approve`, `changeset.reject`; screen `/agent` |
| CRM drafts | `crates/modules/crm/src/outreach.rs`, entity `crm_outreach_draft` | a message the pulse drafted | `crm.outreach.approve`, `crm.outreach.reject`; screen `/crm/queue` |

No production code creates an engine run yet, so `engine_approval` holds no pending row on any live site. The owner is not told when something waits. Outside the three stores, an agent's `Ask` call is refused with `command.needs_approval` and leaves nothing behind.

## Decisions

Written for the option in bold. Accepted by the founder on 2026-12-21, with S2-2 as amended in its row.

| # | Question | Options |
|---|---|---|
| S2-1 | How changesets and CRM drafts reach the inbox | **(a)** through an inbox source that lists the store's own rows and names its own approve and reject commands. (b) a second proposal row per item (needs a human-only command to run through a proposal, which the store refuses) |
| S2-2 | The engine's `engine.approval.decide` and `engine.approval.list` | (a) removed; `proposal.decide` and the inbox replace them. **(b)** kept as thin aliases over the kernel store, with their permission `engine:approve`, deciding and listing only proposals of origin `engine`. Changed to (b) on 2026-12-21 during the build: ADR 0022 says a shipped name is not removed quickly, and a role granting only `engine:approve` must keep working |
| S2-3 | Rows left in `engine_approval` | **(a)** not copied: no production code creates a run, so none can be pending; the table stays in place, unread. (b) copied at boot |
| S2-4 | The notice that something waits | **(a)** one Bale message at most once in 24 hours, with the count only; no SMS. (b) SMS too. (c) no notice |
| S2-5 | Text kept after a decision | **(a)** summary, input and result are blanked 30 days after the proposal is settled; the hash, the status and who decided stay. (b) kept for good, as the engine does today |
| S2-6 | Which commands an agent may propose (Part B) | **(a)** only a command that offers a dry run, and for generated record writes only a record type that opts in (`faq_item` and `shop_product` first). (b) every `Ask` command the agent's owner may run |
| S2-7 | Error codes | **(a)** the kernel keeps the engine's codes (`approval.decided`, `approval.expired`, `approval.stale`, `approval.held`), so nothing that reads them changes. (b) renamed to `proposal.*` |

## Global Constraints

- **The approver executes** (ADR 0025): an approved command runs at decision time, as the approving person, with that person's permissions, through `Commands::run`. Never as the proposer, never as the system.
- **Only a person decides.** `decide` refuses any actor whose kind is not `Human`. A command whose autonomy is `Never` never runs through a proposal.
- **Events carry names, ids and hashes only.** Never the input, the summary or the result. No personal data in logs, events or error messages.
- **The kernel names no module.** `crates/core` does not mention CRM, shop or any record type of a module (tests F21, F22). Modules use `karb_core::sdk` only (test `sdk_boundary`).
- **No role changes.** The new permissions (`proposal:read`, `proposal:decide`) reach the owner through the owner's wildcard. No role preset is edited; a staff role gets them only on the founder's word.
- **Migrations are frozen.** A new file in `crates/core/migrations` with the next free number, and its line in `FROZEN.sha256`; no existing migration is edited.
- **Kernel line limit (F20).** `CORE_LINE_BUDGET` in `crates/core/tests/architecture.rs` is set to the line count measured on the finished, rebased branch. The pull request states the number.
- **Both build shapes pass:** default features, and `--no-default-features --features leads` (production). The CRM module is compiled into every build; appointments, shop and the other optional modules are not in the production shape. A test that needs an optional module is gated on that module's feature.
- **One server process per database.** The decision lock is in-process, as today.
- **Persian first.** Every dashboard string has its Persian text and its English twin; dates go through the dashboard's existing Jalali helpers.
- **No new dependency** in any crate or in the dashboard.
- **Build hygiene.** Use a private target directory (`CARGO_TARGET_DIR=$HOME/.cargo-target/proposals`); the shared one returned results that did not match the tree in stage 1. Check free disk before the first build.
- **What is stored about a person.** A proposal's summary and input may name a customer. A pending proposal lives at most its time to live (24 hours by default); a settled one is blanked after 30 days (S2-5). Export and erase do not cover proposals until stage 12.

## Review Focus

Each line is pinned by a test in the task named.

1. **Two people decide the same item at once**, one in the inbox and one on the store's own screen: the command runs once, the second caller is told what is true. (Task 2: `two_simultaneous_approvals_run_the_command_once`; Task 5: `approving_on_the_crm_screen_removes_the_inbox_item`.)
2. **A crash after the approved command committed and before the proposal was marked:** the command is not run again; the proposal is settled as approved by the first approver; a later rejection cannot overwrite it. (Task 2: three ported tests named there.)
3. **The command is gone when the person decides** (renamed, its module disabled): approval is refused with `command.not_found`, the proposal can still be rejected, and the inbox still lists everything else. (Task 2: `approving_an_unknown_command_is_refused_and_can_be_rejected`; Task 4: `a_failing_source_does_not_hide_the_others`.)
4. **One origin floods the queue** (an assistant fed hostile text): its cap stops it; another origin can still propose; the inbox returns at most 100 items. (Task 1: `the_cap_is_per_origin`; Task 4: `the_inbox_is_capped`.)
5. **A reader without the permission** sees none of a source's items, and an agent cannot list or decide. (Task 4: `a_reader_sees_only_what_they_may_read`; Task 2: `an_agent_cannot_decide`.)

## File Structure

| File | Part | Responsibility |
|---|---|---|
| `crates/core/migrations/00NN_proposal.sql` (create) | A | table `proposal` and its two indexes |
| `crates/core/src/proposal.rs` (create) | A | `Proposals`: propose, status, pending, hash, caps, sweep; `Provenance`; later `submit` |
| `crates/core/src/proposal/decide.rs` (create) | A | the decision path, guards, `proposal.decide` |
| `crates/core/src/inbox.rs` (create) | A | `InboxItem`, `InboxSource`, `Inbox`; the notice command |
| `crates/core/src/changeset.rs` (modify) | A | implements `InboxSource` |
| `crates/core/src/command.rs` (modify) | A, B | `Commands::autonomy`; in B the dry run seam |
| `crates/core/src/module.rs`, `sdk.rs`, `lib.rs` (modify) | A | `ModuleBuilder::inbox_with`, `ModuleRegistry::inbox_sources`, exports |
| `crates/engine/src/approval.rs` (rewrite, about 150 lines), `approval/decide.rs` (delete) | A | adapter over `Proposals`; `EngineGuard` |
| `crates/engine/src/journal.rs`, `park.rs`, `runner.rs`, `lib.rs` (modify) | A | use the kernel's `Provenance`, hash and status |
| `crates/modules/crm/src/inbox.rs` (create), `lib.rs` (modify) | A | drafts waiting, as an inbox source |
| `crates/server/src/api/inbox.rs` (create), `api/mod.rs`, `app.rs`, `engine.rs` (modify) | A | `GET /v1/inbox`; wiring; kernel jobs |
| `web/dashboard/src/routes/inbox/` (create), `src/lib/api/inbox.ts` (create), messages (modify) | A | the screen, its menu entry and badge |
| `crates/core/src/entity/commands.rs`, `entity/mod.rs` (modify) | B | dry run of generated writes; `Entity::AGENT_PROPOSES` |
| `crates/core/src/agent/turn.rs` (modify) | B | the assistant offers and files proposals |
| `docs/adr/00NN-proposals-and-the-inbox.md`, `KERNEL.md`, `docs/PRIMITIVES.md` (modify) | A, B | the record |

---

# Part A: the store, the engine on it, the inbox (stage 2a)

### Task 1: The proposal store

**Files:**
- Create: `crates/core/migrations/00NN_proposal.sql`, `crates/core/src/proposal.rs`
- Modify: `crates/core/migrations/FROZEN.sha256`, `crates/core/src/lib.rs`, `crates/engine/src/journal.rs`
- Test: `crates/core/tests/proposal.rs`, `crates/engine/tests/journal.rs`

**Interfaces:**
- Consumes: `karb_core::clock::{Clock, to_db}`, `karb_core::ctx::Ctx`, `karb_core::eventlog::{append, NewEvent}`.
- Produces:

```rust
pub enum Provenance { Trusted, Internal, Untrusted }      // as_str(): "trusted" | "internal" | "untrusted"; parse(&str)
pub enum ProposalStatus { Pending, Approved, Rejected, Expired }
pub struct NewProposal<'a> {
    pub origin: &'a str,              // who files it: "engine", "assistant", or a module's name
    pub key: &'a str,                 // the proposer's own key for this request
    pub command: &'a str,
    pub input: &'a Value,
    pub summary: &'a str,             // what the person reads; stays on the row
    pub provenance: Provenance,
    pub effect_key: Option<&'a str>,  // the cause the approved command runs under; default "proposal:<id>"
    pub ttl: Option<chrono::Duration>, // default DEFAULT_TTL_HOURS = 24
}
pub struct Proposal {                  // Serialize
    pub id: String, pub origin: String, pub key: String, pub command: String, pub input: Value,
    pub content_hash: String, pub summary: String, pub provenance: String, pub proposed_by: String,
    pub created_at: String, pub expires_at: String,
}
#[derive(Debug, thiserror::Error)] pub enum ProposalError { #[error("too many proposals are waiting for a decision")] QueueFull }
pub const DEFAULT_MAX_PENDING: u32 = 50;
pub fn canonical_hash(v: &Value) -> String;                       // SHA-256 hex of canonical JSON
pub fn content_hash(command: &str, input: &Value) -> String;      // canonical_hash(&json!({"tool": command, "input": input}))
impl Proposals {
    pub fn new(pool: SqlitePool, clock: Arc<dyn Clock>) -> Proposals;       // Clone; clones share state
    pub fn limit(&self, origin: &str, max_pending: u32);                    // cap for one origin
    pub async fn propose(&self, ctx: &Ctx, new: NewProposal<'_>) -> anyhow::Result<String>;
    pub async fn status(&self, id: &str) -> anyhow::Result<ProposalStatus>;
    pub async fn check_unchanged(&self, id: &str, command: &str, input: &Value) -> anyhow::Result<bool>;
    pub async fn result(&self, id: &str) -> anyhow::Result<Option<Value>>;
    pub async fn pending(&self, origin: Option<&str>) -> anyhow::Result<Vec<Proposal>>;
}
```

The table:

```sql
CREATE TABLE proposal (
    id TEXT PRIMARY KEY,
    origin TEXT NOT NULL,
    key TEXT NOT NULL,
    command TEXT NOT NULL,
    input TEXT,
    content_hash TEXT NOT NULL,
    summary TEXT,
    provenance TEXT NOT NULL CHECK (provenance IN ('trusted', 'internal', 'untrusted')),
    effect_key TEXT NOT NULL,
    proposed_by TEXT NOT NULL,
    status TEXT NOT NULL DEFAULT 'pending'
        CHECK (status IN ('pending', 'approved', 'rejected', 'expired')),
    result TEXT,
    created_at TEXT NOT NULL,
    expires_at TEXT NOT NULL,
    decided_at TEXT,
    decided_by TEXT
);
CREATE INDEX proposal_status ON proposal (status, created_at);
CREATE UNIQUE INDEX proposal_pending_key ON proposal (origin, key, content_hash) WHERE status = 'pending';
```

- [ ] **Step 1: Pin the hash before moving it.** In `crates/engine/tests/journal.rs` add `input_hash_is_stable`, asserting the hex that today's `journal::input_hash` returns for `json!({"b": [1, {"z": null, "a": "ب"}], "a": 1.5})`. Run it once to read the value, write the value into the assertion, run again. Expected: PASS on the untouched tree.

- [ ] **Step 2: Write the failing store tests** in `crates/core/tests/proposal.rs`, on a `TestSite`:

```rust
#[tokio::test] async fn propose_stores_a_pending_row_and_logs_no_content()
// row: status pending, expires_at = created_at + 24 h, effect_key = "proposal:<id>";
// one event "proposal.proposed" whose `after` has exactly command, origin, key, content_hash, status.
#[tokio::test] async fn the_same_request_twice_returns_the_same_id()
// same origin, key and content: one row, one event.
#[tokio::test] async fn a_changed_input_under_the_same_key_is_a_new_proposal()
#[tokio::test] async fn the_cap_is_per_origin()
// limit("a", 2): third propose from "a" fails with ProposalError::QueueFull; "b" still proposes.
#[tokio::test] async fn pending_leaves_out_expired_rows_and_filters_by_origin()
// oldest first; a row past expires_at is not listed and status() reports Expired.
#[tokio::test] async fn check_unchanged_compares_the_pinned_content()
#[tokio::test] async fn canonical_hash_ignores_key_order_and_matches_the_engine_value()
// the hex pinned in Step 1.
```

- [ ] **Step 3: Run them.** `cargo test -p karb-core --test proposal`. Expected: FAIL, `proposal` is not a module.

- [ ] **Step 4: Add the migration and its `FROZEN.sha256` line**, the way stage 1 added `0027_job_state.sql`.

- [ ] **Step 5: Implement `proposal.rs`.** `propose` does the lookup, the cap count for that origin and the insert in one `BEGIN IMMEDIATE` transaction, as `ApprovalStore::request` does today (`crates/engine/src/approval.rs:120`). Move the canonical JSON writer and `input_hash` out of `crates/engine/src/journal.rs` into `canonical_hash`; `journal::input_hash` becomes a call to it, and `journal::Provenance` becomes `pub use karb_core::proposal::Provenance`.

- [ ] **Step 6: Run.** `cargo test -p karb-core --test proposal --test frozen_migrations && cargo test -p karb-engine --test journal`. Expected: PASS.

- [ ] **Step 7: Commit.** `feat(core): the proposal store (#685)`.

### Task 2: The decision path

**Files:**
- Create: `crates/core/src/proposal/decide.rs`
- Modify: `crates/core/src/proposal.rs`, `crates/core/src/command.rs`
- Test: `crates/core/tests/proposal_decide.rs`

**Interfaces:**
- Consumes: Task 1; `Commands::run`.
- Produces:

```rust
impl Commands { pub fn autonomy(&self, name: &str) -> Option<Autonomy>; }
#[async_trait] pub trait ApproveGuard: Send + Sync {
    /// Called under the decision lock, after the row was loaded as pending and before its command
    /// runs. An `Err` refuses the approval. A rejection is never guarded.
    async fn may_approve(&self, p: &Proposal) -> Result<(), CommandError>;
}
impl Proposals {
    pub fn bind(&self, commands: &Arc<Commands>);                       // late-bound, weak; panics when called twice
    pub fn guard(&self, origin: &str, guard: Arc<dyn ApproveGuard>);    // panics on a second guard for one origin
    pub async fn decide(&self, ctx: &Ctx, id: &str, approve: bool) -> Result<Value, CommandError>;
    pub async fn expire(&self, ctx: &Ctx, id: &str) -> anyhow::Result<ProposalStatus>;
    pub fn register_commands(&self, commands: &mut Commands);           // proposal.decide
}
// proposal.decide: input {id: String, approve: bool}; PERMISSION "proposal:decide"; Autonomy::Never
// returns {"id", "status"} plus "result" when approved
```

The order inside `decide`, which is the engine's order today (`crates/engine/src/approval/decide.rs:68`):

1. An actor that is not `Human` is refused: `Forbidden`, "only a human may decide an approval".
2. Take the decision lock. Load the row: unknown id is `NotFound("approval <id>")`; not pending is `approval.decided`; past its expiry it is settled first and the caller gets `approval.expired` or `approval.decided`.
3. A rejection: if the effect already happened (an event exists with `cause = effect_key`), settle as approved and answer `approval.decided`; otherwise mark `rejected`.
4. An approval: if the effect already happened, settle as approved by the actor of that event and return `result: null`. This comes before any guard.
5. The origin's guard, when one is set.
6. The command must exist (`command.not_found`) and must not be `Never` (`Forbidden`, "<name> never runs through an approval").
7. Run it through `Commands::run` with `cause = effect_key`, as the deciding person. A failure is returned and the row stays pending.
8. Mark `approved` with the result and log `proposal.decided`; if the row moved meanwhile, report what is true.

- [ ] **Step 1: Write the failing tests** in `crates/core/tests/proposal_decide.rs`. They are the engine's cases from `crates/engine/tests/approval_exec.rs`, with a fake `ApproveGuard` in place of the parked run. Port each by name:

```rust
approve_runs_the_command_as_the_approver_with_the_effect_cause
two_simultaneous_approvals_run_the_command_once
crash_after_commit_before_mark_does_not_rerun
failing_command_leaves_the_proposal_pending
never_command_is_refused_even_when_approved
expired_proposal_cannot_be_approved
already_decided_reports_approval_decided
reject_runs_nothing
decided_event_holds_no_content
unbound_store_refuses_approve_but_rejects
proposal_cannot_expire_while_its_command_is_running
proposal_whose_effect_already_happened_is_settled_not_expired
rejecting_after_the_effect_happened_settles_as_approved
mark_reports_the_real_status_when_the_row_moved
reapproving_after_the_effect_happened_keeps_the_first_approver
a_settled_decision_names_the_decide_command
```

and four new ones:

```rust
#[tokio::test] async fn an_agent_cannot_decide()                  // kind Agent and kind System: Forbidden, row untouched
#[tokio::test] async fn a_guard_refusal_keeps_the_proposal_pending_and_rejection_still_works()
#[tokio::test] async fn a_guard_is_not_asked_once_the_effect_happened()
#[tokio::test] async fn approving_an_unknown_command_is_refused_and_can_be_rejected()
// propose a command name that is not registered: approve gives command.not_found, reject marks rejected.
```

- [ ] **Step 2: Run.** `cargo test -p karb-core --test proposal_decide`. Expected: FAIL to compile (`decide` missing).
- [ ] **Step 3: Implement** `decide.rs` by moving `crates/engine/src/approval/decide.rs` and the settle and expire functions of `approval.rs`, replacing `run_id` and `step_no` with `effect_key`, and the parked-run and kill-switch checks with the origin's guard. Add `Commands::autonomy`.
- [ ] **Step 4: Run.** `cargo test -p karb-core --test proposal_decide --test proposal`. Expected: PASS.
- [ ] **Step 5: Commit.** `feat(core): deciding a proposal runs its command as the approver (#685)`.

### Task 3: The engine moves onto the store

**Files:**
- Rewrite: `crates/engine/src/approval.rs`; delete `crates/engine/src/approval/decide.rs`
- Modify: `crates/engine/src/park.rs`, `runner.rs`, `lib.rs`; `crates/server/src/engine.rs`, `app.rs`
- Test: `crates/engine/tests/approval_exec.rs` (shrinks), `crates/server/tests/engine_approval.rs`, `engine_boot.rs`, `kernel_invariants.rs`

**Interfaces:**
- Consumes: Tasks 1 and 2.
- Produces (engine): `ApprovalStore` keeps the methods the runner and the scheduler call, each one line over `Proposals`:

```rust
impl ApprovalStore {
    pub fn new(proposals: Proposals) -> ApprovalStore;
    pub fn with_ttl(self, ttl: Duration) -> ApprovalStore;
    pub async fn request(&self, ctx: &Ctx, run: &RunId, step_no: i64, tool: &str, input: &Value,
                         summary: &str, provenance: Provenance) -> anyhow::Result<String>;
    // origin "engine", key "<run id>:<step_no>", effect_key journal::effect_key(run, step_no)
    pub async fn status(&self, id: &str) -> anyhow::Result<ApprovalStatus>;
    pub async fn expire(&self, ctx: &Ctx, id: &str) -> anyhow::Result<ApprovalStatus>;
    pub async fn check_unchanged(&self, id: &str, tool: &str, input: &Value) -> anyhow::Result<bool>;
    pub async fn result(&self, id: &str) -> anyhow::Result<Option<Value>>;
}
pub struct EngineGuard { /* private */ }            // impl ApproveGuard
impl EngineGuard { pub fn new(pool: SqlitePool, control: Control) -> EngineGuard; }
```

`ApprovalStatus` becomes `pub use karb_core::proposal::ProposalStatus as ApprovalStatus`. `ApprovalError::QueueFull` stays and is produced from `ProposalError::QueueFull`, so the runner's retry (`runner.rs:610`) is unchanged. `EngineGuard::may_approve` holds the two checks that stay engine business: the run named in the proposal's key is `parked` on `approval:<id>` (else `approval.stale`), and no kill switch covers its role at `RiskTier::R3` (else `approval.held`, with the switch's reason).

- [ ] **Step 1: Change the tests first.** In `crates/engine/tests/approval_exec.rs` keep only what is engine business and make it decide through `Proposals::decide`: `agent_actor_cannot_run_the_ask_command_directly`, `approval_for_a_run_not_parked_on_it_is_refused`, `approve_is_refused_while_a_switch_covers_the_run`, `a_paused_role_does_not_hold_another_roles_approval`, `reapproving_after_the_effect_happened_is_not_held_by_a_switch`, and one new test, `a_parked_run_resumes_with_the_result_of_the_approved_command`. Delete the cases ported in Task 2 and `phase_a_row_without_a_step_can_only_be_rejected` (the new table has no row without a key). In `crates/server/tests/engine_approval.rs` and `engine_boot.rs` replace `engine.approval.decide` with `proposal.decide` and the table name with `proposal`; remove `engine.approval.list`. In `crates/server/tests/kernel_invariants.rs` replace the two engine fixtures with one for `proposal.decide` (insert a pending `proposal` row whose command is a registered `Ask` command) and update the lists that named the old commands.
- [ ] **Step 2: Run.** `cargo test -p karb-engine --test approval_exec`. Expected: FAIL to compile.
- [ ] **Step 3: Rewrite the adapter**, delete `decide.rs`, remove `register_approval_commands` and `PendingApproval` from `lib.rs`. In `crates/server/src/engine.rs` build one `Proposals`, call `proposals.limit("engine", budgets.max_pending_approvals)` and `proposals.guard("engine", Arc::new(EngineGuard { .. }))`, and hand it to `ApprovalStore::new`. In `crates/server/src/app.rs` register `proposal.decide`, call `proposals.bind(&commands)` beside `changesets.bind`, and put `proposals` on `AppState`. `engine_approval` and its DDL stay untouched (S2-3).
- [ ] **Step 4: Run.** `cargo test -p karb-engine && cargo test -p karb-server --test engine_approval --test engine_boot --test kernel_invariants --test h0_safety`. Expected: PASS.
- [ ] **Step 5: Commit.** `refactor(engine): approvals are kernel proposals; the engine keeps a guard (#685)`.

### Task 4: The inbox

**Files:**
- Create: `crates/core/src/inbox.rs`
- Modify: `crates/core/src/proposal.rs`, `changeset.rs`, `module.rs`, `sdk.rs`, `lib.rs`
- Test: `crates/core/tests/inbox.rs`, `crates/core/tests/module.rs`

**Interfaces:**
- Produces:

```rust
#[derive(Debug, Clone, PartialEq, Serialize)] pub struct Call { pub command: String, pub input: Value }
#[derive(Debug, Clone, PartialEq, Serialize)] pub struct InboxItem {
    pub source: &'static str,          // "proposal" | "changeset" | a module's source name
    pub id: String,
    pub summary: String,               // what the person reads
    pub created_at: String,
    pub expires_at: Option<String>,
    pub href: &'static str,            // the dashboard path of this source's own screen
    pub approve: Option<Call>,         // None: the person must open `href`
    pub reject: Option<Call>,
    pub detail: Value,                 // source-specific facts the screen shows
}
#[async_trait] pub trait InboxSource: Send + Sync {
    fn name(&self) -> &'static str;
    /// Oldest first, at most `limit`; empty when `ctx.actor` may not read this source.
    async fn waiting(&self, ctx: &Ctx, limit: u32) -> anyhow::Result<Vec<InboxItem>>;
    /// How many wait in all. The notice job uses it; it returns a number and nothing else.
    async fn count(&self) -> anyhow::Result<u64>;
}
pub const INBOX_LIMIT: u32 = 100;
#[derive(Serialize)] pub struct InboxView { pub items: Vec<InboxItem>, pub failed: Vec<&'static str> }
impl Inbox {
    pub fn new(sources: Vec<Arc<dyn InboxSource>>) -> anyhow::Result<Inbox>;   // source names are unique
    pub async fn waiting(&self, ctx: &Ctx) -> InboxView;    // merged by created_at, oldest first, at most INBOX_LIMIT
    pub async fn count(&self) -> u64;                       // a failing source counts as zero and is logged by name
}
impl ModuleBuilder { pub fn inbox_with<S, F>(&mut self, build: F) where S: InboxSource + 'static, F: /* as command_with */; }
impl ModuleRegistry { pub fn inbox_sources(&self) -> Vec<Arc<dyn InboxSource>>; }   // enabled modules only, checked at read time
```

The two kernel sources:

| Source | Reads when the actor has | `summary` | `approve` / `reject` | `href` | `detail` |
|---|---|---|---|---|---|
| `proposal` (`Proposals`) | `proposal:read` | the proposal's summary | `proposal.decide {id, approve: true}` / `{id, approve: false}` | `/inbox` | `{command, origin, provenance, input}` |
| `changeset` (`Changesets`) | `changeset:read` | the changeset's summary | `changeset.approve {id}` / `changeset.reject {id}` | `/agent` | `{stale, pages: [slug]}` |

- [ ] **Step 1: Write the failing tests** in `crates/core/tests/inbox.rs`:

```rust
#[tokio::test] async fn proposals_and_changesets_are_listed_together_oldest_first()
#[tokio::test] async fn a_reader_sees_only_what_they_may_read()
// an actor with changeset:read and no proposal:read gets changeset items only; an actor with neither gets none.
#[tokio::test] async fn a_decided_item_leaves_the_inbox()
#[tokio::test] async fn a_failing_source_does_not_hide_the_others()
// a fake source whose waiting() errs: the others are listed and `failed` names it.
#[tokio::test] async fn the_inbox_is_capped()               // 150 pending proposals: 100 items, the oldest
#[tokio::test] async fn duplicate_source_names_are_refused()
#[tokio::test] async fn a_stale_changeset_is_flagged()      // detail.stale is true
```

and in `crates/core/tests/module.rs`: `a_module_declares_an_inbox_source`, `a_disabled_modules_source_is_left_out`.

- [ ] **Step 2: Run.** `cargo test -p karb-core --test inbox --test module`. Expected: FAIL to compile.
- [ ] **Step 3: Implement.** `inbox_with` mirrors `command_with` (`crates/core/src/module.rs:165`). Export `InboxItem`, `InboxSource`, `Call` through `sdk.rs`.
- [ ] **Step 4: Run.** `cargo test -p karb-core --test inbox --test module --test sdk_boundary --test architecture`. Expected: PASS, except F20, which is settled in Task 9.
- [ ] **Step 5: Commit.** `feat(core): one inbox over proposals, changesets and module sources (#685)`.

### Task 5: CRM drafts in the inbox

**Files:**
- Create: `crates/modules/crm/src/inbox.rs`
- Modify: `crates/modules/crm/src/lib.rs`
- Test: `crates/modules/crm/tests/inbox.rs`

**Interfaces:**
- Consumes: `karb_core::sdk::{InboxItem, InboxSource, Call}`, `ModuleBuilder::inbox_with`.
- Produces: source `crm_outreach_draft`. Lists drafts whose state is `draft`, oldest first. Reads when the actor has `crm_outreach_draft:read`.

| Field | Value |
|---|---|
| `summary` | the draft's `body` |
| `approve` | `crm.outreach.approve {id, version}` with the row's current version |
| `reject` | `crm.outreach.reject {id, reason: ""}` |
| `href` | `/crm/queue` |
| `detail` | `{channel, asset_tag, reason}` |
| `expires_at` | `None` |

- [ ] **Step 1: Write the failing tests** in `crates/modules/crm/tests/inbox.rs`:

```rust
#[tokio::test] async fn a_pulse_draft_is_listed_with_its_approve_call()
#[tokio::test] async fn approving_on_the_crm_screen_removes_the_inbox_item()
// run crm.outreach.approve directly; the source no longer lists the draft.
#[tokio::test] async fn the_approve_call_from_the_inbox_runs_as_the_person()
// take item.approve, run it through Commands::run as a human with crm_outreach:approve: state is queued or approved.
#[tokio::test] async fn a_reader_without_the_draft_permission_sees_nothing()
#[tokio::test] async fn an_approved_manual_draft_is_not_listed()     // state "approved" waits for mark_sent, not for a decision
```

- [ ] **Step 2: Run.** `cargo test -p karb-module-crm --test inbox`. Expected: FAIL to compile.
- [ ] **Step 3: Implement** and declare it in `Crm::register` with `m.inbox_with(|db| inbox::DraftsWaiting { db })`.
- [ ] **Step 4: Run.** `cargo test -p karb-module-crm`. Expected: PASS.
- [ ] **Step 5: Commit.** `feat(crm): drafts waiting for a decision appear in the inbox (#685)`.

### Task 6: The endpoint

**Files:**
- Create: `crates/server/src/api/inbox.rs`
- Modify: `crates/server/src/api/mod.rs`, `crates/server/src/app.rs`
- Test: `crates/server/tests/inbox_api.rs`

**Interfaces:**
- Consumes: `Inbox::new`, `ModuleRegistry::inbox_sources`, `Proposals`, `Changesets`.
- Produces: `GET /v1/inbox` for a signed-in user, returning `{"items": [InboxItem], "failed": [name]}`. `AppState.inbox: Arc<Inbox>`, built in `app.rs` from the proposal source, the changeset source and `modules.inbox_sources()`. Decisions go through the existing `POST /v1/commands/{name}` with the item's `approve` or `reject` call.

- [ ] **Step 1: Write the failing tests** in `crates/server/tests/inbox_api.rs`:

```rust
#[tokio::test] async fn a_signed_out_caller_gets_401()
#[tokio::test] async fn the_owner_sees_a_proposal_and_a_changeset()
#[tokio::test] async fn deciding_through_the_commands_route_empties_the_inbox()
#[tokio::test] async fn a_crm_draft_is_listed_over_http()
```

The CRM module is in every build and needs no feature gate; enable it for the test site the way `crates/server/tests/crm_module.rs` does.

- [ ] **Step 2: Run.** `cargo test -p karb-server --test inbox_api`. Expected: FAIL (404).
- [ ] **Step 3: Implement** the route file after the pattern of `crates/server/src/api/changesets.rs:22-56` and add it to `GROUPS` in `api/mod.rs`.
- [ ] **Step 4: Run.** `cargo test -p karb-server --test inbox_api && cargo test -p karb-server --no-default-features --features leads --test inbox_api`. Expected: PASS in both shapes.
- [ ] **Step 5: Commit.** `feat(server): GET /v1/inbox (#685)`.

### Task 7: The sweep and the notice, as jobs

**Files:**
- Modify: `crates/core/src/proposal.rs`, `crates/core/src/inbox.rs`, `crates/server/src/app.rs`
- Test: `crates/core/tests/proposal.rs`, `crates/core/tests/inbox.rs`, `crates/server/tests/jobs.rs`, `crates/server/tests/kernel_invariants.rs`

**Interfaces:**
- Consumes: stage 1's `JobDecl`, `Jobs::new`, `Actor::job`; `karb_core::notify::owner_via`.
- Produces two commands and two job declarations the server adds beside `modules.jobs()` under the module name `kernel`:

| Job and command | Every | Permission | Does | Output |
|---|---|---|---|---|
| `proposal.sweep` | 10 minutes | `proposal:system` | settles every pending proposal past its expiry (through the same path as `expire`), and sets `summary`, `input` and `result` to NULL on rows settled more than `BLANK_AFTER_DAYS = 30` days ago | `{"expired": n, "blanked": n}` |
| `inbox.notice` | 30 minutes | `inbox:system` | when `Inbox::count() > 0` and no `inbox.noticed` event is younger than 24 hours, queues one owner message through `notify::owner_via(tx, ctx, text, true, false)` and logs `inbox.noticed {waiting}` | `{"waiting": n, "noticed": 0 or 1}` |

Both are `Autonomy::Never`. The notice text is `«{n} مورد در صندوق تأیید منتظر تصمیم شماست.»` with the count in Persian digits; it holds no name and no content.

- [ ] **Step 1: Write the failing tests.**

```rust
// crates/core/tests/proposal.rs
#[tokio::test] async fn sweep_expires_what_is_due_and_logs_each()
#[tokio::test] async fn sweep_settles_as_approved_when_the_effect_already_happened()
#[tokio::test] async fn sweep_blanks_text_thirty_days_after_settling_and_keeps_the_hash()
// crates/core/tests/inbox.rs
#[tokio::test] async fn the_notice_is_sent_once_in_a_day()          // run twice with items waiting: one outbox row, one event
#[tokio::test] async fn no_notice_when_nothing_waits_or_no_channel_is_set()
#[tokio::test] async fn the_notice_text_has_only_the_count()
// crates/server/tests/jobs.rs
#[tokio::test] async fn the_kernel_jobs_are_listed()                // job.list names proposal.sweep and inbox.notice
```

In `kernel_invariants.rs` add fixtures for both commands and put each in the list that fits it, as stage 1 did for `job.list`.

- [ ] **Step 2: Run.** Expected: FAIL to compile.
- [ ] **Step 3: Implement.** `Proposals::sweep(&self, ctx: &Ctx) -> anyhow::Result<(u64, u64)>` takes the decision lock for each row it settles.
- [ ] **Step 4: Run.** `cargo test -p karb-core --test proposal --test inbox && cargo test -p karb-server --test jobs --test kernel_invariants`. Expected: PASS.
- [ ] **Step 5: Commit.** `feat(core): proposals expire and the owner is told once a day, as jobs (#685)`.

### Task 8: The screen

**Files:**
- Create: `web/dashboard/src/routes/inbox/+page.svelte`, `logic.ts`, `menu.ts`, `messages.ts`, `inbox.test.ts`; `web/dashboard/src/lib/api/inbox.ts`; `web/dashboard/src/lib/messages/en/inbox.ts`
- Modify: `web/dashboard/src/lib/menu.ts` (the list of taken orders), `web/dashboard/src/lib/messages/index.ts` (the `approval.*` problem codes)

**Interfaces:**
- Consumes: `GET /v1/inbox`; `runCommand(name, input)` from `src/lib/api/commands.ts`.
- Produces: the screen `/inbox`, titled «صندوق تأیید» ("Approvals"), first in the menu section that holds `/agent`, with the number waiting as a badge. One card per item: a label by source («پیشنهاد دستیار» for `proposal`, «تغییر صفحه» for `changeset`, «پیام آمادهٔ ارسال» for `crm_outreach_draft`), the summary, when it was filed, when it expires, a marker when `detail.provenance` is `untrusted` or `detail.stale` is true, two buttons («تأیید»، «رد») when the item carries the calls, and a link to `href`. A refusal shows the message of its problem code and reloads the list. `logic.ts` exports:

```ts
export type InboxItem = { source: string; id: string; summary: string; created_at: string; expires_at: string | null;
  href: string; approve: Call | null; reject: Call | null; detail: Record<string, unknown> };
export const sourceLabel: (source: string) => string;       // unknown source: the source name itself
export const flags: (item: InboxItem) => ('untrusted' | 'stale')[];
export const decide: (item: InboxItem, approve: boolean) => Promise<void>;   // runCommand with the item's call
```

- [ ] **Step 1: Write the failing unit tests** in `inbox.test.ts`, after `routes/crm/queue/queue.test.ts`: `labels_each_known_source`, `an_unknown_source_falls_back_to_its_name`, `flags_untrusted_and_stale`, `decide_posts_the_items_own_call`, `an_item_without_calls_offers_only_the_link`.
- [ ] **Step 2: Run** the dashboard's unit tests as CI's `web` job runs them. Expected: FAIL.
- [ ] **Step 3: Implement** the screen with the dashboard's existing card, button and empty-state components; no new component library entry.
- [ ] **Step 4: Run** the unit tests, the dashboard's lint and its build. Expected: PASS.
- [ ] **Step 5: Commit.** `feat(dashboard): the approvals inbox (#685)`.

### Task 9: The record and the limit (Part A)

**Files:**
- Create: `docs/adr/00NN-proposals-and-the-inbox.md`
- Modify: `docs/adr/README.md`, `KERNEL.md`, `docs/PRIMITIVES.md`, `crates/core/tests/architecture.rs`, `docs/adr/0025-engine-approvals-approver-executes.md` (one line: superseded in part, the store is now the kernel's)

- [ ] **Step 1: Write the ADR**: context (three stores, no notice), decision (the store, the guard, the inbox source seam, the two jobs, S2-1 to S2-5 and S2-7 as decided), consequences (the engine's commands are gone; the inbox is a read over three stores until changesets move), and what a later stage does (changesets onto proposals through the dry run of Part B).
- [ ] **Step 2: Add the rows** to `KERNEL.md` and `docs/PRIMITIVES.md` for Proposal and Inbox, with their consumers (engine, changesets, CRM) and the review date the ledger uses.
- [ ] **Step 3: Rebase on `dev`, measure, set the limit.** Run `cargo test -p karb-core --test architecture`, read the measured count from the failure, set `CORE_LINE_BUDGET` to exactly that count, run again. Expected: PASS.
- [ ] **Step 4: Run everything the two shapes need.** `cargo fmt --all --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && cargo test -p karb-server --no-default-features --features leads`. Expected: PASS.
- [ ] **Step 5: Commit** `docs: ADR, ledger rows and the measured kernel limit for proposals (#685)`, push, open the pull request with the measured number in its description, and report its number to the release-agent session.

---

# Part B: submit, the dry run, and the assistant (stage 2b)

Line references in `crates/core/src/agent/turn.rs` are read again when this part starts: the UI lane's stage 2b changes that file first.

### Task 10: The dry run

**Files:**
- Modify: `crates/core/src/command.rs`, `crates/core/src/entity/commands.rs`
- Test: `crates/core/tests/dry_run.rs`

**Interfaces:**
- Produces:

```rust
// trait Command
async fn dry_run(&self, _ctx: &Ctx, _input: &Self::Input) -> Result<Option<Value>, CommandError> { Ok(None) }
// trait ErasedCommand
async fn dry_run(&self, _ctx: &Ctx, _input: Value) -> Result<Option<Value>, CommandError> { Ok(None) }
impl Commands {
    /// Not-found, then policy, then the command's dry run. No autonomy gate, because a dry run
    /// writes nothing; an agent is still refused a `Never` command. `Ok(None)`: no dry run offered.
    pub async fn dry_run(&self, ctx: &Ctx, name: &str, input: Value) -> Result<Option<Value>, CommandError>;
}
```

Generated record writes (`CrudCommand`) offer one: `create` returns `{"before": null, "after": <data as it would be stored>}`; `update` returns `{"before": <stored data>, "after": <data as it would be stored>}` and fails with `entity.conflict` on a wrong version and `entity.not_found` on an unknown id; `delete` returns `{"before": <stored data>, "after": null}`. It runs the validation the write runs and none of the module's hooks. `intake` and `erase` offer none.

- [ ] **Step 1: Write the failing tests** in `crates/core/tests/dry_run.rs`:

```rust
#[tokio::test] async fn a_command_without_a_dry_run_returns_none()
#[tokio::test] async fn create_dry_run_validates_and_writes_nothing()     // row count and event count unchanged
#[tokio::test] async fn update_dry_run_shows_before_and_after()
#[tokio::test] async fn update_dry_run_reports_a_version_conflict()
#[tokio::test] async fn invalid_data_fails_the_dry_run_with_the_same_errors_as_the_write()
#[tokio::test] async fn a_caller_without_the_permission_is_refused()
#[tokio::test] async fn an_agent_may_dry_run_an_ask_command_but_not_a_never_command()
```

- [ ] **Step 2: Run.** `cargo test -p karb-core --test dry_run`. Expected: FAIL to compile.
- [ ] **Step 3: Implement.** Where the write path validates inline, lift that into one function both paths call.
- [ ] **Step 4: Run.** `cargo test -p karb-core --test dry_run --test entity`. Expected: PASS.
- [ ] **Step 5: Commit.** `feat(core): a command may offer a dry run; generated record writes do (#685)`.

### Task 11: `submit`, and the preview in the inbox

**Files:**
- Modify: `crates/core/src/proposal.rs`, `crates/core/src/sdk.rs`
- Test: `crates/core/tests/proposal_submit.rs`, `crates/core/tests/inbox.rs`

**Interfaces:**
- Consumes: Task 10; `Commands::authorize`.
- Produces:

```rust
pub enum Submitted { Ran(Value), Proposed(String) }
pub struct Why<'a> { pub origin: &'a str, pub key: &'a str, pub summary: &'a str, pub provenance: Provenance }
impl Proposals {
    pub async fn submit(&self, ctx: &Ctx, command: &str, input: Value, why: Why<'_>) -> Result<Submitted, CommandError>;
}
```

`submit` asks `Commands::authorize`. Allowed: the command runs and the answer is `Ran`. `NeedsApproval` (an agent, an `Ask` command, the permission held): the command's dry run is called; `Ok(None)` refuses with `Forbidden`, "<name> cannot be proposed: it offers no dry run"; an error is returned as it is, so the agent can correct its input; `Ok(Some(_))` files the proposal and answers `Proposed(id)`. Every other refusal is returned unchanged. A full queue is `CommandError::Invalid` with code `approval.queue_full`.

The `proposal` inbox source adds `detail.preview`: the dry run of the item's command as the reader, or null when the reader may not run it or it no longer validates.

- [ ] **Step 1: Write the failing tests:**

```rust
// proposal_submit.rs
#[tokio::test] async fn a_person_submitting_runs_the_command()
#[tokio::test] async fn an_agent_submitting_an_auto_command_runs_it()
#[tokio::test] async fn an_agent_submitting_an_ask_command_files_a_proposal()      // nothing written to the record
#[tokio::test] async fn an_agent_submitting_a_never_command_is_refused()
#[tokio::test] async fn an_agent_without_the_permission_is_refused_and_nothing_is_filed()
#[tokio::test] async fn an_ask_command_without_a_dry_run_cannot_be_proposed()
#[tokio::test] async fn invalid_input_is_refused_at_submit_with_the_commands_own_errors()
#[tokio::test] async fn the_approved_proposal_writes_the_record_as_the_person()   // event actor is the approver, cause "proposal:<id>"
// inbox.rs
#[tokio::test] async fn a_proposal_item_carries_its_preview()
#[tokio::test] async fn a_preview_that_no_longer_validates_is_null_and_the_item_is_still_listed()
```

- [ ] **Step 2: Run.** Expected: FAIL to compile.
- [ ] **Step 3: Implement**; export `Submitted`, `Why`, `Provenance` through `sdk.rs`.
- [ ] **Step 4: Run.** `cargo test -p karb-core --test proposal_submit --test inbox --test sdk_boundary`. Expected: PASS.
- [ ] **Step 5: Commit.** `feat(core): submit turns an agent's Ask call into a proposal with a preview (#685)`.

### Task 12: The assistant proposes record changes

**Files:**
- Modify: `crates/core/src/entity/mod.rs`, `crates/core/src/agent/turn.rs`; `crates/modules/faq/src/lib.rs`, `crates/modules/shop/src/lib.rs` (the two record types that opt in)
- Test: `crates/core/tests/agent_turn.rs`, `crates/server/tests/h0_safety.rs`

**Interfaces:**
- Consumes: Task 11.
- Produces: `trait Entity { const AGENT_PROPOSES: bool = false; }`, carried on `EntityDef` as `agent_proposes: bool`. `faq_item` and `shop_product` set it to `true`. The assistant's tool list gains `<type>.create` and `<type>.update` for every record type that opts in and whose permission the acting person holds. During a turn each such call is checked at once with `Commands::dry_run`, so the model sees a validation error and can correct it. When the turn ends, each accepted call is filed with `Proposals::submit`:

| `Why` field | Value |
|---|---|
| `origin` | `"assistant"` |
| `key` | `"<conversation id>:<reply sequence>:<n>"`, `n` counting the calls of this turn |
| `summary` | the turn's reply, cut as the changeset summary is cut today |
| `provenance` | `Internal` when the turn's message came from a signed-in dashboard user or the owner's linked chat; `Untrusted` otherwise |

Page ops keep going into the turn's changeset. The turn's result gains `proposal_ids: Vec<String>` beside `changeset_id`. `proposals.limit("assistant", 20)` is set where the turn's dependencies are built.

- [ ] **Step 1: Write the failing tests:**

```rust
// crates/core/tests/agent_turn.rs, with the scripted model the file already uses
#[tokio::test] async fn a_record_change_asked_in_chat_becomes_a_proposal()       // the record is unchanged; one pending proposal with origin "assistant"
#[tokio::test] async fn an_invalid_record_change_is_returned_to_the_model_and_nothing_is_filed()
#[tokio::test] async fn a_type_that_did_not_opt_in_is_not_offered_as_a_tool()
#[tokio::test] async fn a_repeated_turn_files_nothing_twice()                    // the same bot key replayed
#[tokio::test] async fn page_ops_still_go_into_the_changeset()
// crates/server/tests/h0_safety.rs
const AGENT_PROPOSED_TYPES: &[&str] = &["faq_item", "shop_product"];
#[tokio::test] async fn f1_only_reviewed_record_types_opt_in_to_agent_proposals()
// every registered EntityDef with agent_proposes == true is in the list, and the reverse.
```

- [ ] **Step 2: Run.** Expected: FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run.** `cargo test -p karb-core --test agent_turn && cargo test -p karb-server --test h0_safety --test kernel_invariants`. Expected: PASS.
- [ ] **Step 5: Commit.** `feat(core): the assistant proposes changes to records that opt in (#685)`.

### Task 13: The preview on screen, the record and the limit (Part B)

**Files:**
- Create: `web/dashboard/src/routes/inbox/Preview.svelte`
- Modify: `web/dashboard/src/routes/inbox/+page.svelte`, `logic.ts`, `inbox.test.ts`, messages; the ADR of Task 9, `KERNEL.md`, `docs/PRIMITIVES.md`, `crates/core/tests/architecture.rs`

**Interfaces:**
- Consumes: `detail.preview` of a `proposal` item: `{before, after}` objects or null.
- Produces: `changedFields(before, after): { field: string; before: unknown; after: unknown }[]` in `logic.ts`, and a table of the changed fields on the card («قبل»، «بعد»), using the record's field labels where the dashboard already has them. A null preview shows «پیش‌نمایش در دسترس نیست».

- [ ] **Step 1: Write the failing unit tests:** `changed_fields_lists_only_what_differs`, `a_created_record_lists_every_field_as_new`, `a_null_preview_shows_the_fallback`.
- [ ] **Step 2: Run.** Expected: FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Add to the ADR** the decisions S2-6 and the dry-run seam; update the ledger rows; rebase on `dev`, measure and set `CORE_LINE_BUDGET`; run the full check of Task 9, Step 4. Expected: PASS.
- [ ] **Step 5: Commit**, push, open the pull request with the measured number, report its number to the release-agent session.

---

## What is not in this stage

- **Page changesets onto proposals.** They stay their own store, listed in the inbox. They move when `page.change` (UI lane) has merged: a changeset becomes one proposal whose command applies a list of ops and whose dry run is today's simulation.
- **CRM's own approve moving onto a proposal.** The draft keeps its state machine and its screen.
- **A proposal that spans several commands.** One command, whose input may be a list of ops.
- **Deciding from Bale.** The notice says something waits; the decision is made in the dashboard.
- **Export and erase of proposals** (stage 12).
