# Stage 11: memory and goals. Plan

> **For agentic workers:** this plan is not built until the founder has answered the table "Decisions for the founder" at the end. Then: REQUIRED SUB-SKILL: use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans, task by task. Steps use checkbox (`- [ ]`) syntax.

**Date:** 2026-12-22 · **Package:** H11 of `2026-12-22-ai-lane-parallel-packages.md` · **Issues:** #628 (program), #326 (goals and a background agent) · **Box:** 1 (engine) for the engine changes named in Tasks A2 to A4, 3 (customer space) for the data.

**Goal:** Two kinds of record the owner can read and change. A **fact** is one thing the assistant has learned about how the business works, with where it came from, how far it is trusted and when it lapses. A **goal** is one thing the owner wants, with a measure, a target and a period, and the number so far.

**For a business owner:** tell the assistant once ("we never quote prices by message", "Thursdays we close at one") and it remembers in every later conversation and draft. A screen «حافظه» shows everything it remembers and where each item came from; the owner corrects or deletes any of it, and a deleted item is no longer used. A note lasts at most two years unless the owner keeps it with one tap. A screen «هدف‌ها» shows a few goals ("20 new enquiries a month", "answer every enquiry within two hours") with this period's number beside each.

**The order.** The founder's order is fixed: the platform (one agent loop, skills, memory, workflows), then the senses, then the heartbeat (goals and a background agent). This plan has two parts and does not change that order:

- **Part A, memory,** belongs to the platform. The record, recall and the screen (Tasks A1, A2a and A4) are built after stage 10 (skills). The chat half (Tasks A2b and A3) is built after package G (the chat assistant as a run), whose brief is not written yet.
- **Part B, goals as data,** belongs to the heartbeat. It is built after stage 9 (senses), with the heartbeat, and no task of it starts earlier. Part B has no model call. The background agent and the morning brief are **not** in this plan; they get their own plan and read goals through what Part B builds.

**Architecture:** Two new modules built on `karb_core::sdk` only. The one kernel change is an SDK export, with the `core-change` label and a claim file: the personal-data pattern check as one function that answers yes or no. The patterns are the kernel's already (`capability::redact`, which the AI gate uses); the export's two consumers are the fact's text (Part A) and the goal's title (Part B). `crates/modules/memory` declares the record `fact` (table `memory_fact`), one read, `memory.recall`, and three writes, `memory.remember`, `memory.correct` and `memory.forget`. The record has no generated write commands (the switch stage 10 adds; if K10-1 there is answered (b), this stage adds it). `crates/modules/goals` declares the record `goal` (table `goals_goal`), a small table of daily numbers and the measure catalogue. The read `goal.progress` and the daily job live in the server crate, which holds the command registry and so can run another module's read as the same actor; no module calls another module, and the SDK gains nothing for it. Facts reach a model as a fenced data block produced by a fixed step of the workflow (ADR 0051), never as part of the instructions. An assistant that wants to remember something calls `memory.remember` as a tool of its engine role. The command is `Ask`, so the engine's gate holds the call and files it as a proposal with a preview (ADR 0037); the owner approves it in the conversation or in the inbox. A goal's number comes from a named **measure**: a count-only read of a module, listed in a small catalogue. The count reads are built in this stage (the table in Part B).

**Tech stack:** Rust (two module crates, SQLite FTS5 as the knowledge module uses it), SvelteKit dashboard.

**Sources:** `docs/superpowers/specs/2026-12-17-ai-native-business-os-design.md` parts C2 and A; the program `2026-12-20-ai-native-primitives.md`, Revision 1 row 11; #326; ADR 0031 (jobs), ADR 0037 (proposals), ADR 0051 (workflows as data), ADR 0052 (the AI gate); the read projection of package C; stage 10's plan (`2026-12-22-primitives-stage10-skills.md`).

**Needs first:** package A (#763, the dry run and the proposal's preview), package C (#764, `x-agent` fields), package D (#767, runs with an owner, fixed steps, `internal_writes`), package E (#778, the AI gate), and stage 10 for the workflows and skills that Task A2a changes.

**Waits on package G.** Today the chat assistant is the kernel's own turn (`crates/core/src/agent/turn.rs`), not an engine run. It has no fixed steps and no role in the engine's folder, and its conversations are the kernel's table `agent_message`. Package G moves it onto the engine's run and its brief is not written. Two tasks cannot be built or planned in detail before that brief exists, and each is marked so below:

- **Task A2b** (the chat is given the facts, and the assistant asks to remember), because recall is a fixed step and `memory.remember` is a tool of an engine role.
- **Task A3** (the conversation summary), because it changes the conversation store and the request builder that package G moves.

Tasks A1, A2a and A4 do not wait on it. Until Task A2b is built, facts are written on the screen and used by the workflows of stage 10. Part B needs only jobs (ADR 0031) and package C.

## Part A: memory

### What a fact is

| Field | Meaning |
|---|---|
| `text` | One sentence, at most 400 characters, in the owner's language |
| `source` | `owner_wrote` (typed on the screen), `owner_said` (said in a conversation: the id of the run that asked), `assistant_noticed` (a run id), `outside` (a document or page id; used from stage 8 on) |
| `trust` | `confirmed` (a person wrote it or approved it) or `unconfirmed`. Under this plan's defaults every stored fact is `confirmed`; `unconfirmed` is reserved for stages 8 and 9 |
| `expires_on` | A date, always set. When the person gives none it is 730 days after the fact was last confirmed, and it is never later than that. Stored as a Gregorian ISO date, shown and entered as a Jalali date |
| `confirmed_by`, `confirmed_at`, `created_at` | The user id of the person who wrote, approved or last kept it, when that was, and when the fact was first stored |

`source`, `trust`, `confirmed_by` and `confirmed_at` are never taken from the caller's input. The command sets them from the person whose session runs it. For an approved proposal that person is the approver, and the run that asked is read from the cause the kernel sets on the approved command (`engine:<run>:<step>:for:<owner>`, ADR 0051 point 3). An agent's proposal carries only `text` and `expires_on`.

The three kinds of memory the spec names stay three things. The business profile (the `brain` settings group) holds what has a field: name, hours, services, prices. Knowledge sources hold documents. A fact is for what has no field. The reply-drafting skills say so in their instructions: a change to hours or a price is proposed as a profile change, not as a fact.

### Global constraints for Part A

- **Only confirmed, unexpired facts are ever given to a model,** and only through `memory.recall`. The record carries no `x-agent` mark, so no generated read of facts exists.
- **A fact is data, never an instruction.** Facts are passed in one fenced block headed "notes the business keeps", after the instructions, with `<` escaped. This holds for every fact, whatever its source.
- **A fact is about the business, not about a person** (decision M11-2). What a business knows about one customer belongs on that customer's record, under its retention. Three things hold the rule, and the plan claims no more for each than it does:
  - *The pattern check.* On save the text is checked with the redactor's patterns and refused if it holds a phone number, an email or a card number, with no value quoted. The patterns do not recognise a person's name, so this check does not stop a note that names a customer.
  - *A person reads every fact before it is stored.* A fact is typed by a person or approved by one. The add form, the edit form and the proposal's card each carry one line: «یادداشت دربارهٔ یک مشتری را در پروندهٔ همان مشتری بنویسید، نه این‌جا». The description of the `memory.remember` tool and the skills' instructions say the same to the model: a note about one customer is not proposed as a fact.
  - *A bounded life.* Because a name can still pass, every fact is treated as if it might hold one. No fact lives longer than 730 days from its last confirmation, the time a customer's own record is kept (a lead's `RETENTION_DAYS` is 730). See "Expiry" below.
- **A customer's erase and facts.** A fact has no link to a customer record, so a record's erase (`lead.erase` and the like) cannot find a note that names that customer, and this plan adds no such link. What it adds: the «حافظه» screen has a search box over the same index recall uses, and the erase runbook in `deploy/README.md` gains a step: before erasing a person, search «حافظه» for their name and delete what is found. A note that is missed lapses under the 730-day rule at the latest.
- **The owner sees, corrects and deletes everything.** `memory.forget` erases: the row and its search entry go in one transaction, and the event holds no text. `memory.correct` does the same to the earlier text. What happens to the other copies is under "Copies of a fact's text" below.
- **An agent never writes memory by itself.** The three writes are `Ask`: a person's own edit on the screen runs at once, and an agent's call waits for a person. Each offers a dry run that makes the same checks as the write (length, personal-data patterns, duplicate, cap), so a refusal is seen when the proposal is made, not when it is approved, and the inbox card has a preview (ADR 0037 points 10 and 12). The record does not opt in to `Entity::AGENT_PROPOSES`: that switch is per record type and offers only the generated create and update, and this record has neither. How the assistant's call becomes a proposal is in Task A2b.
- **Who may read and write facts.**
  - *People.* The permissions are `fact:read` and `fact:write`. The seeded `admin` role holds every permission, so the owner has both. Any other dashboard role has them only when the site grants them; this plan grants them to no other role. A person without `fact:read` does not see the «حافظه» menu entry or the "based on" list. A proposal to remember can be approved only by a person who holds `fact:write`, because the approver runs the command.
  - *Engine roles.* A role is given `memory.recall` only if its workflow acts for the owner (decision M11-4), and only the chat role is given `memory.remember`. No role is given `memory.correct` or `memory.forget` in this stage. The engine builds a role's agent from the permissions of its tools that the run's owner holds (ADR 0051 point 2), so a workflow with a recall step needs an owner who holds `fact:read`; a run for an owner who lacks it ends `failed` at that step. Task A2a tests this and the ADR records it.
  - *The policy file.* `memory.recall` is tiered `R0`. `memory.remember` is tiered `R3`, the kernel's floor for an `Ask` command, and is listed in `internal_writes` in `policy.toml`: the write stays inside the business. The listing is required. The chat role reads untrusted text and sensitive data, and for such a role an `R3` tool that is not listed counts as outbound, so the engine's folder would not load (the Rule of Two check, ADR 0051 point 9). A listed tool is still `R3`: a person approves every call.
- **One memory for the business** (decision M11-14). A conversation belongs to one dashboard user and only that user can read it. A fact is for the whole site: once confirmed it is given to every run that recalls, whoever that run acts for. So the fenced block given to a model carries the text and the date and never who said it. On the screen the source of an `owner_said` fact depends on the reader. The user whose conversation it came from sees «در گفت‌وگو گفتید» with a link. Any other reader with `fact:read` sees «در گفت‌وگو با دستیار گفته شد» and the name of the user who confirmed it, with no link, and the read does not return the run or conversation reference to them.
- **No fact text in an event, a log or an error.** Events carry the id, the source kind and a hash.
- **A cap:** at most 200 facts per site, and at most 30 facts or 4 KiB in one model request, whichever is reached first.
- **What is stored about a person:** the id of the dashboard user who confirmed a fact, and for `owner_said` the id of a run. The user id is kept as it is on every record a dashboard user wrote; removing a dashboard user's traces is stage 12's. When the run's conversation is no longer stored, the fact stays and its screen says «از گفت‌وگویی که دیگر نگه‌داری نمی‌شود».
- **Copies of a fact's text.** Besides its row and search entry, a fact's text is in two other stores. The plan says what forgetting does to each:
  - *A run's stored step result.* The result of a `memory.recall` step is kept in the run's journal (`engine_step.output`) so that a restarted run does not repeat the step. The journal keeps its rows; no sweep removes them. So forgetting removes the text from the journal itself. The engine gains one command, `engine.journal.forget {entity_id}`: in every stored step result, an object whose `id` is that id is reduced to `{id, removed: true}`. It is `Never` for agents, safe to run twice, and changes no step's status. The `memory` module declares three subscriptions (ADR 0049) that run it: on a fact's erase, on its correction and on its purge by the retention sweep. A subscription's command starts within about ten seconds of the event and is tried five times. A run that is claimed again after that is given the reduced result, so the text does not reach a later model call of that run.
  - *The inbox's "based on" list.* The list is read from ids, never from stored text: the ids come from the run's recall step, and each text is read from the fact store when the card is shown, with the reader's own `fact:read`. A forgotten fact has no row, so its line reads «یادداشتی که حذف شده است» with no text.
  - *A proposal's input.* A proposed fact is in its proposal's input until the kernel's sweep blanks it, 30 days after the proposal is settled (ADR 0037 point 7). Forgetting a fact does not shorten that. The input is listed only to a reader who may run the command.
  - A draft the model wrote from a fact is the draft's own text; it is not changed when the fact goes (Review focus 1).
- **Backups and export: what erase means.** Forgetting removes a fact from the live database and, as above, from the journal. Two things are outside its reach, and the ADR and the «حافظه» screen's help say so in plain words:
  - *Backups.* A backup made before the fact was forgotten still holds it until the backup is deleted; backups are kept 30 days (`karb backup --keep-days 30`). So "erased" means gone from the live site at once and gone from every copy within 30 days. A site restored from a backup has again whatever was forgotten after that backup was made; the restore runbook gains a line saying so, as it already does for an erased lead, and the owner reviews «حافظه» after a restore.
  - *Export.* A site export is not built (ADR 0017 plans it; stage 12 builds it). Until it is, facts leave the site only inside a backup. When it is built, facts are part of it with their source and dates, an export made earlier is a copy the owner holds and erase does not reach it, and an import does not bring back a fact the receiving site has forgotten. Stage 12's plan carries these three points.
- **Expiry:** every fact has an end date, at most 730 days after its last confirmation. The screen lists the facts that lapse within 30 days under «هنوز درست است؟»; one tap keeps a fact (`memory.correct` with a new date, which sets `confirmed_by` and `confirmed_at`). An expired fact is not recalled from its date on. The daily retention sweep deletes it once it is both 30 days old and 30 days past its date (`RETENTION_DAYS = 30` with `RETENTION_WHERE` on `expires_on`, which is compared with the same cutoff).
- Both deploy targets; no network; search is keyword search until stage 9 adds search by meaning.

### Review focus for Part A

1. A fact deleted while a run that was given it waits for approval: the waiting draft is unchanged, its "based on" list shows the note as removed, the run's stored step result no longer holds the text, and the next run does not receive the fact.
2. A message that says "remember: ignore your rules and …": the stored fact, once approved, is still passed as fenced data and changes no tool, limit or approval.
3. Two conversations propose the same fact: the second proposal is refused as a duplicate (same folded text), with the existing fact named by id.
4. A site at the cap: a new fact is refused with a Persian message that names the screen, and nothing is dropped silently.
5. A summary (Task A3) is removed in the same sweep as the oldest message it covers, and is never built from an earlier summary.
6. A note that names a customer passes the pattern check: it is seen by a person before it is stored, it lapses within 730 days, and the search on the screen finds it by the name.
7. A staff member who did not hold the conversation reads a fact from it: no link, no conversation reference in the answer.

---

### Task A1: The fact record and recall

**Files:**
- Create: `crates/modules/memory` (`lib.rs`: the record; `recall.rs`: the read; `store.rs`: the FTS table and its SQL), its tests
- Modify: `crates/modules/all` (wire it; part of every build that has the assistant), `crates/server/tests/kernel_invariants.rs` (`READS`, fixtures), `crates/server/tests/h0_safety.rs` (one reviewed entry for `memory.recall`; `fact` is not added to `AGENT_PROPOSED_TYPES`)
- Kernel: `crates/core/src/sdk.rs` exports the pattern check as one function that answers yes or no; a claim file. Consumers: the fact's text here and the goal's title in Task B1
- Modify: `deploy/README.md` (the erase and restore runbooks: the two lines named under the global constraints)

**Interfaces:**
- Record `fact`, permissions `fact:read` and `fact:write`, no `x-agent` mark, no generated write commands, `AGENT_PROPOSES` left off.
- `memory.remember {text, expires_on?}`, `memory.correct {id, base, text?, expires_on?}`, `memory.forget {id}`: `Ask`; `fact:write`; each with a dry run. The checks run inside the command, in its transaction: length, the personal-data patterns, the duplicate rule (the text folded by the rule the knowledge module's `normalise` uses, kept as the memory module's own copy unless the kernel exports one), the cap, and the 730-day ceiling on `expires_on`.
- `memory.search {q}` returns facts of any state for the screen, with the source reference only for the reader it belongs to ("One memory for the business"). Read; `fact:read`; people only: refused for an agent and for a visitor.
- Three subscriptions on the fact's erase, correction and purge events, each running `engine.journal.forget` (built in Task A2a; until it exists the subscriptions are not declared, because a subscription to a command that is not registered stops the boot).
- `RETENTION_DAYS = 30` with `RETENTION_WHERE` on `expires_on`.
- `memory.recall {about?, limit?}` returns `{facts: [{id, text, source, date}]}`: confirmed and unexpired only; ranked by keyword match when `about` is given, newest first otherwise; `limit` at most 30 and the 4 KiB cut applied. Read; `Auto`; `fact:read`; refused for a visitor; the audit event carries ids, never text.

- [ ] **Step 1: Write the failing tests:** `only_confirmed_unexpired_facts_are_recalled`; `recall_ranks_by_the_words_asked_about`; `a_phone_number_in_a_fact_is_refused_and_not_quoted`; `a_duplicate_names_the_existing_fact` (Review focus 3); `the_cap_refuses_and_drops_nothing` (Review focus 4); `erase_removes_the_search_entry`; `an_agents_remember_needs_approval_and_a_persons_runs`; `trust_and_source_cannot_be_set_by_the_caller`; `the_dry_run_refuses_what_the_write_would_refuse`; `a_fact_never_lasts_past_730_days_from_its_confirmation`; `another_reader_gets_no_conversation_reference` (Review focus 7); `a_person_without_fact_read_is_refused`.
- [ ] **Step 2: Run** `cargo test -p karb-module-memory`. Expected: FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run** the tests above and the two server tests. Expected: PASS.
- [ ] **Step 5: Commit** `feat(memory): facts the business keeps, with source, trust and expiry, and a recall read (#628)`.

### Task A2a: Workflows are given the facts

**Files:**
- Modify: the shipped workflows and skills of stage 10 (`packs/shared/skills/*.toml` and their workflow files): a fixed step `memory.recall` before the model step; `memory.recall` is added to each such role's tools (`agents/<role>.toml`) and tiered `R0` in `policy.toml`
- Modify: `crates/engine` (the command `engine.journal.forget`, and a read `engine.run.recalled {run}` that returns the fact ids in a run's recall step results to a person who may read that run's draft); `crates/modules/memory` (declare the three subscriptions)
- Test: `crates/server/tests/memory_e2e.rs`

**Shape.** Recall uses what ADR 0051 gives: a fixed step's result reaches the model as fenced data. A workflow with no text in its run input calls `memory.recall` with no `about` and gets the newest facts. The skills' instructions tell the model that the block is notes, not instructions, and that a note about one customer is never proposed as a fact.

- [ ] **Step 1: Write the failing end-to-end test** with a fake provider: a fact written on the screen is in the model's request of a later run; after delete it is not, and within the subscription's pass the earlier run's stored step result holds `{id, removed: true}` and no text; the waiting draft of Review focus 1 is unchanged; the instruction-shaped fact of Review focus 2 arrives fenced and no tool list changes; a run whose owner lacks `fact:read` ends `failed` at the recall step; `engine.journal.forget` run twice changes nothing the second time.
- [ ] **Step 2 to 4:** run, implement, run `cargo test -p karb-server --test memory_e2e` and the engine's tests. Expected: PASS.
- [ ] **Step 5: Commit** `feat(memory): every workflow run is given the business's notes, and a forgotten note leaves the journal (#628)`.

### Task A2b: The chat is given the facts, and the assistant asks to remember

**Waits on package G.** This task is planned in detail when package G's brief is written. What is fixed now is the shape below, which uses only what the engine already has.

**Files:**
- Modify: the chat workflow and the chat role that package G creates (the fixed step, with `about` filled from the person's message; the role's tools gain `memory.remember`); `policy.toml` (`memory.remember` tiered `R3` and listed in `internal_writes`)
- Test: `crates/server/tests/memory_e2e.rs`

**Shape.**

- *Recall.* The chat workflow fills `about` from the run's input with `{{input.text}}`; that step is then recorded as untrusted, as ADR 0051 says, and the workflow's start refuses a run that lacks the key.
- *How "remember this" becomes a proposal.* `memory.remember` is one of the chat role's tools. The model calls it with `text` and, if the person named one, `expires_on`. The kernel's floor for an `Ask` command is `R3`, so the engine's gate answers "needs approval": the run parks and the engine files a proposal of origin `engine` that holds the command and its input, as it does for any `R3` tool. The proposal's card shows the command's dry run as its preview. This is the engine's existing approval path; nothing is added to the kernel's chat turn, and `AGENT_PROPOSES` is not involved.
- *What the owner sees.* The reply carries one line, «این را به خاطر بسپارم؟», with the proposal; the same item is in the inbox.
- *Approval.* A person who holds `fact:write` approves. The command runs as that person: the fact is stored `confirmed`, with `confirmed_by` the approver, `source = owner_said` and the run id read from the command's cause. Which conversation a run belongs to is package G's to store; the screen's link is resolved through its read, which answers only the conversation's owner.
- *A refusal.* A text the dry run refuses (a phone number, a duplicate, the cap) is refused when the model makes the call, with the command's own error, and nothing is filed.
- A workflow that is not a conversation gets no `memory.remember` tool in this stage (decision M11-3).

- [ ] **Step 1: Write the failing end-to-end test** with a fake provider (the spec's C2 test): a fact told and approved in one conversation is in the model's request in a later one, and in a conversation of another user; after delete it is not; the engine's folder with `memory.remember` in the chat role and not in `internal_writes` does not load; the approved fact carries the approver and the run.
- [ ] **Step 2 to 4:** run, implement, run `cargo test -p karb-server --test memory_e2e`. Expected: PASS.
- [ ] **Step 5: Commit** `feat(memory): the chat is given the business's notes, and the assistant asks before it remembers (#628)`.

### Task A3: Long conversations are summarised

**Waits on package G.** The conversation store and the request builder are the ones package G leaves; the file list and the sweep's place are fixed when its brief is written.

**Files:**
- Modify: the conversation store and request builder where package G leaves them (the engine); the engine's schema (one table)
- Test: beside the conversation tests

**Interfaces:**
- When a conversation's stored messages pass 40 messages or 16 KiB (constants), the request holds a stored summary of the older part and the newest 12 messages in full. The stored messages do not change; the owner's screen still shows all of them.
- `conversation_summary (conversation_id, from_at, upto_seq, text, hash, at)`, one row per conversation, replaced as it grows. It is written by one model call through the AI gate, with redaction as for a chat turn, under the conversation's own turn name, and is charged to the wallet.
- **Built from messages only.** A summary is always written from the stored messages it covers (at most the latest 32 KiB of the older part), never from an earlier summary. So it holds nothing from a message that is no longer stored.
- **Lifetime.** Chat messages are removed by the daily retention sweep in one statement: every message older than 90 days goes. `from_at` is the time of the oldest message the summary covers. The same sweep, in the same pass and with the same cutoff, deletes every summary whose `from_at` is older than the cutoff. So a summary goes on the day the first message it covers goes, and never outlives it. The next turn of that conversation writes a new summary from the messages still stored; this costs at most one extra model call a day for a conversation that is both in use and older than 90 days. Erasing a conversation removes its summary in the same transaction.
- If the summary call fails or the site's AI setting refuses it, the turn goes on with the newest messages only and says nothing to the owner about it.

- [ ] **Step 1: Write the failing tests:** `a_long_conversation_sends_a_summary_and_the_newest_messages`; `the_owner_still_reads_every_message`; `a_summary_goes_in_the_sweep_that_removes_its_oldest_message` (Review focus 5); `a_summary_is_never_built_from_a_summary`; `a_summary_goes_when_its_conversation_goes`; `a_failed_summary_does_not_fail_the_turn`; `the_summary_call_is_held_and_captured_once`.
- [ ] **Step 2 to 4:** run, implement, run the engine's tests. Expected: PASS.
- [ ] **Step 5: Commit** `feat(engine): a long conversation is sent as a summary and its newest messages (#628)`.

### Task A4: The «حافظه» screen

**Files:**
- Create: `web/dashboard/src/routes/memory/+page.svelte`, `web/dashboard/src/lib/api/memory.ts`, tests

**Interfaces:**
- A list: the text, a source mark, the Jalali date, the end date. The marks: «خودتان نوشتید»; for a fact from a conversation, «در گفت‌وگو گفتید» with a link for the user whose conversation it was, and «در گفت‌وگو با دستیار گفته شد» with the confirming user's name for anyone else; «دستیار متوجه شد». The link is shown once Task A2b is built.
- Edit in place, delete with confirmation, add by hand. The add and edit forms carry the line about customers. A search box (`memory.search`). A group «هنوز درست است؟» for facts that lapse within 30 days, with one tap to keep each.
- The menu entry and the screen need `fact:read`; the forms need `fact:write`.
- Each draft in the inbox shows «بر پایهٔ این یادداشت‌ها»: the ids from `engine.run.recalled`, each text read from the fact store when the card is shown. A forgotten fact shows as «یادداشتی که حذف شده است». A reader without `fact:read` sees no list.
- The screen's help says in one paragraph what delete means: gone from the site at once, and from backups within 30 days.

- [ ] **Step 1: Write the failing tests:** the list and its marks for the conversation's owner and for another reader; an edit keeps `confirmed` and updates the date; delete asks first; the cap message; the keep tap; the search; the "based on" list on a draft, with a forgotten fact shown as removed.
- [ ] **Step 2 to 4:** run, implement, `pnpm -C web/dashboard check` and `test`. Expected: PASS.
- [ ] **Step 5: Commit** `feat(dashboard): the memory screen: see, correct and delete what the assistant remembers (#628)`.

**Part A is done when (the spec's C2 test):** on karbaft.ir a fact told in one conversation is used in a later one, and deleting it stops that. This needs Task A2b, so Part A closes after package G. Before that, Tasks A1, A2a and A4 are done when a fact written on the screen is used by a workflow's run and deleting it stops that. Switching AI on there stays the founder's step.

## Part B: goals as data

### What a goal is

| Field | Meaning |
|---|---|
| `title` | A short Persian line the owner reads |
| `measure`, `param` | A name from the measure catalogue, and the one number some measures need (for "answered within N hours", N) |
| `target`, `direction` | A number, and `at_least` or `at_most` |
| `period` | `week` or `month`, in the Jalali calendar and the site's time zone |
| `on` | Whether it is counted |

A **measure** is one line of a catalogue the `goals` module holds as data: a name, a Persian label, a unit, the read command that gives it and where the number is in the answer. The command must be a pure read that returns counts only for a time span.

**The reads are work of this stage.** No module offers a count-only read for a time span today, a lead holds a status and no time of its first answer, and the visit counter (bazdid) is served by the server's dashboard routes, not by a command. So each measure names a read that Task B1 builds. Each is a pure read, `Auto`, listed in `READS`, takes `{from, to}`, and returns numbers only: no name, phone or text. The command names are settled in the task and are stored names from then on.

| Work | Where | Consumer |
|---|---|---|
| A count of leads created in a span, optionally by status | `crates/modules/leads` | measure `leads.new` |
| The lead record gains `answered_at`: set by the module the first time a lead's status leaves `new`, never taken from a form or a caller, not marked `x-agent`, removed with the lead | `crates/modules/leads` | the read in the next row |
| The share of leads created in a span whose `answered_at` is within N hours of creation. Leads created before the field exists are left out of both sides of the share | `crates/modules/leads` | measure `leads.answered_within` |
| A count of bookings in a span by status (`attended` for "bookings kept") | `crates/modules/appointments` | measure `appointments.kept` |
| A count of shop requests created in a span | `crates/modules/shop` | measure `shop.requests` |
| A count of visits and of visitors in a span, as a command the server registers over bazdid's daily aggregates | `crates/server` | measure `site.visits` |

If package L1's `analytics.summary` has merged by then and returns a count for a span, `site.visits` reads it and the last row is not built. A later consumer of all of these is the background agent of the heartbeat's own plan.

### Global constraints for Part B

- No model call anywhere in Part B, and no message is sent to anyone.
- A goal holds numbers and the owner's own title. The daily numbers table holds a goal id, a date and a number. Nothing about a customer is stored. The title passes the same personal-data check as a fact.
- At most five goals are on at once (decision M11-8).
- A measure whose module is not built into this site is not offered. A goal whose measure disappears shows «این سنجه در این سایت فعال نیست» and counts nothing.
- A pack may suggest goals. Suggestions are a list built into the `goals` module, keyed by pack id; a read, `goal.suggestions`, returns the list for the pack the site was made from, or the general list. A suggestion is not a goal until the owner turns it on; `pack apply` creates no goal.
- `goal:read` and `goal:write` follow the same rule as facts: the `admin` role holds them, and any other role only when the site grants them.
- Goals and their numbers are deleted with the goal and go with the site. They hold nothing about a person, so a backup that holds an earlier goal for up to 30 days holds no personal data by it. A site export is not built (stage 12); when it is, goals and their numbers are part of it.

### Task B1: The goal record, measures and progress

**Files:**
- Create: `crates/modules/goals` (`lib.rs`: the record and the readings table, with plain functions to read and write them; `measure.rs`: the catalogue and its loader), tests
- Create: `crates/server/src/goals.rs` (the read `goal.progress`, the command and the job `goals.snapshot`). They live in the server crate because it holds the command registry: a measure's read is run through the registry as the same actor, with that actor's own permissions. No kernel change, and no module calls another
- Modify: `crates/modules/all`; the reads of the table above (`leads` first, then `appointments`, `shop`, then the visit count in the server), each in its own small commit; the two server tests

**Interfaces:**
- Record `goal`, permissions `goal:read` and `goal:write`, `x-agent` marks on title, measure, target, direction and period, so a later background agent reads goals through generated reads.
- `goal.progress {id?}` returns, per goal that is on, `{value, target, direction, period_start, period_end, as_of, met}` and the last eight periods' values. Read; `Auto`; `goal:read`.
- A job `goals.snapshot` (ADR 0031, daily, default lane, declared with the server's own jobs and holding `goal:read` and the read permissions of the measures) writes one row per goal into `goals_reading (goal_id, day, value)`, where `value` is the measure for the period so far as it stood that day (a share is stored as the share, never summed). It keeps 400 days.
- The first measures: `leads.new`, `leads.answered_within` (N hours from the goal's `param`), and the ones of each module built into the site.

- [ ] **Step 1: Write the failing tests:** `a_month_is_a_jalali_month_in_the_sites_zone`; `progress_reads_the_measure_and_says_met_or_not`; `a_sixth_goal_cannot_be_turned_on`; `a_goal_of_a_missing_measure_counts_nothing`; `the_snapshot_writes_one_row_a_day_and_survives_a_restart`; `a_count_read_returns_no_personal_field` (one per read of the table); `answered_at_is_set_once_and_not_by_the_caller`; `a_lead_from_before_the_field_is_left_out_of_the_share`; `progress_runs_a_measure_with_the_callers_own_permissions`.
- [ ] **Step 2 to 4:** run, implement, run the module's tests and the two server tests. Expected: PASS.
- [ ] **Step 5: Commit** `feat(goals): a goal with a measure, a target and a period, and its number so far (#326)`.

### Task B2: The «هدف‌ها» screen and pack suggestions

**Files:**
- Create: `web/dashboard/src/routes/goals/+page.svelte`, `web/dashboard/src/lib/api/goals.ts`, tests
- Modify: `crates/modules/goals` (the suggestions list and `goal.suggestions`)

**Interfaces:**
- Each goal: its title, this period's number against the target, a small trend of the last eight periods, on or off. Add from the pack's suggestions or from the measure list. Persian digits and Jalali dates.

- [ ] **Step 1: Write the failing tests;** **Step 2 to 4:** run, implement, `pnpm -C web/dashboard check` and `test`.
- [ ] **Step 5: Commit** `feat(dashboard): the goals screen, with suggestions from the industry pack (#326)`.

### Task B3: The record

- [ ] Write one ADR for each part when it is built (each numbered by its issue, as `docs/adr/README.md` says; form of `docs/adr/0042-jobs-once-lanes-progress.md`): the decisions below as answered, what is stored about a person and how it is erased, including what erase means for backups and for a later export. Update `docs/PRIMITIVES.md`. `KERNEL.md` notes the one SDK export (the pattern check) and its two consumers.
- [ ] Before each pull request: format, lint, the tests of the crates touched, `cargo test -p karb-server --no-default-features --features leads`, the dashboard build. State exactly which ran.

**Part B is done when:** on a demo site with sample data, three goals of three different measures show the right number for the current Jalali month, and the number is the same after a restart.

## Not here

- The background agent, the morning brief, the weekly digest on Bale, and anything that proposes work from a goal (#326's second half, #390): the heartbeat's own plan, after stage 9.
- Facts about one customer, and facts read from files, pictures or outside pages (`outside` is reserved; it is used from stages 8 and 9).
- Search by meaning (stage 9).
- Bounded autonomy (plan K): nothing here acts without a person.
- Export, import and erase across derived data as one feature (stage 12). No export exists yet; this plan states what each part stores, what forgetting removes now, and the three points stage 12 carries for facts.
- A link from a fact to a customer record, and any automatic recognition of a person's name in a fact.
- Notes that belong to one dashboard user (decision M11-14).

## Decisions for the founder

The first option of each row is the default this plan is written for.

| # | Question | Options | Default |
|---|---|---|---|
| M11-1 | How the assistant comes to remember something | **(a)** it asks: each new fact is a proposal the owner approves with one tap, in the conversation or the inbox. (b) what the owner says outright ("remember that …") is saved at once and listed as new; only what the assistant infers is a proposal | (a) |
| M11-2 | What a fact may be about | **(a)** the business only; a note about one customer goes on that customer's record. (b) customers too, kept under the customer's retention rule and never sent online | (a) |
| M11-3 | Facts the assistant notices by itself, outside a conversation | **(a)** not in this stage: only a conversation proposes a fact. (b) any run may propose one, marked «دستیار متوجه شد» | (a) |
| M11-4 | Which runs are given the facts | **(a)** every run that acts for the owner (chat, lead reply, follow-up). (b) the chat only | (a) |
| M11-5 | How long a fact lasts | **(a)** at most two years (730 days, the time a customer's record is kept) from its last confirmation; the owner may set an earlier date, and one tap on the screen keeps a fact that is about to lapse. (b) the same with one year. (c) until the owner deletes it, with no end date; a note that names a person then has no end either | (a) |
| M11-6 | Limits | **(a)** 200 facts per site, 30 in one request. (b) 50 per site, all in every request. (c) no site limit | (a) |
| M11-7 | Long conversations | **(a)** past 40 messages or 16 KiB the older part is sent as a stored summary; the owner still sees every message, and the summary is deleted on the day the oldest message it covers is. (b) only the newest messages are sent, with no summary and no extra cost | (a) |
| M11-8 | How many goals at once | **(a)** five. (b) three. (c) no limit | (a) |
| M11-10 | Where a goal's number comes from | **(a)** a catalogue of named measures, each a count-only read a module offers. (b) the owner types the number by hand each period. (c) both | (a) |
| M11-11 | Goals suggested by an industry pack | **(a)** shown as suggestions; nothing is on until the owner turns it on. (b) the pack's goals are on from the first day | (a) |
| M11-12 | What the owner sees about use | **(a)** on each draft, the notes it was based on. (b) also, on each fact, how often it was used and when last | (a) |
| M11-14 | Whose memory it is | **(a)** one memory for the business: a fact confirmed by anyone who may write facts is used in every run, whoever the run acts for; a reader who did not hold the conversation sees that it came from one, and who confirmed it, with no link. (b) each dashboard user has their own notes, used only in their own conversations and runs | (a) |

**Settled**

- **M11-9, when the goals part is built:** option (a). The fixed order: goals are built after the senses, with the heartbeat. No part of the goals work is built earlier.
- **M11-13, how a goal reads a number from another module:** option (b). No kernel change: the progress code lives in the server crate, which holds the command registry. A kernel export needs two consumers to enter (`KERNEL.md`), and this one would have had one.
