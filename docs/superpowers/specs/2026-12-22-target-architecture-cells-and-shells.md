# Target architecture: one cell per entity, four shells on one contract

**Date:** 2026-12-22 · **Status:** accepted by the founder on 2026-12-22 as the target map ("accept the defaults": T1 to T8 in §9 stand as written). Planning only: this document changes no code. Written from the founder's chat of 2026-12-22. Each numbered part in §6 gets its own plan when its turn comes; part 1, the contract file, is first (T2).
**Boxes:** 1 (engine) and 3 (customer space) for the cell; new clients outside the three boxes for the desktop and Android shells; box 2 (control room) is touched only by federation (§5.9).
**Builds on:** `PRINCIPLES.md`, `KERNEL.md`, FD-52 to FD-57, `2026-12-17-ai-native-business-os-design.md`, `2026-12-18-envelope-design.md`, `2026-12-17-android-owner-app-design.md`, `2026-12-20-roles-staff-and-accounts-design.md`, `2026-12-20-ui-descriptor-design.md`, `docs/superpowers/plans/2026-12-20-ai-native-primitives.md` (#628), the UI primitives program (#670), ADR 0001, 0005, 0006, 0009, 0010, 0014, 0015, 0016, 0017, 0023, 0025, 0027, 0029.
**It does not replace those documents.** It is the map that shows where each one sits and names what no document covers yet.

## 1. Intent

Every entity gets its own digital infrastructure, run with AI: an individual, a business, an organisation, a government body, an international body. The entity reaches it through four surfaces: a public web site, a dashboard, a desktop app and an Android app. Inside, it holds everything the entity works with (intentions, goals, projects, tasks, workflows, jobs), and agents work on the same records as people, from assisted to autonomous.

The founder's requirements, as given:

1. Four surfaces (desktop, web, dashboard, Android), in our own stack, each built in its own Ubuntu home with its own `gh` login and landing in its own private GitHub repository.
2. Five sizes of entity, and each app understands them.
3. The whole work graph of an entity: intention, goal, project, task, workflow, job.
4. Agents with any model and any modality: text, voice, image, video, 3D.
5. Any input and any output: any file for import and export; channels for reach and income such as Instagram, Facebook, X, Telegram and YouTube.
6. Any language, geography, industry and culture.
7. UI, logic and database that a person and an agent can both configure and extend.
8. Payment, blockchain, and integration with any outside application.

## 2. The model in six sentences

1. An entity is a **cell**: one `karb` binary and one database, in the cloud or on the entity's own machine. An individual is a cell of one.
2. A larger entity is a **tree of cells** that talk through signed envelopes (§5.9). Scale comes from more cells, not from a bigger cell.
3. The four surfaces are **shells**. A shell sends commands, draws views and listens to events. It holds no rules of its own.
4. Inside the cell, three planes are **data, not code**: the UI (Definition, Node, View), the logic (workflow, skill, subscription, policy) and the records (record types, relations). This is what lets a person or an agent change the system through the same commands.
5. An agent is an **operator** (principle 8): it uses the commands, permissions and history a person uses, inside an autonomy grant.
6. The cell meets the outside at three edges: the **AI gate** (any model), the **envelope** (any input, output, file or channel) and **adapters** (payment, SMS, channels, chains, other applications).

```
  android     desktop    dashboard     web          <- shells: no rules of their own
     |           |           |          |
  ================= the contract =================   commands in; views and events out
     |
  +-- cell: one binary, one database, cloud or on-prem ---------------+
  |  UI as data        logic as data        records as data           |
  |  agents (one loop, skills, memory)      work graph                |
  |  kernel: event log, commands + policy, jobs, subscriptions,       |
  |          proposals + inbox, documents                             |
  |  AI gate           envelope             adapters                  |
  +-------------------------------------------------------------------+
     |
  federation: person, business, organisation, government, international body
```

## 3. Today

Read from `dev` at `4bdbcc5` on 2026-12-22: `KERNEL.md`, the plans and specs named above, the server's route table and the crate list. Depth inside each piece was not checked (§10).

| Layer | On `dev` | Designed, not built | No document yet |
|---|---|---|---|
| Cell | One binary, one SQLite per site, `cloud` and `onprem`; event log, commands and policy, entity store, module registry, jobs, subscriptions, proposals and inbox, documents | — | Federation of cells (§5.9) |
| Contract | Run-time descriptions for a signed-in user: `GET /v1/commands`, `/v1/schema`, `/v1/views`, `/v1/agent/tools`, `/v1/modules`; the dashboard's API files are written by hand | Kotlin models generated from the API schema (Android design) | One exported, versioned contract file and generated clients (§5.1) |
| Work graph | `leads`, `crm`, `appointments`, `journeys`, `shop`, `knowledge`; runs with an owner and workflows as data (#767) | Goals and memory (plan H11), skills as data (plan H10), roles and staff | Intention, goal, project and task as records; a general party record (§5.3) |
| Agents | The chat assistant with changesets and record proposals; the engine's durable runs, budgets and stop switches; the AI gate (#778); read projection; the redactor; the wallet | One agent loop (package G), bounded autonomy (plan K), the Persian case set (package I), the sandbox (C4, RFC first) | MCP in both directions; agent-to-agent between cells |
| Models and senses | One OpenAI-compatible adapter with failover (AvalAI, local model), text only | `transcribe`, `vision`, `ocr`, `extract`, `embed` (senses, part B) | Generation of speech, image, video and 3D; a model registry by verb (§5.5) |
| Input and output | Intake forms; the outbox (Bale, SMS); storage and uploads; importers for a course site and licences; export (ADR 0017) | The envelope (`envelope.admit`, `envelope.send`, receptors, artifacts); the file module | Channel adapters for social platforms; a converter family for import and export (§5.6) |
| UI as data | Definition, Node, Change, Composition, Scale, View; the page editor; two dashboard screens drawn from documents behind a switch | The assistant's answers as views (stage 6b-3); one descriptor for the catalogue | The view renderer as a package that every shell uses (§5.2) |
| Logic as data | Autonomy per command (`Auto`, `Ask`, `Never`); subscriptions; jobs; workflows as data | Skills as data | Conditions and rules as data; extension code in a sandbox (§5.8) |
| Records as data | A record is a Rust struct with generated schema, form, API and commands | Runtime-defined fields (ADR 0010, not built) | Record types defined at run time (§5.7) |
| Surfaces | Public site (server-rendered); dashboard (SvelteKit, `web/dashboard`); the Bale bot through the hub | The Android app (parked); a module can mount a built browser app (ADR 0027) | The desktop app (§5.4) |
| Language and market | The language layer (Persian, Arabic, English); Jalali dates; nine industry packs; the `iran` and foreign lanes | Many brands, many markets | Other calendars and currencies as display packs; culture and tone packs |
| Money | Zibal and Zarinpal; the prepaid wallet; the shop catalogue | — | A double-entry ledger; chain adapters (§5.10) |
| Identity | Users per instance; phone-code sign-in; end users | Roles, staff and accounts | Sign-in across cells; device pairing (§5.9) |

## 4. Principles this design keeps

- **One-way doors early, two-way doors late.** The contract's names and the envelope's fields are one-way. The choice of desktop framework is two-way.
- **A shell never decides.** Every action is a typed Command; the cell's Policy decides (principle 3). This holds for a person in a shell and for an agent.
- **A primitive enters the kernel from real consumers** (two to enter, three to freeze). Each part below names its first two consumers or stays in a module.
- **Iran first on the critical path.** A foreign model, channel or payment rail is an adapter under ADR 0023 and ADR 0029: an optional, metered, server-side extra for an `iran` site, and a first-class provider on the foreign lane.
- **Personal data stays personal.** Redaction before a model call, retention per record, audit on export. Pixels and audio that hold personal data do not go online (envelope design §4).
- **Built in-house as karb modules** (FD-41).

## 5. Design

### 5.1 The contract: one exported description, generated clients

The cell already describes itself at run time. What the shells need is the same description as a **file per release**.

- `karb contract export` writes one JSON document: every command (name, input schema, autonomy, permission), every record type (schema with its `x-` keywords), every view, every public source, every event name with its payload schema, and the contract version.
- The release attaches the file. A TypeScript client and the view renderer's types are generated from it; a Kotlin client can be generated the same way.
- CI compares the file with the last release's. A removed command or field without a version step fails the build. This is the kernel rule "never break the ABI", checked by a machine.
- A shell declares the contract version it was built for. A cell answers an older shell for as long as that version is supported.

**Lives in:** `crates/server` (the export command) and a small `contract/` package for the generated clients. No kernel change expected. **Consumers at entry:** the dashboard (its hand-written API files move onto the generated client) and the desktop shell.

### 5.2 Shells and server-driven screens

A View is already a Definition, and a view tree is already a Node tree whose facts come from declared reads (ADR 0047). So a screen is data that the cell sends and a shell draws.

- The **view renderer** becomes a package: Svelte components for the catalogue entries, the tree walker, the read provider and the action dispatcher. The dashboard is its first consumer; the desktop and Android shells are the second and third.
- A new screen is then written once, as a view document, and appears in every shell. A module, a pack, a person in the editor or an agent through a changeset can add one.
- A shell adds only what the platform alone can give: on the desktop, files, the tray, hotkeys, the microphone and the screen; on the phone, the SIM, notifications, the camera and contacts.
- Offline: the cell is authoritative (ADR 0015). A shell queues writes with client-made UUIDv7 ids (ADR 0001), so a retry has one effect.

### 5.3 The work graph

One module, `work`, holds the records an entity plans and acts with. They are ordinary records, so every shell, every view and every agent can use them from the first day.

| Record | Holds | Links |
|---|---|---|
| `intention` | What the entity wants, in its own words, with who said it and when | Leads to goals |
| `goal` | A measure, a target and a period (as plan H11 defines it) | Belongs to an intention; read by the heartbeat |
| `project` | A bounded piece of work with an owner and a state | Serves a goal |
| `task` | One action with an assignee, a due time and a state | Belongs to a project; may start or be closed by a run |
| `party` | A person or an organisation the entity deals with | The subject of leads, contacts, bookings, tasks |

- An assignee is a person or an **agent in a role** (`Actor::agent_in_role`), never more than its owner holds.
- A workflow run can be attached to a task, so "who did this and under whose authority" has one answer in the event log.
- `workflow`, `run`, `job`, `subscription` and `proposal` already exist or are in flight (#628); `work` adds no second executor.
- `party` generalises what `crm` holds today as `contact`. Its second consumer is appointments (the person booked) and its third is roles and staff.

### 5.4 The desktop shell

A Tauri 2 application: a Rust shell around the same Svelte code and the view renderer.

- **Remote mode:** the shell signs in to a cell in the cloud or on a mini PC, as a paired device.
- **Local mode:** the shell starts `karb` itself on the loopback address with a database in the user's folder. The laptop is then an on-prem cell: it works with no internet and keeps the data with its owner. A local model is reached through the same OpenAI-compatible contract, and the AI gate's `local_only` setting applies.
- **Working with files and folders:** the user grants a folder; files enter through the envelope; an agent's work on them runs under the same proposals and autonomy grants as everything else.
- **Voice and screen:** captured by the shell, admitted as envelopes, understood by the senses.

### 5.5 Any model, any modality

The `ai` capability grows from one verb to a small closed list, each metered and each decided by the AI gate (deny, local, online):

| Verb | In | Out |
|---|---|---|
| `complete` (exists) | messages, tools | text, tool calls |
| `embed` | text | vector reference |
| `transcribe` | audio | text |
| `see` | image or document | text, fields (covers vision, OCR, extraction) |
| `speak` | text | audio |
| `draw` | text, optional image | image |
| `film` | text, optional images | video |
| `shape` | text or images | 3D model |

- A provider declares the verbs it serves. A **model registry** (data per site, seeded by the pack) maps verb, lane and sensitivity to a provider order. The gate reads it; nothing else chooses a model.
- Large inputs and outputs travel by reference (a stored object's id), never inline.
- A generated file is an outbound envelope artifact with its model, version and the run that made it, so it can be traced, reviewed and exported.
- 3D uses glTF as the stored form; the `cad` module is its first viewer.

### 5.6 Any input, any output: the envelope, converters and channels

The envelope design stands. Three additions complete "any file, any channel":

- **Converters.** A converter is a registered pair of functions on a receptor type: `decode` (file to artifacts or draft records) and `encode` (records to a file). Import and export are then the same pipeline in two directions, and a new format is a new converter, not a new feature. First set: CSV and spreadsheet, PDF, image, audio, WXR (WordPress), vCard, iCalendar, glTF.
- **Channels.** A channel adapter implements three things: receive (to `envelope.admit`), send (from `envelope.send`) and, for a publishing platform, publish (a post, a reel, a video) with its result and its metrics read back as envelopes. Each channel is a provider crate behind the trait. Bale and SMS are the first two; Telegram, Instagram, Facebook, X and YouTube follow on the lane their site is in.
- **Income per channel.** A sale, a lead or a booking carries the envelope it came from (`caused_by`), so income by channel is a read over records, not a separate tracker.

### 5.7 Records defined at run time

Today a record type is compiled in. To let a person or an agent add one:

- A `record_type` row holds a Definition (JSON Schema with the checked `x-` keywords) and a version. Defining one is a command, `record_type.define`: `Ask` for an agent, so it arrives as a proposal with a preview.
- Rows of such a type live in one kernel table with a JSON column, with generated columns and indexes for fields marked as queried. This is ADR 0010's shape extended from fields to whole types; no EAV.
- The kernel generates for a runtime type what it generates for a compiled one: create, update and delete commands, validation, revisions, read projection from `x-agent`, and a default table view and form view.
- Typed relations between records (a reference field with a target type and a cardinality) are part of the Definition. The engines knowledge site is the consumer already parked for this.
- A compiled type and a runtime type are the same thing to a shell and to an agent. A runtime type that proves itself in three sites can be promoted to a module.

### 5.8 Extension by code: one sandbox

One isolation mechanism serves two needs: a tool an agent writes (C4 in the AI-native OS design) and an extension a third party ships.

- WebAssembly components on `wasmtime`, with no ambient authority: no network, no file system, no clock beyond what the host passes in.
- The host offers a short list of functions: `submit` a command (so autonomy, proposals and the event log apply), run a declared read, read an envelope's text projection.
- Fuel and memory limits per call; the run's budget pays for it.
- A tool is stored as a versioned document with its declared inputs, outputs and permissions. A person approves it before its first use.
- This un-parks the WASM plugin runtime in `PARKING.md` for a named consumer. It changes ADR 0016 ("never writes code"), so it starts with the RFC that C4 already asks for.

**Applications outside the cell** connect through MCP in both directions:

- *The cell as a server:* commands become tools (through `submit`), declared reads and views become resources. Any MCP client, including a desktop assistant, can then operate a cell within a role.
- *The cell as a client:* an outside MCP server is registered as a connection. Its tools appear as commands of an external kind, `Ask` by default, and what they return enters as envelopes with `external` trust.

### 5.9 Federation: from one cell to a tree

A larger entity is several cells with a declared relation.

- **Cell identity.** Each cell has a key pair. A parent cell signs a child's membership; the child stores the certificate.
- **Calls between cells.** A cell sends another cell an envelope that carries a command and its signature. The receiving cell admits it through `envelope.admit` under its own policy: it runs, becomes a proposal, or is refused. There is no second trust path: federation is envelopes, commands and proposals between cells.
- **Roll-up reads.** A record marks the fields a parent may read, in the way `x-agent` marks fields for an agent. A ministry sees the totals its offices publish, not their rows.
- **People across cells.** A person's own cell is their home. Membership in another cell is a role grant there, proved by a signed assertion from the home cell or the parent. This replaces the parked Kanidm item with a mechanism of our own, and it is how the accountant with five clients signs in once.
- **Devices.** A shell is paired to a user on a cell with a QR code and a revocable token (Android design).
- **Replicas.** A laptop cell and its cloud copy are one cell in two places. First step: one writer at a time with a lease and log shipping, which the event log already allows. Hybrid logical clocks and merge rules come later (ADR 0015).
- **A large cell.** When one cell outgrows a single SQLite file, the second database engine parked in `PARKING.md` returns. All SQL already sits behind storage ports (#719).
- **Agent to agent.** An agent in one cell asks another cell's agent by sending an envelope; the answer is an envelope. Each side stays inside its own autonomy grant.

### 5.10 Money and chains

- **Ledger.** A double-entry ledger primitive enters with its second consumer (the wallet is the first; shop orders or invoices the second). Integer minor units with a currency code (ADR 0003).
- **Payment rails** stay adapters behind the existing trait: Zibal and Zarinpal on the `iran` lane, others on the foreign lane.
- **Chains**, behind one adapter trait, for three separate uses:
  1. *Anchoring:* the head hash of the event log is written to a public chain on a schedule. This answers the parked item "sign the event-log head outside the database" with public tamper evidence, which a government or international cell can show to a third party.
  2. *Settlement:* a stable-value token as one more payment rail.
  3. *Credentials:* a cell's certificate or a person's role assertion published as a verifiable credential.
- No chain is on the critical path: a cell works fully without one.

### 5.11 Language, geography, industry, culture

- Market, locale, language and currency stay independent ids (FD-52).
- Display packs add calendars (Gregorian, Hijri beside Jalali), number forms and currency display. Stored data does not change (principle 5).
- An industry pack already carries pages and looks. It grows to carry record types (§5.7), views, workflows, skills and the model registry's defaults, so "a clinic in Shiraz" and "a law office in Berlin" are two packs on one engine.
- A culture pack carries tone, forms of address and prompt packs for the skills.

## 6. Order of work

Each part is a vertical slice with its own plan and its own real consumer. Part 1 comes first because every shell depends on it; after it the homes in §7 work at the same time.

| # | Part | Home | Needs | First real consumer |
|---|---|---|---|---|
| 1 | The contract file and generated clients (§5.1) | engine | nothing | the dashboard |
| 2 | The agent foundation, already in flight (#628): one loop, skills, memory and goals, bounded autonomy | engine | nothing | karbaft.ir |
| 3 | The `work` module and `party` (§5.3) | engine | roles and staff | karbaft.ir's own projects |
| 4 | The view renderer as a package; the desktop shell, remote mode then local mode (§5.2, §5.4) | dashboard, desktop | 1 | the founder's own laptop |
| 5 | The envelope's phases, then senses, then converters and channels (§5.5, §5.6) | engine | 2 | one thin path through Bale (already chosen) |
| 6 | Runtime record types, the sandbox, MCP (§5.7, §5.8) | engine | 2 | the knowledge-site archetype; one generated report tool |
| 7 | The Android shell (§5.2) | android | 1, 4 | the SMS gateway (#356) |
| 8 | Federation, the second engine, anchoring (§5.9, §5.10) | engine | 5, 6 | karbaft.ir's control room and its customer cells |

The founder's order inside the AI lane stands: platform, then senses, then heartbeat.

## 7. Homes and repositories

One Ubuntu user per lane on the build machine. Each home has its own clone, its own `gh` login, its own build folder and its own agent session, so builds do not contend and a session touches only its lane.

| Home | Repository | Builds |
|---|---|---|
| `kb-engine` | `mbaneshi/karbaft` (exists) | the cell, modules, providers, the contract export |
| `kb-dashboard` | the same repository, `web/dashboard` (default) | the dashboard and the view renderer package |
| `kb-web` | `karbaft-web` (private, new) | themes, packs and site packages for public sites |
| `kb-desktop` | `karbaft-desktop` (private, new) | the Tauri desktop shell |
| `kb-android` | `karbaft-android` (private, new) | the Android shell |

- A shell repository depends on a **contract version**, never on engine source.
- The rules of `docs/operations/work-plan.md` apply in every home: one branch and one pull request per piece of work, one merger.
- A setup script creates the users, the clones and the build folders. It is run by the founder; it is not part of this document.

## 8. Kernel impact

Stated per part so that each can be judged on its own (FD-57):

| Part | Kernel change |
|---|---|
| Contract export | None expected: it reads the registries |
| `work`, `party` | None: a module on the SDK. `party` is proposed for the kernel at its second consumer |
| View renderer, desktop, Android | None |
| Model verbs | The `ai` capability trait grows; the gate gains the registry read |
| Envelope, converters, channels | As the envelope design states; converters and channels are registrations |
| Runtime record types | New kernel storage and generation; a one-way door (stored data), so it needs an ADR |
| Sandbox | A new host boundary; RFC first (changes ADR 0016) |
| Federation | Cell keys, signed envelopes, roll-up marks; an ADR per one-way door |
| Ledger | A new primitive at its second consumer |

## 9. Decisions (the founder accepted the defaults T1 to T8 on 2026-12-22)

| # | Question | Options | Default |
|---|---|---|---|
| T1 | Is this map accepted as the target, with each part still needing its own plan? | yes · yes with changes · no | yes |
| T2 | Which part does a builder take first? | the contract file (§5.1) · the `work` module (§5.3) · the desktop shell (§5.4) | the contract file |
| T3 | Android shell technology | Tauri 2 mobile with a Kotlin plugin for SMS and notifications · Kotlin and Compose, as the Android design chose | Tauri 2 mobile, so the dashboard code and the view renderer are reused |
| T4 | Where the dashboard lives | stays in the engine repository with its own home · its own private repository | stays, because it ships inside the binary |
| T5 | Un-park the WASM runtime for the sandbox (§5.8)? | yes, RFC first · not yet | yes, RFC first |
| T6 | Un-park the Android app and cross-cell sign-in (§5.9)? | yes, in the order of §6 · not yet | yes, in the order of §6 |
| T7 | Social channels on an `iran` site | optional server-side extras through a foreign relay (FD-21) · foreign lane only | optional extras, with Bale and SMS as the Iranian path |
| T8 | New private repositories and the homes of §7 | create them now · create each when its part starts | when its part starts |

## 10. Not verified

- The "On `dev`" column of §3 comes from the repository's documents and route table, not from reading each implementation.
- No outside research was done for this draft: Tauri 2 on Android (maturity, foreground services, store rules), `wasmtime` on the mini PC target, the publishing APIs of each social platform, and which Iranian providers offer the verbs of §5.5.
- GitHub issues were not read; issue numbers are quoted from the documents that cite them.
- Whether the run-time descriptions of §5.1 already cover events and public sources was not checked.
