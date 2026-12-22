# Stage 10: skills as data and prompt packs. Plan

> **For agentic workers:** this plan is not built until the founder has answered the table "Decisions for the founder" at the end. Then: REQUIRED SUB-SKILL: use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans, task by task. Steps use checkbox (`- [ ]`) syntax.

**Date:** 2026-12-22 · **Package:** H10 of `2026-12-22-ai-lane-parallel-packages.md` · **Issues:** #628 (program), #389 (prompt packs with evaluation) · **Box:** 1 (engine) for the code, 3 (customer space) for the data.

**Goal:** How the business's assistant does one job (reply to a new lead, write a follow-up, describe a product) becomes a record the owner can read, change and take back. Each industry pack ships its skills with Persian test cases. Every draft says which skill, which version of it and which model wrote it.

**For a business owner:** a screen «مهارت‌ها» lists what the assistant knows how to do, in plain Persian. The owner opens one, changes its wording (for example "be more formal, never quote a price"), tries it on a sample, saves it, and can go back to any earlier version or to the shipped one. A dental clinic starts with skills written for a dental clinic.

**Architecture:** A **skill** is a record type, `skill`, declared by a new small module `skills` (`crates/modules/skills`, table `skills_skill`, document kind `skill`, wired in `modules/all` and part of every build that has the engine) and stored in the site's own database. The module holds the declaration only; the engine owns the checks and the commands. It keeps every saved version through the Document store of stage 7, like a page. A workflow's model step (ADR 0051) names a skill; the run pins the skill's version and hash when it starts and keeps them to the end. The skill can only narrow what its role may do: its tools are a subset of the role's tools, and its limits are at or below the role's. The skill's text is fixed instructions; business data reaches the model only as fenced data blocks, the way ADR 0051 already passes the results of fixed steps. The reply is checked against the skill's output shape, and the result is filed through the command the skill names, which is an `Ask` command, so a person approves it in the inbox. A **prompt pack** is the set of skills an industry pack ships, each with its case file for `evals/` (package I). `karb pack apply` adds the skills that are missing and changes none that exist.

**Tech stack:** Rust (the engine crate, `serde`, and the `jsonschema` crate the kernel already uses, added to the engine), SvelteKit dashboard, Node for the case runner that exists in `evals/`.

**Sources:** `docs/superpowers/specs/2026-12-17-ai-native-business-os-design.md` parts C1 and R; the program `2026-12-20-ai-native-primitives.md`, Revision 1 row 10; #389; ADR 0025 (the engine), ADR 0037 (proposals), ADR 0043 (documents), ADR 0051 (runs with an owner, workflows as data), ADR 0052 (the AI gate); `evals/README.md`.

**Needs first:** package A (#763, `Proposals::submit` and the dry run), package D (#767, workflows as data), package E (#778, the AI gate) and package I (#782, the case set) merged. Package C (#764, generated reads) for the first skill's read of a lead. Package F (the lead follow-up) gives the draft record the first skill files into; if F has not merged, Task 6 waits and Tasks 1 to 5 do not.

## What a skill is

One record. The owner sees the first four fields in Persian; the rest is the shape that code depends on.

| Field | Meaning | Who may change it (default, decision K10-3) |
|---|---|---|
| `name` | `a-z`, `0-9`, `_`; fixed for life | nobody |
| `role` | The engine role the skill runs in | pack only |
| `title`, `purpose` | A short Persian name and one sentence on what it is for | owner |
| `instructions` | The text the model is given as its rules | owner |
| `examples` | Up to three pairs of sample input and good answer, written by hand | owner |
| `tools` | Read tools the model may call. A subset of the role's tools | owner may switch one off; only a pack adds one |
| `inputs` | Named pieces of data the skill needs, each from the run's input or from a fixed step's result | pack only |
| `output` | A JSON Schema the reply must match | pack only |
| `files_as` | The one `Ask` command the result is handed to, and how output keys map to its input | pack only |
| `max_turns` | Model calls one run may make. A run is held to the lower of this and its workflow's number | owner may lower |
| `origin` | The pack, the pack's version and the hash of the shipped skill (its body without `origin`); empty for a skill the owner made | set by `pack apply` |

A skill never names a model, a provider, a price or a permission. The role names the model class and the tools; the owner of the workflow lends the permissions (ADR 0051); the site's AI setting and the wallet are the gate's (ADR 0052).

## Global constraints

- **Narrow only.** The tools a run is offered are the role's tools that the skill also lists. A skill that lists a tool its role does not hold is refused when it is saved and again when a run starts. No skill field can raise a tier or a budget, and a run makes no more model calls than its workflow allows.
- **Instructions are fixed text.** Nothing is filled into `instructions`. Each input is passed as a fenced data block with `<` escaped, after the instructions, and is recorded as untrusted when it holds a value the caller chose (the ADR 0051 rule).
- **Nothing reaches the outside unapproved.** `files_as` must name a command whose autonomy is `Ask` and that offers a dry run (ADR 0037). The engine refuses a skill whose `files_as` is `Auto`, `Never`, or missing. Only `try` (Task 3) files nothing.
- **A person writes a skill, an agent never does.** The write commands are `Never` for an agent (decision K10-5).
- **A run keeps the skill it started with.** `engine_run` records `skill`, `skill_version` and `skill_hash`. A later edit reaches only runs started after it.
- **Every draft is traceable.** The proposal's reason carries the skill's name, version and hash and the model that answered. Names, numbers and hashes only: no instruction text and no reply text in an event, a log or an error.
- **Personal data.** A skill is the owner's wording, not customer data. On save, `instructions` and `examples` are checked with the redactor's patterns and refused if they hold a phone number, an email or a card number, with the field named and no value quoted. What is stored about a person: the user id of whoever saved each version. It follows the Document store's rules: versions are pruned by its retention (newest 20, 90 days, kept ones), all of a skill's versions go when the skill is deleted (`engine.skill.delete`, Task 3), and when a user is erased their id on a skill's versions is treated exactly as it is on a page's versions. The outcome counts (Task 5) hold numbers only.
- **Both deploy targets.** Skills live in the site's SQLite; nothing is fetched at run time. Shipped skills and cases are files in the repository, built into the pack.
- **Iranian providers only on the critical path.** A skill run goes through the AI gate like every model call; the case runner has no default provider.
- **Kernel.** Two small changes, both in decision K10-1: the document commands for history, opening a version and keeping one work for the kind of any versioned record type, under that type's own read and write permissions (today the kinds are a fixed list of two); and a record type may be declared without generated write commands, so that a skill is written only through the engine's commands. `document.revert` stays as it is, for pages and the theme: a skill is reverted by `engine.skill.revert`, because its checks need the role and the command list, which the kernel does not hold. The pull request adds its claim file under `crates/core/line-budget/` with the measured lines and needs the `core-change` label. Everything else is in `crates/engine`, `crates/server`, `packs/`, `evals/` and the dashboard.
- **Numbers.** One ADR, numbered by its issue as `docs/adr/README.md` says (not added to the README's table; the release pull request does that). The engine's own schema gains its next step; no kernel migration.
- Dashboard copy is Persian with Jalali dates, built from the dashboard kit's existing components.

## Review focus

1. A skill is edited while a run of it waits for approval: the run finishes with the version it started with, and the draft names that version.
2. A pack is applied again after it shipped a newer text: no existing skill changes, whether the owner edited it or not, and the dry run reports "kept, a newer shipped version exists".
3. A role loses a tool after a skill listing it was saved: the next run is refused before any model call, with the tool named, and no money is held.
4. A reply that does not match `output`: one more call with the names of the failing keys, then the run ends `failed` with the reason `output_invalid`; nothing is filed.
5. Reverting a skill to an old version (`engine.skill.revert`) runs today's checks: an old version listing a tool the role no longer holds is refused.

---

### Task 1: The skill record and its checks

**Files:**
- Create: `crates/modules/skills` (the record type only), `crates/engine/src/skill.rs` (`SkillDef`, validation against a role), `crates/engine/tests/skill.rs`
- Modify: `crates/engine/src/lib.rs`, `crates/engine/Cargo.toml` (`jsonschema`), `crates/modules/all`
- Kernel (decision K10-1): `crates/core/src/document.rs` and `document/commands.rs` (history, open and keep for the kind of any versioned record type, with that type's permissions), `crates/core/src/entity/` (a record type declared without generated write commands); one claim file under `crates/core/line-budget/`

**Interfaces:**
- Record type `skill`, `VERSIONED = true`, permissions `skill:read` and `skill:write`. No field is marked `x-agent`: an agent does not read skills through generated reads.
- `pub struct SkillDef { name, role, title, purpose, instructions, examples, tools, inputs, output, files_as, max_turns, origin }` with `#[serde(deny_unknown_fields)]`.
- `pub fn check(skill: &SkillDef, config: &EngineConfig, commands: &Commands) -> Result<(), SkillError>`: the role exists; tools within the role's; `output` is a valid schema; `files_as` names an `Ask` command with a dry run; `max_turns` is at least 1; size limits (instructions at most 8 KiB, three examples, 16 inputs); the personal-data check. `SkillError` names a field and a fixed word, never a value.
- Limits are constants in `skill.rs`.

- [ ] **Step 1: Write the failing tests:** `a_skill_cannot_list_a_tool_its_role_lacks`; `a_skill_cannot_file_into_an_auto_or_never_command`; `a_phone_number_in_an_example_is_refused_and_not_quoted`; `each_save_is_one_version`; `an_unknown_field_is_refused`.
- [ ] **Step 2: Run** `cargo test -p karb-engine --test skill`. Expected: FAIL.
- [ ] **Step 3: Implement.** The kernel part first, with its own test in `crates/core/tests/document_commands.rs` (a second versioned record type gets history, open and keep under its own permissions, and has no generated write command).
- [ ] **Step 4: Run** the tests above, `cargo test -p karb-core --test document_commands`, `cargo test -p karb-server --test kernel_invariants --test h0_safety`. Expected: PASS.
- [ ] **Step 5: Commit** `feat(engine): a skill is a versioned record that can only narrow its role (#628)`.

### Task 2: A run uses a skill

**Files:**
- Modify: `crates/engine/src/workflow.rs` (a model step names `skill` or `prompt`, exactly one), `crates/engine/src/runner.rs` and `runner/replay.rs` (build the request from the pinned skill; validate the reply; file the result), `crates/engine/src/run.rs` and `schema.rs` (`skill`, `skill_version`, `skill_hash` on `engine_run`), `crates/engine/src/config.rs` (the role's `skills` list becomes the list of skills the role may run)
- Test: `crates/engine/tests/skill_run.rs`

**Interfaces:**
- `StepDef::Model { prompt: Option<String>, skill: Option<String> }`: exactly one is set. A `prompt` step behaves as in ADR 0051.
- At `engine.run.start`: read the skill's head, run `check`, refuse if the skill's role is not the workflow's role or that role's `skills` list does not hold it, and pin name, version and hash on the run. The run's turn limit is the lower of the workflow's and the skill's.
- Request: the role's system line, the skill's instructions, its examples, then each input as a fenced data block. Tools offered: role ∩ skill.
- Reply: parsed and validated against `output`. On failure, one more model step that names the failing keys; then `failed` with `output_invalid`.
- Filing: `Proposals::submit(ctx, files_as.command, mapped_input, why)` where `why` carries `skill`, `skill_version`, `skill_hash` and the model. `Submitted::Proposed` parks the run on the proposal as an engine approval does today.

- [ ] **Step 1: Write the failing tests** with a fake provider: `a_run_pins_the_skill_version_it_started_with` (Review focus 1); `the_model_is_offered_only_tools_in_both_lists`; `a_role_that_lost_a_tool_refuses_the_run_before_any_call` (Review focus 3: no wallet hold, no `ai_invocation` row); `a_reply_outside_the_shape_gets_one_retry_then_fails` (Review focus 4); `the_result_is_a_proposal_that_names_skill_version_and_model`; `input_text_cannot_close_its_block`; `a_site_with_ai_off_runs_no_skill`.
- [ ] **Step 2: Run** `cargo test -p karb-engine --test skill_run`. Expected: FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run** `cargo test -p karb-engine`. Expected: PASS.
- [ ] **Step 5: Commit** `feat(engine): a workflow's model step runs a skill, pinned for the run (#628)`.

### Task 3: Commands

**Files:**
- Modify: `crates/engine/src/commands.rs`, `crates/server/tests/kernel_invariants.rs` (fixtures, `READS`), `crates/server/tests/h0_safety.rs`, `docs/architecture/SYSTEM_MAP.md` (regenerated)
- Test: `crates/engine/tests/commands.rs`

**Interfaces:**
- `engine.skill.list {}` returns name, title, purpose, version, whether the owner changed it from the shipped text, and whether a newer shipped version exists. Read; `skill:read`.
- `engine.skill.get {name, version?}`. Read; `skill:read`.
- `engine.skill.save {name, base, title?, purpose?, instructions?, examples?, tools_off?, max_turns?}` returns `{version}`. `Never` for an agent; `skill:write`. It accepts only the fields decision K10-3 opens to the owner, and writes through the record's update path with `base`, so two people saving at once get `entity.conflict`.
- `engine.skill.reset {name, base}`: a new version whose body is the skill as its pack ships it now, read from the pack built into the binary; `origin` is set to that pack version and hash. `Never`; `skill:write`.
- `engine.skill.revert {name, version, base}`: runs `check` on the old version, then writes it as a new version through the record's update path. `Never`; `skill:write`.
- `engine.skill.delete {name, base}`: deletes the skill, its versions and its outcome counts. A workflow that names it then starts nothing and answers `skipped`. `Never`; `skill:write`. The skill returns only if the operator applies the pack again, and the dry run shows that line as `add`.
- `engine.skill.try {name, draft?, sample}` (decision K10-6): runs the skill once on one of its shipped sample inputs, with the unsaved `draft` wording if given, and returns the answer to the person. It files nothing, calls no write tool, and makes at most the skill's `max_turns` calls in the skill's role, with that role's routing and day budget. Each call goes through the AI gate under the turn name `skill-try:<new id>` and is charged to the wallet like a chat turn. `Never`; `skill:write`.
- History, opening an old version and keep are the document commands of ADR 0043, on kind `skill`.
- The record type has no generated write commands (the K10-1 kernel change); creation by a person is decision K10-4.

- [ ] **Step 1: Write the failing tests:** `save_changes_only_the_owners_fields`; `save_cannot_add_a_tool`; `reset_returns_the_shipped_text_as_a_new_version`; `revert_runs_todays_checks` (Review focus 5); `delete_removes_versions_and_counts`; `try_files_nothing_and_holds_then_captures_once`; `an_agent_is_refused_every_skill_write`; `events_carry_no_instruction_text`.
- [ ] **Step 2 to 4:** run, implement, run `cargo test -p karb-engine --test commands` and the two server tests. Expected: PASS.
- [ ] **Step 5: Commit** `feat(engine): list, read, save, reset and try a skill (#628)`.

### Task 4: Prompt packs: skills shipped with an industry pack

**Files:**
- Create: a new folder `packs/shared/skills/<name>.toml` and `packs/<pack>/skills/<name>.toml` (a pack's own file wins over the shared one), with `<name>.cases.json` beside each in the form `evals/README.md` describes, and `<name>.samples.json` (hand-written sample inputs for `try`)
- Modify: `crates/server/src/pack.rs` (a `skills` list in `pack.json`; apply and dry run), `evals/run.mjs` (a `--skill <file>` option: the skill's instructions and examples become the system message of its own cases), the packs' `pack.json`
- Test: `crates/server/tests/pack_skills.rs`; `evals/test/skill.test.mjs`; one CI step

**Interfaces:**
- `pack.json`: `"skills": ["reply_to_lead", ...]`.
- `karb pack apply`: adds a skill that is missing and changes none that exists (decision K10-7). `--dry-run` prints one line per skill: `add`, `same`, `keep (a newer shipped version exists)`. Whether the owner changed a skill is read by comparing the hash of its body without `origin` to the hash in `origin`.
- A site with no engine folder still gets the records; they are used once a workflow is on.
- CI (not a required check at first): every shipped skill loads, passes `check` against the role its pack's workflows name, has at least five cases, and `node evals/run.mjs --fake --skill <file>` passes. The case runner makes no tool calls, so each shipped skill also has one Rust test with a fake provider (`crates/engine/tests/shipped_skills.rs`) that states the tool calls it expects and the actions it forbids: the model is offered no write tool, a reply that asks for a tool outside the list is refused, and the only write is the one proposal (the spec's part R). A pull request that changes a shipped skill states, in its description, the score of the changed skill against one named model before and after.

- [ ] **Step 1: Write the failing tests:** `apply_adds_missing_skills_once`; `apply_changes_no_existing_skill_and_reports_a_newer_one` (Review focus 2); `dry_run_writes_nothing`; `a_shipped_skill_without_cases_fails_the_check`.
- [ ] **Step 2 to 4:** run, implement, run `cargo test -p karb-server --test pack_skills` and `node --test evals/test/*.test.mjs`. Expected: PASS.
- [ ] **Step 5: Commit** `feat(packs): an industry pack ships its skills with cases, and apply changes no skill that exists (#389)`.

### Task 5: The dashboard screen and the outcome counts

**Files:**
- Create: `web/dashboard/src/routes/skills/+page.svelte`, `web/dashboard/src/routes/skills/[name]/+page.svelte`, `web/dashboard/src/lib/api/skills.ts`, their tests
- Modify: `crates/engine/src/schema.rs` and a small `crates/engine/src/skill/outcome.rs` (counts per skill version), the proposal decision path in the engine's adapter (add one count when a skill's proposal is decided)

**Interfaces:**
- List «مهارت‌ها»: title, purpose, «تغییر داده‌اید» or «نسخهٔ اصلی», «نسخهٔ تازه‌تری آماده است» with a button that takes it (it calls `engine.skill.reset`), and the share of this version's drafts that were approved as written, approved after an edit, or rejected.
- Detail: the purpose and instructions in an editor; examples; tools as switches that can only be turned off; the shape fields shown read-only under «جزئیات فنی»; «امتحان کن» on a shipped sample, with the cost shown before and after; «ذخیره»; «بازگشت به نسخهٔ اصلی»; the history panel of ADR 0043 (`DocHistory`) with keep, and revert through `engine.skill.revert`; «حذف مهارت» with a confirmation.
- `engine_skill_outcome (skill, version, approved, edited, rejected)`: numbers only. "Edited" means the approved input's hash differs from the proposed one.

- [ ] **Step 1: Write the failing tests:** the list shows the three shares; a tool switch cannot be turned on if the pack did not list it; «امتحان کن» shows the answer and files nothing; a save conflict shows «این مهارت در این فاصله تغییر کرده است؛ صفحه را دوباره باز کنید.»; reset asks for confirmation.
- [ ] **Step 2 to 4:** run, implement, `pnpm -C web/dashboard check` and `pnpm -C web/dashboard test`. Expected: PASS.
- [ ] **Step 5: Commit** `feat(dashboard): the skills screen: read, change, try, take back (#628)`.

### Task 6: The first skill, end to end, and the record

**Files:**
- Create: `packs/shared/skills/reply_to_lead.toml` with its cases and samples; the workflow file that names it; `crates/server/tests/skill_reply_to_lead.rs`; the ADR
- Modify: the lead's screen in the dashboard (a button «پیش‌نویس پاسخ»), `KERNEL.md` (Document: a third consumer), `docs/PRIMITIVES.md`, the program file (the measured kernel lines in the ledger)

**Shape.** The owner opens a lead and presses «پیش‌نویس پاسخ». That calls `engine.run.start` on the workflow `reply_to_lead`. A fixed step reads the lead through its generated read (message, page, status; no name, no phone). The model step runs the skill. The result is filed as a draft the owner approves in the inbox. Approving saves the draft; the owner sends it by hand (the spec's builder's call: drafts are not sent).

The second consumer, in the same pull request or the next: package F's follow-up moves from its `prompt` file to a skill, `follow_up_lead`.

- [ ] **Step 1: Write the failing end-to-end test** with a fake provider: the draft appears in the inbox naming the skill and its version; the model's request holds no name and no phone; an edit to the skill changes the next draft and not the waiting one; the run survives a restart.
- [ ] **Step 2 to 3:** run, implement.
- [ ] **Step 4:** write the ADR (form of `docs/adr/0042-jobs-once-lanes-progress.md`): the decisions below as answered, what is stored about a person and how it is erased. Measure the kernel lines and write the claim file.
- [ ] **Step 5: Run** `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, the tests of the crates touched, `cargo test -p karb-server --no-default-features --features leads`, `pnpm -C web/dashboard build`. State in the pull request exactly which ran.
- [ ] **Step 6: Commit** `feat(leads): "draft a reply" on a lead, written by a skill and approved in the inbox (#628)`.

**Done when (the spec's C1 test):** on karbaft.ir, one skill, reply to a new lead, is run by hand and its draft waits for approval. Switching it on there is the founder's step: it needs the engine folder, AI configured and a funded wallet.

## Not here

- A skill that a model writes or improves (the write commands are `Never`).
- Skills for content (blog post, product description, Bale post, caption) and the `content_writer` role: #389's other items, built in the content lane on this foundation.
- Running the case set on a customer's site, or as a required CI check.
- Memory and goals (plan H11), standing grants (plan K), the sandbox (C4), senses (plan H9).
- A skill in several languages: one text per skill; a site in another language gets its pack's own file.
- Moving the chat assistant's instructions into a skill: that follows package G.

## Decisions for the founder

The first option of each row is the default this plan is written for.

| # | Question | Options | Default |
|---|---|---|---|
| K10-1 | Where a skill and its versions are stored | **(a)** a record type with versions in the Document store of stage 7; the kernel lets any versioned record type use history, open and keep, and lets a record type have no generated write commands (two small kernel changes with the `core-change` label; the Document primitive gets its third consumer). (b) two tables of the engine's own, with its own history screen; no kernel change | (a) |
| K10-2 | Files or records | **(a)** a pack ships skills as files; `pack apply` copies them into the site's database, and from then on the dashboard owns them. (b) skills stay files in the site's engine folder, changed only by the operator | (a) |
| K10-3 | What the owner may change | **(a)** the wording (title, purpose, instructions, examples), switching a tool off, and lowering the turn limit; the shape (inputs, output, where the result is filed) changes only with a pack. (b) wording only. (c) everything, with the same checks | (a) |
| K10-4 | May the owner make a new skill | **(a)** not in this stage: the owner changes shipped skills; a new one comes with a pack. (b) the owner may copy a skill under a new name | (a) |
| K10-5 | May the assistant propose a change to a skill | **(a)** no: only a signed-in person writes a skill (`Never` for an agent). (b) yes, as a proposal the owner approves (`Ask`) | (a) |
| K10-6 | Trying a skill before saving | **(a)** «امتحان کن» runs it once on a shipped sample and is charged to the wallet like a chat turn. (b) no try; the owner sees the effect on the next real draft. (c) free tries, a few per day, paid by Karbaft | (a) |
| K10-7 | When a pack ships a newer text for a skill | **(a)** `pack apply` changes no skill that exists, as the rule "apply adds only what is missing" says; the screen says a newer shipped version exists and the owner takes it with one button. (b) a skill the owner never changed is updated by `pack apply` (a stated exception to that rule). (c) always update and keep the owner's text as an old version | (a) |
| K10-8 | The first skill and the second | **(a)** `reply_to_lead`, run by hand from the lead's screen; then the lead follow-up of package F moves onto a skill. (b) the follow-up first, no button on the lead | (a) |
| K10-9 | Who chooses the model | **(a)** the role, as today; a skill never names a model or a model class. (b) a skill may name one of the classes its role allows (`writer`, `cheap`) | (a) |
| K10-10 | Workflow `prompt` files (ADR 0051) once skills exist | **(a)** both stay: a `prompt` file is the operator's form, a skill is the owner's; the shipped workflows move to skills. (b) `prompt` files are removed and every model step names a skill | (a) |
| K10-11 | How a change to a shipped skill is judged | **(a)** its case file must pass with the offline stand-in in CI, and the pull request states the score against one named model before and after; a person reads the replies. (b) a fixed minimum score against a real model as a required check | (a) |
| K10-12 | What the owner sees about how well a skill works | **(a)** three shares per version: approved as written, approved after an edit, rejected. (b) nothing in this stage | (a) |
