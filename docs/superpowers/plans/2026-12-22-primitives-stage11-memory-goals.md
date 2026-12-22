# Stage 11: memory and goals. Plan

> **For agentic workers:** this plan is not built until the founder has answered the table "Decisions for the founder" at the end. Then: REQUIRED SUB-SKILL: use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans, task by task. Steps use checkbox (`- [ ]`) syntax.

**Date:** 2026-12-22 · **Package:** H11 of `2026-12-22-ai-lane-parallel-packages.md` · **Issues:** #628 (program), #326 (goals and a background agent) · **Box:** 1 (engine) for the two small engine changes, 3 (customer space) for the data.

**Goal:** Two kinds of record the owner can read and change. A **fact** is one thing the assistant has learned about how the business works, with where it came from, how far it is trusted and when it lapses. A **goal** is one thing the owner wants, with a measure, a target and a period, and the number so far.

**For a business owner:** tell the assistant once ("we never quote prices by message", "Thursdays we close at one") and it remembers in every later conversation and draft. A screen «حافظه» shows everything it remembers and where each item came from; the owner corrects or deletes any of it, and a deleted item is no longer used. A screen «هدف‌ها» shows a few goals ("20 new enquiries a month", "answer every enquiry within two hours") with this period's number beside each.

**The order.** The founder's order is fixed: the platform (one agent loop, skills, memory, workflows), then the senses, then the heartbeat (goals and a background agent). This plan has two parts and does not change that order:

- **Part A, memory,** belongs to the platform. It is built after stage 10 (skills) and package G (the chat assistant as a run).
- **Part B, goals as data,** belongs to the heartbeat. It is built after stage 9 (senses), unless the founder answers M11-9 otherwise. Part B has no model call. The background agent and the morning brief are **not** in this plan; they get their own plan and read goals through what Part B builds.

**Architecture:** Two new modules built on `karb_core::sdk` only. The kernel changes are two small exports, each with the `core-change` label and a claim file: the personal-data pattern check as one function, and a way for a module's read to run another module's pure read as the same actor (decision M11-13). `crates/modules/memory` declares the record `fact` (table `memory_fact`), one read, `memory.recall`, and three writes, `memory.remember`, `memory.correct` and `memory.forget`. The record has no generated write commands (the switch stage 10 adds; if K10-1 there is answered (b), this stage adds it). `crates/modules/goals` declares the record `goal` (table `goals_goal`), a small table of daily numbers, one read, `goal.progress`, and one daily job. Facts reach a model as a fenced data block produced by a fixed step of the workflow (ADR 0051), never as part of the instructions. An assistant that wants to remember something calls `memory.remember`, which for an agent becomes a proposal with a preview; the owner approves it in the conversation or in the inbox (ADR 0037). A goal's number comes from a named **measure**: a count-only read that a module already offers, listed in a small catalogue.

**Tech stack:** Rust (two module crates, SQLite FTS5 as the knowledge module uses it), SvelteKit dashboard.

**Sources:** `docs/superpowers/specs/2026-12-17-ai-native-business-os-design.md` parts C2 and A; the program `2026-12-20-ai-native-primitives.md`, Revision 1 row 11; #326; ADR 0031 (jobs), ADR 0037 (proposals), ADR 0051 (workflows as data), ADR 0052 (the AI gate); the read projection of package C; stage 10's plan (`2026-12-22-primitives-stage10-skills.md`).

**Needs first:** package A (#763, an agent's record write becomes a proposal with a preview), package C (#764, `x-agent` fields), package D (#767), package E (#778). Task A3 and the chat half of Task A2 need package G, whose brief is not written yet; they are planned in detail when it is. Part B needs only jobs (ADR 0031) and package C.

## Part A: memory

### What a fact is

| Field | Meaning |
|---|---|
| `text` | One sentence, at most 400 characters, in the owner's language |
| `source` | `owner_wrote` (typed on the screen), `owner_said` (said in a conversation: the conversation id and message number), `assistant_noticed` (a run id), `outside` (a document or page id; used from stage 8 on) |
| `trust` | `confirmed` (a person wrote it or approved it) or `unconfirmed`. Under this plan's defaults every stored fact is `confirmed`; `unconfirmed` is reserved for stages 8 and 9 |
| `expires_on` | A date, or empty. Stored as a Gregorian ISO date, shown and entered as a Jalali date |
| `confirmed_by`, `created_at` | The user id of the person who wrote or approved it, and when |

`source`, `trust` and `confirmed_by` are never taken from the caller's input. The command sets them from the person whose session runs it and from the proposal's own record of which run asked. An agent's proposal carries only `text` and `expires_on`.

The three kinds of memory the spec names stay three things. The business profile (the `brain` settings group) holds what has a field: name, hours, services, prices. Knowledge sources hold documents. A fact is for what has no field. The reply-drafting skills say so in their instructions: a change to hours or a price is proposed as a profile change, not as a fact.

### Global constraints for Part A

- **Only confirmed, unexpired facts are ever given to a model,** and only through `memory.recall`. The record carries no `x-agent` mark, so no generated read of facts exists.
- **A fact is data, never an instruction.** Facts are passed in one fenced block headed "notes the business keeps", after the instructions, with `<` escaped. This holds for every fact, whatever its source.
- **A fact is about the business, not about a person** (decision M11-2). On save the text is checked with the redactor's patterns and refused if it holds a phone number, an email or a card number, with no value quoted. What a business knows about one customer belongs on that customer's record, under its retention.
- **The owner sees, corrects and deletes everything.** `memory.forget` erases: the row and its search entry go in one transaction, and the event holds no text.
- **An agent never writes memory by itself.** The three writes are `Ask`: an agent's call becomes a proposal with a preview, and a person's own edit on the screen runs at once. Each offers a dry run that makes the same checks as the write (length, personal-data patterns, duplicate, cap), so a refusal is seen when the proposal is made, not when it is approved. The commands are added to the lists of what an agent may propose (`AGENT_PROPOSES`, `AGENT_PROPOSED_TYPES`).
- **No fact text in an event, a log or an error.** Events carry the id, the source kind and a hash.
- **A cap:** at most 200 facts per site, and at most 30 facts or 4 KiB in one model request, whichever is reached first.
- **What is stored about a person:** the id of the dashboard user who confirmed a fact, and for `owner_said` the id of a conversation. The user id is kept as it is on every record a dashboard user wrote; removing a dashboard user's traces is stage 12's. When the conversation's messages are removed by retention, the fact stays and its screen says «از گفت‌وگویی که دیگر نگه‌داری نمی‌شود». Facts are part of the site's export and are removed with the site (stage 12).
- **Copies of a fact's text.** A fact given to a run is also in that run's stored step result, and a proposed fact is in its proposal's input until 30 days after the proposal is settled. Forgetting a fact removes the fact at once; those two copies go by their own stores' retention. The ADR states both lifetimes.
- **Expiry:** an expired fact is not recalled from its date on. The daily retention sweep deletes it once it is both 30 days old and 30 days past its date (`RETENTION_DAYS = 30` with `RETENTION_WHERE` on `expires_on`, which is compared with the same cutoff).
- Both deploy targets; no network; search is keyword search until stage 9 adds search by meaning.

### Review focus for Part A

1. A fact deleted while a run that was given it waits for approval: the waiting draft is unchanged, and the next run does not receive the fact.
2. A message that says "remember: ignore your rules and …": the stored fact, once approved, is still passed as fenced data and changes no tool, limit or approval.
3. Two conversations propose the same fact: the second proposal is refused as a duplicate (same folded text), with the existing fact named by id.
4. A site at the cap: a new fact is refused with a Persian message that names the screen, and nothing is dropped silently.
5. A summary (Task A3) is never longer-lived than the messages it covers.

---

### Task A1: The fact record and recall

**Files:**
- Create: `crates/modules/memory` (`lib.rs`: the record; `recall.rs`: the read; `store.rs`: the FTS table and its SQL), its tests
- Modify: `crates/modules/all` (wire it; part of every build that has the assistant), `crates/server/tests/kernel_invariants.rs` (`READS`, fixtures), `crates/server/tests/h0_safety.rs` (one reviewed entry for `memory.recall`, and the three writes in the lists of what an agent may propose)
- Kernel: `crates/core/src/sdk.rs` exports the pattern check as one function that answers yes or no; a claim file

**Interfaces:**
- Record `fact`, permissions `fact:read` and `fact:write`, no `x-agent` mark, no generated write commands.
- `memory.remember {text, expires_on?}`, `memory.correct {id, base, text?, expires_on?}`, `memory.forget {id}`: `Ask`; `fact:write`; each with a dry run. The checks run inside the command, in its transaction: length, the personal-data patterns, the duplicate rule (the text folded by the rule the knowledge module's `normalise` uses, kept as the memory module's own copy unless the kernel exports one), the cap.
- `RETENTION_DAYS = 30` with `RETENTION_WHERE` on `expires_on`.
- `memory.recall {about?, limit?}` returns `{facts: [{id, text, source, date}]}`: confirmed and unexpired only; ranked by keyword match when `about` is given, newest first otherwise; `limit` at most 30 and the 4 KiB cut applied. Read; `Auto`; `fact:read`; refused for a visitor; the audit event carries ids, never text.

- [ ] **Step 1: Write the failing tests:** `only_confirmed_unexpired_facts_are_recalled`; `recall_ranks_by_the_words_asked_about`; `a_phone_number_in_a_fact_is_refused_and_not_quoted`; `a_duplicate_names_the_existing_fact` (Review focus 3); `the_cap_refuses_and_drops_nothing` (Review focus 4); `erase_removes_the_search_entry`; `an_agents_remember_is_a_proposal_and_a_persons_runs`; `trust_and_source_cannot_be_set_by_the_caller`; `the_dry_run_refuses_what_the_write_would_refuse`.
- [ ] **Step 2: Run** `cargo test -p karb-module-memory`. Expected: FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run** the tests above and the two server tests. Expected: PASS.
- [ ] **Step 5: Commit** `feat(memory): facts the business keeps, with source, trust and expiry, and a recall read (#628)`.

### Task A2: Runs use memory, and the assistant asks to remember

**Files:**
- Modify: the shipped workflows and skills of stage 10 (`packs/shared/skills/*.toml` and their workflow files): a fixed step `memory.recall` before the model step; `memory.recall` is added to each role's tools and given a tier in `policy.toml`; the chat role's tools gain `memory.remember`
- Modify: the chat workflow of package G (the same fixed step, with `about` filled from the person's message)
- Test: `crates/server/tests/memory_e2e.rs`

**Shape.** Recall uses what ADR 0051 gives: a fixed step's result reaches the model as fenced data. A workflow whose run input has a text (the chat) fills `about` from it with `{{input.text}}`; that step is then recorded as untrusted, as ADR 0051 says, and the workflow's start refuses a run that lacks the key. A workflow with no such input calls `memory.recall` with no `about` and gets the newest facts. For remembering: the chat role may call `memory.remember`; because it is `Ask`, the call becomes a proposal, and the reply to the owner carries one line, «این را به خاطر بسپارم؟», with the proposal. Approving it stores the fact as `confirmed`, with `source = owner_said` and the conversation read from the proposing run. A workflow that is not a conversation gets no `memory.remember` tool in this stage (decision M11-3).

- [ ] **Step 1: Write the failing end-to-end test** with a fake provider (the spec's C2 test): a fact told and approved in one conversation is in the model's request in a later one; after delete it is not; the waiting draft of Review focus 1 is unchanged; the instruction-shaped fact of Review focus 2 arrives fenced and no tool list changes.
- [ ] **Step 2 to 4:** run, implement, run `cargo test -p karb-server --test memory_e2e`. Expected: PASS.
- [ ] **Step 5: Commit** `feat(memory): every run is given the business's notes, and the assistant asks before it remembers (#628)`.

### Task A3: Long conversations are summarised

**Files:**
- Modify: the conversation store and request builder where package G leaves them (the engine); the engine's schema (one table)
- Test: beside the conversation tests

**Interfaces:**
- When a conversation's stored messages pass 40 messages or 16 KiB (constants), the request holds a stored summary of the older part and the newest 12 messages in full. The stored messages do not change; the owner's screen still shows all of them.
- `conversation_summary (conversation_id, upto_seq, text, hash, at)`, one row per conversation, replaced as it grows. It is written by one model call through the AI gate, with redaction as for a chat turn, under the conversation's own turn name, and is charged to the wallet. Messages are removed one by one as each reaches its age, so the summary row is removed when the message at its `upto_seq` is removed, in the same transaction, by retention and by erase.
- If the summary call fails or the site's AI setting refuses it, the turn goes on with the newest messages only and says nothing to the owner about it.

- [ ] **Step 1: Write the failing tests:** `a_long_conversation_sends_a_summary_and_the_newest_messages`; `the_owner_still_reads_every_message`; `a_summary_goes_when_its_conversation_goes` (Review focus 5); `a_failed_summary_does_not_fail_the_turn`; `the_summary_call_is_held_and_captured_once`.
- [ ] **Step 2 to 4:** run, implement, run the engine's tests. Expected: PASS.
- [ ] **Step 5: Commit** `feat(engine): a long conversation is sent as a summary and its newest messages (#628)`.

### Task A4: The «حافظه» screen

**Files:**
- Create: `web/dashboard/src/routes/memory/+page.svelte`, `web/dashboard/src/lib/api/memory.ts`, tests

**Interfaces:**
- A list: the text, a source mark («خودتان نوشتید», «در گفت‌وگو گفتید» with a link to the conversation, «دستیار متوجه شد»), the Jalali date, the expiry if any. Edit in place, delete with confirmation, add by hand.
- Each draft in the inbox shows «بر پایهٔ این یادداشت‌ها» with the facts its run was given, by id (the run's journal already holds the fixed step's result).

- [ ] **Step 1: Write the failing tests:** the list and its marks; an edit keeps `confirmed` and updates the date; delete asks first; the cap message; the "based on" list on a draft.
- [ ] **Step 2 to 4:** run, implement, `pnpm -C web/dashboard check` and `test`. Expected: PASS.
- [ ] **Step 5: Commit** `feat(dashboard): the memory screen: see, correct and delete what the assistant remembers (#628)`.

**Part A is done when (the spec's C2 test):** on karbaft.ir a fact told in one conversation is used in a later one, and deleting it stops that. Switching AI on there stays the founder's step.

## Part B: goals as data

### What a goal is

| Field | Meaning |
|---|---|
| `title` | A short Persian line the owner reads |
| `measure`, `param` | A name from the measure catalogue, and the one number some measures need (for "answered within N hours", N) |
| `target`, `direction` | A number, and `at_least` or `at_most` |
| `period` | `week` or `month`, in the Jalali calendar and the site's time zone |
| `on` | Whether it is counted |

A **measure** is one line of a catalogue the `goals` module holds as data: a name, a Persian label, a unit, the read command that gives it and where the number is in the answer. The command must be a pure read that returns counts only for a time span, for example the number of new enquiries, the share answered within N hours, bookings kept, visits (from bazdid), shop requests. A module that has no such read gains one small one in this stage; each is listed in `READS` and returns no name, phone or text.

### Global constraints for Part B

- No model call anywhere in Part B, and no message is sent to anyone.
- A goal holds numbers and the owner's own title. The daily numbers table holds a goal id, a date and a number. Nothing about a customer is stored. The title passes the same personal-data check as a fact.
- At most five goals are on at once (decision M11-8).
- A measure whose module is not built into this site is not offered. A goal whose measure disappears shows «این سنجه در این سایت فعال نیست» and counts nothing.
- A pack may suggest goals. Suggestions are a list built into the `goals` module, keyed by pack id; a read, `goal.suggestions`, returns the list for the pack the site was made from, or the general list. A suggestion is not a goal until the owner turns it on; `pack apply` creates no goal.
- Goals and their numbers are part of the site's export and go with the site.

### Task B1: The goal record, measures and progress

**Files:**
- Create: `crates/modules/goals` (`lib.rs`: the record; `measure.rs`: the catalogue and its loader; `progress.rs`: the read and the daily job), tests
- Kernel (decision M11-13): `crates/core/src/sdk.rs` gains one function by which a module's read runs another registered pure read (one listed in `READS`) as the same actor; a claim file
- Modify: `crates/modules/all`; the modules that need a count read (`leads` first, then `appointments`, `shop`), each in its own small commit; the two server tests

**Interfaces:**
- Record `goal`, permissions `goal:read` and `goal:write`, `x-agent` marks on title, measure, target, direction and period, so a later background agent reads goals through generated reads.
- `goal.progress {id?}` returns, per goal that is on, `{value, target, direction, period_start, period_end, as_of, met}` and the last eight periods' values. Read; `Auto`; `goal:read`.
- A job `goals.snapshot` (ADR 0031, daily, default lane) writes one row per goal into `goals_reading (goal_id, day, value)`, where `value` is the measure for the period so far as it stood that day (a share is stored as the share, never summed). It keeps 400 days.
- The first measures: `leads.new`, `leads.answered_within` (N hours from the goal's `param`), and the ones of each module built into the site.

- [ ] **Step 1: Write the failing tests:** `a_month_is_a_jalali_month_in_the_sites_zone`; `progress_reads_the_measure_and_says_met_or_not`; `a_sixth_goal_cannot_be_turned_on`; `a_goal_of_a_missing_measure_counts_nothing`; `the_snapshot_writes_one_row_a_day_and_survives_a_restart`; `a_count_read_returns_no_personal_field`.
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

- [ ] Write one ADR for each part when it is built (each numbered by its issue, as `docs/adr/README.md` says; form of `docs/adr/0042-jobs-once-lanes-progress.md`): the decisions below as answered, what is stored about a person and how it is erased. Update `docs/PRIMITIVES.md`. `KERNEL.md` notes the two SDK exports.
- [ ] Before each pull request: format, lint, the tests of the crates touched, `cargo test -p karb-server --no-default-features --features leads`, the dashboard build. State exactly which ran.

**Part B is done when:** on a demo site with sample data, three goals of three different measures show the right number for the current Jalali month, and the number is the same after a restart.

## Not here

- The background agent, the morning brief, the weekly digest on Bale, and anything that proposes work from a goal (#326's second half, #390): the heartbeat's own plan, after stage 9.
- Facts about one customer, and facts read from files, pictures or outside pages (`outside` is reserved; it is used from stages 8 and 9).
- Search by meaning (stage 9).
- Bounded autonomy (plan K): nothing here acts without a person.
- Export, import and erase across derived data as one feature (stage 12); this plan only states what each part stores.

## Decisions for the founder

The first option of each row is the default this plan is written for.

| # | Question | Options | Default |
|---|---|---|---|
| M11-1 | How the assistant comes to remember something | **(a)** it asks: each new fact is a proposal the owner approves with one tap, in the conversation or the inbox. (b) what the owner says outright ("remember that …") is saved at once and listed as new; only what the assistant infers is a proposal | (a) |
| M11-2 | What a fact may be about | **(a)** the business only; a note about one customer goes on that customer's record. (b) customers too, kept under the customer's retention rule and never sent online | (a) |
| M11-3 | Facts the assistant notices by itself, outside a conversation | **(a)** not in this stage: only a conversation proposes a fact. (b) any run may propose one, marked «دستیار متوجه شد» | (a) |
| M11-4 | Which runs are given the facts | **(a)** every run that acts for the owner (chat, lead reply, follow-up). (b) the chat only | (a) |
| M11-5 | How long a fact lasts | **(a)** until the owner deletes it; the owner may set an end date. (b) every fact lapses after a year unless confirmed again | (a) |
| M11-6 | Limits | **(a)** 200 facts per site, 30 in one request. (b) 50 per site, all in every request. (c) no site limit | (a) |
| M11-7 | Long conversations | **(a)** past 40 messages or 16 KiB the older part is sent as a stored summary; the owner still sees every message. (b) only the newest messages are sent, with no summary and no extra cost | (a) |
| M11-8 | How many goals at once | **(a)** five. (b) three. (c) no limit | (a) |
| M11-9 | When the goals part is built | **(a)** in the fixed order: after the senses, with the heartbeat. (b) the record and the screen now, since they call no model; the background agent still waits | (a) |
| M11-10 | Where a goal's number comes from | **(a)** a catalogue of named measures, each a count-only read a module offers. (b) the owner types the number by hand each period. (c) both | (a) |
| M11-11 | Goals suggested by an industry pack | **(a)** shown as suggestions; nothing is on until the owner turns it on. (b) the pack's goals are on from the first day | (a) |
| M11-12 | What the owner sees about use | **(a)** on each draft, the notes it was based on. (b) also, on each fact, how often it was used and when last | (a) |
| M11-13 | How a goal reads a number from another module | **(a)** the SDK gains one function: a module's read may run another module's pure read as the same person (a small kernel change with the `core-change` label). (b) no kernel change: the progress code lives in the server crate, which already holds every command | (a) |
