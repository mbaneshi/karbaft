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

State on 2026-12-22, 17:00 Tehran time. The `ai` session updates this table.

| Piece | State |
|---|---|
| Job: recurring (stage 1), run-once, lanes, progress (stage 3a) | merged (#677, #721) |
| Proposal and the inbox (stage 2a); one-tap approval in the inbox | merged (#701, #760) |
| Document: versions of pages and the theme (stage 7) | merged (#753) |
| Package A (the assistant proposes record changes) and package C (read projection) | merged (#763, #764) |
| Package B (subscription) | merged (#766) |
| Package D (runs with an owner) and package E (the AI gate) | merged (#767, #778) |
| Package I (the Persian case set) | pull request #782 |
| Package J (follow-ups) | pull requests #783, #784 |
| Plans H8 to H12 and K | draft pull requests #785, #786, #789, #791, #793, #794; each waits for the founder's answers |
| Packages F, G, L0 to L3, S1 | open; see "What a session can take now" |

All seven primitives of the program are on `dev`.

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
| **K** | A plan for bounded autonomy: how an owner lets one workflow act without asking, within limits (document only) | nothing | none | 1 day | 2 |
| **L1** | Content, slice 1: the business as safe reads for an agent, and posts ready to share | C | a little | 1 to 2 days | 2 |
| **L2** | Content, slice 2: channel profiles and publishing to the site and a Bale channel, by hand first | nothing | a little | 1 to 2 days | 2 |
| **L0** | The content engine design, back on `dev` as a spec on top of the primitives (document only) | nothing | none | half a day | 2 |
| **L3** | Content, the first drafted post: asked for by the owner, drafted by a run, approved in the inbox, published by L2 | D, E, L1, L2, and L0 approved | none | 1 to 2 days | 3 |
| **S1** | Studio: the composition module of #644 brought up to `dev`, and one medium end to end (the carousel) | nothing | none | 2 days | 2 |

Wave 1 packages do not wait for each other. On one shared computer run at most three of them at once; cloud sessions, each on its own machine, can run all of them.

The `ai` session keeps this map current, answers questions between packages, and builds one-tap approval in the inbox and the shared-file clean-up itself.

## What a session can take now

The founder's order for what comes after the foundation is fixed: the platform first (one agent loop, skills, memory, workflows), then the senses (files, images, voice), then the heartbeat (goals and a background agent per business). Nothing here moves a later part ahead of an earlier one.

Two kinds of session, each working down its own list. A session takes the first item on its list that no open pull request already covers, opens one pull request, reports its number, and takes the next.

| Session | Its list, in order | Starts when |
|---|---|---|
| **Builder** (code) | **I** (the Persian case set), then **J** (follow-ups), then **F** (the lead follow-up), then **L1** and **L2** (content, slices 1 and 2), then **L3** | now. The founder set this order on 2026-12-22: the lead follow-up first, then content slices 1 and 2. L3 waits for L0's approval |
| **Studio builder** (code), a second session if the founder starts one | **S1** | now (#802) |
| **Planner** (documents only) | **L0** (the content engine design, #802), then the corrections to its open plans, then any of **H8** to **H12** and **K** not yet opened | now |

Package G stays with the `ai` session: it moves the code packages A and E changed.

Content and the studio are tracked in #802 (the founder's brief of 2026-12-22): text to the site and Bale first (L0 to L3), then one medium end to end (S1), then video and audio in issues of their own.

Paste for a studio builder session, named `ai-studio`:

```
You are a builder in the Karbaft AI lane. Read
docs/superpowers/plans/2026-12-22-ai-lane-parallel-packages.md and issue #802,
then build package S1 exactly as its brief says. Follow "Rules for every
session". When your pull request is open, report its number with one line on
what it does for a business owner, and stop.
```

A planner's pull request is one plan file. It ends with a table "Decisions for the founder": each row is one question, two or three short options, and a default. The plan is not built until the founder has answered that table.

Paste for a builder session, named `ai-build`:

```
You are a builder in the Karbaft AI lane. Read
docs/superpowers/plans/2026-12-22-ai-lane-parallel-packages.md. Work down the
builder list in "What a session can take now": take the first package that no
open pull request already covers, and build it exactly as its brief says.
Follow "Rules for every session". When your pull request is open, report its
number with one line on what it does for a business owner, then take the next
package on the list.
```

Paste for a planner session, named `ai-plan`:

```
You are a planner in the Karbaft AI lane. Read
docs/superpowers/plans/2026-12-22-ai-lane-parallel-packages.md and
docs/superpowers/plans/2026-12-20-ai-native-primitives.md. Work down the
planner list in "What a session can take now": write the first plan that no
open pull request already covers, as its brief says. Documents only: change no
code. End the plan with the table "Decisions for the founder". When your pull
request is open, report its number with one line on what the plan would give a
business owner, then take the next plan on the list.
```

## Decisions (the founder accepted W1 to W5 on 2026-12-22)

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

## Package K: a plan for bounded autonomy

**Why.** Today every write an agent wants is a proposal a person approves. That is the right start, and it is also the ceiling: nothing in the system can say "this one workflow may send up to twenty reminders a day without asking". FD-55 approves an autonomous Karbaft in principle with every approval boundary kept, and FD-56 names L0 to L5 as the proposed vocabulary for autonomy. No approved document says where a level is stored, who may raise it, or how it is taken back.

**Goal.** One plan file, `docs/superpowers/plans/<date>-bounded-autonomy.md`, in the form of `2026-12-21-primitives-stage7-documents.md`. Document only: no code.

**Sources.** #599 (autonomy is fixed per command in code), #598 (which loops the stop switches reach), #234 and #235 (which commands may never be agent tools; the two meanings of the highest risk tier), FD-32, FD-55 and FD-56 in `docs/architecture/reviews/2026-12-07-fable/FOUNDER_DECISIONS.md`, ADR 0025 (the engine), ADR 0037 (proposals), ADR 0051 (runs with an owner) and ADR 0052 (the AI gate) once they are on `dev`, and #393 (the missed-appointment trial) as the first workflow that would use it.

**The plan must answer.**

1. Where a level lives: on a workflow that a person switched on, as data, never in a prompt and never on an agent.
2. What a standing grant holds: the one command, its scope, and its limits (how many times a day, how much money, how many people).
3. What can never be granted, whatever the level.
4. Who may grant it, and how it is taken back at once: the engine's stop switches, the workflow's own switch, the AI gate.
5. What happens at a limit: the work falls back to a proposal, it does not stop silently and does not go over.
6. How the owner sees what ran without asking: one line per action in the inbox, and how to undo it where an undo exists.
7. What is recorded, so that "who allowed this" always has an answer.
8. How L0 to L5 map onto what the code has today (`Auto`, `Ask`, `Never`, and the engine's risk tiers), in one table.
9. The first workflow to run at a level above "ask", and the test that proves a limit holds.

**Not here.** Any code; goals and the background agent (plan H11); pricing by outcome (#394).

**Done when.** The plan is merged and its "Decisions for the founder" table is answered.

## Package L1: content, slice 1: the business as safe reads, and posts ready to share

**Why.** The content engine (#361, direction approved as FD-49) lets a site draft its own content from its real data. Its design was written before the seven primitives and is not on `dev`. This brief is slice 1 (#387) on top of them. No model writes anything in this slice.

**Goal.** An agent can answer "which of my services has no post yet?" from the site's real records, without seeing any personal data. A post carries what a link preview and a feed need.

**Spec.** #387 and #361; ADR 0050 (read projection); `docs/superpowers/specs/2026-12-20-long-form-content-series-and-addresses.md` for anything about a post's address or series.

**Owns.**

1. **Marks.** `x-agent` on the fields an agent may read, for the record types that describe the business and hold no personal data: `post`, `faq_item`, the services a clinic books (the `appointments` module's service record), and what else the code shows is of that kind. Never a lead beyond what is marked today, never a booking, a CRM contact or an end user. Each type and field is added to the reviewed list `AGENT_READABLE` in `crates/server/tests/h0_safety.rs`.
2. **One summary read.** `analytics.summary`: the top pages and the top sources of the last 30 days, as counts. A read (`Auto`), no personal data, no visitor ids.
3. **The reads in the chat.** The chat assistant is offered the generated reads, `knowledge.search` and `analytics.summary`, as reads that need no approval. Shared file: `crates/core/src/agent/turn.rs`, only where the toolbox is built. Package G will move that file, so keep the change small and proven by tests in `crates/core/tests/agent_turn.rs`.
4. **Posts.** A post gains an excerpt, a cover (a stored file's id), tags, a category, an author name, and its own title and description for search. The public page gains what is missing of: a link-preview card, a canonical address, article data for search engines, a feed at `/rss.xml` of published posts, and related posts by tag. Read `crates/modules/seo` first: add only what it does not already give.

**Contract.** No new write command. Reads are `Auto` behind `<type>:read`. A post's new fields are optional, so every stored post still loads.

**Done when.** A chat test shows the model was offered the reads and that its request holds no phone, email or name of a lead, booking or contact; a post page carries the preview card, the canonical address and the article data (a snapshot test); `/rss.xml` lists published posts only; `h0_safety` passes with the reviewed list updated. **Numbers:** an ADR numbered by its issue, as `docs/adr/README.md` says; a migration, named by time, only if a table is needed; the kernel pull request carries its claim file and needs the `core-change` label. It may be two pull requests: the reads, then the posts.

**Not here.** Any text written by a model (slice 3); pictures made by a model; publishing to Bale (L2).

## Package L2: content, slice 2: channels and publishing, by hand first

**Goal.** One post written by hand goes live on the site and on the business's Bale channel from one action by a person, at a set time, and can be withdrawn from both. Slice 2 of #361 (#388). No model is involved.

**Owns.** A new module, `crates/modules/content`: the record `channel_profile` (channel, handle, voice, enabled) and the commands that publish and withdraw. One port, `Publisher`, with two adapters: `site` (the post becomes published at its time, through a run-once job) and `bale_channel` (the message is sent through the outbox, its id is kept so it can be withdrawn). The Bale provider gains what sending to a channel needs.

**Defaults this brief is written for.** Anything an owner sees that is not on this list: stop and ask the founder.

| # | Question | Default |
|---|---|---|
| L2-1 | Which bot posts to a channel | The site's own Bale bot, which the owner adds to the channel as an admin. The shared hub bot does not post to channels. |
| L2-2 | Who may publish | A person who holds the module's publish permission. For an agent the command is `Ask`, so a later slice can file it as a proposal. |
| L2-3 | What "withdraw" does | The post goes back to unpublished and the Bale message is deleted; if Bale refuses the delete, the screen says so. |
| L2-4 | Pictures | The post's cover, if it has one, with the text as its caption; else text only. No card is drawn by the server in this slice. |
| L2-5 | A site with no Bale channel | Publishing to the site still works, and the screen says the channel is not set up. |
| L2-6 | The first real use | Karbaft's own site and channel, only on the founder's go. |

**Contract.** Each publish is one command through the outbox, so it retries, is logged and can be held. A publish at a set time is a run-once job with a key, so the same post is never sent twice. No personal data in a channel message, an event or a log.

**Done when.** With the test messenger: a scheduled publish runs once at its time, the post is published and the message id is stored; a withdraw undoes both; a failed send is retried by the outbox and the post's screen shows it; a site with no channel publishes to the site only. **Numbers:** an ADR numbered by its issue; a migration, named by time, only if a table is needed; the `core-change` label if the messenger port in the kernel changes.

**Not here.** Drafting by a model, prompt packs and the content writer role (slice 3, which waits for the founder's answers on the skills plan, #785); other channels; pictures made by a model.

## Package L0: the content engine design, back on `dev`

**Why.** The design for the content engine was written on 2026-12-15 and its pull request (#362) was closed without merging, so nothing about it is on `dev`. It also predates the seven primitives. Nothing is built on a design the founder cannot read and approve (#802, step 1).

**Goal.** One spec file under `docs/superpowers/specs/`, taken from #362 (`gh pr diff 362`) and rewritten where the primitives changed the answer. Document only.

**What must change in it.** Reading the business is the read projection (ADR 0050), not new list and get commands. A draft reaches the owner as a proposal in the inbox (ADR 0037). A draft is made by a run that has an owner and whose steps are data (ADR 0051), started by a person, or later by a subscription (ADR 0049). Every model call goes through the AI gate (ADR 0052). Prompt packs point at the skills plan (H10) and do not repeat it. Publishing is package L2. Goals are stage 11 and come last in the founder's order.

**Form.** Short. It ends with "Decisions for the founder": five rows at most, each with a default. The slices keep their issue numbers (#387 to #391).

**Done when.** The spec is merged with the founder's approval recorded in it.

## Package L3: content, the first drafted post

**Goal.** The owner asks for a post about one of the business's real services. A run reads the business through the generated reads, drafts the post with one model step, and files it as a proposal. The owner reads the draft in the inbox and approves it; the post is created, and L2 publishes it to the site and the Bale channel. The run's cost shows in the wallet. Nothing is published without that approval, and a test holds it (#802, acceptance).

**Needs.** L1 and L2 merged, and L0 approved. It needs no new primitive: a workflow with fixed steps and one model step, and a prompt file, are what ADR 0051 already gives. Skills as data (H10) can replace the prompt file later.

**Owns.** The workflow and its prompt file, shipped with the `content` module of L2; the command that starts it for the owner; `post` opting in to proposals (`AGENT_PROPOSES`, with the reviewed list in `h0_safety.rs`); the end-to-end test in `crates/server/tests/`.

**Done when.** The test passes with a fake provider: the draft names the reads it used, holds no personal data, waits in the inbox, and reaches the site and the test messenger only after one approval; a site with AI switched off drafts nothing and says why. Switching it on for a real site stays the founder's step.

## Package S1: the studio, one medium end to end

**Goal.** One carousel can be created, edited, previewed and exported from the studio module (#802, step 3; #617).

**Start from.** Draft pull request #644 (the composition document with edits, time and validation). Bring it up to `dev` first. Versions of a composition use the Document primitive (ADR 0043) where #644 kept its own history; say in the pull request what was replaced.

**Defaults.** The carousel is the first medium because it needs no video rendering. Export is still images. Video and audio get issues of their own, linked from #802, once this works. Anything an owner sees that #617 does not describe: stop and ask the founder.

**Done when.** The module's tests show create, edit, preview and export of one carousel; no file leaves the site's own storage; the dashboard screen passes the existing browser checks.
