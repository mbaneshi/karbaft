# Stage 10: skills as data and prompt packs. Plan

> **For agentic workers:** this plan is not built until the founder has answered the table "Decisions for the founder" at the end. Then: REQUIRED SUB-SKILL: use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans, task by task. Steps use checkbox (`- [ ]`) syntax.

**Date:** 2026-12-22 · **Package:** H10 of `2026-12-22-ai-lane-parallel-packages.md` · **Issues:** #628 (program), #389 (prompt packs with evaluation) · **Box:** 1 (engine) for the code, 3 (customer space) for the data.

**Goal:** How the business's assistant does one job (write a follow-up to a lead, describe a product) becomes a record the owner can read, change and take back. Each industry pack ships its skills with Persian test cases. Every draft can be traced to the skill, the version of it and the model that wrote it.

**For a business owner:** a screen «مهارت‌ها» lists what the assistant knows how to do, in plain Persian. The owner opens one, changes its wording (for example "be more formal, never quote a price"), tries it on a sample, saves it, and can go back to any earlier version or to the shipped one. A dental clinic starts with skills written for a dental clinic.

**Architecture:** A **skill** is a row in the engine's own tables in the site's database: `engine_skill` holds the current one, `engine_skill_version` every saved version, and `engine_skill_body` each body once, under its hash. Only the engine's commands write them, and no kernel file changes (decision K10-1). A workflow's model step (ADR 0051) names a skill. When the run starts it pins the skill's body by hash, in the same transaction, the way a run pins its config, and keeps it to the end. The skill can only narrow what its role may do: its tools are read tools among the role's tools, and its limits are at or below the role's. The skill's text is fixed instructions; business data reaches the model only as fenced data blocks, the way ADR 0051 already passes the results of fixed steps. The reply is checked against the skill's output shape, and the result is filed through the command the skill names, which is an `Ask` command the role holds, so a person approves it in the inbox. A **prompt pack** is the set of skills an industry pack ships, each with its case file for `evals/` (package I). `karb pack apply` copies the shipped text into the site's database, adds the skills that are missing and changes none that exist.

**Tech stack:** Rust (the engine crate, `serde`, and the `jsonschema` crate the kernel already uses, added to the engine), SvelteKit dashboard, Node for the case runner that exists in `evals/`.

**Sources:** `docs/superpowers/specs/2026-12-17-ai-native-business-os-design.md` parts C1 and R; the program `2026-12-20-ai-native-primitives.md`, Revision 1 row 10; #389; ADR 0025 (the engine), ADR 0037 (proposals), ADR 0050 (read projection), ADR 0051 (runs with an owner, workflows as data), ADR 0052 (the AI gate); `evals/README.md`.

**Needs first:** package A (#763, the dry run), package D (#767, workflows as data), package E (#778, the AI gate) and package I (#782, the case set) merged. Package C (#764, generated reads) for the first skill's read of a lead. Package F (the lead follow-up) gives the workflow the first skill runs in and the draft command it files through; if F has not merged, Task 6 waits and Tasks 1 to 5 do not.

## What a skill is

One record. The owner sees the first four fields in Persian; the rest is the shape that code depends on.

| Field | Meaning | Who may change it (default, decision K10-3) |
|---|---|---|
| `name` | `a-z`, `0-9`, `_`; fixed for life | nobody |
| `role` | The engine role the skill runs in | pack only |
| `title`, `purpose` | A short Persian name and one sentence on what it is for | owner |
| `instructions` | The text the model is given as its rules | owner |
| `examples` | Up to three pairs of sample input and good answer, written by hand | owner |
| `tools` | Read tools the model may call. A subset of the role's tools, each on the engine's list of read tools | owner may switch one off; only a pack adds one |
| `inputs` | Named pieces of data the skill needs, each from the run's input or from a fixed step's result | pack only |
| `output` | A JSON Schema the reply must match | pack only |
| `files_as` | The one `Ask` command the result is handed to, and how output keys map to its input. The role must hold this command | pack only |
| `max_turns` | Model calls one run may make. A run is held to the lower of this and its workflow's number | owner may lower |
| `origin` | The pack, the pack's version and the hash of the shipped skill (its body without `origin`); empty for a skill the owner made | set by `pack apply` |

A skill never names a model, a provider, a price or a permission. The role names the model class and the tools; the owner of the workflow lends the permissions (ADR 0051); the site's AI setting and the wallet are the gate's (ADR 0052).

A skill's hash is the hash of its body without `origin`. A run, a version and the shipped copy all name a body by that hash.

## Global constraints

- **Narrow only.** The tools a run's model is offered are the role's tools that the skill also lists. A skill that lists a tool its role does not hold is refused when it is saved and again when a run starts. No skill field can raise a tier or a budget, and a run makes no more model calls than its workflow allows.
- **A skill's tools only read.** Each tool a skill lists must be `Auto` in the kernel and on the engine's reviewed list of read tools, a constant in `skill.rs`: the generated reads `<type>.read` and `<type>.find` (ADR 0050) and the hand-written reads named there. `Auto` alone is not the test, because some `Auto` commands write. A server test proves each listed command writes nothing, as `READS` does in `kernel_invariants.rs`. The command in `files_as` is never offered to the model.
- **The role holds the filing command.** A run's agent holds only the permissions of its role's tools (ADR 0051), and the engine's gate refuses a tool outside the role's list or without a tier. So `check` refuses a skill whose `files_as` command is not in the role's `tools`, has no tier in `policy.toml`, or does not come out of the gate as "needs approval".
- **Instructions are fixed text.** Nothing is filled into `instructions`. Each input is passed as a fenced data block with `<` escaped, after the instructions, and is recorded as untrusted when it holds a value the caller chose (the ADR 0051 rule).
- **Nothing reaches the outside unapproved.** `files_as` must name a command whose autonomy is `Ask`. The engine refuses a skill whose `files_as` is `Auto`, `Never`, or missing. Before a result is filed the engine asks the command for its dry run (ADR 0037) with that input; a command that gives no preview files nothing and the run ends `failed` with `no_preview`. Only `try` (Task 3) files nothing.
- **A person writes a skill, an agent never does.** Every skill command is `Never`, the writes (save, reset, revert, delete, install) and the reads alike, so an agent can neither run one nor propose one (decision K10-5). Their permission is `engine:skills`, one of the engine's own grants: the engine never lends an `engine:` grant to a role's agent, whatever the role's tool list says. For the chat assistant's agent the bar is `Never`.
- **A run keeps the skill it started with.** `engine_run` records `skill`, `skill_version` and `skill_hash`, and the body under that hash is written to `engine_skill_body` in the transaction that creates the run, first write wins, as `engine_config_version` is. The run reads its skill by the hash, never by the version number. A later edit reaches only runs started after it. Pruning a version or deleting the skill removes a body only when no version and no run that has not ended names its hash, so a run that waits in the inbox finishes with the text it started with.
- **Every draft is traceable.** A proposal carries an origin, a key, a summary and a provenance, and none of them is a place for a skill, a version or a model. They are recorded where the engine already keeps a run's facts: skill name, version and hash on `engine_run`; the model that answered on the model step (`gen_ai.response.model` in `engine_step.attrs`) and in the `ai_invocation` row of that step (`engine:<run>:<step>`). The proposal's key is `<run>:<step>`, so `engine.skill.trace` (Task 3) finds all of it from a proposal's id. The summary is one short Persian line with the skill's title and version number. Names, numbers and hashes only: no instruction text and no reply text in an event, a log or an error.
- **Personal data.** A skill is the owner's wording, not customer data. On save, `instructions` and `examples` are checked with the redactor's patterns and refused if they hold a phone number, an email or a card number, with the field named and no value quoted. What is stored about a person: the user id of whoever saved each version, and no name. The name shown in the history is read from the user's row when the list is opened, and no name is shown once that user is gone, which is the rule the Document store follows for a page's versions. Versions are pruned by the engine with the Document store's numbers (the newest 20, anything younger than 90 days, and the kept ones stay). All of a skill's versions go when the skill is deleted (`engine.skill.delete`, Task 3). The outcome counts (Task 5) and the daily count of tries hold numbers only.
- **Both deploy targets.** Skills live in the site's SQLite; nothing is fetched at run time. Shipped skills, cases and samples are files in the pack's folder. `karb pack apply` reads them where it reads the pack: from the binary for the built-in `professional` pack, from the pack's directory for a pack applied by path, which is how every industry pack is applied. What a pack ships is then kept in the site's database (`engine_skill_shipped`), and nothing after the apply reads the pack's files again.
- **Iranian providers only on the critical path.** A skill run goes through the AI gate like every model call; the case runner has no default provider.
- **Kernel.** No kernel change under the default of decision K10-1. Everything is in `crates/engine`, `crates/server`, `packs/`, `evals/` and the dashboard. The other option of K10-1 lists the three kernel changes it would need.
- **Numbers.** One ADR, numbered by its issue as `docs/adr/README.md` says (not added to the README's table; the release pull request does that). The engine's own schema gains its next step; no kernel migration.
- Dashboard copy is Persian with Jalali dates, built from the dashboard kit's existing components.

## Review focus

1. A skill is edited while a run of it waits for approval: the run finishes with the body it pinned, and the draft's trace names that version and hash.
2. A skill is deleted, or its version pruned, while a run of it waits for approval: the pinned body is still there, and the run finishes.
3. A pack is applied again after it shipped a newer text: no existing skill changes, whether the owner edited it or not; the shipped copy on the site is updated, and the dry run reports "keep, a newer shipped text".
4. A pack is applied again after the owner deleted one of its skills: the skill is not brought back.
5. A role loses a tool after a skill listing it was saved: the next run is refused before any model call, with the tool named, and no money is held.
6. A reply that does not match `output`: one more call with the names of the failing keys, then the run ends `failed` with the reason `output_invalid`; nothing is filed.
7. Reverting a skill to an old version (`engine.skill.revert`) runs today's checks: an old version listing a tool the role no longer holds is refused.
8. A try is stopped by the same day and month caps as a run, and by its own daily count.

---

### Task 1: The skill record and its checks

**Files:**
- Create: `crates/engine/src/skill.rs` (`SkillDef`, validation against a role, the list of read tools), `crates/engine/src/skill/store.rs` (every query on the skill tables, in one file), `crates/engine/tests/skill.rs`
- Modify: `crates/engine/src/lib.rs`, `crates/engine/Cargo.toml` (`jsonschema`), `crates/engine/src/schema.rs` (the next step: `engine_skill`, `engine_skill_version`, `engine_skill_body`, `engine_skill_shipped`)

**Interfaces:**
- `engine_skill (name PRIMARY KEY, version, hash, updated_at)`; `engine_skill_version (name, version, hash, author, cause, at, kept, label)`; `engine_skill_body (hash PRIMARY KEY, body)`; `engine_skill_shipped (pack, name, pack_version, hash, body, samples, applied_at)`.
- `pub struct SkillDef { name, role, title, purpose, instructions, examples, tools, inputs, output, files_as, max_turns, origin }` with `#[serde(deny_unknown_fields)]`.
- `pub fn check_shape(skill: &SkillDef) -> Result<(), SkillError>`: what needs no role. The name; `output` is a valid schema; `max_turns` is at least 1; size limits (instructions at most 8 KiB, three examples, 16 inputs); the personal-data check.
- `pub fn check(skill: &SkillDef, config: &EngineConfig, commands: &Commands) -> Result<(), SkillError>`: `check_shape`, and then: the role exists; each tool is in the role's tools and on the list of read tools; `files_as` names an `Ask` command that is in the role's tools, has a tier, and comes out of the gate as "needs approval". `SkillError` names a field and a fixed word, never a value.
- The store writes a version with `base`: a save whose `base` is not the head's version is a conflict. Every write carries its cause.
- Limits and the retention numbers are constants in `skill.rs`.

- [ ] **Step 1: Write the failing tests:** `a_skill_cannot_list_a_tool_its_role_lacks`; `a_skill_cannot_list_a_tool_that_writes`; `a_skill_cannot_file_into_an_auto_or_never_command`; `a_skill_cannot_file_into_a_command_its_role_lacks`; `a_phone_number_in_an_example_is_refused_and_not_quoted`; `each_save_is_one_version`; `a_stale_base_is_a_conflict`; `pruning_keeps_a_body_a_waiting_run_names`; `an_unknown_field_is_refused`.
- [ ] **Step 2: Run** `cargo test -p karb-engine --test skill`. Expected: FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run** the tests above and `cargo test -p karb-engine --test schema`. Expected: PASS.
- [ ] **Step 5: Commit** `feat(engine): a skill is a versioned record that can only narrow its role (#628)`.

### Task 2: A run uses a skill

**Files:**
- Modify: `crates/engine/src/workflow.rs` (a model step names `skill` or `prompt`, exactly one), `crates/engine/src/runner.rs` and `runner/replay.rs` (build the request from the pinned skill; validate the reply; file the result), `crates/engine/src/run.rs` and `schema.rs` (`skill`, `skill_version`, `skill_hash` on `engine_run`; the body pinned in the run's own transaction), `crates/engine/src/config.rs` (the role's `skills` list becomes the list of skills the role may run)
- Test: `crates/engine/tests/skill_run.rs`

**Interfaces:**
- `StepDef::Model { prompt: Option<String>, skill: Option<String> }`: exactly one is set. A `prompt` step behaves as in ADR 0051.
- At `engine.run.start`: read the skill's head, run `check`, refuse if the skill's role is not the workflow's role or that role's `skills` list does not hold it, then write name, version and hash on the run and the body under its hash, in the transaction that creates the run. A workflow whose skill is not on the site starts nothing and answers `skipped`. The run's turn limit is the lower of the workflow's and the skill's.
- At every claim the runner loads the body by `skill_hash`. A run whose body is not found ends `failed`, as a run whose pinned config is not found does.
- Request: the role's system line, the skill's instructions, its examples, then each input as a fenced data block. Tools offered: role ∩ skill.
- Reply: parsed and validated against `output`. On failure, one more model step that names the failing keys; then `failed` with `output_invalid`.
- Filing: the reply, mapped by `files_as`, becomes a tool step of the journal that calls `files_as.command`, on the path a model's `Ask` call takes today: the kill switch, the gate, the effect key, and the engine's approval adapter, which files the proposal under origin `engine` with the key `<run>:<step>` and parks the run on it. Before it files, the engine asks `Commands::dry_run` with the mapped input; no preview ends the run `failed` with `no_preview`. The summary is the skill's title and version number. Skill, version, hash and model are not put on the proposal; they are on the run and its model step (see "Every draft is traceable").

- [ ] **Step 1: Write the failing tests** with a fake provider: `a_run_pins_the_skill_body_it_started_with` (Review focus 1); `a_waiting_run_outlives_a_deleted_skill_and_a_pruned_version` (Review focus 2); `the_model_is_offered_only_tools_in_both_lists`; `the_filing_command_is_never_offered_to_the_model`; `a_role_that_lost_a_tool_refuses_the_run_before_any_call` (Review focus 5: no wallet hold, no `ai_invocation` row); `a_reply_outside_the_shape_gets_one_retry_then_fails` (Review focus 6); `the_result_is_a_proposal_whose_run_names_skill_version_and_model`; `a_command_with_no_preview_files_nothing`; `input_text_cannot_close_its_block`; `a_site_with_ai_off_runs_no_skill`.
- [ ] **Step 2: Run** `cargo test -p karb-engine --test skill_run`. Expected: FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run** `cargo test -p karb-engine`. Expected: PASS.
- [ ] **Step 5: Commit** `feat(engine): a workflow's model step runs a skill, pinned for the run (#628)`.

### Task 3: Commands

**Files:**
- Modify: `crates/engine/src/commands.rs`, `crates/engine/src/budget.rs` (a spend with no run row), `crates/engine/src/schema.rs` (`engine_skill_try (day, count)`), `crates/server/tests/kernel_invariants.rs` (fixtures, `READS`), `crates/server/tests/h0_safety.rs`, `docs/architecture/SYSTEM_MAP.md` (regenerated)
- Test: `crates/engine/tests/commands.rs`

**Interfaces:** every command below needs `engine:skills` and is `Never` for an agent, the reads included, as the engine's other commands are. A person calls them from the dashboard.

- `engine.skill.list {}` returns name, title, purpose, version, whether the owner changed it from the shipped text, whether a newer shipped text is on the site, and the shipped skills the owner deleted. Read.
- `engine.skill.get {name, version?}`. Read.
- `engine.skill.history {name, before?, limit?}` returns version, hash, author, time and whether it is kept, newest first. Read. `engine.skill.keep {name, version, label?}` and `engine.skill.unkeep {name, version}` mark a version so pruning leaves it.
- `engine.skill.trace {proposal}` returns the skill's name, version and hash and the model that answered, for a proposal a skill's run filed; nothing for any other proposal. Read.
- `engine.skill.save {name, base, title?, purpose?, instructions?, examples?, tools_off?, max_turns?}` returns `{version}`. It accepts only the fields decision K10-3 opens to the owner, runs `check` when the site has an engine config and `check_shape` when it has none, and writes with `base`, so two people saving at once get `entity.conflict`.
- `engine.skill.reset {name, base}`: a new version whose body is the shipped copy the site holds in `engine_skill_shipped`; `origin` is set to that pack version and hash. With `base` 0 on a shipped skill the owner deleted, it brings the skill back. The shipped copy is whatever the last `karb pack apply` recorded, for a built-in pack and for a pack applied by path alike.
- `engine.skill.revert {name, version, base}`: runs `check` on the old version, then writes it as a new version. This is the only way to revert a skill, and it is `Never` like the other writes: an agent cannot propose it.
- `engine.skill.delete {name, base}`: deletes the skill, its versions and its outcome counts, and each body that no run still waiting names. A workflow that names it then starts nothing and answers `skipped`. The shipped copy stays, so the pack is known to have shipped it: `karb pack apply` does not bring it back (Task 4), and the owner brings it back with `engine.skill.reset`.
- `engine.skill.install {pack, pack_version, skill, samples}`: what `karb pack apply` calls (Task 4). It records the shipped copy and creates the skill only when it is missing and was never installed from that pack.
- `engine.skill.try {name, draft?, sample}` (decision K10-6): runs the skill once on one of its shipped samples, with the unsaved `draft` wording if given, and returns the answer to the person. It files nothing and calls no write tool; reads run as the role's agent for the person who pressed the button, so a try reads nothing that person may not. A try is not a run, so it is bounded by name:
  - it needs a loaded engine config, and answers `skipped: "off"` without one;
  - at most the lower of the skill's `max_turns` and 3 model calls, and no more money than the role's `per_run_usd`;
  - the kill switches are checked before each call, and so is the budget guard for the role's day, the site's day and the site's month;
  - each call's cost is written to `engine_spend` under `try:<id>` with the skill's role, so those three caps count tries and runs together;
  - at most 20 tries a day per site (a constant; the count is one number per day in `engine_skill_try`);
  - each call goes through the AI gate under the turn name `skill-try:<id>`, so the site's AI setting applies, the wallet is held and charged like a chat turn, and one `ai_invocation` row is written.
- Creation by a person is decision K10-4.

- [ ] **Step 1: Write the failing tests:** `save_changes_only_the_owners_fields`; `save_cannot_add_a_tool`; `reset_returns_the_shipped_copy_as_a_new_version`; `reset_brings_back_a_deleted_shipped_skill`; `revert_runs_todays_checks` (Review focus 7); `delete_removes_versions_and_counts_and_keeps_the_shipped_copy`; `try_files_nothing_and_holds_then_captures_once`; `try_stops_at_the_day_cap_and_at_its_daily_count` (Review focus 8); `trace_names_skill_version_and_model`; `an_agent_is_refused_every_skill_write`; `a_roles_agent_never_holds_the_skills_grant`; `events_carry_no_instruction_text`.
- [ ] **Step 2 to 4:** run, implement, run `cargo test -p karb-engine --test commands` and the two server tests. Expected: PASS.
- [ ] **Step 5: Commit** `feat(engine): list, read, save, reset, revert and try a skill (#628)`.

### Task 4: Prompt packs: skills shipped with an industry pack

**Files:**
- Create: a new folder `packs/shared/skills/<name>.toml` and `packs/<pack>/skills/<name>.toml` (a pack's own file wins over the shared one), with `<name>.cases.json` beside each in the form `evals/README.md` describes, and `<name>.samples.json` (hand-written sample inputs for `try`)
- Modify: `crates/server/src/pack.rs` (a `skills` list in `pack.json`; where a skill's file is read from; apply and dry run; the seeder's grant), `evals/run.mjs` (a `--skill <file>` option: the skill's instructions and examples become the system message of its own cases), the packs' `pack.json`
- Test: `crates/server/tests/pack_skills.rs`; `evals/test/skill.test.mjs`; one CI step

**Interfaces:**
- `pack.json`: `"skills": ["follow_up_lead", ...]`.
- Where the files come from. A pack applied by path: `skills/<name>.toml` in the pack's directory, then `shared/skills/<name>.toml` beside that directory. The built-in `professional` pack: the same files built into the binary beside its `pack.json`. A listed skill found in neither place stops the apply before anything is written.
- `karb pack apply` calls `engine.skill.install` for each listed skill, as the seeding actor with the `engine:skills` grant added. For each skill it records the shipped copy (body, samples, pack version, hash) in `engine_skill_shipped`, replacing an older copy from the same pack, and then:
  - no skill of that name and no earlier copy from this pack: the skill is created, `add`;
  - the skill exists and its `origin` hash equals the shipped hash: `same`;
  - the skill exists and the shipped hash differs: the skill is left as it is, `keep (a newer shipped text)` (decision K10-7);
  - no skill of that name but an earlier copy from this pack: the owner deleted it, and it is not brought back, `gone`. This is the rule a pack's seeded rows already follow.
- `--dry-run` prints those lines and writes nothing, the shipped copy included.
- Whether the owner changed a skill is read by comparing its hash to the hash in `origin`. Whether a newer shipped text exists is read by comparing the hash in `origin` to the shipped copy's hash. Both are answered from the site's database. A site learns of a newer shipped text when the operator applies a newer pack; upgrading the binary alone changes nothing here.
- A site with no engine folder still gets the records, checked with `check_shape`; the role checks run at the first save with a config and at every run start.
- CI (not a required check at first): every shipped skill loads, passes `check` against the role its pack's workflows name, has at least five cases, and `node evals/run.mjs --fake --skill <file>` passes. The case runner makes no tool calls, so each shipped skill also has one Rust test with a fake provider (`crates/engine/tests/shipped_skills.rs`) that states the tool calls it expects and the actions it forbids: the model is offered no write tool, a reply that asks for a tool outside the list is refused, and the only write is the one proposal (the spec's part R). A pull request that changes a shipped skill states, in its description, the score of the changed skill against one named model before and after.

- [ ] **Step 1: Write the failing tests:** `apply_adds_missing_skills_once`; `apply_changes_no_existing_skill_and_records_a_newer_text` (Review focus 3); `apply_does_not_bring_back_a_deleted_skill` (Review focus 4); `a_pack_applied_by_path_ships_its_skills_from_its_folder`; `dry_run_writes_nothing`; `a_listed_skill_with_no_file_stops_the_apply`; `a_shipped_skill_without_cases_fails_the_check`.
- [ ] **Step 2 to 4:** run, implement, run `cargo test -p karb-server --test pack_skills` and `node --test evals/test/*.test.mjs`. Expected: PASS.
- [ ] **Step 5: Commit** `feat(packs): an industry pack ships its skills with cases, and apply changes no skill that exists (#389)`.

### Task 5: The dashboard screen and the outcome counts

**Files:**
- Create: `web/dashboard/src/routes/skills/+page.svelte`, `web/dashboard/src/routes/skills/[name]/+page.svelte`, `web/dashboard/src/lib/api/skills.ts`, their tests
- Modify: `crates/engine/src/schema.rs` and a small `crates/engine/src/skill/outcome.rs` (counts per skill version), the proposal decision path in the engine's adapter (add one count when a skill's proposal is decided), the proposal card in `web/dashboard/src/routes/inbox/` (one line from `engine.skill.trace`)

**Interfaces:**
- List «مهارت‌ها»: title, purpose, «تغییر داده‌اید» or «نسخهٔ اصلی», «نسخهٔ تازه‌تری آماده است» with a button that takes it (it calls `engine.skill.reset`), and the share of this version's drafts that were approved and the share rejected. Below it, the shipped skills the owner deleted, each with «بازگرداندن».
- Detail: the purpose and instructions in an editor; examples; tools as switches that can only be turned off; the shape fields shown read-only under «جزئیات فنی»; «امتحان کن» on a shipped sample, with the cost shown before and after and the tries left today; «ذخیره»; «بازگشت به نسخهٔ اصلی»; a history list from `engine.skill.history`, in the look of the page history, with keep, and revert through `engine.skill.revert`; «حذف مهارت» with a confirmation.
- The inbox card of a draft a skill wrote shows the skill's title, its version and the model, read from `engine.skill.trace`.
- `engine_skill_outcome (skill, version, approved, rejected)`: numbers only. A proposal is approved or rejected as it was filed, so these two counts are the whole picture; a proposal that expires adds to neither.

- [ ] **Step 1: Write the failing tests:** the list shows the two shares; a tool switch cannot be turned on if the pack did not list it; «امتحان کن» shows the answer and files nothing; a save conflict shows «این مهارت در این فاصله تغییر کرده است؛ صفحه را دوباره باز کنید.»; reset asks for confirmation; a deleted shipped skill can be brought back.
- [ ] **Step 2 to 4:** run, implement, `pnpm -C web/dashboard check` and `pnpm -C web/dashboard test`. Expected: PASS.
- [ ] **Step 5: Commit** `feat(dashboard): the skills screen: read, change, try, take back (#628)`.

### Task 6: The first skill, end to end, and the record

**Files:**
- Create: `packs/shared/skills/follow_up_lead.toml` with its cases and samples; `crates/server/tests/skill_follow_up_lead.rs`; the ADR
- Modify: package F's follow-up workflow (its model step names the skill in place of its `prompt` file), the lead's screen in the dashboard (a button «پیش‌نویس پیگیری»), `docs/PRIMITIVES.md`, the program file (this stage adds no kernel lines to the ledger)

**Shape.** The first skill is the follow-up to a lead, because it needs only what an agent may read of a lead: the page it came from and its status (ADR 0050 point 8). The owner opens a lead and presses «پیش‌نویس پیگیری». That calls `engine.run.start` on package F's follow-up workflow, which a person may call as a subscription does. A fixed step reads the lead through its generated read (page and status; no name, no phone, no message). The model step runs the skill `follow_up_lead`. The result is filed through the draft command package F files its follow-up through, as a draft the owner approves in the inbox. Approving saves the draft; the owner sends it by hand (the spec's builder's call: drafts are not sent). The same skill serves the runs the subscription starts.

The role of that workflow must list the draft command in its `tools`, with a tier, and `follow_up_lead` in its `skills`.

- [ ] **Step 1: Write the failing end-to-end test** with a fake provider: the draft appears in the inbox and its trace names the skill, its version and the model; the model's request holds no name, no phone and no message text; an edit to the skill changes the next draft and not the waiting one; deleting the skill leaves the waiting draft approvable; the run survives a restart.
- [ ] **Step 2 to 3:** run, implement.
- [ ] **Step 4:** write the ADR (form of `docs/adr/0042-jobs-once-lanes-progress.md`): the decisions below as answered, what is stored about a person and how it is erased.
- [ ] **Step 5: Run** `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, the tests of the crates touched, `cargo test -p karb-server --no-default-features --features leads`, `pnpm -C web/dashboard build`. State in the pull request exactly which ran.
- [ ] **Step 6: Commit** `feat(leads): "draft a follow-up" on a lead, written by a skill and approved in the inbox (#628)`.

**Done when:** on karbaft.ir, the follow-up skill is run by hand for one lead and its draft waits for approval. The spec's C1 test names the reply to a new lead; that skill reads the visitor's message and is listed under "Not here". Switching the skill on there is the founder's step: it needs the engine folder, AI configured and a funded wallet.

## Not here

- A skill that a model writes or improves (the write commands are `Never`).
- The skill `reply_to_lead`. A reply answers what the visitor wrote, and a lead's `message` is not among the fields an agent may read. Marking a field of free text is a founder decision made per field (ADR 0050 point 9). When `message` is marked, `reply_to_lead` is one more skill file and one workflow on this foundation.
- Editing a draft before approving it, and with it a count of drafts "approved after an edit": a proposal is approved or rejected as it was filed (ADR 0037).
- Skills for content (blog post, product description, Bale post, caption) and the `content_writer` role: #389's other items, built in the content lane on this foundation.
- Running the case set on a customer's site, or as a required CI check.
- Memory and goals (plan H11), standing grants (plan K), the sandbox (C4), senses (plan H9).
- A skill in several languages: one text per skill; a site in another language gets its pack's own file.
- Moving the chat assistant's instructions into a skill: that follows package G.

## Decisions for the founder

The first option of each row is the default this plan is written for.

| # | Question | Options | Default |
|---|---|---|---|
| K10-1 | Where a skill and its versions are stored | **(a)** the engine's own tables in the site's database (the skill, its versions, and each body under its hash), with the engine's own history list on the skills screen; no kernel change. (b) a record type `skill` with versions in the Document store of stage 7, which gives that primitive its third consumer and needs three kernel changes with the `core-change` label: the document commands for history, open and keep accept the kind of any versioned record type, under that type's own permissions; `document.revert`, which handles a page and treats every other kind as the theme, is taught the kind explicitly and refuses `skill`, so that a skill is reverted only by the engine's command with the skill's checks and never proposed by an agent; and a write path for a record type that has no generated write commands, which the engine and `karb pack apply` can call. Under (b) the grant `skill:write` must also be kept out of what a role's agent is lent | (a) |
| K10-2 | Files or records | **(a)** a pack ships skills as files; `pack apply` copies them into the site's database, and from then on the dashboard owns them. (b) skills stay files in the site's engine folder, changed only by the operator | (a) |
| K10-3 | What the owner may change | **(a)** the wording (title, purpose, instructions, examples), switching a tool off, and lowering the turn limit; the shape (inputs, output, where the result is filed) changes only with a pack. (b) wording only. (c) everything, with the same checks | (a) |
| K10-4 | May the owner make a new skill | **(a)** not in this stage: the owner changes shipped skills; a new one comes with a pack. (b) the owner may copy a skill under a new name | (a) |
| K10-5 | May the assistant propose a change to a skill | **(a)** no: only a signed-in person writes a skill. Save, reset, revert and delete are `Never` for an agent. (b) yes, as a proposal the owner approves: save and revert become `Ask` | (a) |
| K10-6 | Trying a skill before saving | **(a)** «امتحان کن» runs it once on a shipped sample and is charged to the wallet like a chat turn; it counts against the same day and month caps as a run, and a site has 20 tries a day. (b) no try; the owner sees the effect on the next real draft. (c) free tries, a few per day, paid by Karbaft | (a) |
| K10-7 | When a pack ships a newer text for a skill | **(a)** `pack apply` changes no skill that exists, as the rule "apply adds only what is missing" says; it records the newer shipped text on the site, the screen says a newer one exists and the owner takes it with one button. (b) a skill the owner never changed is updated by `pack apply` (a stated exception to that rule). (c) always update and keep the owner's text as an old version | (a) |
| K10-9 | Who chooses the model | **(a)** the role, as today; a skill never names a model or a model class. (b) a skill may name one of the classes its role allows (`writer`, `cheap`) | (a) |
| K10-10 | Workflow `prompt` files (ADR 0051) once skills exist | **(a)** both stay: a `prompt` file is the operator's form, a skill is the owner's; the shipped workflows move to skills. (b) `prompt` files are removed and every model step names a skill | (a) |
| K10-11 | How a change to a shipped skill is judged | **(a)** its case file must pass with the offline stand-in in CI, and the pull request states the score against one named model before and after; a person reads the replies. (b) a fixed minimum score against a real model as a required check | (a) |
| K10-12 | What the owner sees about how well a skill works | **(a)** two shares per version: approved and rejected. (b) nothing in this stage | (a) |

### Settled

- **K10-8, the first skill:** the lead follow-up, `follow_up_lead`, run by hand from the lead's screen and by package F's subscription. It needs only the page and the status of a lead. `reply_to_lead` is not in this stage: it waits for the decision on a lead's `message` (ADR 0050 point 9).
