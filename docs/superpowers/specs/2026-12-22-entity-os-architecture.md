# One engine for any entity: the home, the work graph, the agent and the edges

**Date:** 2026-12-22 · **Status:** draft for the founder, written from his chat of 2026-12-22. The same day he chose stage 1 (D9) to be built first; its first slice, `karb home export`, is in `docs/guides/home-export.md`. Everything else here is planning: no server, DNS or provider account changes with this document.
**Builds on:** ADR 0005 (event log), 0006 (commands), 0016 (the agent is an operator), 0017 (export), 0020 (deployment model), 0025 (engine), 0028 (language layer), 0029 (foreign lane), 0037 (proposals), 0043 (documents), 0047 (views), 0049 (subscription), 0050 (read projection), 0670 (screens on the tree); the AI-native primitives program (`docs/superpowers/plans/2026-12-20-ai-native-primitives.md`, #628) and its package plan (`2026-12-22-ai-lane-parallel-packages.md`); `2026-12-17-ai-native-business-os-design.md`; `2026-12-18-envelope-design.md`; `2026-12-19-multi-brand-multi-market-model.md`; `2026-12-15-project-management-design.md`; `2026-12-17-android-owner-app-design.md`.
**Box (FD-24):** engine and customer space. The control room keeps talking to a home only through its API.

## 1. Intent, in the founder's words

One stack that gives any entity its own digital-transformation infrastructure: an individual, a business, an organisation, a government body, an international entity. Each lives in one home on Ubuntu, tracked with `gh` and landed on GitHub as a private repository. It has web, dashboard, desktop and Android surfaces. It understands the entity and helps it by AI with everything it works on: tasks, jobs, intentions, goals, projects, workflows. It is AI-native and agentic, with any model and any modality: text, voice, image, video, 3D. It covers any language, geography, industry and culture. It reaches the channels that bring income: Instagram, Facebook, X, Telegram, YouTube. It takes any input and gives any output, and imports and exports any file. UI, logic and database are configurable and extensible, by a person and by the AI. It integrates payments, blockchain and any other application. The reference class is the Claude app, Cowork, Hermes and Dot, but for any entity and any work.

## 2. The model in seven sentences

1. Every entity is one **home**: one `karb` process, one SQLite file, one folder of files and one git repository of its definitions.
2. The same kernel serves every entity. What differs comes from data: an **entity profile** made of kind × industry × geography × language packs.
3. Everything the entity does is a **typed command**, checked by policy and written to the event log, whether a person, the agent or another application asks for it.
4. Everything the entity works on is a record in one **work graph**: intention, goal, project, task, run.
5. The **agent** is an operator with an owner. It acts through the same commands, inside limits a person granted, through one gate for every model call of every modality.
6. Everything that enters or leaves passes one **edge**: files, channels, payments, other applications.
7. Every screen is a **document** that each client draws: web, dashboard, desktop and Android show the same thing.

## 3. What exists on `dev` today

Checked against `dev` at `4bdbcc5` on 2026-12-22. "Found" means the file or symbol is there; behaviour was not re-tested for this document.

| Part | Found | Where |
|---|---|---|
| One process and one database per site | yes | `deploy/karb.service`: an instance unit per site, `DynamicUser=yes` with the named user `karb-%i`, `StateDirectory=karb/%i`, `MemoryMax=96M` |
| Provisioning a site as a job | yes | `deploy/karb-job-runner` (`provision`), `crates/modules/fleet` (hosts, site requests), `crates/agent`, `crates/fleet-proto` |
| Commands with policy and an autonomy level | yes | `crates/core/src/command.rs` (`Autonomy::{Auto, Ask, Never}`), `policy.rs` |
| Append-only, hash-chained event log | yes | `crates/core/src/eventlog.rs` (SHA-256 over the previous hash) |
| Records from a definition, with generated commands | yes | `definition.rs`, `entity/commands.rs` |
| Reads generated for an agent from marked fields | yes | `entity/agent_read.rs` |
| Jobs, subscriptions, proposals and the inbox, versioned documents | yes | `jobs/`, `subscription.rs`, `proposal.rs`, `inbox.rs`, `document/` |
| Durable runs, workflows as data, approvals, budgets | yes | `crates/engine/src/{run,workflow,approval,budget}.rs` |
| A run acts as its owner and never above | yes | `Actor::agent_in_role` in `crates/core/src/auth.rs` |
| One gate for model calls, with a site switch | yes | `crates/core/src/capability/gate.rs` (`AiMode::{Off, Online, LocalOnly}`) |
| Model contract | text and tool calls | `capability/ai.rs`: a message's `content` is a `String`; `AiProvider::is_local` |
| Providers | yes | `crates/providers`: bale, kavenegar, mellipayamak, smsgate, openai_compat, s3, zibal, zarinpal |
| Views and screens as documents | yes | `crates/core/src/view.rs` (`check_view`), `web/dashboard/src/lib/screens` (two screens, behind a switch) |
| Dashboard and public site | yes | `web/dashboard`, `crates/server`, `themes/` |
| Industry packs | nine | `packs/`; `karb pack apply` with `--vars`, `--direction`, `--dry-run` |
| Modules | fifteen | `crates/modules`: appointments, crm, shop, leads, knowledge, licenses, journeys, seo, blocks, redirects, aliases, fleet, faq, cad, all |
| The list of every command an actor could run | yes | `crates/server/src/api/commands.rs`, written as "the seed of the future MCP tool list" |
| Outbound queue | yes | `crates/core/src/outbox.rs` |

Not found in `crates`, `deploy`, `tools` or the dashboard source when this was written: a git repository per site, an export that writes definitions to files (now `karb home export`), an MCP server or client, a desktop shell, an Android app, a WASM runtime, speech, image, video or 3D model calls, adapters for Instagram, Facebook, X, Telegram or YouTube, a module for tasks and projects, and a record type defined at run time.

In plans and open pull requests, not on `dev`: skills as data (#785), memory and goals (#786), bounded autonomy (#789), the envelope's first phases (#791), senses on the gate (#793), export and erase (#794), money in any currency (#748), the Persian case set (#782), the Android owner app (spec only), project management (spec only).

## 4. Design

### 4.1 The home

A home is today's site instance, given a name and a shape:

```
<home>/
  data.sqlite      the entity's data; the only truth for rows
  files/           uploads and generated files
  repo/            a git working tree: the entity's definitions, and nothing personal
  work/            scratch space for the agent's tools; emptied freely
```

`repo/` holds what describes the entity and can be reviewed line by line:

```
entity.toml        kind, industry, geography, languages, enabled modules
records/*.json     record definitions (fields, the x-agent marks)
workflows/*.json   workflow definitions and their switches
skills/*.md        skills and prompt packs
views/*.json       screens and views
pages/, theme/     the latest version of each page document and the theme
grants/*.json      standing grants for bounded autonomy
packs.lock         which packs were applied, and their versions
```

Rules:

- **Rows stay in SQLite, definitions go to git.** No lead, customer, message, phone number or secret is ever written under `repo/`. This keeps personal data inside the home and makes the repository safe to host anywhere.
- **The first slice uses the pack format.** A pack is already "definitions as files", and `karb pack apply` already adds what is missing with a dry run. So `karb home export` writes a pack: `pack.json` and `media/`. The layout above is where the tree grows as records, workflows, skills, views and grants become files.
- **Two commands, both through the kernel.** `karb home export` writes the current definitions as files, in a stable order, so an unchanged state gives an unchanged tree. `karb home apply` reads the files and runs the matching commands; it has `--dry-run`, it adds and changes but deletes only with `--prune`, and when the author is an agent each change becomes a proposal. This is the export the project instructions name as planned and missing; `karb pack apply` already has the "add what is missing, with a dry run" half.
- **One commit per applied change.** A commit's trailer carries the event-log sequence number; the event carries the commit hash. History can be read from either side.
- **The remote is a port.** `GitRemote` has `push`, `fetch` and `create`. Adapters: GitHub through `gh` for the foreign lane, and a self-hosted git server for an `iran` site, with GitHub as an optional mirror (ADR 0029, FD-21).
- **The process boundary is the one that exists.** A home keeps its own system user and state directory. Agent tools that run programs (file converters, scripts) run as that user, confined to `work/` and `files/`.
- **Provisioning** gains two steps after `provision`: `git init` in `repo/` with a first export, and `GitRemote::create` when a remote is configured.

### 4.2 The entity profile

`entity.toml` is the one place that says what this home is. Four independent axes, each a pack:

| Axis | Examples | Carries |
|---|---|---|
| Kind | individual, business, organisation, government body, international body | the starting modules, roles, vocabulary, and how members relate |
| Industry | dental, engineering, law office, restaurant (today's nine) | records, pages, workflows, looks |
| Geography | Iran, a Gulf country, an EU country | providers, currency, calendar, tax and invoice rules, legal texts, lane (ADR 0029) |
| Language | fa, ar, en, and more | direction, wording, translations (ADR 0028) |

A pack stays what it is now: files that seed and never overwrite. The pack format gains a `kind` and a `geography` field so `karb pack apply` can refuse a mix that does not fit.

### 4.3 The work graph

One module, `work`, built on generated records and nothing new in the kernel:

| Record | Meaning | Links |
|---|---|---|
| `intention` | what the entity wants, in its own words | has goals |
| `goal` | a measurable outcome with a date and an owner | has projects, reads a metric |
| `project` | a body of work | has tasks |
| `task` | one unit of work, done by a person or by a run | may start a run |
| run (engine) | work a workflow does | belongs to a task, has an owner |

Every record carries `x-agent` marks, so the agent reads the graph through generated reads and changes it through proposals. A person and the agent see the same objects. The project-management spec and the memory-and-goals plan (#786) supply the fields; this document only fixes that they are one graph.

### 4.4 The agent

The pieces on `dev` stay as they are: the gate, runs with an owner, workflows as data, proposals. Four additions, three of which already have a plan:

- **Skills as data** (#785) and **memory** (#786), stored as documents and exported to `repo/skills`.
- **Standing grants** (#789): a person lets one workflow act without asking, inside limits. Stored in `repo/grants` so a grant is reviewable.
- **Tools that run programs**, inside the home's own user and `work/`: convert a file, run a script, read a spreadsheet. Each tool is a command with an autonomy level, like any other.
- **Any modality through the same gate.** The model contract grows from text to parts, and each kind of model gets its own small trait beside `AiProvider`:

```rust
pub enum Part { Text(String), Image(FileRef), Audio(FileRef), Video(FileRef), Model3d(FileRef), File(FileRef) }
pub trait SpeechToText  { async fn transcribe(&self, audio: FileRef, lang: Option<&str>) -> Result<Transcript, CapabilityError>; }
pub trait TextToSpeech  { async fn speak(&self, text: &str, voice: &str) -> Result<FileRef, CapabilityError>; }
pub trait Embedder      { async fn embed(&self, texts: &[String]) -> Result<Vec<Vec<f32>>, CapabilityError>; }
pub trait MediaGenerator{ async fn generate(&self, kind: MediaKind, prompt: &MediaPrompt) -> Result<FileRef, CapabilityError>; }
```

Every call still goes through `AiGate::call`, with a class (`chat`, `speech_in`, `speech_out`, `vision`, `image_gen`, `video_gen`, `3d_gen`, `embed`) and a sensitivity. The gate picks a provider for that class from the home's lane, redacts, holds the wallet, and writes one telemetry row. A provider is one adapter crate. The senses plan (#793) covers reading; generation uses the same shape.

### 4.5 The edges

- **Envelope.** Everything that enters or leaves gets an identity, an origin, a trust level and a content hash (`2026-12-18-envelope-design.md`, #791).
- **Any file.** A file enters as an envelope, a converter tool turns it into something the kernel reads (text, table, image frames), and an importer maps it to commands with a dry run. Export is the reverse. Converters are ordinary programs run as the home's user.
- **Channels.** One port for a place where the entity speaks and listens:

```rust
pub trait Channel { fn id(&self) -> &'static str;
  async fn publish(&self, post: &Post) -> Result<PostRef, CapabilityError>;
  async fn receive(&self, raw: Inbound) -> Result<Vec<ChannelEvent>, CapabilityError>;
  async fn metrics(&self, post: &PostRef) -> Result<PostMetrics, CapabilityError>; }
```

  Bale and SMS move behind it; Telegram, Instagram, Facebook, X and YouTube are new adapters on the foreign lane. Publishing goes through the outbox and, by default, a proposal. `metrics` feeds goals, which is how a channel becomes an income channel the agent can reason about.
- **Any application, through MCP in both directions.** The home serves an MCP endpoint whose tool list is the list `api/commands.rs` already builds for an actor. A call is a command: `Auto` runs, `Ask` becomes a proposal, `Never` is refused, and the caller's token decides the actor. In the other direction, a workflow may name outside MCP servers it is allowed to call; their answers are data, never instructions.
- **Payments and ledgers.** Payments stay behind the existing port. A `Ledger` port adds two things: anchoring the event log's head outside the database (already a parked idea), and receiving or sending value on a chain, for a geography that allows it.

### 4.6 The surfaces

A screen is a view document checked by `check_view`. Each client is a renderer of that document plus a conversation with the agent.

| Client | Shape |
|---|---|
| Web and dashboard | today's SvelteKit build, moving screen by screen onto documents (ADR 0670) |
| Desktop | a Tauri shell around the same dashboard build. It can also start a home on the user's own machine, since the binary and SQLite run anywhere: the on-prem mode for an individual |
| Android | the owner app of the existing spec; a web view of the same screens first, native rendering of the document later, plus what only a phone has (SMS, notifications, camera, microphone) |

### 4.7 Extending by a person or by the AI, without a rebuild

Three tiers, each safer than the next is powerful:

1. **Data.** Records, views, workflows, skills and grants are documents. A new command `record.define` stores a record definition as a versioned document, and the kernel generates its commands and reads as it does for a module's record. The agent proposes; a person approves.
2. **Expressions.** One small, total expression language for conditions and computed fields, evaluated by the kernel with a step limit. No I/O.
3. **Code.** A sandboxed component that can do only what it is handed: read its input and call named commands as its owner. WASM components are the parked option; a program under the home's user speaking MCP is the other. Either way it is a file in `repo/`, reviewed like any change.

Compiled modules stay the way to add a capability that needs the kernel's trust.

### 4.8 Entities above and beside a home

- **Members.** People belong to a home with roles (`2026-12-20-roles-staff-and-accounts-design.md`). An individual's home has one member.
- **Homes that contain homes.** An organisation is a home whose records include its member homes. It reaches them the way the control room does: through their API, with a token each member home issued.
- **Homes that work together.** A command sent from one home to another arrives as a signed envelope and lands as a proposal in the receiver's inbox. Nothing crosses without the receiver's policy saying yes. This one rule serves a supplier and a shop, a ministry and its offices, and two international bodies.

## 5. Order of work

One thing at a time; each stage ends on something that runs.

| Stage | Builds | Done when |
|---|---|---|
| 0 | The open AI lane: the lead follow-up (package F), the chat assistant as a run (package G) | one agent loop on `dev` |
| 1 | The home: `karb home export` and `apply`, the `repo/` layout, `GitRemote` with two adapters, provisioning | a new site is born with a repository; a change made in the dashboard shows as a commit; a commit applied with `--dry-run` shows what it would change |
| 2 | The MCP endpoint over the command list | an outside agent lists tools, runs an `Auto` read, and its `Ask` write appears in the inbox |
| 3 | The `work` module, with memory and goals (#786) and standing grants (#789) | the agent turns an intention into a goal and tasks as proposals, and one workflow runs inside a grant |
| 4 | Envelope (#791), parts and the speech and vision traits (#793), converter tools | a voice note and a spreadsheet each become proposals |
| 5 | The desktop shell, then the Android owner app | the same two screens draw in all four clients |
| 6 | The `Channel` port and the first two outside adapters; `MediaGenerator` | a post is drafted with a generated image, approved, published, and its numbers reach a goal |
| 7 | `record.define`, expressions, the code tier | the agent proposes a new record type and a screen for it, and both work after approval |
| 8 | Kind and geography packs, homes that contain homes, the `Ledger` port | an organisation home sends a command to a member home and sees the answer |

Stages 1 and 2 need nothing that is not on `dev`. Stage 0 is already in flight in the AI lane.

## 6. Decisions for the founder

| # | Question | Options | Default |
|---|---|---|---|
| D1 | Where a home lives | (a) today's state directory with `repo/` and `work/` added; (b) a real login user and `/home/<id>` | (a): it keeps the sandboxing the unit already has |
| D2 | The git remote of an `iran` home | (a) self-hosted, GitHub as an optional mirror; (b) GitHub only | (a) |
| D3 | What goes into `repo/` | (a) definitions only; (b) definitions and content rows | (a) |
| D4 | The first home that is not a business | (a) the founder as an individual; (b) an organisation with two member homes | (a) |
| D5 | The desktop shell | (a) Tauri around the dashboard; (b) a native app per system | (a) |
| D6 | Who may call the MCP endpoint first | (a) the owner's own token only; (b) tokens per outside application | (a), then (b) |
| D7 | The first modality after text | (a) voice in; (b) pictures in; (c) image generation | (a), as in #793 |
| D8 | The code tier | (a) WASM components; (b) a program under the home's user | decide at stage 7 |
| D9 | Which stage this session builds first | stage 1 (the home) or stage 2 (the MCP endpoint) | stage 1 |

## 7. What each part stores about a person

- `repo/`: nothing. A check in `karb home export` refuses a file that holds a field not marked as a definition.
- The work graph: names of members as owners of goals and tasks; erased with the member.
- Memory: covered by #786 and #794.
- Channels: a post's public reference and its numbers; inbound messages follow the envelope's retention rule.
- The MCP endpoint: the caller's token id and the commands it ran, in the event log, with no payload values.

## 8. Not verified

- Behaviour of the parts listed in §3 was read from the source tree, not run.
- Whether `definition.rs` can already accept a record definition after start-up; no command for it was found.
- The pull requests named as open were open when listed on 2026-12-22; their content was read by title and plan, not by diff.
- No provider was checked for speech, image, video or 3D on either lane.
- Tauri and the Android toolchains were not tried against this repository.
