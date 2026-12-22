# AI lane: work packages for parallel sessions

**Date:** 2026-12-22 · **Owner:** the `ai` session · **Program:** `2026-12-20-ai-native-primitives.md` (#628), with its three revisions.

The rest of the AI-native primitives program, cut into packages that separate sessions can build at the same time. Each package owns its own files, so two sessions rarely touch the same line. A session takes one package, builds it, opens one pull request, and stops.

## How to start a session on a package

Start a new Claude session in this repository, name it `ai-<letter>` (for example `ai-b`), and paste:

```
You are a builder in the Karbaft AI lane. Read
docs/superpowers/plans/2026-12-22-ai-lane-parallel-packages.md, then build
package <LETTER> exactly as its brief says. Follow "Rules for every session".
When your pull request is open, report its number with one line on what it
does, and stop.
```

## Where the program stands

| Piece | State |
|---|---|
| Job: recurring (stage 1), run-once, lanes, progress (stage 3a) | merged (#677, #721) |
| Proposal and the inbox (stage 2a) | merged (#701) |
| Document: versions of pages and the theme (stage 7) | pull request #753 |
| Everything below | open |

## The map

| Package | Builds | Needs first | Kernel | Size | Wave |
|---|---|---|---|---|---|
| **A** | Stage 2b: dry run, `submit`, the assistant proposes record changes | nothing | grows | 1 to 2 days | 1 |
| **B** | Subscription: "when this event is committed, run this command" | nothing | grows | 1 to 2 days | 1 |
| **C** | Read projection: generated reads for agents from `x-agent` fields | nothing | grows | 1 day | 1 |
| **D** | Run: an owner, fixed steps, workflows as data, `engine.run.start`, `agent_in_role` | nothing | a few lines | 2 days | 1 |
| **E** | AI gate: one door for every model call | nothing | about even | 1 to 2 days | 1 |
| **H** | Plans for stages 8 to 12 (documents only) | nothing | none | 1 day each | 1 |
| **I** | A Persian case set to judge a model or a prompt | nothing | none | 1 day | 1 |
| **J** | Follow-ups: #720 (run-once jobs), then #751 (documents) | #753 for #751 | small | half a day each | 1 |
| **F** | The lead follow-up, end to end: the first run a model starts by itself | B, C, D | none | 1 day | 2 |
| **G** | The chat assistant becomes a run (the kernel loses about 1,300 lines) | D, E | shrinks | 2 days | 3 |

Wave 1 packages do not wait for each other. On one shared computer run at most three of them at once; cloud sessions, each on its own machine, can run all of them.

The `ai` session keeps this map current, answers questions between packages, and builds one-tap approval in the inbox and the shared-file clean-up itself.

## Decisions (defaults; the founder approves them once for all packages)

| # | Question | Default |
|---|---|---|
| W1 | How a package is approved | Each brief below is the plan. A session builds on these defaults without a separate plan approval. Anything that changes what an owner sees and is not written here: stop and ask the founder. |
| W2 | The first real consumer of Subscription (package B) | The CRM's referral ask, which today lives inside the pulse scan. The engine's workflows are the second, in package F. |
| W3 | The second record with generated reads (package C) | `shop_product`, which holds no personal data. `booking` with the mobile masked comes later. |
| W4 | The AI gate's site setting (package E) | `off`, `online`, `local_only`. An existing site stays `online`, today's behaviour. Only the owner changes it. |
| W5 | Tests on the shared computer | A session runs the tests of the crates it touched, with format and lint. CI is the one full run. |

## Rules for every session

1. Read `.claude/CLAUDE.md` first. One package is one branch off `dev` and one pull request. Never merge and never update someone else's branch. On the founder's computer, tell the `release-agent` session the pull request number.
2. **Own only your files.** Each brief lists what the package owns. Touch a shared file only at the place the brief names, with the fewest lines.
3. **Numbers.** Use the ADR number reserved in your brief and do not add a row to the table in `docs/adr/README.md` (the release pull request does). Name a new migration by its UTC time and record its checksum in its own file, as `crates/core/migrations/README.md` says (#758). A kernel pull request adds its own claim file `crates/core/line-budget/<issue>-<name>.txt` (see the README there) and needs the founder's `core-change` label.
4. **Kernel rules a new command must meet:** a fixture in `crates/server/tests/kernel_invariants.rs` (the test stops at an unknown command), `READS` for a pure read, the cause on every write, `Ask` or `Never` for a write an agent could reach (`h0_safety.rs`), modules use `karb_core::sdk` only, a new migration has its checksum file, a new kernel table is reserved in `module.rs`.
5. **Storage behind a port (#719).** New kernel storage keeps all its SQL in one file and joins the caller's transaction through `*_in` functions, as `crates/core/src/document/sqlite.rs` does. Nothing new is exported from `sdk.rs` that shows `sqlx`.
6. **Privacy.** No name, phone or message text in a log, an event or an error. Events carry names, ids and hashes. The repository is public: a pull request, a commit message and an ADR say what was built, never what is weak (#557).
7. **Tests first,** then the code. Before the pull request: one fresh reviewer reads the whole branch once; fix what it finds. State in the pull request exactly which tests you ran.
8. **Build folder.** On the founder's computer use your own: `CARGO_TARGET_DIR=$HOME/.cargo-target/<your-branch>` and `CARGO_BUILD_JOBS=3`. Do not delete another session's folder.
9. Write a short ADR for a kernel primitive, in the form of `docs/adr/0042-jobs-once-lanes-progress.md`. Plain English, short sentences.

---

## Package A: stage 2b, the dry run and `submit`

**Goal.** A non-human can ask for a command that needs a person, and the person sees what it would do before deciding.

**Spec.** `2026-12-20-primitives-stage2-proposals.md`, Tasks 10 to 13 (the plan is already written and its decisions accepted). Issue #685; follow-ups in #700 may be taken with it.

**Owns.** `crates/core/src/command.rs` (the `dry_run` seam), `crates/core/src/proposal.rs` and `proposal/` (`submit`), `crates/core/src/entity/commands.rs` (the dry run of generated record writes), the tool dispatch of `crates/core/src/agent/tools.rs`, the proposal card's preview in `web/dashboard/src/routes/inbox/`.

**Shared.** `crates/core/src/agent/turn.rs`: only where an `Ask` call is handled (package E changes only the model-call site of the same file). `crates/core/src/site/change.rs`: add the dry run of `page.change` (the pure `apply_with` already exists).

**Contract.**
```rust
// Command: default Ok(None) = "offers no dry run"
async fn dry_run(&self, ctx: &Ctx, input: Self::Input) -> Result<Option<Value>, CommandError>;
impl Commands { pub async fn dry_run(&self, ctx: &Ctx, name: &str, input: Value) -> Result<Option<Value>, CommandError>; }
pub enum Submitted { Ran(Value), Proposed(String) }
impl Proposals { pub async fn submit(&self, ctx: &Ctx, name: &str, input: Value, why: &Why) -> Result<Submitted, CommandError>; }
```

**Done when.** The assistant's request to change a record leaves a proposal in the inbox with a preview; `submit` queues only a command that offers a dry run; a `Never` command is refused. **Numbers:** ADR 0048 if one is needed (else amend 0037); no migration.

**Not here.** Page changesets moving onto proposals; deciding from Bale.

## Package B: Subscription

**Goal.** "When this event is committed, run this command, now or after a delay." A durable bookmark on the event log: a restart loses nothing and nothing fires twice.

**Spec.** The program, primitive 2 and decision P5.

**Owns.** New `crates/core/src/subscription.rs` and `subscription/sqlite.rs`; the migration for its bookmark table; `ModuleBuilder::on` in `crates/core/src/module.rs`; the CRM's referral ask in `crates/modules/crm` moved onto it (W2).

**Shared.** `crates/server/src/app.rs`: one kernel job in the existing kernel jobs list (`subscription.scan`, default lane). `crates/core/src/sdk.rs`: export `SubscriptionDecl`.

**Contract.**
```rust
pub struct SubscriptionDecl { pub name: &'static str, pub event: &'static str, pub command: &'static str, pub delay: Duration, pub perms: &'static [&'static str] }
// module: m.on(SubscriptionDecl { .. });  the command's input is {entity_type, entity_id, event, at}
```
The scanner is a job. Delayed work is a run-once job (`jobs::once::at`) with the key `sub:<name>:<event sequence number>`, so one event makes exactly one job. A subscription starts at the log's tip when it is first seen: older events do not fire. The command runs with the declared permissions and the cause of its run-once job.

**Done when.** An event creates exactly one delayed command across a restart; events from before the subscription existed do not fire; the CRM referral ask behaves as before, now through a subscription. **Numbers:** one migration, named by time; ADR 0049.

## Package C: Read projection

**Goal.** A record says which of its fields an agent may read, and the kernel generates the read tools. Reading business data stops being one hand-written command per need.

**Spec.** The program, primitive 6, and Revision 1 change 2 (the fields are marked with the `x-agent` keyword in the record's schema, not listed in a second constant).

**Owns.** New `crates/core/src/entity/agent_read.rs`; the `x-agent` keyword in `crates/core/src/definition.rs`; the marks on `lead` (message, page, status) in `crates/modules/leads` and on `shop_product` in `crates/modules/shop` (W3).

**Shared.** `crates/core/src/entity/commands.rs`: register the generated commands beside the other generated ones. `crates/server/tests/h0_safety.rs`: one reviewed class entry for generated reads, as `*.intake` has.

**Contract.** For a record with at least one `x-agent` field: `<type>.read {id}` and `<type>.find {where, limit}`; `Autonomy::Auto`; permission `<type>:read`; refused for a visitor; the answer holds only the marked fields; the audit event carries the type, the id and the field names, never values. `limit` is at most 50.

**Done when.** An agent actor reads a lead through the generated tool and receives no name and no phone; a record with no marked field gets no generated read. **Numbers:** ADR 0050; no migration.

## Package D: Run, with an owner, fixed steps and workflows as data

**Goal.** A run has an owner and never acts above that person. A run can start with fixed steps, so a rule with no model is the same thing as an agent. A workflow is data with an on/off switch. A command starts a run.

**Spec.** The program, primitives 4 and 5, decisions P1, P3 (a rule is an engine run) and P7 (an explicit `internal_writes` list). The tasks carried over are in the closed pull request #650 (`gh pr view 650`, branch `docs/628-c0-plan`): its tasks 2, 4, 5, 6 and its decision D4.

**Owns.** `crates/engine/src/run.rs`, `runner.rs`, `runner/`, `config.rs`, `policy.rs`, `commands.rs`, `identity.rs`, `schema.rs`; `Actor::agent_in_role` in `crates/core/src/auth.rs`.

**Shared.** None in the kernel beyond `auth.rs`. Package E owns `crates/engine/src/gateway.rs`: do not change it.

**Contract.**
```rust
impl Actor { pub fn agent_in_role(owner: &Actor, role: &str, allowed: &[String]) -> Actor; } // never more than the owner holds
// command: engine.run.start {workflow, input, key}  ->  {run_id}; the same key starts one run
```
A workflow definition names its steps (a fixed step is a command and its input; a model step is a role and a prompt reference), who switched it on, and whether it is on.

**Done when.** A run of fixed steps, started by `engine.run.start`, runs a command as its owner, survives a restart, and writes its owner in each event's cause; a workflow that is off starts nothing; no code outside the kernel builds an agent's permissions by hand. **Numbers:** ADR 0051; the engine's own schema, no kernel migration.

**Not here.** The lead follow-up (package F).

## Package E: the AI gate

**Goal.** One door for every model call, in a fixed order: decide (deny, local model, online), redact, hold the wallet, call with failover, capture, write one telemetry row.

**Spec.** The program, primitive 7, and W4.

**Owns.** New `crates/core/src/capability/gate.rs`; `crates/core/src/capability/ai.rs`; `crates/engine/src/gateway.rs` and `credit.rs`; the site setting and its place on the settings screen.

**Shared.** `crates/core/src/agent/turn.rs`: only the place that calls the model, holds the wallet and writes telemetry (package A changes only the `Ask` handling in the same file).

**Contract.**
```rust
pub struct AiCall { pub class: &'static str, pub sensitivity: Sensitivity, pub request: AiRequest, pub hold_ref: String }
impl AiGate { pub async fn call(&self, ctx: &Ctx, call: AiCall, r: &mut Redactor) -> Result<AiResponse, AiGateError>; }
```
The engine's routing, retries and circuit breaker stay provider wrappers handed to the gate. Iranian providers only on the critical path.

**Done when.** Neither the chat assistant nor the engine runner holds the wallet or writes telemetry itself; an engine call writes one `ai_invocation` row; a site switched to `off` makes no model call from either. **Numbers:** ADR 0052; a migration, named by time, only if a table is needed.

## Package F: the lead follow-up, end to end (wave 2)

**Goal.** The first thing a model does by itself: a lead stays unanswered, and a follow-up draft appears in the owner's inbox.

**Needs.** Packages B, C and D merged. Package E if it has merged; otherwise the engine's current model path.

**Owns.** The workflow definition and its record in `crates/modules/leads` and `crates/modules/crm`; the end-to-end test in `crates/server/tests/`.

**Shape.** A subscription on `lead.created` with a delay starts a run (`engine.run.start`). The run reads the lead through its generated read (no name, no phone), checks it is still unanswered, drafts one message with one model step, and files it as a draft the owner approves in the inbox. Nothing is sent without that approval.

**Done when.** The test passes with a fake provider, the run survives a restart, and an answered lead makes no model call. Switching it on for a real site stays the founder's step.

## Package G: the chat assistant becomes a run (wave 3)

**Needs.** Packages D and E. The dashboard chat and the Bale bot move onto the engine's run; `crates/core/src/agent/turn.rs` and its helpers leave the kernel (about 1,300 lines, a negative line claim). Its brief is written when wave 1 has merged.

## Package H: plans for stages 8 to 12

Documents only, one file each under `docs/superpowers/plans/`, in the form of `2026-12-21-primitives-stage7-documents.md`: goal, architecture, decisions with defaults, tasks. Each states what it stores about a person and how that is erased. One session may take one or several.

| Plan | Sources |
|---|---|
| H8 Envelope, first phases: identity, origin, trust and a content hash on everything that enters, files first | `docs/superpowers/specs/2026-12-18-envelope-design.md`, #575, #627 |
| H9 Senses on the AI gate: image, sound and document reading; personal pictures and sound never go online | `2026-12-17-ai-native-business-os-design.md` part B, #359, #633, #622 |
| H10 Skills as data, prompt packs | the same spec, C1 and R; #389 |
| H11 Memory and goals | the same spec, C2; #326 |
| H12 Export, import and erase across derived data | ADR 0017 |

## Package I: a Persian case set

**Goal.** A small set of Persian cases with expected properties, and a command-line runner that scores a model or a prompt against them through the same OpenAI-compatible contract the site uses. It is how a prompt pack or a model change is judged before it ships (#626 question 4, #389).

**Owns.** A new folder `evals/` at the repository root (cases as data, the runner as a small tool). No kernel or module file. No real customer text in a case: write the cases by hand.

**Done when.** `evals/README.md` says how to run it; a run prints a score per case and a total; a fake provider makes the runner's own tests pass offline.

## Package J: follow-ups

Small pull requests from finished stages: #720 (run-once jobs: scheduling through the module's own handle, separate caps in `job.list`, `progress` answering `Stop` for a job that is no longer running), then #751 (documents) once #753 has merged. Each list item may be its own pull request. #700 (the inbox) goes with package A.
