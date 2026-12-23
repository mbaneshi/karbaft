# Package G: one agent loop. The chat assistant becomes a run of the engine. Plan

**Date:** 2026-12-22 · **Issue:** #834 · **Owner:** the `ai` session · **Program:** `2026-12-20-ai-native-primitives.md` (#628), primitive 4 and stage 6. Its main statements about the code were checked on `dev` at `ff1e5164`.

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to carry out this plan task by task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** One agent loop. The dashboard chat (`POST /v1/agent/chat`) and the Bale bot (`POST /v1/bot/chat`) run on the engine's runner. The kernel's `crates/core/src/agent/turn.rs` leaves. What the owner sees does not change: the same reply, the same single changeset, the same record proposals, the same history, the same error codes, and the same replay of a Bale message. One new code covers a kill switch.

**Architecture:** Each chat turn is one engine run, created already claimed by the request and worked inline to its end. `Runner` gains one seam, `RunKind`, so that one loop serves two kinds of run. The default kind is today's workflow and agent runs, unchanged. The `assistant` kind lives in a new folder, `crates/engine/src/assistant/`. It offers the assistant's tools (three reads, the page edits that are drafted and simulated, and package A's record writes, which are dry-run). Each call is a journal tool step that runs nothing. When the model answers or runs out of turns, one settle step files one changeset and the record proposals, appends the turn to `agent_message`, and marks the chat turn done. Each part of the settle step is idempotent. Every model call still goes through the AI gate (ADR 0052). The engine's kill switches, its lease and its journal now cover the chat; its money limits follow decision F-1. The server keeps the two handlers and maps errors to the same Problem codes.

**Tech stack:** Rust (sqlx on SQLite, tokio, axum). No dashboard change. One line in the Bale hub (`crates/hub/src/site.rs`) for the new code.

**Needs:** packages A (stage 2b: `Commands::dry_run`, `Proposals::submit`, `RecordProposals`, `ASSISTANT_ORIGIN`, `proposal_ids`), D (runs with an owner, `agent_in_role`, `engine.run.start`) and E (`AiGate`). All three are on `dev` (#763, #767, #778).

**Spec:** `docs/superpowers/plans/2026-12-20-ai-native-primitives.md` (primitives 4, 5 and 7, stage 6, decisions P1, P3 and P7), ADR 0025, 0037, 0051 and 0052, and issue #598 (the kill switches reach the assistant).

## Global constraints

- **No change the owner can see beyond the decisions below.** The request and response shapes of `/v1/agent/chat`, `/v1/agent/conversations/{id}` and `/v1/bot/chat` are unchanged, `proposal_ids` included. Persian copy is unchanged (`INSTRUCTIONS`, `CAPPED_REPLY`, the "not queued" note).
- **Nothing the assistant asks for runs.** A page edit is simulated and drafted. A record change is dry-run and proposed. Reads read. The settle step is the only step with an effect, and it only files.
- **Exactly once.** The settle step's changeset is written under `effect_cause(run, step)` and skipped when `effect_applied` finds that cause. Record proposals keep A's key `<turn>:<n>`, where `<turn>` is the run id. The history write and the "turn done" mark are one transaction, keyed by the run.
- **The AI gate is the only door.** Chat model calls use `turn_ref = effect_key(run, step)` and `call_index = next_index(turn_ref)`, with `release_open` before a retried step, as the runner already does. `AiCall.conversation_id` is the chat conversation id, not the run id, because the usage screen filters by it (`InvocationFilter.conversation_id`). `owner` is the person.
- **Provenance of proposals** follows A: both the dashboard chat and Bale file as `Provenance::Internal`, because the text is the owner's own. The journal's `untrusted` mark on model tool steps does not change what a proposal says.
- **Privacy.** No message text, tool argument or tool result goes into a log, an event, an error or Debug output. Events carry ids, counts and hashes, as `agent.turn` does today. The journal's text is cleared at settle (default G-11). `engine_run.input` for a chat run holds `{conversation_id, history_seq, text, source}`, and `text` is cleared at settle too.
- **The engine is always compiled.** `crates/server/Cargo.toml` lists `karb-engine` as a plain dependency, not behind a feature, so the production build `--no-default-features --features leads` includes it. A site with no `<data_dir>/engine/` folder still gets the built-in assistant role and its pinned config. The minute tick stays off on such a site, as now.
- **The kernel only shrinks.** G1 to G3 add no kernel lines. G4 removes them and adds its own negative claim file, `crates/core/line-budget/834-assistant-run.txt`. Only G4 needs `core-change`.
- **Storage.** The new engine tables follow the engine's own schema steps (`crates/engine/src/schema.rs`). No kernel migration. `bot_turn` and `agent_message` stay kernel tables, unchanged.
- **Tests.** Every test in `crates/core/tests/agent_turn.rs` gets an engine twin with the same name in `crates/engine/tests/assistant.rs` before G4 deletes it. `agent_api.rs`, `bot_api.rs`, `wallet_api.rs`, `s2_exit.rs` and `binding_action.rs` are the HTTP contract: they stay, and in G2 to G3 they run under both values of the switch. `phase_a_exit.rs` and `workflow.rs` must pass unchanged. That proves background runs did not move.
- **Rules for every session** in `2026-12-22-ai-lane-parallel-packages.md` apply: own build folder, `CARGO_BUILD_JOBS=3`, tests first, one fresh reviewer per branch, and the release-agent merges.

## Measured on `dev`, and what is still open

- `crates/core/src/agent/turn.rs` is 1,048 lines and `crates/core/tests/agent_turn.rs` holds 62 tests (2026-12-22, with packages A and E merged).
- The engine has what this plan leans on: `effect_key`, `effect_cause` and `effect_applied` (`journal.rs`), `RunStore::start` and `claim_due` (`run.rs`), a `start_key` column with a unique index, and `max_turns` counted against model calls (`runner.rs`).
- The inbox does not show who proposed a change, so default G-5 changes nothing an owner sees there.
- The server always builds with the engine (`karb-engine` is a plain dependency), and a site with no engine folder runs with the engine's tick off.
- Still open, to be settled in the pull request that meets it: how long the shared spend lock would make a chat wait on a busy site (measure in G2, see F-1); whether anything but the 90-day sweep removes a person's chat messages (none was found).

## Decisions for the founder

Three. The first option of each row is the default this plan is written for.

| # | Question | Options | Cost if the default is wrong |
|---|---|---|---|
| F-1 | Is the chat held to the engine's daily money limits | **(a)** Not yet: a chat run keeps today's two limits, six model calls a turn and the wallet. The engine's limits per day and per month, and its one-at-a-time lock on model calls, stay for background runs; they come to the chat in a later small change, once the waiting is measured. (b) Yes, from the start: one rule for every run | (a) leaves two rules for a while. (b) makes two people who chat at the same moment wait for each other's model call, and a busy site can reach the default daily limit and lose its chat until the next day |
| F-2 | How long the engine keeps the record of a finished run that is not a chat | **(a)** 90 days, the same as chat messages, built with the chat clean-up in G3. (b) Decided with stage 12 (export, import and erase) | A kept run holds what its tools were given and what they answered. (a) removes a record someone may want to look back at after three months. (b) keeps them until that stage is built |
| F-3 | Switching it on | **(a)** One switch per site, off when G2 lands. A demo site first, then our own sites on the founder's word (FD-50), then every site when G4 removes the old path. (b) A clean cut in one release | (b) leaves no way back without a new release |

## Defaults this plan is written for

Engineering choices. No answer is needed; say so if one is wrong.

| # | Question | Options (default first) | Cost if the default is wrong |
|---|---|---|---|
| G-1 | How a chat turn answers at once | **(a)** The request creates the run already claimed (`running`, leased to this request) and works it inline in a spawned task. The tick never claims a chat run. (b) A dedicated fast lane that ticks every second. (c) The minute tick | (a) holds a request open for the whole turn, as today. (b) adds polling and a second worker. (c) makes the person wait up to a minute |
| G-2 | What a turn becomes | **(a)** One run per turn, linked by `conversation_id`. (b) One run per conversation that waits for the next message | (b) grows without bound, each turn is capped by the run's max turns, and the engine has no "wait for input" state. Going back to (a) later means moving stored runs |
| G-3 | One source of history | **(a)** `agent_message` stays the owner's history and the next turn's context. The run records `history_seq` (the last message it saw), so a resumed run rebuilds the same context. (b) History is read back from the journal | (b) changes the history endpoint, ties retention to the journal, and would keep text in two places for longer |
| G-4 | The assistant's writes | **(a)** Draft and dry-run steps run nothing, and one settle step files one changeset plus A's proposals. Engine approvals are not used for chat. (b) Each write is an R3 engine approval that parks the run | (b) changes the inbox (one card per edit, not one changeset), parks the chat mid-reply, and breaks "approve the whole page change at once" |
| G-5 | Who the assistant acts as | **(a)** `Actor::agent_in_role(owner, "assistant", perms of its tools plus page:read and settings:read)`. (b) Keep `Actor::agent_for(owner)` for chat | (a) narrows the agent to its tools, the rule for every run, but `proposed_by` and `ai_invocation.agent_sub` read `agent:assistant` where they read `agent:<owner id>`; the owner stays in the cause, and no screen shows the difference today. (b) keeps a second rule for agents in a second place |
| G-6 | Where the assistant's role is defined | **(a)** Built into the engine and reserved: its tools come from the registry at boot, and a site folder that declares `assistant` refuses to load. (b) As data in each site's engine folder | (b) breaks chat on every site with no engine folder, which is every site today |
| G-8 | What a kill switch does to a chat | **(a)** Checked at the door and before every step. A stopped chat run ends `cancelled`, files nothing, and answers 503 `agent.paused`. The hub gets one line for it. (b) Reuse 503 `agent.unavailable` | (b) tells the person to try again shortly when the owner has paused the agents on purpose |
| G-9 | Which providers a chat calls | **(a)** The kernel's provider chain through the gate, as today: `[[ai]]` in order, no engine retries or breakers. (b) The engine gateway's route for a model class, with retries and breakers | (b) adds backoff delays and breaker waits to a reply someone is waiting for, and needs a route on sites with no folder |
| G-10 | A chat turn cut off by a restart | **(a)** A Bale retry with the same `turn_ref` resumes the run inline once its lease has run out. A dashboard run that was cut off is ended `failed` when the next message on that conversation arrives. (b) The tick resumes chat runs in the background | (b) posts replies nobody is waiting for, and needs the tick to run on every site |
| G-11 | Chat text in the engine's journal | **(a)** At settle, the chat run's step outputs and `input.text` are cleared, leaving hashes, status, cost and attrs. Chat runs and their steps are deleted after 90 days, with `agent_message`. (b) Keep the text for 90 days and then delete. (c) Keep it | (b) keeps a second copy of the owner's text for 90 days. (c) keeps it with no end date |
| G-14 | Old `bot_turn` rows | **(a)** The new path checks its own chat-turn row first, then a legacy `bot_turn` row: `done` replays and `running` answers in progress. The existing sweep removes them at 90 days. The table stays. (b) Ignore old rows | (b) lets a Bale message sent just before the upgrade, then delivered again, call the model again and propose a second changeset |

G-7 (the one cap rule), G-12 (other runs' records) and G-13 (landing in stages) of the first draft are the founder's rows F-1, F-2 and F-3 above.

## Review focus

1. A Bale message delivered twice, with the process killed between the model's answer and the settle step: exactly one changeset, one set of proposals and one history append, and the second delivery replays. Owner: Task 4.
2. A page edit drafted in step 3 and a second edit to the same page in step 5, with the process restarted between them: the second op carries the chained version (stored version + 1). Owner: Task 3.
3. `pause_agents` turned on while a chat turn is between two model calls: no further model call, nothing filed, 503 `agent.paused`, and no running row left behind. Owner: Task 4.
4. The minute tick never claims a chat run, even when the chat run's lease has run out. Owner: Task 1.
5. After settle, no chat text remains in `engine_run.input` or `engine_step.output`. Owner: Task 5.
6. `phase_a_exit.rs` and `workflow.rs` pass with no edit. Owner: Task 1.

---

### Task 1 (PR G1): the runner's seam and the chat run's storage, with no change in behaviour

**Files:**
- Create: `crates/engine/src/runner/kind.rs`
- Modify: `crates/engine/src/runner.rs` (call the kind at claim, tool step, settle and end; add `work_inline`), `crates/engine/src/runner/replay.rs` (the opening messages and the drafted-call output come from the kind), `crates/engine/src/run.rs` (`kind` column, `start_claimed`, the tick skips chat runs), `crates/engine/src/schema.rs` (step 4), `crates/engine/src/lib.rs` (exports)
- Test: `crates/engine/tests/run_kind.rs`; `phase_a_exit.rs` and `workflow.rs` unchanged

**Interfaces (signatures only):**
```rust
// runner/kind.rs
#[async_trait]
pub trait RunKind: Send + Sync {
    /// Tools offered for this run, fixed at claim time.
    async fn tools(&self, ctx: &Ctx, run: &RunRow) -> anyhow::Result<Vec<ToolSpec>>;
    /// System message and prior history before the run's own steps.
    async fn opening(&self, run: &RunRow) -> anyhow::Result<Vec<Message>>;
    /// A call this kind answers itself (read or draft); None = the governed command path.
    async fn handle(&self, ctx: &Ctx, run: &RunRow, call: &ToolCall, earlier: &[StepRecord])
        -> anyhow::Result<Option<Value>>;
    /// Once, when the model answered or the turns ran out. Idempotent by `step_no`.
    async fn settle(&self, ctx: &Ctx, run: &RunRow, step_no: i64, end: Ending) -> anyhow::Result<Value>;
    /// True: never wait; an outcome that would wait ends the run instead.
    fn interactive(&self) -> bool;
    /// The gate this run calls through (None: the engine's routed gate).
    fn gate(&self) -> Option<AiGate>;
    /// The conversation id written on each model call's telemetry row.
    fn conversation_id(&self, run: &RunRow) -> String;
}
pub enum Ending { Answered, OutOfTurns }
pub enum Halted { Done(Value), Paused, AiOff, NoLocalModel, Unavailable, OverBudget, InsufficientFunds { needed_rial: i64, available_rial: i64 } }

// run.rs
impl RunStore {
    pub async fn start_claimed(&self, ctx: &Ctx, s: StartedChat<'_>, worker: &str) -> anyhow::Result<Claim>;
}
pub enum Claim { New(Lease), Done(RunId), InProgress, Resume(Lease) }

// runner.rs
impl Runner {
    pub fn with_kind(self, kind_name: &'static str, kind: Arc<dyn RunKind>) -> Runner;
    pub async fn work_inline(&self, lease: Lease) -> anyhow::Result<Halted>;
}
```
Schema step 4: add `engine_run.kind TEXT NOT NULL DEFAULT 'run'`, add a unique index on `(kind, start_key)` where `kind = 'chat'`, and add `claim_due` filter `kind = 'run'`.

**Tests:**
- `the_tick_never_claims_a_chat_run`
- `a_run_kind_answers_a_drafted_call_without_running_a_command`
- `settle_runs_once_when_the_model_answers`
- `settle_runs_once_when_the_turns_run_out`
- `an_interactive_run_ends_instead_of_waiting_on_a_switch`
- `an_interactive_run_ends_instead_of_waiting_on_a_provider_outage`
- `start_claimed_returns_the_existing_run_for_the_same_key`
- `start_claimed_resumes_a_run_whose_lease_expired`
- `a_failed_chat_run_frees_its_key`

**Kernel:** none. Not `core-change`. Size: about +350 lines in the engine.

### Task 2 (PR G2, part 1): the assistant's role and tools in the engine

**Files:**
- Create: `crates/engine/src/assistant/mod.rs` (the `Assistant` handle, built-in role, errors), `assistant/tools.rs` (the three reads, page drafts with version chaining, A's record dry-run and the queue-room check, `without_version`, `without_form_hints`), `assistant/prompt.rs` (`INSTRUCTIONS`, `system_prompt(brain)`, `CAPPED_REPLY`, `not_queued_note`)
- Modify: `crates/engine/src/config.rs` (`EngineConfig::with_assistant`; `ConfigError::ReservedRole`), `crates/engine/src/lib.rs`

**Interfaces:**
```rust
pub const ASSISTANT_ROLE: &str = "assistant";
pub const MAX_MODEL_CALLS: u32 = 6;
pub fn assistant_role(commands: &Commands, records: &RecordProposals) -> AgentDef;
impl EngineConfig { pub fn with_assistant(self, role: AgentDef) -> Result<EngineConfig, ConfigError>; }
pub enum ChatError { Missing, Off, NoLocalModel, Unavailable(String), InsufficientFunds { needed_rial: i64, available_rial: i64 },
                     ConversationNotFound, TurnInProgress, Paused, OverBudget, Other(anyhow::Error) } // Debug prints the variant name only
```
The role's tools are `SIMULATED_COMMANDS`, plus `<type>.create` and `<type>.update` for each `AGENT_PROPOSES` type, plus `read__pages`, `read__page` and `read__brain`. `reads_untrusted = false`, `reads_sensitive = false`, and no tool is outbound. For the switch, a drafted or read call is checked at tier R0: pause switches apply and `hold_outbox` does not, because nothing is sent.

**Tests** (`crates/engine/tests/assistant.rs`, same names as the kernel tests):
- `turn_includes_brain_and_tools`
- `versions_are_set_by_the_loop_not_the_model`
- `bad_tool_calls_return_errors_and_continue`
- `read_page_shows_every_section_id`
- `the_assistant_and_the_editor_offer_the_same_ops`
- `the_style_schema_the_assistant_sees_lists_every_step`
- `the_assistant_sees_the_pieces`
- `the_assistant_sees_the_twins`
- `the_assistant_is_refused_what_a_person_is_refused`
- `the_assistant_is_refused_containers_while_the_switch_is_off`
- `a_site_folder_may_not_declare_the_assistant_role`
- A's record tests, carried with their names from A's branch.

### Task 3 (PR G2, part 2): the turn as a run, and settle

**Files:**
- Create: `crates/engine/src/assistant/turn.rs` (start, inline work, settle), `assistant/history.rs` (`agent_message` read and append, `conversation()`, the conversation lock), `assistant/replay.rs` (chat-turn row plus legacy `bot_turn` read)
- Modify: `crates/engine/src/schema.rs` (step 5: `engine_chat_turn (run_id PK, key UNIQUE NULL, conversation_id, owner_sub, reply_seq, changeset_id, proposal_ids, at)`)

**Interfaces:**
```rust
impl Assistant {
    pub async fn chat(&self, owner: &Actor, conversation_id: Option<&str>, text: &str) -> Result<TurnOutcome, ChatError>;
    pub async fn bot_chat(&self, owner: &Actor, conversation_id: Option<&str>, text: &str, turn_ref: &str) -> Result<TurnOutcome, ChatError>;
    pub async fn conversation(&self, owner_sub: &str, id: &str) -> anyhow::Result<Option<Vec<Message>>>;
    pub async fn on(&self) -> anyhow::Result<bool>; // the switch of F-3
}
pub struct TurnOutcome { pub conversation_id: String, pub reply: String, pub changeset_id: Option<String>, pub proposal_ids: Vec<String> }
```
Settle does three things, each idempotent:
1. Propose the changeset under the step's effect cause, with summary = reply cut to 200 characters and `conversation_id` set.
2. Submit each drafted record change keyed `<run>:<n>`. A change that fails to file adds the "not queued" note, as A does.
3. In one transaction: append the user text, the model messages and the tool messages to `agent_message`; write the `agent.turn` event (counts and ids only); mark `engine_chat_turn` done.

**Tests** (same names):
- `turn_queues_edit_as_changeset_not_applied`
- `turn_redacts_owner_phone`
- `loop_capped_at_six_calls`
- `ai_unavailable_returns_error_and_queues_nothing`
- `no_provider_is_missing`
- `turn_event_has_no_text`
- `conversation_continues_with_history`
- `turns_on_one_conversation_are_serialized`
- `conversations_belong_to_their_owner`
- all wallet and telemetry tests (`turn_holds_then_captures_the_reported_cost` through `capture_failure_after_a_model_call_still_writes_a_row`)
- `a_site_with_ai_off_refuses_the_turn_before_any_call`
- `unknown_tool_names_are_recorded_as_unknown`
- `the_assistant_can_move_and_remove_a_block`
- `the_assistant_can_set_a_section_gap`
- `the_assistant_can_wrap_blocks_in_a_grid`
- `the_assistant_proposes_a_piece_through_a_changeset`
- `the_assistant_converts_a_hero_through_a_changeset`

New tests:
- `a_crash_between_answer_and_settle_files_once`
- `settle_clears_the_journal_text`
- `pause_agents_stops_a_chat_between_two_model_calls`
- `pause_role_assistant_stops_the_chat`
- `hold_outbox_does_not_stop_drafting`

Rewritten for the new hold names (`ai:engine:<run>:<step>:<n>`) and kept under their old names:
- `hold_ref_uses_the_given_turn_ref`
- `retry_numbers_calls_past_the_highest_hold_not_the_count`
- `keys_sharing_a_prefix_number_their_calls_apart`

### Task 4 (PR G2, part 3): Bale replay, and the server on the switch

**Files:**
- Modify: `crates/server/src/engine.rs` (build `Assistant` at every boot; pin built-in or merged config), `crates/server/src/app.rs` (hold the `Assistant` in `AppState`; gate stays in `AppState`), `crates/server/src/api/agent.rs` and `api/bot.rs` (choose path by `Assistant::on`), `crates/server/src/problem.rs` (`From<ChatError>`, new 503 `agent.paused`), `crates/engine/src/control.rs` (`engine.assistant.set`, Never, `engine:control`), `crates/hub/src/site.rs` (`agent.paused` → its own message), `crates/server/tests/kernel_invariants.rs` (fixture for the new command)
- Test: `crates/server/tests/assistant_parity.rs` runs the bodies of `agent_api.rs` and `bot_api.rs` with the switch off and on

**Tests** (engine twins, same names):
- `same_turn_ref_twice_calls_model_once`
- `same_turn_ref_on_a_continued_conversation_replays`
- `running_turn_ref_is_in_progress`
- `failed_turn_deletes_its_running_row` (now: frees its key)
- `insufficient_funds_deletes_its_running_row`
- `foreign_conversation_leaves_no_running_row`
- `other_user_cannot_replay_a_turn_ref`
- `retry_after_a_partial_failure_is_billed_with_fresh_holds`
- `panicked_turn_clears_its_running_row` (now: a panicking inline worker leaves a run that the next retry resumes)

New tests:
- `a_bot_turn_done_before_the_upgrade_replays_from_bot_turn`
- `a_dashboard_turn_cut_off_is_failed_by_the_next_message`
- server: `chat_while_agents_are_paused_is_agent_paused`
- hub: `agent_paused_has_its_own_message`

**Kernel:** none. Not `core-change`. Size of G2: about +1,300 in the engine (mostly moved code) and +120 in the server.

### Task 5 (PR G3): the privacy sweep, then switching on

**Files:**
- Modify: `crates/engine/src/assistant/history.rs` (`sweep(pool, now)`: chat runs, steps and `engine_chat_turn` older than 90 days), `crates/server/src/app.rs` (call it from the existing retention task, with a count logged, no text)
- Create: `docs/adr/0834-one-agent-loop.md` ("The chat assistant is a run"), numbered by its issue, with no row added to the ADR table
- Operation, not code: turn the switch on for own sites only with the founder's go (FD-50).

**Tests:**
- `chat_runs_older_than_ninety_days_are_swept`
- `the_sweep_leaves_background_runs`
- `retention_log_has_counts_only`

### Task 6 (PR G4, `core-change`): the kernel loses the turn

**Files:**
- Delete: `crates/core/src/agent/turn.rs`
- Modify: `crates/core/src/agent/mod.rs` (exports), `crates/server/src/api/agent.rs` and `api/bot.rs` (old path gone), `crates/server/src/problem.rs` (the `AgentError` mapping gone)
- Move, if decided in review: `crates/core/src/agent/tools.rs` (53 lines) to the engine. Only the engine and the server use it once `turn.rs` is gone.
- Stays in the kernel: `agent/brain.rs` (the `brain` settings group), `agent/telemetry.rs` (used by the gate), `retention.rs` (it still sweeps `agent_message` and `bot_turn`), and the table names in `module.rs`
- Delete: `crates/core/tests/agent_turn.rs`, only after a checklist in the pull request shows an engine twin for each of its 62 tests
- Delete: `engine.assistant.set` and the switch row, or keep them as a rollback until the next release (decide in review)
- Create: `crates/core/line-budget/834-assistant-run.txt` with the measured negative count

**Line claim.** `turn.rs` is 1,048 lines today. Add about 4 from `mod.rs`, and 53 if `tools.rs` moves. The kernel loses **about 1,050 to 1,105 lines**. The lane map's 1,300 was counted before package E moved the wallet and telemetry code into the gate.

**Tests:** the whole `agent_api.rs`, `bot_api.rs`, `wallet_api.rs`, `s2_exit.rs` and `binding_action.rs` suites, unchanged, on the new path only; `crates/core/tests/architecture.rs` (F20).

## Stages and labels

| PR | What lands | Product after it | `core-change` |
|---|---|---|---|
| G1 | The runner's seam, chat-run columns, `work_inline` | Unchanged | no |
| G2 | The assistant in the engine, settle, replay, the switch (off), `agent.paused`, parity suite | Unchanged until a site turns it on | no |
| G3 | The 90-day sweep, the ADR; own sites turned on with the founder's go | Own sites chat through the engine | no |
| G4 | `turn.rs` and the old path deleted; negative line claim | One agent loop | **yes** |

## Not in package G

- Holding core outbox sends and system jobs with `hold_outbox`. #598 names them too, and they stay open.
- Streaming chat (#634).
- Moving page changesets onto proposals (R1, a later stage).
- A runs screen.
- The clean-up rule for non-chat runs, unless the founder picks (a) in F-2.
