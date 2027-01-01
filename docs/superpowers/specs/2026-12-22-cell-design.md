# The cell: one digital home for every entity

**Date:** 2026-12-22 · **Status:** draft for the founder (issue #807). Design only: nothing here is built, and no code, server, DNS or provider account changes with this document. The founder asked for plans of K1 and K3 on 2026-12-22: `docs/superpowers/plans/2026-12-22-cell-home-and-repository.md` and `docs/superpowers/plans/2026-12-22-run-time-record-types.md`. No other keystone gets a plan until the founder has answered the table in section 12.
**Asked for by the founder on 2026-12-22**, in chat. His words are kept in section 1.
**Box:** all three. The engine gains primitives, the customer space becomes the cell, the control room becomes the registry of cells.
**Builds on:** `PRINCIPLES.md`, `KERNEL.md`, FD-52 to FD-58, ADR 0005, 0006, 0009, 0010, 0014, 0015, 0016, 0017, 0020, 0022, 0025, 0029, 0032 to 0050, `2026-12-17-ai-native-business-os-design.md`, `2026-12-20-ai-native-primitives.md` (#628), `2026-12-18-envelope-design.md` (#575), `2026-12-19-multi-brand-multi-market-model.md`, `2026-12-17-android-owner-app-design.md`, `2026-12-20-roles-staff-and-accounts-design.md`, `2026-12-21-foreign-adapter-contracts.md`.
**Gives one map to, and does not replace:** #589 (autonomous digital workspace), #592 (sovereign digital entities), #593 (business as a codebase), #594 (governed self-extension), #381 (personal digital OS), #538 (organisation architecture), #539 (agentic architecture), #537 (module architecture), #459 (MCP server), #324 (unified inbox), #323 (data in and out), #326 (goals and a background agent).
**Proposed decision records:** ADR 0808 (the cell's home and repository), ADR 0809 (record types at run time), ADR 0810 (the device protocol).

## 1. Intent

The founder's request, shortened and in his order:

- Web, dashboard, desktop and Android, for an individual, a business, an organisation, a government and an international body.
- Each one on its own Ubuntu home, tracked with `gh` and landing on GitHub as a private repository, on our stack.
- Each app understands its owner and helps by AI with everything the owner needs: tasks, jobs, intentions, goals, projects, workflows. Each owner gets its own digital-transformation infrastructure: AI-native and agentic.
- Any model and any medium: text, voice, image, video, 3D.
- Any language, geography, industry and culture.
- Many income channels: social networks, messengers, video platforms.
- Any input and output, any file, as import and export.
- UI, logic and data are configurable and extensible, by a person and by the AI.
- Payment, blockchain, and integration with any application.
- In the spirit of an AI desktop app, an AI co-worker and an agent infrastructure, but for any business, any work, any person, any entity.

This document treats that as an engineering problem and answers three questions: what does it reduce to, what of it exists on `dev`, and what is built next.

## 2. The reduction

"Anything" is reachable only when it is a small closed set of primitives in the kernel, plus open sets that arrive as data. Each "any" in section 1 maps to one primitive:

| "Any…" | The closed primitive | The open set, as data |
|---|---|---|
| entity | **Cell**: identity, boundary, state, policy, agents | cell kinds, organisation shapes |
| input and output | **Envelope**, through a receptor (in) or an actuator (out) | receptors, channels, file types |
| data | **Record** and **Document**, each described by a **Definition** | record types, fields, relations |
| change | **Command** under **Policy**, logged as an **Event** | commands of modules and of run-time types |
| UI | **Node** tree and **View**, edited by **Change** operations | blocks, views, pieces, screens, themes |
| logic | **Subscription**, **Job**, **Run**, expressions, sandboxed code | workflows, rules, skills, tools |
| intention | Goal, project, task, run, measured outcome | goals, measures, autonomy grants |
| model | **AI gate** with one port per medium | providers, models, prompts |
| integration | **Adapter** behind a port, a protocol projection, or a **Device** | providers, MCP servers, devices |
| place and trade | **Pack**: industry × market × organisation type | packs, languages, price books |
| value | **Money** with a currency, one ledger | gateways, chains |

Two rules keep the set closed:

1. A new kind of thing is first tried as data over the existing primitives. A primitive is added only by the kernel rule (two consumers to enter, three to freeze).
2. Every primitive is reachable the same way by a person, an agent, a module and another cell: through a Command. There is no second door.

## 3. Goals, non-goals, anti-goals

**Goals**

- One cell format that fits a person, a shop, a ministry department and a company with branches, differing only in data.
- The whole declarative state of a cell is text under version control, so a cell can be read, reviewed, branched, copied and rebuilt.
- An agent that works toward the owner's goals inside limits the owner set, on every surface the owner uses.
- Any medium in, any medium out, through one door each way.
- New record types, screens, rules and tools without a new binary.
- Desktop and phone as first-class surfaces and as the agent's hands.
- Cells that deal with each other as peers.

**Non-goals of this document**

- Prices, brands and market order. FD-52 to FD-58 and #545 (the go-to-market roadmap) stand.
- A plan for any keystone. Each gets its own plan after section 12 is answered.
- Replacing a module that exists. Modules keep their compiled record types.

**Anti-goals**

- A second write path. Nothing in this design writes state except a Command.
- Personal data in a repository, a log, an event or a prompt that was not redacted.
- An agent action that reaches the outside world above its granted autonomy.
- A foreign service on the critical path of an `iran` cell (FD-21, ADR 0029).
- A shared multi-tenant process (rejected in ADR 0020).

## 4. What stands

This design changes none of these: the hard constraints of `.claude/CLAUDE.md`; the two lanes (ADR 0029); the order of work (FD-42, FD-43) and the founder's order for AI, platform then senses then heartbeat; approvals decided in the dashboard (FD-56); the approver executes (ADR 0025); every production step needs the founder's go; one merger (`release-agent`); kernel changes need the `core-change` label; capabilities are built in-house as karb modules (FD-41).

## 5. Today

Read from `dev` at `4bdbcc5` on 2026-12-22. "Built" means merged; whether it is switched on for a live site was not checked.

| Primitive | State | Where |
|---|---|---|
| Command, Policy, autonomy per command | built; 144 commands in the default build | `core/command.rs`, `core/policy.rs`, `SYSTEM_MAP.md` |
| Event log, hash-chained | built | `core/eventlog.rs` |
| Definition (kinds: block, record, composition, view) | built | `core/definition.rs`, ADR 0032 |
| Record store | built for compiled types: one table per type with `id`, `data` (JSON), `version`, `search_key` | `core/entity/mod.rs` |
| Record types at run time | not built; ADR 0010 accepted fields at run time, not types | |
| Document (versions, revert, keep) | built for pages and the theme | `core/document`, ADR 0043 |
| Node, Change, Composition, Scale, View | built; two dashboard screens draw from documents behind a switch | ADR 0033 to 0047, 0670 |
| Job (recurring, once, lanes) | built | `core/jobs`, ADR 0031, 0042 |
| Subscription | built | `core/subscription`, ADR 0049 |
| Proposal and the inbox | built | `core/proposal`, `core/inbox.rs`, ADR 0037 |
| Read projection for agents | built for `lead` and `shop_product` | ADR 0050 |
| Run with an owner, workflows as data | built (#767) | `crates/engine` |
| AI gate, one door for a model call | built (#778); text only | `core/capability/gate.rs` |
| Skills, memory, goals, bounded autonomy | plans in draft pull requests #785, #786, #789 | |
| Envelope | designed; code parked (#575); plan in draft pull request #791 | |
| Capability ports | `ai`, `sms`, `messenger`, `payments`; storage | `core/capability` |
| Money with a currency | in pull request #748 | |
| Languages | built (Persian, Arabic, English, translations) | ADR 0028 |
| Packs | nine industry packs; `pack apply` adds what is missing | `packs/`, `server/src/pack.rs` |
| Export of state to text | not built; ADR 0017 accepted it. Engine workflows, agents and prompts are already text files in the data folder | `crates/engine/src/config.rs` |
| A cell's process | one process and one SQLite per site, a systemd template unit, a dynamic user `karb-<site>`, state in `/var/lib/karb/<site>` | `deploy/karb.service`, ADR 0020 |
| Provisioning | the host agent and the job runner make a site from a request (FD-48) | `crates/agent`, `deploy/karb-job-runner` |
| Signed messages between hosts | built: Ed25519, check-in and signed commands, outbound mode | `crates/fleet-proto`, `crates/agent/src/outbound.rs` |
| Staff roles, end users | roles as rows with one seeded role; end-user sign-in by phone; no per-record scope | roles spec, `core/end_user.rs` |
| Desktop app, Android app | not built; the Android design is a draft | |
| Protocol projections (MCP) | not built; `/v1/commands` lists every command an actor may run | `server/src/api/commands.rs` |
| Code written by the AI | not built; ADR 0016 says the agent does not write code | |

The table is the argument of this document: most of the closed set exists. What follows is the remainder.

## 6. Architecture

```
Surfaces    public site · dashboard · desktop app · Android app · messengers · voice
            every surface speaks three things: Commands, View documents, one event stream

Edge        envelope door (admit, send) · sign-in · protocol projections (MCP)

Agents      one run loop · skills · memory · goals · AI gate · sandbox · devices
(engine)

Kernel      Command/Policy · event log · Definition · records · documents · Node/View/Change
            Job · Subscription · Proposal/Inbox · actors and roles · money

Modules     site, leads, crm, shop, appointments, knowledge, journeys, licenses …
            new: work (goals, projects, tasks) · org · ledger · assets

Adapters    models · SMS · messengers · social channels · payments and chains · storage · git · devices

Cell home   one Linux user · SQLite · files · a git repository · a systemd unit

Control     registry of cells · provisioning · fleet health · billing
room
```

**The cell.** A cell is one entity's instance: today's "site" with a kind (`person`, `business`, `organisation`, `public_body`, `network`), a lane, a market, languages, a key pair, and an optional parent cell. Everything an entity owns lives in its cell. Nothing in the kernel names a kind: a kind selects packs and defaults.

**Surfaces are thin.** A surface holds no business rule. It shows View documents the cell serves, sends Commands, and listens to one stream. A screen made once works on every surface that has a renderer.

**Agents are operators** (principle 8). An agent is an actor in a role, acting for the person who switched it on, never above that person.

## 7. The seven keystones

Each keystone is one program with its own plan. Each ends with a test on one real cell.

### K1. The cell's home and its repository (ADR 0808)

**What.** Every cell has a home with one layout, and the declarative part of its state is text in a git repository inside that home.

```
<home>/
  cell.toml      id, kind, lane, market, languages, parent, public key
  data/          the SQLite database and stored files          (never in git)
  repo/          a git work tree                               (declarative state)
    modules.json                          which modules are on
    definitions/<type>.json               the shape of each exported record type
    records/<type>/<id>.json              one row of a reviewed type: {"id", "type", "data"}
    settings/<group>.json                 a saved settings group from the reviewed list (the theme is one)
    translations/<lang>/<type>/<id>.json  translations of exported rows
    HEAD.json                             the event log's head: sequence number and hash
    later, each with its own slice: workflows/ skills/ grants/ views/ ext/ media.lock packs.lock
  work/          the agent's workspace: files in progress, size-capped
```

The `repo/` layout above is the one `karb home export` writes (branch `claude/home-export`, built by the session of pull request #811). This document follows that build; section 14 lists what changed here because of it. Pages, posts and pieces are rows under `records/`, named by id, so a changed address never renames a file.

**The database stays the truth while the cell runs; the repository is its projection.** Two flows keep them equal:

- **Out.** Three steps, each with only what it needs. The site's process writes the files (no git, no network). A second unit, run as the home's user, commits them (no network). A third pushes with the home's own deploy key. The commit's author is the home. The message names what changed by type and id, never a value. Trailers carry the event log's sequence number and hash and the kind of actor (person, agent or job), never a person's name, so git history and the event log can be checked against each other and no personal value reaches a remote. A commit is made a few minutes after a change, at most one in five minutes (the default for K1-2). A push that fails changes nothing for the site and is tried again; the control room shows each home's last commit and last push.
- **In.** A commit that arrives from outside (a merged pull request, a file a person edited) is read by `repo.pull`, turned into Change operations and record writes, and placed in the inbox as one proposal with a preview. The approver executes it. The next `repo.sync` must then write nothing: export after import is a fixed point, and a test holds it.

**What is exported is a reviewed list, never "everything but".** A record type or a settings group is written only if it is named on the export's list, and a listed type with a retention rule or intake fields is refused: the rule a pack's seed rows already follow. **What is never exported:** a row of a type that holds personal data, a secret, a provider key, wallet balances, payments, sessions, the event log, and the bytes of a stored file (only its hash and size). Serialisation is deterministic (sorted keys, one object per file), so a change is a small diff.

**The remote is a port.** `GitRemote` has two adapters at first: `local` (a bare repository of ours, on the host or on a second host of ours so that a copy lives off the host; the default for an `iran` cell) and `github` (a private repository per home, for a `foreign` cell and for the founder's own cells). One key per home: each home holds a deploy key that can write only to its own repository, so a key can be revoked and a lost one exposes one home. No token that reaches every repository is stored on a host. A mirror from `local` to `github` is an optional, server-side extra (FD-21).

**Erasing a person from history.** The repository holds no row of a type with a retention rule and no secret, and commits hold types and ids only. A definition can still name a person (a page that carries a staff member's name). That is content the owner published: the owner changes the page, and when a person asks to be erased from the history too, the operator rewrites that home's repository and its remotes. Because each home has its own repository, the rewrite touches one home.

**What a repository gives.** A branch is a safe copy of a business change: a new pricing page or a new workflow is tried on a branch, shown on a preview cell, and merged. A cell is rebuilt from `repo/` plus a restored `data/`. A new cell is a fork of a template repository plus a pack. Issues on the remote can mirror the `work` module's tasks, as an optional extra.

**The Linux account.** Today a cell runs as a dynamic user. With `work/` and a git checkout it needs a stable owner. Default: a named system user `k-<name>` whose home is `/home/k-<name>`, mode 0700, an ordinary Ubuntu home as the founder asked. The unit keeps its limits and its hardening; two lines change: it runs as that user, and it sees only its own home (`ProtectHome=tmpfs` with `BindPaths` to that home), so one home cannot read another. The job runner cannot write under `/home` today (#332); the slice that creates homes changes that, and proves create and adopt with a backup, a smoke test and a roll-back.

**Builds on:** Documents (ADR 0043), Definitions, `pack apply`, changesets, the translations import, ADR 0017.
**Done when:** on one cell, every approved dashboard change of a page appears as a commit; a pull request that edits a page arrives in the inbox with a preview and applies on approval; a fresh cell built from the repository renders the same pages.

### K2. One agent loop, with skills, memory and goals

**What.** The founder's order (platform, then senses, then heartbeat) as already planned. This document adds only the shape of intention:

```
intention  ->  goal  ->  project  ->  task  ->  run  ->  outcome
(any envelope)  (measure, target,      (owner,   (journal,  (measured,
                period, budget,         due)     budget)    fed back to the goal)
                autonomy grant)
```

A new module `work` owns `goal`, `project` and `task` as ordinary records, so they get commands, forms, agent reads and the inbox for free. A run links to the task it serves. A goal carries its autonomy grant in the L0 to L5 vocabulary (FD-56): what the agent may do toward it without asking, within a budget and a period.

**Builds on:** the AI-native primitives program (#628), packages F and G, and the plans in #785, #786 and #789.
**Done when:** on the founder's own cell, one goal with a measure produces a morning brief with up to three proposals for seven days, and one standing grant lets one workflow act without asking inside its limits.

### K3. Record types at run time (ADR 0809)

**What.** A person or the assistant adds a record type as data. The kernel creates its table, commands, form, list, agent reads and intake from the Definition, with no build.

- **Storage.** The same shape compiled types use today: one table per type with `id`, `data`, `version`, `search_key` and the stamps. A field marked `x-index` gets an expression index on its JSON path, as reference fields have today. No entity-attribute-value tables.
- **Names.** Run-time types live under one reserved name, `cell`, so they can never collide with a module's type. Until module-qualified names are built (ADR 0022) the stored name is `cell_<type>`; `cell.<type>` becomes canonical with them. A renamed type or field keeps its old name as an alias for ever (FD-58).
- **Generated surface.** `<type>.create`, `.update`, `.delete` (`Ask` for an agent), `.read` and `.find` from `x-agent` fields, `.intake` from `x-intake` fields, a form and a list from the existing `x-` keywords. `x-index` and `x-intake` are new keywords in the checked table of ADR 0032; compiled types state the same two things as constants today.
- **Evolution.** Adding an optional field is free. Any other change is a new Definition version with a list of migration steps, checked by a dry run and run as a job. The Definition is a Document, so it has history and revert.
- **Relations.** `x-ref` exists, with a check on save and a guard on delete. It gains a reverse lookup an agent and a view can use.
- **Expressions.** One small pure language: paths, comparison, arithmetic, boolean logic, a short list of functions, a step limit, no loops and no input or output. It serves computed fields, validation rules, `x-show-when`, view filters and workflow conditions. One evaluator in Rust, used by the server and compiled for the dashboard.
- **Scope per record.** A role may be limited to its own records, decided on the server from the signed-in identity, as the roles spec states.

**Builds on:** Definition, the record store, read projection, the roles spec, #691 (metadata-driven records research).
**Done when:** on one cell, the owner adds a type "contract" with four fields and a relation to a contact in the dashboard; it has a form, a list, an intake form on a page and an agent read; a field is renamed and old rows still read.

### K4. Envelope, channels and a gate for every medium

**What.** The envelope design stands as written (#575, #791). This document adds three things.

- **A channel is one port.** `publish(content, profile)` out, signed push events in through the inbound relay of the foreign adapter contracts, and `profile()` for limits (length, media, rate). Every network in section 1 is an adapter of this one port. Each published item carries a tracking id, so a lead, a booking or an order that follows is linked to the channel that brought it, and income per channel is a measure a goal can use.
- **The AI gate gains one capability per medium**, each metered through the wallet and routed by the site's mode (`off`, `online`, `local_only`):

| Capability | In | Out | Canonical stored form |
|---|---|---|---|
| `chat` (built) | text, tool results | text, tool calls | message |
| `embed` | text | vector | asset derivation |
| `transcribe` | audio | text with times | asset derivation |
| `speak` | text | audio | asset |
| `see` | image, document page | text, fields | asset derivation |
| `extract` | any file | typed fields against a Definition | proposal of a record |
| `draw` | prompt, references | image | asset |
| `film` | prompt, images, audio | video | asset |
| `shape` | prompt, images | 3D model (glTF) | asset |

- **Import and export are mappings as data.** An importer is a file reader plus a mapping from columns or fields to a Definition. The assistant proposes the mapping, and the type itself when none fits (K3); a person approves. Export of everything a cell owns stays a principle (ADR 0017).

**Builds on:** the envelope spec, the assets design, the foreign adapter contracts, #359, #324, #323, #623.
**Done when:** on one cell, a voice note and a photo of an invoice arriving through a messenger each become a proposed record; one post is published to two channels and a lead that follows names its channel.

### K5. Devices (ADR 0810)

**What.** A desktop computer or a phone joins a cell as a **device**: a principal with its own key that offers capabilities and dials out to the cell.

- **Pairing.** A signed-in person shows a one-time code or a QR in the dashboard; the device sends its public key with it. The person sees the capabilities the device offers and grants a subset.
- **Capabilities.** Named and versioned: `files` (inside granted folders), `shell` (confined), `browser`, `screen`, `input`, `notify`, `sms.send`, `sms.read`, `camera`, `microphone`, `location`, `contacts`. A device says which it has; the grant says which the cell may use.
- **One door.** The engine reaches a device through one command, `device.call`, so policy, autonomy, proposals, budgets and the event log apply as to any command. The result returns as an envelope (K4), so what a device reads is untrusted data, never an instruction.
- **Transport.** The device opens the connection, as the host agent's outbound mode does: signed check-in, signed commands, signed results. No inbound port, no VPN on the device. A call queues with an expiry while the device is away.
- **The apps.** One desktop app and one Android app, each a shell that holds the device runtime and shows the dashboard's own build. The desktop app can also run a cell on the same machine, which is the `onprem` target on a laptop. A phone's SMS and notification access need native code in either case.

**Builds on:** `fleet-proto` signing and the outbound mode, the Android design, #589, #337, #342, #356.
**Done when:** the founder's laptop and phone are paired to his cell; a run reads a file from a granted folder on the laptop after approval; the phone sends one SMS from its SIM and reports a heartbeat.

### K6. Sandbox and protocol projections

**What.** Two ways a cell gains a tool that nobody compiled in.

- **Sandboxed code.** A tool is a WebAssembly component with declared inputs and outputs, a step and memory limit, no network and no files. Its only way out is `submit` on a declared list of commands. Its source, built hash and manifest live in `ext/` of the cell's repository (K1). Switching one on is a proposal with its test results attached. This changes ADR 0016, so it starts with an RFC and a spike on the mini PC target, as the AI-native design says (part C4).
- **Projections.** Outward, the cell's command list is served as an MCP server: same actor, same autonomy, same log. Inward, an MCP server or an OpenAPI description is registered as a tool source. Its tools enter as commands of an `external` class, `Ask` by default, and everything they return is untrusted data.
- **The last resort.** An application with no interface is driven through a device's `browser` or `screen` capability (K5).

**Builds on:** #594, #459, #590, the extension ladder of the master reference.
**Done when:** one generated report tool runs under the limits on a mini PC; an outside assistant lists and proposes a command through the projection and the proposal appears in the inbox.

### K7. The cell network, the ledger and chains

**What.**

- **Cells as peers.** A cell has a key pair and an address. A message between cells is a signed envelope admitted under the receiver's policy. The control room keeps an optional registry for discovery. An organisation is a tree of cells: a child's policy can only tighten its parent's, and a parent reads from a child only what the child's read projection offers. One person in many cells signs in once through the registry (ADR 0014's later step).
- **One ledger.** A module `ledger` keeps a double-entry journal on the money type with a currency (#748). The wallet becomes an account in it. Posted entries are immutable and reversed, never edited (ADR 0011).
- **Chains.** A chain is an adapter of the payment port: an address per invoice, confirmations as inbound events, the same intent and reconcile path as a gateway. A second use is anchoring: the event log's head hash is published at intervals so a third party can check a cell's history was not rewritten, which is the open item in `PARKING.md` and what a public body needs for audit. Lane rules decide which chain and whether any.

**Builds on:** #592, #538, `fleet-proto`, the foreign adapter contracts, #609, #329.
**Done when:** two cells exchange a signed order and an invoice; a parent cell reads a branch's totals and nothing else; one payment arrives through a chain adapter on a `foreign` cell.

## 8. Across the keystones

- **Packs compose.** A cell's starting state is `engine + industry pack × market pack × organisation-type pack`, then the owner's changes. A market pack carries language, calendar, currency, tax rules, formats and the providers of that market. Culture is data in the market pack: calendar and holidays, forms of address, content norms. A pack is a repository a cell forks from (K1).
- **Identity.** A person is a user in each cell they belong to; the registry links them. A device and a cell are principals with keys. An agent is an actor in a role with an owner.
- **Privacy boundary.** Personal data stays in `data/`. It is redacted before a model call, kept out of events, logs and the repository, and exported only by its owner's command.
- **Offline.** A device queues Commands with their versions and replays them; the server stays authoritative (ADR 0015). A cell on a laptop or a mini PC keeps working with no network and syncs its repository later.
- **Size.** A person's cell is small and mostly idle: a unit that starts on the first request lets one host carry many. A large organisation is many cells, and a single very large cell moves to a second storage engine behind the storage port (#719) when one is measured to need it.
- **Money.** Every model call, message and stored byte is metered through the wallet, as today. A device's SIM and a chain fee are metered the same way.

## 9. Where each request lands

| The founder asked for | Lands in |
|---|---|
| web, dashboard | built; Views on the tree continue (ADR 0670) |
| desktop, Android | K5 |
| individual, business, organisation, government, international body | cell kinds; organisation as a tree of cells (K7); packs (section 8) |
| each on one Ubuntu home, a private repository | K1 |
| understand the owner; tasks, jobs, intentions, goals, projects, workflows | K2 |
| AI-native, agentic | #628 (built in part), K2 |
| any model; text, voice, image, video, 3D | the AI gate's capabilities (K4) |
| language, geography, industry, culture | the language layer (built), market and industry packs (section 8) |
| income channels and social networks | the channel port (K4) |
| any input and output, any file, import and export | envelope and mappings (K4) |
| configurable, extensible UI | Definition, Node, View, Change (built); run-time views (K3) |
| configurable, extensible logic | workflows as data (built), expressions (K3), sandbox (K6) |
| configurable, extensible data | K3 |
| by a person and by the AI | every item above is edited through Commands and proposals |
| payment, blockchain | payment port and money (#748), ledger and chains (K7) |
| integration with any application | adapters, projections (K6), devices (K5) |

## 10. Order

```
now      K2 continues in the AI lane (packages F, G; plans H8 to H12, K)
next     K1  the home and the repository        small, unlocks review, branching, rebuild
         K3  record types at run time           unlocks "any data" and most of "any logic"
then     K4  envelope, channels, media          the senses
         K5  devices                            desktop and Android
later    K6  sandbox and projections
         K7  network, ledger, chains
```

K1 and K3 do not wait for each other. K5 needs K4's envelope for results. K6's sandbox stores its tools in K1's repository. K7's ledger needs #748.

**First proof.** The founder's own cell (FD-55: Karbaft is its own first autonomous organisation). Each keystone's "done when" is run there first, then on one person's cell and one business's cell.

## 11. One-way doors

Three choices in this design live in stored data or a wire format and are hard to change later. Each has a proposed record:

| Record | Decides | Why it is one-way |
|---|---|---|
| ADR 0808 | the layout of a cell's home and repository, and the two flows | every cell and every tool reads the layout |
| ADR 0809 | how a run-time record type is stored and named | stored rows and names live for ever (FD-58) |
| ADR 0810 | how a device registers, offers capabilities and takes work | devices in the field keep speaking it |

Everything else in this document sits behind an interface and can be decided late.

## 12. Decisions for the founder

| # | Question | Options | Default |
|---|---|---|---|
| C1 | Is "cell" the name, and does it replace "site" in new text? | cell · space · keep "site" | cell; old names stay valid (FD-58) |
| C2 | The Linux account of a cell | a named user `k-<name>` with the home `/home/k-<name>` · a static user with a home outside `/home` · today's dynamic user with a state directory | `/home/k-<name>`, mode 0700, the unit bound to its own home only |
| C3 | The default git remote | `local` for `iran`, `github` for `foreign` and the founder's own · `github` for all · `local` for all | the first |
| C4 | What the repository holds | the reviewed list the export has today (pages, posts, pieces, the catalogue and booking set-up, settings with no secret, translations) · definitions only | the reviewed list, as built |
| C5 | Which comes first after K2 | K1 then K3 · K3 then K1 · both at once in two sessions | both at once |
| C6 | The desktop shell | one shared shell for desktop and Android · a shared desktop shell and a native Android app | decide by a one-week spike of each on the founder's devices |
| C7 | Run-time types: who may add one | owner only · owner, and the assistant by proposal · any role with a permission | owner, and the assistant by proposal |
| C8 | Sandboxed code (changes ADR 0016) | RFC and spike now · after K3 and K4 · not yet | after K3 and K4 |
| C9 | Chains | payment adapter and anchoring · anchoring only · neither for now | neither until a `foreign` client or a public body asks |
| C10 | The first cell outside the founder's own | a person · a clinic from the dental roadmap · an organisation | a clinic from #545 |

## 13. What this document does not settle, and what was not checked

- No measurement backs any size or speed in section 8; they are design intent.
- Whether a shared shell can hold the Android capabilities the Android design lists (SMS, notification access) was not tested. C6 exists for that.
- The memory cost of a WebAssembly runtime on the mini PC target was not measured. The AI-native design already makes it a gate.
- Which media each configured provider serves, and at what price, was not checked (#359, #527).
- Whether a host inside Iran reaches a foreign git remote reliably was not checked. The `local` default does not depend on it.
- Legal questions for a public body, for minors and for cross-border data are open (#636, #640).
- The open pull requests named in section 5 may have changed since this was written.

## 14. One design from four

On 2026-12-22 four sessions answered the same founder note with four designs: this one (#816), "a home for every entity" (#811), "one engine for any entity" (#813) and "the cell, one architecture" (#814, with the C1 plan in #819). The supervisor session made this document the single design and gave the export to one builder, the session of #811. This section records what that changes and where each other design's own parts live. The other three documents stay as they were written; where they and this one differ, the table says which reading holds or who decides.

### 14.1 What the export build changes in this document

Read from `claude/home-export` at `40c3919` (`crates/server/src/home.rs`, `crates/server/tests/home_export.rs`).

| # | This document said | The build does | Changed here |
|---|---|---|---|
| 1 | `cell.json`, `pages/`, `theme.json`, `settings/` | `modules.json`, `definitions/`, `records/<type>/<id>.json`, `settings/`, `translations/`, `HEAD.json` | K1's layout; ADR 0808 decisions 1 and 2; the K1 plan |
| 2 | a page file named by its slug | every row named by its id | K1; the K1 plan's constraint on names |
| 3 | pages, posts and pieces only | the reviewed list in the export's code (17 record types in pull request #823: content, catalogue and booking set-up, none describing a staff member), and of a type with a `published` field only its published rows; five settings groups (`chrome`, `languages`, `layout`, `site`, `theme`) | K1 "what is exported"; decision C4; K1-4; K1-5 |
| 4 | the log's head only in a commit trailer | `HEAD.json` in the tree, rewritten only when another file changed, and a trailer later | K1 "Out"; ADR 0808 decision 5 |
| 5 | no translations in the tree | `translations/<lang>/<type>/<id>.json` | K1's layout |
| 6 | a small logo or favicon file may go to `repo/media/` | no file bytes in the repository, ever; hash and size only | K1; the K1 plan's constraint on stored files |
| 7 | the command is `karb repo export` | the command is `karb home export` | the K1 plan; "repo" stays the name of the directory, "home" of the command family |
| 8 | `definitions/` holds run-time Definitions only | `definitions/` holds the shape of every exported type | K1; K3 adds run-time types to the same directory |

### 14.2 Where the four designs still disagree

These are the founder's to settle. Until then no session builds on either reading.

| # | Question | Readings | Section 12 |
|---|---|---|---|
| X1 | What "each on one Ubuntu home" binds to | each entity (#811, #813, #814, this document) · each app's source (the reading in #815) | new |
| X2 | The Linux account and path | a named user under `/home/k-<name>` (#811, and now this document's default) · a static user with a home outside `/home` (this document before) · today's unit user and state directory (#813, and #814 for shared hosts) | C2 |
| X3 | When a commit is made | a few minutes after, never more than one in five minutes (#811, and now this document's default) · within a minute of a change (this document before) · once a day and on demand (#819) | K1-2 |
| X4 | The desktop shell | Tauri around the dashboard (#813) · our own small Rust window program (#814) · decide by a spike (this document) | C6 |
| X5 | Sandboxed code | WebAssembly components (this document, #814) · a program under the home's user speaking MCP (#813 offers both) | C8 |
| X6 | The expression language in the dashboard | a second small evaluator checked by shared vectors (the K3 plan) · the dashboard asks the server (#814) | K3-4 |
| X7 | The `ai` settings group in the tree | left out (this document, the build) · included (#819) | K1-4 |
| X8 | Who owns the remote repositories | a new organisation of ours (#811, #814) · not stated here | new |

Settled the same way by all four, and by the supervisor: the site's process never runs git and holds no repository key; the database stays the truth; a change from git arrives only as a proposal; an `iran` cell's remote is ours, with GitHub as an optional mirror.

### 14.3 Where the other designs' own parts live

| From | Part | Lives in |
|---|---|---|
| #811 | `home create` and `home adopt` with backup, move, smoke and roll-back | K1, the plan's Task 6 |
| #811 | three separate units: export, commit, push; one deploy key per home | K1, Tasks 4 and 5; ADR 0808 decision 8 |
| #811 | erasing a person from a repository's history by rewriting that repository | section 8, the privacy boundary |
| #811 | the control room shows each home's last commit and last push | K1, Task 5 |
| #813 | the entity profile: kind, industry, geography, language as four packs | section 8, packs |
| #813 | `intention` as the first record of the work graph | K2 |
| #813 | `Part` and one small trait per medium beside `AiProvider` | K4, the gate's table |
| #813 | the `Channel` trait with `metrics`, so a channel's numbers reach a goal | K4 |
| #813 | the MCP endpoint over the command list, as an early stage | K6; its order is a founder question (it needs nothing that is not on `dev`) |
| #813 | tools that run programs as the home's user inside `work/` | K6, beside the sandbox (X5) |
| #813 | standing grants as reviewable files (`grants/`) | K1's layout, K2 |
| #814 | each backup names the commit it was taken at, and restore from repository plus backup | K1, a slice after Task 5 |
| #814 | parent and child cells, roll-up through a subscription across the boundary | K7 |
| #814 | the shell contract and the catalogue's conformance suite for every shell | K5 |
| #814 | links with a cardinality in one link table; a scope expression on a type; promotion of a run-time type to a module | K3, after the plan's Task 6 |
| #814 | culture as a fourth pack beside industry, market and language | section 8, packs |
| #814 | a `publish` module for channels | K4 |
| #819 | plans, the engine's files (only when they parse) and the theme package in the tree | K1, slices after the export; today they are outside it |
| #819 | `media.lock`: every stored file an exported row refers to, by both `/media/<id>` and bare-id fields | K1, with the round trip |
| #819 | `--check` with an exit code | K1, the export |
| #819 | five findings on a host step that copies a tree written by the site's user | K1, Task 4: its acceptance list |
| #819 | a stored string that starts with `@` or holds `{{` is read by `pack apply` as a key or a placeholder | K1, Task 2: the reader must escape or refuse them |

### 14.4 What #811 says that this document now holds

The session that built the export listed what its design (#811) says and this document did not. Each is now in the text above, so #811 can close without losing anything.

| From #811 | Now in |
|---|---|
| Home isolation: the home is 0700, the unit runs with `ProtectHome=tmpfs` and `BindPaths` to its own home (§3) | K1 "The Linux account"; ADR 0808 decision 9; plan Task 6 |
| Three units and one deploy key: export, commit and push are separate; a home's key writes only to its own repository; no host-wide token (§5.3, §6) | K1 "Out" and "The remote is a port"; ADR 0808 decisions 5 and 8; plan Tasks 4 and 5 |
| The commit's author is the home; a trailer gives only the actor's kind (§5.5) | K1 "Out"; ADR 0808 decision 5; plan Task 4 |
| Erasure by the operator rewriting one home's repository; the bare remote may sit on a second host of ours (§10, §6) | K1 "Erasing a person from history" and "The remote is a port"; ADR 0808 decisions 8 and 10 |
| Slices: `karb-ctl home create` and `adopt` with backup, smoke and roll-back proven in `deploy/test-ctl.sh`; the control room shows last commit and last push; a host-agent verb `home.create` for the demo form (§8) | plan Tasks 4, 5, 6 and the new Task 6b |

Three contradictions, each with the default this document now takes. They stay the founder's to change (X2, X3, C4).

| Contradiction | Default | Why |
|---|---|---|
| `/home/k-<name>` against a home outside `/home` | `/home/k-<name>` | It is the plain reading of "each on one Ubuntu home", and isolation comes from the mode and the unit's two lines, not from the path |
| A commit at most once in five minutes against within a minute | at most once in five minutes | The files are written at once either way; fewer commits and pushes cost less, and `HEAD.json` still ties each commit to the event log |
| "21 reviewed types" against the export as built | the list in the export's code is the truth: 17 record types and five settings groups in #823, published rows only | A document that repeats a count goes stale; the test that fails on an unlisted type keeps the list honest |

### 14.5 What this session holds locally

Before the export had one builder, this session built its own (`karb repo export`, `status` and `import`) on a local branch, with 11 passing tests. It is not pushed and is not for merge. Two parts of it carry over to Tasks 2 and 3 once the export's pull request is up: the import that turns changed pages and the theme into one changeset proposed by an actor with no permission, and the fixed-point test (export, apply to an empty site, export again, equal trees).

## 15. Ownership: a cell and its sites (D17)

The founder confirmed this on 2026-12-22 as decision D17. Until then this document used "cell" for two things at once: the entity that owns, and the running site. D17 separates them. This section is the contract between the two. Where it differs from an earlier section, this section wins; 15.6 lists the places.

### 15.1 The decision

1. A cell may exist without a site.
2. A cell may own several sites.
3. Who owns a site is a logical fact. It does not depend on where or how the site is deployed.
4. Today's shape is kept during the move: one process and one SQLite database per site (ADR 0020).

### 15.2 The words

| Word | Means | Has |
|---|---|---|
| **Cell** | The owner: one person, business, organisation, public body or international entity | An id, a kind, a name, a parent cell if any, a lane and market, and the list of what it owns |
| **Site** | One deployed unit of the engine | One process, one SQLite database, one address, its own users, settings, records and event log |
| **Home** | Where one site's files live on a host (K1) | `data/`, `repo/`, `work/` |
| **Ownership** | The link from a site to the one cell that owns it | The cell's id, the site's id, a role for the site, the day it began |

A cell is a row in a registry. A site is a running thing. The registry says which cell each site belongs to.

### 15.3 The rules

1. **A cell's id does not come from a site.** It is given when the cell is registered and never changes. No address, host name or site name is part of it.
2. **Zero sites is a valid state.** A cell can be a prospect, a customer waiting for its first site, a person with no site, or a parent body whose members hold the sites. Nothing that reads the registry may assume a site exists.
3. **Several sites is a valid state.** Branches, brands, a public site beside an internal one, a site in each lane. Each site names its role within the cell (for example `main`, `branch`, `shop`).
4. **A site has exactly one owning cell at a time.** A site with no owner is an error the control room reports. Shared work between cells goes through the cell network (K7), never through shared ownership.
5. **Ownership changes only by a recorded transfer.** The transfer names the site, the old cell, the new cell, who approved it and when. It is an audited step in the control room. It moves no data.
6. **Deployment does not change ownership.** Moving a site to another host, changing its address, rebuilding it from its repository or restoring it from a backup leaves its owner as it was. The reverse also holds: a transfer of ownership moves no file and restarts nothing.
7. **The boundary stays the site.** Two sites of one cell do not read each other's database. They talk through the site API with a grant, as any two sites do (FD-24, ADR 0020). Owning both gives the right to ask for a grant; it does not give access.
8. **The lane belongs to the site.** A cell may hold one site in the `iran` lane and one in the foreign lane. Each site follows its own lane's provider and page-script rules (ADR 0029). The cell records its home market; it does not override a site's lane.
9. **The registry is in the control room's box.** Today that is the `fleet` module inside karbaft.ir's own instance, and later a central store (FD-24). The control room reaches a site only through its API. A site learns its owner from the control room and keeps a copy for display; the registry is the truth.
10. **A site works without the registry.** If the control room cannot be reached, every site keeps serving and keeps its own data. Ownership is needed to provision, bill, transfer and report across sites, not to run one.

### 15.4 What stays per site during the move

Nothing below changes for a running site. Each line is today's behaviour, kept.

| Thing | Stays with |
|---|---|
| Process, systemd unit, memory limit | the site |
| SQLite database, stored files, event log | the site |
| Dashboard users, roles and sessions | the site |
| Settings, pages, records, modules | the site |
| The home and its repository (K1), one per site | the site |
| Address and certificates | the site |

A cell with three sites therefore has three homes and three repositories. Each home's `home.toml` carries the cell's id, so the three can be found as one cell's.

### 15.5 The move, in steps that each leave the system working

| Step | What changes | What does not |
|---|---|---|
| **O0, today** | Nothing. Every site is, in effect, its own cell | Everything |
| **O1, the registry** | The control room gets a cell record and an ownership record. Every existing site gets one cell that owns only it | No site is touched; no site reads the registry |
| **O2, a cell without a site** | A cell can be registered before any site exists: a paying customer waiting for provisioning, a prospect the founder chooses to track as a cell | Sites |
| **O3, a second site** | Provisioning a site takes a cell id. A cell can then own two sites | The first site |
| **O4, transfer** | The recorded transfer of a site from one cell to another | The site's data |
| **O5, across sites** | Reports and grants that span one cell's sites, through each site's API | The boundary of rule 7 |

O1 is the only step with a data model. It lives in the `fleet` module, not in the kernel. Each later step needs the founder's go before it touches a production host.

### 15.6 What this changes elsewhere in this document

| Place | Was | Now |
|---|---|---|
| Section 2, "Cell" | identity, boundary, state, policy, agents in one thing | The cell holds identity and policy that span sites. Boundary and state are each site's. Agents run in a site and act for the cell |
| K1 | "the cell's home" | A home is one site's. A cell has as many homes as it has sites, and none when it has no site |
| K7, the cell network | cells talk to cells | Sites talk, each on behalf of its owning cell; a grant names both the site and the cell |
| Packs (section 8) | a pack is applied to a cell | A pack is applied to a site. Which packs a cell's sites should carry is the cell's policy |

### 15.7 Still open, for the founder

| # | Question | Readings |
|---|---|---|
| O-1 | The wallet (FD-20 says one per business) | one per cell, spent by all its sites · one per site, as it is stored today |
| O-2 | People | a person is a user of each site separately, as today · a person is a member of the cell and gets a role in each site |
| O-3 | When a CRM prospect becomes a cell | at payment · at qualification · never automatically; the founder registers it |
| O-4 | The form of a cell's id | a random id with no meaning · a readable handle chosen at registration |
| O-5 | A cell with no site: where its documents and tasks live until it has one | in the control room only · in a small site made for every cell |

This section was written from the decision's words and from the code as read earlier in this document. Nothing in it was built or run.
