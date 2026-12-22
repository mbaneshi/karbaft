# The cell: one architecture for any person, business, organisation or public body

**Date:** 2026-12-22 · **Status:** accepted by the founder on 2026-12-22 ("Accept the defaults": every default in section 8 stands). Nothing here is built, and no code, host, DNS or provider account changes with this document. Written from the founder's chat of 2026-12-22. **Decision owner:** the founder. The first plan is C1's.
**Box:** all three. Each section names its box.
**Builds on:** `PRINCIPLES.md`, `KERNEL.md`, ADR 0005, 0006, 0009, 0016, 0017, 0019, 0020, 0025, 0029, 0032 to 0043, 0047, 0049 to 0052, FD-24, FD-41, FD-52, FD-53, FD-55 to FD-58, `2026-12-17-ai-native-business-os-design.md`, `2026-12-18-envelope-design.md`, `2026-12-19-multi-brand-multi-market-model.md`, `2026-12-20-roles-staff-and-accounts-design.md`, `2026-12-21-foreign-adapter-contracts.md`, `2026-12-17-android-owner-app-design.md`, `docs/superpowers/plans/2026-12-20-ai-native-primitives.md`, `docs/superpowers/plans/2026-12-20-ui-primitives.md`.
**It does not replace those documents.** It is the map that joins them and names what none of them covers yet. Where a section here and an accepted document differ, the accepted document wins until the founder says otherwise.

## 1. Intent

The founder's words, summarised (2026-12-22): desktop, web, dashboard and Android, for an individual, a business, an organisation, a government and an international body. Each lives in one Ubuntu home, is tracked with git and `gh`, and lands in a private GitHub repository, on our own stack. The system understands each of them and helps with everything they need: tasks, jobs, intentions, goals, projects, workflows. Each gets its own digital-transformation infrastructure: AI-native, agentic, with any model (text, voice, image, video, 3D). It covers any language, geography, industry and culture. It has several income channels (Instagram, Facebook, X, Telegram, YouTube). It understands any input and output, and imports and exports any file. UI, logic and database are configurable and extensible, by a person and by an AI. It reaches payment, blockchain and any outside application.

One sentence: **every entity is a cell, and every cell is the same machine fed different data.**

## 2. Goals, non-goals, anti-goals

**Goals**
- One unit, the cell, that fits a person and a ministry without a second code base.
- A cell's shape (its records, screens, rules, skills) is data that a person or an agent can read, change, version and move.
- A cell's shape lives in git, in a private repository, so it can be tracked, reviewed, rolled back and cloned.
- Four shells (public web, dashboard, desktop, Android) draw the same descriptions.
- Any input becomes a typed, trusted thing the cell can act on. Any output leaves through one door.
- Any model and any kind of content go through one metered gate.
- Cells join into larger cells: departments into an organisation, organisations into a federation.

**Non-goals**
- A date or an order of work. The order of work stays the founder's (FD-42, FD-43). Section 7 gives the dependency order only.
- Choosing providers. A provider is named when a cell needs it (ADR 0029 point 3).
- Prices and plans.

**Anti-goals**
- A second engine for big customers. Size changes configuration, not code.
- A shape that only a developer can change, or only an agent can change.
- A secret, a customer's personal data or a provider key in a git repository.
- A foreign provider reachable from an `iran` cell (ADR 0029).
- An agent that acts above the person it works for (ADR 0051).

## 3. Constraints

- Everything is built in-house as `karb` modules; what we cannot build sits behind an adapter (FD-41).
- Two lanes, fixed when a cell is made (ADR 0029). An `iran` cell keeps Iranian providers on the critical path and loads nothing foreign in what users see.
- Both deploy targets from one binary: `cloud` and `onprem`. The desktop shell in 5.8 is a third use of `onprem`, not a third target.
- Two consumers to enter the kernel, three to freeze (`KERNEL.md`). A kernel change needs the founder's `core-change` label.
- Three boxes (FD-24): engine, control room, customer space. The control room talks to cells only through their API.
- Every write is a typed Command that passes Policy, for a person and for an agent (principles 3 and 8).
- Personal data: retention, audit on export, redaction before a model call.

## 4. Today (read from `dev` at `4bdbcc5`, 2026-12-22)

| Layer | On `dev` | Planned in a document | Not in any document |
|---|---|---|---|
| Cell | One process and one SQLite per site, a systemd unit with its own user and state directory (ADR 0020). Encrypted backup and off-site copy. Provisioning through the host agent and job runner. | Export that writes state back to a manifest (ADR 0017, H1). Export, import and erase across derived data (plan in #794). | A home with a fixed layout. The shape as files in git. A repository per cell. |
| Cells of cells | The control room reads sites through their API. The host agent checks in with signed envelopes (`fleet-proto`). | One control room per brand (multi-brand model). | A cell that owns child cells. Messages between two customer cells. |
| Work model | Job (recurring, once, lanes, progress), Subscription, Proposal and the inbox, Document, Run with an owner and fixed steps, workflows as data. | Skills as data (#785). Memory and goals (#786). Bounded autonomy (#789). | Intention, project and task as records. |
| Agents | The AI gate, the engine with budgets and stop switches, generated reads for agents, the assistant's proposals. | The chat assistant as a run (package G). The lead follow-up (package F). | An agent that plans a goal into projects and tasks. |
| Models and content kinds | Chat with tools through one OpenAI-compatible contract, failover, masking, telemetry. A Persian case set is open (#782). | Senses: documents, pictures, voice, search by meaning (#793). | Generating image, video, sound and 3D. |
| Input and output | Public forms, Bale text, SMS, the outbox. Storage objects. Importers for a course site and licences. | The envelope (spec, plan in #791). Inbound events for foreign providers (foreign adapter contracts). | Receptors for social networks and email. A codec registry for file kinds. MCP at the edge. |
| UI | Definition, Node, Change, Scale, Binding, Action, Composition, View. The page builder. Two dashboard screens drawn from documents behind a switch. | The rest of the dashboard on the tree (#670). The Android owner app (spec, parked). | A desktop shell. A shell contract shared by all four. |
| Logic | Commands and Policy. Workflows of fixed steps. Paths as the only expressions (ADR 0036). | A sandbox for tools an agent writes (AI-native OS spec, C4). | An expression language. |
| Data | Records as Rust structs, with generated schema, forms, commands and agent reads. | Roles, staff and per-record scope (spec). Storage behind a port (#719). | Record types defined at run time. Typed relations. |
| Money and chain | A rial wallet, payment intents, Zibal and ZarinPal. | Money in any currency and payments v2 (#748, open). | A ledger. A chain adapter. |
| Variation | Eight industry packs, the language layer, two lanes, per-site provider config. | Market, locale, language and currency as independent ids (FD-52). The Connections page (ADR 0019). | Market packs and culture packs as data. |
| Income channels | Leads, shop catalogue, booking, CRM outreach drafts. | Publishing to social channels as a `karb` module (multi-brand model, section 2). | The module itself. |

## 5. Design

### 5.1 The cell and its home (boxes 1 and 3)

A **cell** is one entity's whole system: one operating-system user, one home directory, one `karb` process, one SQLite database, one private git repository. A site today is already a cell without the last two.

**Home layout.**

```
~/                      the cell's home; today's state directory becomes this
  genome/               git working tree: the cell's shape, as text
    cell.toml           identity, lane, market, languages, parent (no secrets)
    records/            record types defined at run time (5.10)
    views/              dashboard views and screens (ADR 0047)
    pages/              pages, pieces and the theme (documents, ADR 0043)
    workflows/          workflows as data (ADR 0051)
    skills/             skills and prompt packs (#785)
    grants/             standing autonomy grants (#789)
    packs.lock          the packs applied, with versions
  data/                 never in git
    karb.db             the database
    files/              stored objects
  secrets/              never in git; today's credentials directory
```

**Genome and data are separate on purpose.** The genome is small text, written by few people, worth reviewing: git fits it. Data is large, personal and written all day: the encrypted backup fits it (ADR 0017). Each backup records the genome commit it was taken at, and each genome commit can name the last backup, so "this shape with that data" can always be put back together.

**Sync.** The database stays the source of truth while the cell runs. Two kernel-side moves, both Commands:
- `genome.export`: writes the current shape to `genome/` as canonical text (stable key order, one record per file), then commits with the actor and the cause from the event log. This is the export that ADR 0017 plans; it runs as a Job after a change settles, and on demand.
- `genome.apply`: reads `genome/` and proposes the difference as one changeset the owner previews (the path `karb pack apply` already uses, with `--dry-run`). A pull from the remote never changes a running cell by itself.

So a person edits in the dashboard and git records it; or a person, or an agent in a development session, edits the files, opens a pull request, and the cell applies the merge after approval. Both directions pass the same checks (`check_view`, the Definition table, Policy).

**Remote.** The remote is an adapter with one contract: create a private repository, push, fetch, report status. GitHub through `gh` is the first adapter. A plain git remote on our own host is the second, and it is the one an `iran` cell depends on, with GitHub as an optional mirror (section 3, lanes). The push credential is per cell, lives in `secrets/`, and can write to that one repository only.

**Provisioning.** The host agent's `provision` verb gains three steps: make the home with this layout, make the repository through the remote adapter, write the first commit from the applied packs. Restore is the reverse: clone, restore the backup the commit names, start.

**Invariants, each pinned by a test.** A file under `genome/` never holds a secret, a phone number, a name or message text. `genome.export` of an unchanged cell makes no commit. `genome.apply` of the cell's own export proposes nothing. A cell restored from its repository and its backup answers the same reads as before.

### 5.2 Cells of cells (boxes 2 and 3)

- **Identity.** Each cell has a key pair made at provisioning. Its public key and address are its identity to other cells. `fleet-proto` already signs and checks envelopes with nonces and a lifetime; the same envelope carries messages between cells.
- **Parent and child.** `cell.toml` may name a parent. A parent keeps a registry of its children (the `fleet` module is this registry for the control room today). A parent reads a child only through the child's API, with the reads the child publishes for it. A child's personal data stays in the child.
- **Roll-up.** A parent subscribes to named events of its children and keeps its own summary records. This is Subscription (ADR 0049) across a boundary: the child's outbox delivers, the parent's door admits.
- **Shared rules.** A parent may publish packs (records, views, workflows, policies) that its children apply through `genome.apply`. A child can tighten a parent's policy, never loosen it.
- **Peers.** Two unrelated cells exchange envelopes after each owner accepts the other's key: an order, an invoice, a referral, a request between agencies.

| Entity | Shape |
|---|---|
| Individual | One cell, one owner, no staff. May run on the person's own computer (5.8). |
| Business | One cell, an owner and staff with roles. |
| Organisation | A parent cell with a child per department or branch. |
| Government body | The same tree, deeper, with `onprem` children and policies published downward. |
| International body | Parent and children in different markets and languages; each child keeps its own lane's providers. |

### 5.3 The work model (box 3)

Six words, each one thing, in one chain:

| Word | What it is | Stored as |
|---|---|---|
| Intention | What the owner said they want, in their own words | A record with the source envelope |
| Goal | A measure, a target and a period (#786) | A record |
| Project | A bounded piece of work toward a goal, with an owner and an end | A record, new |
| Task | One step a person or an agent does, with a state and a due time | A record, new |
| Workflow | A repeatable way to do a kind of task: trigger, steps, approval points | Data (ADR 0051) |
| Run and Job | One execution of a workflow; timed work | Engine and kernel (ADR 0031, 0042, 0051) |

The chain is filled by an agent and decided by a person. An intention arrives ("I want more patients from Instagram"). A planning skill proposes a goal with a measure, projects under it, and tasks under each. Each is a Proposal in the inbox. Approved tasks that match a workflow start runs; the rest are assigned to people. Results update the goal's measure, and the morning brief (#786) reports the distance left.

Project and task enter as a module (`work`), not the kernel. Their second consumer is the control room's own work.

### 5.4 Agents (boxes 1 and 3)

Already decided, restated in one place: one loop (the engine), one gate for model calls (ADR 0052), an agent acts for its owner and never above (ADR 0051), a write that needs a person becomes a Proposal (ADR 0037), a skill only narrows what its role may do (#785), memory is facts the owner can see and delete (#786), autonomy above "ask" is a standing grant on one workflow with limits (#789).

What this spec adds:
- **An agent per role, not per feature.** A cell's genome lists its roles (reception, sales, bookkeeping, content). A role is a set of skills, the reads it may use, and its grants.
- **The same conversation on every shell.** Chat in the dashboard, the desktop shell, the Android app and a linked messenger are one thread per person, stored once.
- **Agents that build.** Changing the cell's shape is ordinary agent work: a Change on a page or a view, a new record type, a new workflow, each as a Proposal with a preview. The genome commit names the agent's owner.

### 5.5 Any model, any kind of content (box 1)

The AI contract grows by verbs. Every verb goes through the gate: decide, redact, hold the wallet, call with failover, capture, one telemetry row.

| Verb | In | Out | State |
|---|---|---|---|
| `complete` | messages, tools | text, tool calls | on `dev` |
| `transcribe`, `ocr`, `vision`, `extract`, `embed` | sound, picture, document, text | text, fields, vectors | planned (#793) |
| `speak` | text | sound | new |
| `imagine` | prompt, optional picture | picture | new |
| `film` | prompt, pictures, sound | video | new |
| `shape` | prompt, pictures | 3D model | new |

A provider declares the verbs it offers. A cell's settings say, per verb and per sensitivity, `off`, `local_only` or `online` (the gate's switch, widened). What a model makes is an artifact with its model, prompt reference and source, never a silent overwrite (envelope principle 2). The `cad` module is the first consumer of a 3D artifact.

### 5.6 Any input, any output, any file (boxes 1 and 3)

The envelope spec is the door. This spec adds three registries, all data:

- **Receptor:** how one channel's input becomes an envelope (form, Bale, SMS, Telegram, Instagram, X, YouTube comments, email, a watched folder, an API call, a device).
- **Codec:** how one file kind is read into artifacts and written back (text, table, picture, sound, video, document, drawing, 3D, archive). Import of any file is: admit the original, run its codec, propose records. Export is the reverse, through `envelope.send`.
- **Connector:** an outside application reached through a described contract. MCP is one projection at the edge (envelope principle 8): a cell can be an MCP server for its own Commands, and can call outside MCP servers as tools, each under Policy and the gate.

An untrusted envelope never chooses a tool or a recipient (envelope principle 4). That rule holds for every receptor, codec and connector.

### 5.7 Income channels (box 3)

A `publish` module: a post is a record with one body and a form per channel; a schedule is a run-once Job; sending is `envelope.send` through a channel adapter; replies come back through that channel's receptor into the inbox and the CRM. The shop, booking and payment links attach to a post as Actions. One report reads reach, replies, leads and money per channel, so a goal can be measured against a channel.

### 5.8 UI: one tree, four shells (boxes 1 and 3)

Everything visible is already one tree (Definition, Node, Change, Scale, View, Composition). A **shell** draws that tree on one kind of device and adds what only that device has.

| Shell | Draws | Adds | State |
|---|---|---|---|
| Public web | pages, server-rendered | nothing | on `dev` |
| Dashboard | views | editing, the inbox, chat | on `dev`; screens moving onto the tree (#670) |
| Desktop | views | a cell on the person's own computer, local files and folders, a local model, a tray and hotkeys | new |
| Android | views | SMS gateway, notifications, camera, microphone, contacts, location | spec exists, parked |

**Shell contract.** A shell receives a view tree and the reads it declares, draws from the shared catalogue, and sends Commands. It holds no rules of its own. A shell passes the catalogue's conformance suite (FD-27) before it ships.

**Desktop.** A small Rust window program that starts the same `karb` binary on the machine and shows the same Svelte dashboard in the system's web view. An individual's cell can live there entirely: `onprem` on a laptop. It keeps working with no network, uses a local model through the same contract, and pushes its genome and encrypted backups when it is online. A person who also has a hosted cell pairs the two as parent and child (5.2).

**Android.** As the owner-app spec: a thin client over `/v1`, with device services. Views are drawn from the same tree; the first version may show them in a web view and draw only the device screens natively.

**Configurable by a person and by an agent.** Both edit through Change operations checked on the server. A person uses the builder; an agent proposes the same operations. Nothing a shell shows comes from outside the tree.

### 5.9 Logic: three steps of power (box 1)

| Step | What | Who writes it | Limits |
|---|---|---|---|
| 1. Fixed steps | A workflow of Commands with inputs as paths | owner, agent | on `dev` |
| 2. Expressions | One small typed language for conditions, computed fields, validation, access rules and bindings | owner, agent | total: no loops, no input or output, bounded cost, same answer in every shell |
| 3. Tools | A sandboxed program with declared inputs and outputs | agent or developer, as a Proposal | no network, no secrets, no database; time, memory and step limits (C4) |

One expression language everywhere replaces "paths are the only expressions" by widening it, so a rule written for a form works in a workflow. It is evaluated in Rust, and the dashboard asks the server instead of carrying a second evaluator. Step 3 is the WASM runtime parked in `PARKING.md`; it leaves the parking lot when a second consumer after agent-written report tools exists.

### 5.10 Data: record types as data (box 1)

Today a record type is a Rust struct. That stays for anything with kernel or money invariants. Beside it:

- **A run-time record type** is a Definition of kind `record`, stored as a versioned Document and exported to `genome/records/`. It uses the same `x-` keywords as a compiled record, so forms, Commands, agent reads and intake are generated the same way.
- **Storage.** One table per type: id, version, a JSON body, and generated columns with indexes for the fields marked for search or sort. All SQL stays behind the store port (#719).
- **Relations.** A field of kind `link` names a target type and a cardinality. Links are stored in one link table and checked on write. Citations on single fields (the knowledge-site archetype in `PARKING.md`) are links with a source.
- **Access.** A type may carry a scope expression (5.9), such as "the booking's doctor is the reader". It is applied in the store, for people and agents alike (roles spec, D2).
- **Change.** A new version of a type lists its operations (add a field, rename with an alias, narrow a kind). Stored names stay valid through aliases (FD-58).
- **Promotion.** A run-time type that three cells use unchanged can be promoted to a compiled module without moving its data.

SQLite stays the default. A cell that outgrows one file moves to a second engine behind the same port (`PARKING.md`, "Pluggable database"). Search by meaning is an index inside the cell's own database.

### 5.11 Money and chain (box 1)

Money carries its currency (#748). On top of it: a double-entry ledger as a module, so the wallet, orders, refunds and payouts are postings; payment adapters per market; Moadian for `iran` cells. A chain is an adapter kind with two uses: a payment adapter that settles in a named token, and an anchor Job that writes the event log's head hash to a public chain, which is the outside witness `PARKING.md` asks for. Neither puts customer data on a chain.

### 5.12 Variation: four independent packs

| Pack | Carries | State |
|---|---|---|
| Industry | records, pages, pieces, workflows, skills, vocabulary | on `dev`, eight packs |
| Market | lane, providers, currency, tax and invoice rules, legal pages | new as data |
| Language | texts, direction, typography | on `dev` (language layer) |
| Culture | calendar, week, holidays, number and address forms, tone | new as data |

A cell is `industry × market × languages × culture`, written in `cell.toml`. Packs apply in that order; a later pack can tighten, and the owner's own changes sit on top. `packs.lock` records versions so two cells can be compared.

## 6. What a cell looks like when all of it exists

A dentist signs up. The control room provisions a cell: home, database, private repository, first commit from `dental × iran × fa × ir`. The owner says in chat that half the evening slots are empty. The agent proposes a goal, two projects and nine tasks. The owner approves. A workflow drafts posts; the `publish` module schedules them; replies arrive as envelopes; bookings rise or do not; the morning brief shows the measure. The owner asks for a field on the patient record; the agent proposes a new version of the type; the form, the read and the genome follow. A clinic chain later makes a parent cell and reads each branch's measures. Nothing in that story needed a second code base.

## 7. Slices, in dependency order

Each slice is one issue, one plan under `docs/superpowers/plans/`, and its own pull requests. A slice's plan ends with its own decisions for the founder, and the slice is not built until those are answered. C1's plan is written first (D9).

| # | Slice | Needs first | Kernel |
|---|---|---|---|
| C1 | The home layout and `genome.export` (ADR 0017's export), with the invariants of 5.1 | nothing | small |
| C2 | The remote adapter, a repository at provisioning, the commit-to-backup link, restore from a repository | C1 | none |
| C3 | `genome.apply` as a previewed changeset | C1 | small |
| C4 | The `work` module: intention, project, task; the planning skill | skills (#785), goals (#786) | none |
| C5 | The envelope spine and the receptor and codec registries | #791 | grows |
| C6 | Verbs on the AI contract: senses first (#793), then `speak`, `imagine`, `film`, `shape` | C5 | small |
| C7 | The expression language, used first by Binding and workflow conditions | nothing | grows |
| C8 | Run-time record types, links and scope | C7, #719 | grows |
| C9 | The shell contract; the desktop shell | the dashboard on the tree (#670) | none |
| C10 | The Android shell, first release of its spec | C9 | small |
| C11 | The `publish` module and its first channel adapters | C5 | none |
| C12 | Cell identity, parent and child, roll-up | C2, C5 | grows |
| C13 | Market and culture packs as data; the Connections page | #748 | small |
| C14 | The ledger; a chain adapter and the anchor Job | #748 | small |
| C15 | The sandbox for tools | its RFC (C4 of the AI-native OS spec) | grows |

## 8. Decisions (the founder accepted every default on 2026-12-22)

| # | Question | Options | Default |
|---|---|---|---|
| D1 | What "one Ubuntu home, one private repository" binds to | (a) each cell, as written here; (b) each app's source code (desktop, web, dashboard, Android), one home and repository per app; (c) both | (a). The apps' source stays in this repository as crates and `web/` |
| D2 | The cell's operating-system user | (a) keep today's per-unit user and treat its state directory as the home; (b) a real login user under `/home` | (a) on shared hosts, (b) on a person's own machine |
| D3 | The git remote for an `iran` cell | (a) our own remote first, GitHub as an optional mirror; (b) GitHub only | (a) |
| D4 | Who owns a cell's repository | (a) one organisation account of ours, one private repository per cell; (b) the customer's own account when they have one | (a), with (b) on request |
| D5 | Which way the genome flows first | (a) export only (C1, C2), apply later; (b) both from the start | (a) |
| D6 | The desktop shell's window program | (a) a small Rust program with the system web view, written by us; (b) wait for C9's contract and decide then | (a) |
| D7 | Project and task | (a) a new `work` module; (b) fields on CRM and goals | (a) |
| D8 | The expression language | (a) design our own small one; (b) adopt an existing specification and write our own evaluator | (b), if one fits "total and typed" |
| D9 | The first slice to plan | C1 · C4 · C7 · C9 | C1 |

## 9. Not verified

- Whether today's per-unit user can own a git working tree and push from inside the unit's sandbox.
- The size of a real cell's genome as text, and how often it changes.
- Which providers reachable from an `iran` cell offer `speak`, `imagine`, `film` or `shape`.
- Each social network's terms and interfaces for posting and reading replies; whether each allows one callback address per application (foreign adapter contracts, section 4).
- Whether the system web view on the three desktop systems draws the dashboard the same way.
- Whether SQLite generated columns cover every field kind a run-time record needs.

## 10. Left to the builder

File formats inside `genome/`, the canonical text form, table shapes, the link table's indexes, the envelope fields between cells beyond what `fleet-proto` has, and how each slice is split into pull requests.
