# The Home: one AI-native digital home for any person or organisation

**Date:** 2026-12-22 · **Status:** draft for the founder. Nothing in it is built. The founder asked for it on 2026-12-22 after accepting the frame "one home, one grammar, five doors".
**Note (2026-12-22):** five other drafts of the same idea exist as pull requests (#811, #813, #814, #815, #816). This one is pushed as a branch only, as input for the single plan edited under #816. No pull request is opened for it.
**Kind:** umbrella design. It does not replace the designs it builds on. It names the unit they all serve, designs the parts none of them covers, and puts everything in one order.
**Builds on:** `2026-12-17-ai-native-business-os-design.md` (C0 to C4, R, B, A), `2026-12-18-envelope-design.md`, `2026-12-17-android-owner-app-design.md`, `2026-12-19-multi-brand-multi-market-model.md`, `2026-12-08-three-boxes-dashboard-kit-design.md`, `2026-12-08-ui-catalog-design.md`, the UI primitives program (ADR 0032 to 0047), the AI-native primitives program (ADR 0031, 0037, 0042, 0043, 0049 to 0052), ADR 0005, 0006, 0007, 0009, 0010, 0014, 0015, 0016, 0017, 0019, 0020, 0023, 0027, 0028, 0029, `docs/architecture/ARCHITECTURE_BASELINE.md` (K1 to K8), FD-24, FD-41, FD-42, FD-43, FD-52 to FD-58. On the branch `docs/opportunity-atlas-baseline` (not on `dev`): the organisation, agentic-workflow and universal-module architecture documents and their registries.
**Related issues:** #589 (autonomous digital workspace epic), #628 (AI-native primitives program), #575 (envelope), #459 (MCP design), #719 (database independence debt list), #337 (Android RFC), #326 (goals), #380 and #381 (personal AI product and personal OS vision, on hold).
**Boxes (FD-24):** a Home is a customer space, generalised. Each part below names its box.

## 1. Intent

The founder's frame, in his words shortened: desktop, web, dashboard and Android, for individuals, businesses, organisations, governments and international entities; each on one Ubuntu home, tracked with `gh` and landed on GitHub as a private repo; in our own stack; an app that understands its owner and helps by AI with everything they need (tasks, jobs, intentions, goals, projects, workflows); their own AI-native, agentic digital-transformation infrastructure, with any model (text, voice, image, video, 3D); covering language, geography, industry and culture; with many inbound and outbound channels (Instagram, Facebook, X, Telegram, YouTube); understanding any input and output and any file, as import and export; with UI, logic and database that are configurable and extensible by both people and AI; with payment, blockchain and integration with any application. References he named: the Claude app, Claude Cowork, Hermes.

He asked that it be treated as an engineering problem. This document does that: it states what must be true, what exists, what is missing, and in what order the missing parts can be built so that each step is useful on its own.

**Why one design.** Each dimension above already has a document or a registry in this repo. Read one by one, they look like many products. They are one product with one unit. Without naming that unit, every new dimension (a surface, a market, an entity kind) is argued from zero and risks growing its own back end.

## 2. Goals, non-goals, anti-goals

**Goals**
- G1. One unit, the **Home**, serves every kind of entity, from one person to a public body.
- G2. A home belongs to its entity: it runs on a host the entity can name, it is exportable (ADR 0017), and everything that describes how it works lives as files in a private git repository.
- G3. Every surface (web, dashboard, desktop, Android, chat) is a client of the same commands. No surface holds rules of its own.
- G4. The home understands its owner's work (intentions, goals, projects, tasks, workflows) as records, and agents act on that work under approval and bounded autonomy.
- G5. Any model and any modality reach the home through one door.
- G6. Any channel, any file, any payment rail and any outside application reach the home through an adapter behind a fixed contract.
- G7. The shape, look and behaviour of a home can be changed by people and by agents without rebuilding the binary, as far as correctness and safety permit (principle 7, appropriate binding time).
- G8. Language, region, industry and culture are data.
- G9. Large and distributed entities are served by linking homes, not by one giant home.

**Non-goals (of this document)**
- Prices, brand names and dates.
- Choosing vendors or models. The doors make those choices replaceable.
- Rewriting any design listed under "Builds on". Where this document and one of them disagree, section 19 says so and the older one keeps its authority until the founder decides.
- A public marketplace for third-party extensions.
- iOS. The client contract (section 10) leaves it possible.

**Anti-goals (a build that does any of these has failed, even if it works)**
- A second kernel: business rules on a phone, in a desktop shell or in a browser worker.
- A write that does not pass `Commands::run` (K3), whoever asks: a person, an agent, a job, another home, a repository merge, an outside tool.
- Personal data or secrets in git.
- A vendor's shape in the kernel. Adapters live in `crates/providers/<vendor>` or a module (ADR 0023).
- A fork of code per industry, per country or per entity kind.
- A foreign service on the critical path of an `iran` site (hard constraint; ADR 0029).
- Anything unbuilt presented as existing (FD-56).

## 3. Constraints this design keeps

1. **Kernel invariants K1 to K8** (`ARCHITECTURE_BASELINE.md`): one transaction per mutation and its audit event; an append-only, hash-chained log; every mutation through `Commands::run`; agents write only with approval unless a command is `Auto`; commands never call providers, effects go through the outbox; audit payloads carry no personal values; a failed side effect never reverses a committed operation; only the owning module mutates its entities.
2. **Three boxes** (FD-24, FD-33): engine, control room, customer space. Device runtimes are clients, not a fourth box (#589).
3. **One process and one database per business** (ADR 0020); two deploy targets, `cloud` and `onprem`, from one binary.
4. **Modules extend the kernel, never modify it** (ADR 0009); a capability enters the kernel at its second real consumer and freezes at its third (`KERNEL.md`); a kernel change needs the `core-change` label.
5. **Five kinds of integration, one home each** (ADR 0023); platform services are ours, provider accounts ours by default (ADR 0019); build in-house (FD-41).
6. **Two lanes** (ADR 0029): Iranian providers only on every `iran` site; the foreign lane has its own providers and hosts.
7. **Global by design, local by execution, autonomous by evolution** (FD-57); ids for market, locale, language and currency are independent (FD-52); tiers T0 to T8 (FD-53); L0 to L5 is the proposed autonomy vocabulary (FD-56); names that reach stored data stay valid forever (FD-58).
8. **The ten working principles** (approved 2026-12-20), in particular: everything as data where practical (1), one definition and many projections (6), appropriate binding time (7), every proposer passes the command gate (8), constrained expressiveness with no scripting DSL (9).
9. **No dependence on one database** (founder's principle, 2026-12-21; debt list #719). SQLite is the default adapter, not a fixed fact.
10. **Personal data**: retention, audit on export, redaction before any AI call; the privacy line of the envelope design (personal pictures and all voice never go to an online model).
11. **Order of work**: FD-42 with the FD-43 lanes governs. This design does not reorder current work. Section 18 says where each step sits in that order.
12. **Licence**: kernel and server AGPL-3.0; SDK, API and themes Apache-2.0.

## 4. Vocabulary

| Term | Meaning | Existing word it maps to |
|---|---|---|
| **Home** | One entity's running instance: one `karb` process, one database, one blob store, one repository of declared state, and the runtimes paired with it | customer space (FD-24), site or instance (ADR 0020), cell (principles) |
| **Entity** | Whoever a home belongs to: a person, a business, an organisation or one of its units, a public body, an international body | organisation types in `org-types.csv` (27 rows, proposed) |
| **Owner, member** | The people who hold roles in a home | users and roles |
| **Declared state** | Everything that says what the home *is* and how it works: settings, content, definitions, catalogues, workflows, skills, agent roles, policies, links | manifests, packs, documents |
| **Operational state** | Everything that *happened*: people and their data, messages, orders, payments, files, runs, memory, the event log | the database and the blob store |
| **Home repository** | A git working tree holding the declared state as files | (new) |
| **Door** | A fixed contract through which the home deals with one kind of outside thing: models, channels, files, money, hands | capability (ADR 0023 kind 1) and its neighbours |
| **Adapter** | One vendor or protocol behind a door | provider crate, channel module |
| **Surface** | A client a person uses: web, dashboard, desktop, Android, chat | dashboard, public site, Bale |
| **Runtime** | A process outside the home that carries out typed actions for it: a phone, a desktop, a browser worker, a shell executor, an outside tool server | execution environment (#589), host agent |
| **Work graph** | The records that describe the owner's work: intention, goal, project, task, and their links to workflows, runs, decisions and outputs | (new; goals are in the stage 11 plan) |
| **Link** | A declared, signed relation between two homes | (new; group record is org gap G13) |
| **Pack** | Declared state that seeds a home: language, region, culture, industry, organisation | starter packs (`packs/`) |

Fixed terms keep their meaning: *feature* is a business outcome, *capability* is a provider seam in core, *module* is an implementation unit.

## 5. Approaches

**A. Extend karb: one kernel, a few fixed contracts, everything else as data (chosen).** The home is today's customer space with three additions: its declared state as a repository, the doors generalised, and the work graph. Every new dimension becomes data (a pack, a definition, an adapter), never a new back end.
- For: it keeps the one thing the reference products lack, a system of record with a command gate, an audit log, approvals and money. About half of it exists (section 17). One code base serves a person and a ministry.
- Against: the kernel must stay small and general while more leans on it; reaching "any logic" needs a decision on runtime extension (section 12).

**B. Agent-first home.** A general agent with a filesystem, a shell and a messaging gateway is the home (the shape of Hermes Agent and of desktop agent apps). Business functions are tools or outside servers it calls.
- For: fastest path to a personal assistant; everything is a file, so git comes free.
- Against: no shared record model, so two tools disagree about who a customer is; permission is whatever the tool decides; approvals and audit are per tool; it does not hold for a business with staff, let alone a public body. It would also sit beside karb as a second system.

**C. A product per segment or per surface, sharing libraries.** A personal app, a business suite, a government edition, each with its own server.
- For: each can be simple at first.
- Against: the dimensions multiply (entity kinds × surfaces × markets × industries); the anti-goal "a fork per kind" becomes the plan.

**Choice.** A, taking from B the traits that make an agent feel present: it stays running, it is reachable from the owner's messenger, it remembers, it has skills it can revise, it runs on a schedule. Each of those already has a place in karb's designs: the envelope, memory, skills as data, jobs.

## 6. Architecture in one picture

```mermaid
flowchart TB
  subgraph S["Surfaces (clients, no rules)"]
    W["Web and dashboard"]; D["Desktop shell"]; A["Android"]; C["Chat"]
  end
  subgraph H["Home: one process, one database, one repository"]
    AG["Agents and the heartbeat<br/>engine runs, skills, memory"]
    WG["Work graph<br/>intention, goal, project, task"]
    K["Kernel grammar<br/>record, query, command, event,<br/>subscription, job, proposal, policy, definition"]
    ST["State<br/>declared: files in git · operational: database and blobs"]
  end
  subgraph DR["Five doors (contract + adapters)"]
    M["Models"]; CH["Channels"]; F["Files"]; MO["Money"]; HA["Hands"]
  end
  S -->|"commands, reads, change feed"| K
  AG --> K
  WG --> K
  K --> ST
  K --> DR
  HA --> RT["Runtimes: phone, desktop, browser worker, shell, outside tool servers"]
  ST <-->|"export / apply"| G["Private git remote"]
  H <-->|"signed proposals and queries"| H2["Other homes (links)"]
  CR["Control room"] -.->|"provision, upgrade, health"| H
```

Three things are fixed: the **home** (section 7), the **grammar** (section 8) and the **doors** (section 9). Everything else is data on top of them.

| The founder's dimension | Carried by | Authority |
|---|---|---|
| Any entity | Home kinds, organisation model, links | sections 7, 13; organisation architecture (atlas branch) |
| One Ubuntu home, tracked in git | Home, home repository | section 7 (new) |
| Desktop, web, dashboard, Android | Surfaces over one client contract | section 10; Android design |
| Tasks, intentions, goals, projects, workflows | Work graph, engine runs, heartbeat | section 11; AI OS design; stage 11 plan |
| Any model, any modality | Model door | section 9.2; ADR 0052; stage 9 plan |
| Any channel | Channel door | section 9.3; envelope design |
| Any file, import and export | File door | section 9.4; envelope design; stage 8 plan |
| Payment, blockchain | Money door | section 9.5 |
| Integration with any application | Hands door | section 9.6; #589 |
| UI, logic and DB extensible by people and AI | Extensibility ladder | section 12 |
| Language, geography, industry, culture | Packs | section 14 |
| Any database | Storage ports | section 15; #719 |

## 7. Part A: the Home

**Box:** customer space (the home), engine (the code), control room (provisioning).

### 7.1 What a home is made of

1. The `karb` binary at a version the home pins.
2. A data directory: the database, the blob store (`storage/`, or an S3 bucket), the active theme.
3. A **home repository**: a git working tree beside the data directory.
4. Secrets, outside both the repository and the database dump that leaves the host.
5. Zero or more **runtimes** paired with it (section 9.6).
6. Optionally a control room that provisions, upgrades and watches it.

### 7.2 Kinds and hosting forms

`home.kind` takes an organisation-type id (the registry on the atlas branch has 27, from `org:individual` to `org:municipality` and `org:ai-native`; "international body" is not among them and is added with this design).

| Hosting form | Isolation unit | Today |
|---|---|---|
| Shared host, one unit per home | OS user, systemd unit with limits, data directory (ADR 0020) | built (arvan-box) |
| Dedicated Ubuntu server or VM | the same unit, alone on a machine | built (karbaft.ir) |
| On-premises mini PC | the same unit in the entity's office | deploy target exists |
| The owner's own computer | the desktop shell runs `karb` as a child process (section 10.3) | not built |

"One Ubuntu home each" is therefore a property of the unit, not of the machine count: the unit is portable between the four forms (7.7).

### 7.3 Declared and operational state

The split decides what goes to git. Rule: **declared** state is authored, reviewable and carries no personal data; **operational** state is produced by use.

| Store today | Side | Notes |
|---|---|---|
| `settings` groups (site, languages, layout, theme, profile, AI switch) | declared | secrets are never settings values |
| `site_page`, `site_post`, `document`, `document_version` | declared | content; versions already kept (ADR 0043) |
| Definitions, pieces, views, scales | declared | ADR 0032 to 0047 |
| `translation`, wording | declared | ADR 0028 |
| `site_modules` | declared | which modules are on |
| `plan` | declared | seeded archived, as packs do today |
| `roles` (definitions) | declared | membership is operational |
| The engine folder: roles, `policy.toml`, `workflows/<name>.toml`, `prompts/<name>.toml` (ADR 0051); skills (stage 10 plan) | declared | already files on the host, loaded at start and pinned by hash, not written through commands; see 7.5 |
| Module entities that are catalogue-like (products, services, FAQ, knowledge sources, licence catalogue, journey definitions) | declared | each entity states its side (below) |
| `users`, `user_roles`, `end_user*`, sessions, codes | operational | personal |
| CRM contacts, leads, bookings, orders | operational | personal |
| `event_log`, `audit`, `outbox`, `proposal`, `changeset`, `revisions` | operational | history of use |
| `wallet*`, `ledger_entry`, `payment_intent`, `plan_purchase`, `entitlement` | operational | money |
| `storage_object` and its blobs | operational | except media used by declared content (7.4) |
| `ai_invocation`, `agent_message`, `engine_run`, `engine_step`, `engine_approval`, `engine_spend` | operational | |
| Visit and pageview tables, `heartbeat`, `job_state`, `job_once` | operational | |
| Memory (stage 11 plan) | operational | facts about people and the business with provenance |

**How an entity states its side.** `Entity` gains one constant, `STATE`, with values `Declared` and `Operational`; the default is `Operational`. An entity that sets `Declared` may not carry a field of a personal type (today that is `PHONE`, the only one in `crates/core/src/types/`) or a retention rule; a boot check refuses the registration. This is a small kernel change and needs the label.

### 7.4 The home repository

Layout (my call; names may change, the shape should not):

```
home.toml                       id, kind, engine version range, pack references, format version
settings/<group>.json
content/pages/<slug>.json       one page: sections and blocks, text by language
content/posts/<slug>.<lang>.md  front matter + body
content/media/<hash>.<ext>      media used by declared content
content/media.lock              media id ↔ content hash, size, mime
look/theme.json  look/scales.json
definitions/records/<module>.<type>.json     runtime records (section 12)
definitions/views/<id>.json  definitions/pieces/<id>.json
catalog/<module>/<type>/<key>.json           declared entities
engine/                         the engine folder as it is today: roles, policy.toml,
                                workflows/<name>.toml, prompts/<name>.toml
skills/<id>/                    shape per the stage 10 plan
org/units.json  org/roles.json  org/authority.json
connections/<door>/<adapter>.json            later (7.8): configuration and secret *references*
links/<peer>.json                            peer id, public key, scopes
extensions/<id>/manifest.json                extension id, version, hash (section 12)
packs.lock                                   packs applied, with versions
```

**Format rules.**
1. One item per file, named by its natural key (slug, id). The record id (UUIDv7, ADR 0001) is inside the file, so references survive export and apply. For that to hold on an empty home, `create` must accept an id made by the caller: today `<type>.create` takes only the data and the kernel makes the id (`create_in`). The change is an optional, validated id on create, refused if it already exists. It has two consumers (this, and the Android design's queued writes with client-made ids), so it may enter the kernel; it needs the label. The fallback, if the label is not given, is a key-to-id ledger like `pack_seed`, with references written by natural key instead of id.
2. JSON for records, with sorted keys, two-space indent, UTF-8, LF and a final newline; Markdown with front matter where the body is long text. Both validated by the item's Definition.
3. **Export is a pure function of declared state**: no timestamps, no host names, no volatile ordering. Exporting twice without a change gives a byte-identical tree.
4. Media used by declared content is exported as content-addressed files up to a per-file and a total cap; above the cap a pointer (hash, size, mime) is written and the bytes travel with the backup. The caps are the builder's call.
5. Never in the tree: personal data, secrets, tokens, session material, wallet balances, anything from the operational side. A test exports a seeded home and scans the tree for values of personal types.

**This is ADR 0017's export.** The amended ADR (2026-12-07) defines export as "definition and configuration first, then data and assets; secrets excluded; must round-trip through `pack apply`", planned for H1. No export command exists in the server today. The tree of this section is the first half (definition and configuration); `home pack` (7.7) carries the second half. The round-trip rule is kept as a requirement: **an exported tree is a pack in directory form**, so `karb pack apply` on an empty home reproduces the declared state, and the tree's format grows out of today's `pack.json` rather than beside it.

### 7.5 Export, apply and drift

Three commands on the binary (names are my call):

- `karb home export [--check]` writes declared state to the tree. `--check` writes nothing and exits non-zero when the tree differs from the home.
- `karb home apply [--dry-run] [--prune] [--prefer tree|home]` reconciles the home to the tree.
- `karb home status` shows what differs and the last applied commit.

**Apply is a three-way reconcile.** The home stores, per file, the content hash it last applied or exported (`home_applied`). For each item: if only the tree changed, the tree wins; if only the home changed, the home wins and the next export writes it out; if both changed, the item is a **conflict**: nothing is written for it, and it waits in the inbox showing both versions, each choice being a command (the home's waiting conflicts are one more `InboxSource`). `--prefer` resolves conflicts in bulk for scripted use. Deletion happens only with `--prune`, and a record that is referenced fails as it does today (`entity.referenced`).

**Who applies.** Apply is itself a command, `home.apply`, with a dry run that returns the plan: what would be added, changed and removed, and which items conflict.
- From the command line it runs as the system actor, as `pack apply` does: whoever can run it on the host is already the operator.
- From the inbox it runs as the person who approves (ADR 0025: the approver executes).
- An agent, a repository pull or another home never applies. Each files a proposal for `home.apply` through the proposal store, which already requires the dry run it will show. (`Ask` binds agents only, and `Commands::run` answers an agent with `NeedsApproval` without filing anything; filing is the proposer's own step.)

**Every write of an apply goes through `Commands::run`** (K1, K3), so an apply is visible in the event log item by item.

**Not all-or-nothing, and safe to resume.** `Commands::run` holds no transaction across commands, so an apply cannot be one transaction without a kernel change this design does not ask for. Instead: the whole plan is validated first, and nothing is written if any item would be refused; items are then written in dependency order (definitions, catalogue, content, settings); `home_applied` records each item as it lands. An interrupted apply shows in `home status` and completes when run again, because each item is compared by hash.

**The engine folder is the one exception in step 1.** Roles, `policy.toml`, workflows and prompts are files in the site's engine folder today, loaded when the server starts and pinned by hash; they are not written through commands. Export copies that folder into the tree, so its history is tracked. Apply does **not** install it: a difference under `engine/` is reported by `home status`, and installing it stays the operator's step on the host, as today. So a pull can never change what agents may do without a person acting on the host, and a workflow still starts off until a person turns it on (ADR 0051, point 7). When roles, policies and skills become state written through commands (the stage 10 plan; organisation gap G14), they join apply like everything else.

**Packs and apply.** `karb pack apply` keeps its meaning: it seeds and adds only what is missing. `home apply` reconciles a live home. They read the same format (7.4).

**Automatic export.** A job exports after a committed change to declared state, debounced, and commits to the local repository. The commit author is the actor's `sub` (an opaque id; never `username`, a name, a phone or an email), or `system`, or `agent:<role>`; the message carries the command name and the event id. So `git log` is a readable projection of the event log for declared state (principle 6).

### 7.6 Git and the private remote

- **Local git always.** The history is useful with no remote at all.
- **One branch belongs to the home.** The home commits its exports to a single branch (`live`; the name is the builder's) and is the only writer of it. Everything else, by people or by agents, happens on other branches and reaches the home as a commit to pull. **The home never runs a textual git merge**: reconciling is done item by item by `home.apply` (7.5), and git only records the result.
- **A remote is optional and replaceable**: GitHub, or any git host, including a self-hosted forge inside Iran. The home holds a deploy key; the public half is shown once for the owner to add. For an `iran` site the remote is never on the critical path: the home runs the same with the remote unreachable.
- **Push** is an effect, so it runs as a job on the `network` lane with retry, not inside a command (K5, K7). It is a plain push, never forced. If the remote's `live` has moved, the push stops and the remote's head is treated as an incoming commit (next point).
- **Landing changes from the remote.** `karb home pull <commit>` fetches a commit (a branch head, a pull request's head, or a moved `live`) and files one proposal for `home.apply` with that commit, showing the plan ("4 files changed: two pages, one catalogue item, one setting"). The three sides of the reconcile are the common ancestor of that commit and `live`, the commit itself, and the home's current export. When the proposal is approved and applied, the home exports and commits to `live` with the pulled commit as a second parent, so the forge shows the branch as merged and the next push is a fast-forward. A merge on the forge is not, by itself, approval inside the home; the inbox stays the one place where approval is recorded (ADR 0037; envelope principle 6). An owner who wants merges by their own signed commits to apply without a second tap can grant that as a standing grant in the sense of the bounded-autonomy plan; the default is off.
- **Agents propose by branch.** When a remote is configured, a proposal that changes declared state can also be pushed as a branch and opened as a pull request through a forge adapter, so the owner may review it with `gh`. Deciding in either place resolves the same proposal record.

This gives the founder's "track with `gh`, land on GitHub as a private repo" without making GitHub a dependency of running the home.

### 7.7 Lifecycle

| Stage | What happens | Exists |
|---|---|---|
| Provision | The control room's job runner asks the host agent to create the unit and data directory; `home.toml` is composed from packs (organisation, industry, region, language) | provisioning of demo sites exists; composition from four pack kinds does not |
| First run | Owner sign-in by phone code, the first-run checklist | built |
| Pair | Devices and runtimes pair by a code shown in the dashboard; one revocable token per device | designed (Android design) |
| Upgrade | The narrow wrapper upgrades the binary; `home.toml` records the engine range | built for sites |
| Move | `karb home pack --to <public key>` writes one archive: the repository as a bundle, a consistent database copy (`VACUUM INTO`, the way `backup.rs` takes one today), the site's configuration file, and the blob manifest. The whole archive is encrypted to the destination's public key: the destination host makes that key pair and shows the public half, and the private half never leaves it. (Today's off-site backups are encrypted by `deploy/karb-offsite` with `gpg`, to a key whose private half the founder holds off-host; that stays as it is and is not what `pack` uses.) `karb home unpack` restores the archive on the destination, in any hosting form | backup exists; pack and unpack do not |
| Retire | Full export for the owner (ADR 0017), retention applied, the unit removed | export not built |

### 7.8 Secrets and provider configuration

**Today** a home's provider settings and their secret values are in the site's configuration file on the host (read by `crates/core/src/config.rs`), outside the database. There is no secret store and no reference scheme. **Step 1 leaves this as it is**: the configuration file is not part of the tree, and it moves with `home pack` inside the encrypted archive.

**Later**, with the Connections page (deferred to Phase W), a connection becomes declared state: a file under `connections/` that holds configuration and a **reference** to a secret (`secret = "ref:zibal.merchant"`), never the value, with values in a host secret store readable only by the home's OS user.

The format-rule test (7.4, rule 5) scans the tree for secret-shaped values from step 1 on.

## 8. Part B: the grammar

**Box:** engine. The kernel already speaks most of it.

| Word | What it is | Where | Missing for this design |
|---|---|---|---|
| Record | A typed thing with validation and generated commands | `crates/core/src/entity/` | records defined at run time (section 12); `STATE` (7.3); an optional caller-made id on create (7.4) |
| Query | A read an actor may make | read projection, ADR 0050 | scope by unit and by "own records" (organisation gap G5) |
| Command | The only way to write; carries a permission and an autonomy | `command.rs` (`Command`, `ErasedCommand`, `Autonomy`) | a receipt for safe retries (10.1) |
| Event | What happened; names, never personal values | `eventlog.rs`, K1, K2, K6 | a change feed for clients (10.1) |
| Subscription | When an event is committed, run a command | `subscription.rs`, ADR 0049 | subscriptions as data (today declared in code) |
| Job | A schedule plus a command, in lanes | `jobs.rs`, ADR 0031, 0042 | jobs as data |
| Proposal | A command a non-human wants and a person decides | `proposal.rs`, `inbox.rs`, ADR 0037 | proposals from another home and from a repository (7.6, 13) |
| Policy | Who may | `policy.rs`, `auth.rs` | approval policy as data (route, threshold, separation of duties; gap G7) |
| Definition | The one checked description of a type | `definition.rs`, ADR 0032 | record definitions stored as versioned documents |

Everything in the founder's list is a sentence in this grammar. A task is a record. "When a lead is unanswered for two hours, draft a reply" is a job and a command. "The assistant wants to send this, I approve" is a proposal. Because the grammar is closed, a new industry or country adds data, not words.

## 9. Part C: the five doors

**Box:** engine (contracts), providers and modules (adapters).

### 9.1 What every door has in common

This is today's capability pattern, stated once. An adapter:
1. has a stable `id` and lives outside the kernel;
2. implements the door's trait, returns the door's error type, and ships a fake;
3. passes the door's shared contract test (as `capability/contract.rs` does today);
4. declares its **lane** (`iran` or `foreign`, ADR 0029) and whether it is **local** (runs on the home's own machines);
5. is selected per home by configuration, with a failover order;
6. is metered: every call that costs money holds and settles through the wallet;
7. is never called from inside a command; effects go through the outbox or a job (K5).

A door's trait enters the kernel only under the two-consumers rule. Until then it lives in its first consumer.

The sketches below show shape, not final signatures.

### 9.2 Models: any model, any modality

**Today.** `AiProvider::complete(&AiRequest)` is chat with tools; one adapter (`openai_compat`) covers any service that speaks that contract, online or local. The AI gate (ADR 0052, merged) is the single entry for every model call: the home's AI setting (off, on, local only), redaction, wallet hold, failover, one usage row. Agent roles name a model class (`writer`, `cheap`, `vision`, `embed`). The stage 9 plan adds reading documents and pictures, voice, and search by meaning, with the privacy line.

**Design: the unit is a task, not a chat.**

```rust
pub enum ModelTask {   // closed list; a new task is an ADR
    Chat,        // text and tool calls -> text              built
    Embed,       // text -> vector                           stage 9 plan
    Transcribe,  // audio -> text                            stage 9 plan
    See,         // image or document -> text or fields      stage 9 plan
    Speak,       // text -> audio                            new
    Draw,        // text (and image) -> image                new
    Film,        // text (and image) -> video                new, long-running
    Shape,       // text or image -> 3D asset                new, long-running
}

pub struct ModelCall {
    pub task: ModelTask,
    pub class: ModelClass,          // which quality and cost band
    pub parts: Vec<Part>,           // text, or a blob by id and mime
    pub params: Value,              // task-specific, schema per task
    pub sensitivity: Sensitivity,   // from the envelope the input came from
    pub call_id: Uuid,              // idempotency
}

pub enum ModelOutcome {
    Ready(Vec<Part>),
    Pending { ticket: String, poll_after: Duration },
}

#[async_trait]
pub trait ModelProvider: Send + Sync {
    fn id(&self) -> &str;
    fn tasks(&self) -> &[ModelTask];
    fn local(&self) -> bool;
    async fn start(&self, call: &ModelCall) -> Result<ModelOutcome, CapabilityError>;
    async fn poll(&self, ticket: &str) -> Result<ModelOutcome, CapabilityError>;
}
```

- **Routing stays in the gate.** Sensitivity and the home's AI setting decide deny, local or online (the envelope design's `ai_route`); class and task pick the provider order.
- **Long tasks.** `Pending` parks the engine step (`park.rs` already parks and wakes runs) and a run-once job polls. No request waits minutes.
- **Outputs that are files** are stored as artifacts with processor, model, version and cost, with the same standing as an upload (decided 2026-12-18).
- **A model registry as data** (`connections/model/*.json`): provider, endpoint, tasks, class, local, price unit, languages. A model enters a class for a language only after it passes that language's case set (the evaluation runner of #782, open at the time of writing).
- **Wire reality.** The OpenAI-compatible family covers `Chat`, `Embed`, `Transcribe`, `Speak` and `Draw`, so one adapter grows by endpoints. `Film` and `Shape` have no common wire; each vendor is its own adapter behind the ticket contract. 3D results are kept as glTF.
- **Local models** use the same contract. "Local only" must be able to serve at least `Chat`, `Embed`, `Transcribe` and `See` for the privacy line to hold during a cutoff.

### 9.3 Channels: any conversation, any publication

**Authority: the envelope design.** It already fixes the shape: one door (`envelope.admit`, `envelope.send`), trust stamped by the door, artifacts, receptors as data, the outbox as delivery state, protocols as projections. This section adds only what that design leaves open for channels.

| Channel kind | Examples | Direction |
|---|---|---|
| Conversation | Bale, Telegram, WhatsApp Business, Instagram direct, SMS, email, voice call | both |
| Publication | the site's blog, a Bale or Telegram channel, Instagram, X, YouTube, Facebook | out, with replies coming back as feed |
| Feed | comments, mentions, reviews | in |
| Form | public forms, booking | in |

```rust
#[async_trait]
pub trait ChannelAdapter: Send + Sync {
    fn id(&self) -> &'static str;
    fn kinds(&self) -> &[ChannelKind];
    fn limits(&self) -> ChannelLimits;      // rate, size, media types, reply window
    async fn pull(&self, cursor: &str) -> Result<Batch<Inbound>, CapabilityError>;
    async fn send(&self, out: &Outbound) -> Result<Receipt, CapabilityError>;
    async fn publish(&self, post: &Publication) -> Result<Receipt, CapabilityError>;
}
```

- `Inbound` becomes an envelope through `envelope.admit`; the adapter sets no trust field. `send` and `publish` are called only by the outbox worker. `MessengerProvider` (Bale) is the seed of this trait.
- **One thread per contact** across channels comes from `reply_to` links and the Party record, not from the adapter.
- **Publishing** uses the publisher port and channel profiles of the content engine (FD-49); a publication is an outbound envelope whose approval binds the exact text and media.
- **Official interfaces first.** The order of #589 holds: official API, then native capability, then a person-approved hand-off. An adapter does not automate a personal account against a service's rules.
- **Lanes.** Bale, SMS and the site are `iran`. Telegram, WhatsApp, Instagram, X, YouTube and Facebook are `foreign`: for an `iran` home they run on the relay host as optional, metered extras, with store-and-forward so a cutoff delays them and breaks nothing (ADR 0029, FD-21).

### 9.4 Files: any file in, any file out

**Authority: the envelope design and the stage 8 plan** for identity, origin, policy and lineage. New here: the conversion pipeline and export.

**Internal forms** (closed list): `text` (Markdown with structure), `table` (rows and a schema), `image`, `audio`, `video`, `vector` (drawings), `scene3d` (glTF), `data` (JSON), `archive` (a container whose members become children with lineage).

```rust
#[async_trait]
pub trait Importer: Send + Sync {
    fn id(&self) -> &'static str;
    fn accepts(&self, sniffed: &Sniff) -> bool;         // by content, not by extension
    async fn import(&self, blob: &BlobRef, limits: &Limits) -> Result<Vec<Artifact>, ConvertError>;
}

#[async_trait]
pub trait Exporter: Send + Sync {
    fn id(&self) -> &'static str;
    fn formats(&self) -> &[Mime];
    async fn export(&self, source: &ExportSource, format: &Mime) -> Result<BlobRef, ConvertError>;
}
```

- **Import:** admit, identify by content, check (size, type, nesting depth of archives, documents that carry macros), convert **outside the `karb` process** in a confined worker, store artifacts as proposed, then map to records through a proposal that shows a dry run ("add 214 products, change 12"). `Command::dry_run` exists for exactly this.
- **Export:** a command `export.render` takes a query, a record or a page and a format, and stores the result as a file with a share policy. First formats: PDF, CSV and XLSX, DOCX, images, ZIP, ICS, vCard, and the full home export of ADR 0017.
- **"Any file" is honest in this sense:** a file of an unknown type is stored, hashed, labelled and shareable under policy, and visible to agents as metadata only, until an importer exists for it. Nothing is refused for being unknown.
- **Coverage is data:** a registry of importers and exporters with status, grown from real consumers (the price list as PDF or photo; customer and product spreadsheets; WordPress exports from the own-site ports).

### 9.5 Money: rails, one ledger, and chains

**Today.** `PaymentProvider` (`request`, `verify`, `inquire`) with Zibal and ZarinPal; a prepaid wallet with holds and a price list; `ledger_entry`; plans. Money is an integer in minor units with a currency code (ADR 0003).

**Design.**
- **Rails are adapters:** card gateways per market, bank transfer by reference, cash recorded by a person, wallet credit, and on-chain assets. Which rails a home may use is a row of its region pack.
- **One double-entry ledger per home, per currency.** Posted documents are immutable and reversed, never edited (ADR 0011, accepted, not built). Amounts stay integers; an exchange rate is a stored fact with a source and a time.
- **Tax and invoicing are region adapters** behind the ledger. For Iran this is the سامانه مودیان integration, which is a hard constraint for commerce.
- **Chains are two separate things:**

```rust
#[async_trait]
pub trait Anchor: Send + Sync {            // proof, no assets
    fn id(&self) -> &'static str;
    async fn commit(&self, digest: [u8; 32]) -> Result<AnchorReceipt, CapabilityError>;
    async fn verify(&self, digest: [u8; 32], receipt: &AnchorReceipt) -> Result<bool, CapabilityError>;
}
```

  1. **Anchor.** The event log is already hash-chained (K2). Periodically committing its head to an outside witness makes the home's history provable to a third party. The witness can be a timestamping authority, a public chain, or another home over a link. It holds no asset and no key of value. This is the part a public body or an auditor needs.
  2. **Asset rail.** Receiving or paying in on-chain assets is a payment rail like any other, with one difference: signing keys never live in the home's database. The signer is a runtime (a hardware device or a custodian's interface) reached through the hands door, and every signing is a command with an approval.

### 9.6 Hands: any application, any device

**Authority for the idea: #589** (execution environments, the capability protocol, the order of access paths). **Existing code that already has this shape:** the host agent (`crates/agent`: verbs `capabilities`, `job`, `provision`, `status`, `suspend`, `resume`, `ping`) and its wire protocol (`crates/fleet-proto`: an outbound check-in, signed commands with nonces and a clock-skew bound). The Android design chose the same dial-out direction.

**Design: one runtime protocol, generalising `fleet-proto`.**
- A **runtime** dials out to its home, so it works behind NAT and needs no inbound port. It presents a device token, then a `hello` with its kind, version and capabilities.
- The home sends **offers** (`action_id`, capability, input, deadline, the approval it rides on). The runtime answers with progress and a **result** (an observation, and any files as envelopes). Delivery is at-least-once; `action_id` makes it happen once. On the home's side an offer is an outbox row, so backoff, visible failure and retry are today's (K7).
- **A capability lights up a command.** The capabilities are a closed catalogue compiled into the binary (`hands.sms.send`, `hands.call.dial`, `hands.browser.open`, `hands.file.read`, `hands.screen.observe`), each a command with a permission, an autonomy and a side-effect class (reads, reversible write, irreversible, spends money, contacts a person). The registry is filled once at boot (`register_erased` takes `&mut self`), so nothing is registered at run time: a command is `available()` only while a paired runtime advertises its capability, which is what `available()` is for. A runtime cannot invent a command. Policy, proposals, budgets and the audit log apply with no new path and no kernel change.

| Runtime kind | What it reaches | State |
|---|---|---|
| `shell` | registered executors on the host | built as the host agent, for operations only |
| `phone` | SMS, calls, camera, notifications, share target | designed (Android design) |
| `desktop` | granted folders, local applications, screen | not designed in detail (10.3) |
| `browser` | websites with a logged-in session, in an isolated worker | #589, not designed in detail |
| `tool-server` | any application that offers tools over MCP | below |
| `connector` | an official API of an outside service, in-process | pattern exists (providers) |

**Tool projections.** The envelope design's principle 8 holds: a protocol is a projection at the edge, never the shape.
- **Out: the home as a tool server.** `GET /v1/commands` already returns "every command an actor could run" with input schemas and is described in code as the seed of the MCP tool list. The projection maps that list to tools and a tool call to `Commands::run`. **A tool client is paired as an agent of a person, never as the person**: its token resolves to `Actor::agent_in_role(owner, role, allowed)` (ADR 0051, point 2), where `allowed` is chosen at pairing and defaults to read permissions. So K4 holds by construction. A command that is `Auto` runs only if its permission was granted at pairing. One that is `Ask` comes back `NeedsApproval`; the projection then files the proposal through the proposal store and returns "input required" bound to that proposal (the store needs the command's dry run, so a command without one cannot be proposed, and the client is told so). One that is `Never` is refused. Reads come from the read projection. The current MCP revision (2026-07-28) is request and response without session state, which matches commands.
- **In: an outside tool server as a runtime.** Its tools are not known when the binary is built, so they do not become commands of their own. One compiled command, `tool.call {server, tool, input}`, with autonomy `Ask`, reaches them. Which servers and tools it may reach is an allowlist in declared state, with a sensitivity ceiling on what may be sent. What a tool returns is untrusted data and enters as an envelope.
- Agent-to-agent protocols are a later projection of links (section 13).

**Access order** (from #589): official interface, native capability, deep link, registered command line, browser, screen control, hand-off to a person. A hand-off is a normal step state: the run parks, the person does the step, the run resumes.

**Isolation.** A host-side runtime runs as its own OS user with no access to the home's data directory; sessions for outside sites live in that runtime's own vault; what it downloads enters as an untrusted envelope.

## 10. Part D: surfaces

**Box:** engine (the contract), clients outside the three boxes.

### 10.1 One client contract

| Need | Contract | State |
|---|---|---|
| Who am I | session cookie (web); bearer token per device, hashed on the server, revocable. One device store, two pairing kinds: a **device** acts as its person (a person is present: the desktop shell, the Android owner screens); a **tool** acts as an agent of a person (9.6) | cookie built; device tokens designed (Android design, change 1 and 2) |
| What can I do | `GET /v1/commands` with schemas | built |
| Do it | `POST /v1/commands/{name}` with an `Idempotency-Key` | built without the key |
| Read | entities, read projection, views, inbox | built |
| What changed | `GET /v1/events?since=` from the event log (names only; the client then reads) | designed (Android design, change 5) |
| Draw | views and pages as Definitions and Node trees (ADR 0033, 0047) | built for web |
| Files | upload plans, shares, variants | built |
| Generate client types | command **inputs** (already in `GET /v1/commands`) and record shapes from Definitions; outputs stay untyped JSON and clients read again | inputs built; `GET /v1/schema` covers settings groups only; `Command::Output` carries no schema, and typing outputs is a later trait change if a consumer needs it |

**The receipt.** A client sends an `Idempotency-Key`; the API carries it as the command's cause (`Ctx.cause` exists and already reaches the event log). The once-only guard is taken **in the command's own transaction, together with its first event**: K1 makes that the one place every command already passes, so no command's code changes and a crash cannot run an effect twice. A repeat with the same key and input returns "already done" with the event's reference. The outcome itself is not stored, because it can hold personal values; the client reads again. The same key with a different input is refused. This is the effect-key idea the proposal store already uses, moved to where every command can use it. It makes every command safe to retry, which is what an offline queue, a flaky link and a tool client all need. Keys are kept for a bounded time (the builder's call). Kernel change, needs the label.

**Non-browser clients and the same-origin guard.** The guard (`crates/server/src/origin.rs`) already lets a mutating request through when it carries neither `Origin` nor `Sec-Fetch-Site`, as a non-browser client. A bearer token is not an ambient credential, so nothing changes there; a request that carries both a cookie and a bearer token is refused.

**Offline** (ADR 0015 holds: the server is authoritative, no CRDT). A client keeps a working set and a queue of commands with keys; on reconnect it replays the queue in order, then follows the change feed. A stale write fails as today (`entity.conflict` with the current version) and the client asks the person. This is the known pattern of optimistic local changes replayed against an authoritative log.

### 10.2 Web and dashboard

Built (`web/dashboard`, the public renderer). They gain nothing special from this design except the screens for the new parts.

### 10.3 Desktop

A thin shell in Rust (Tauri 2 is my call: it fits the stack rule and ships the system web view rather than a browser) around the **same dashboard build**, plus a local runtime:
1. folders the owner grants, as a `desktop` runtime (a file dropped on the window is an envelope);
2. a global shortcut, a tray entry and notifications;
3. optionally a local model server, registered with the paired home as a `local` provider;
4. later, screen and application control as capabilities;
5. the offline queue of 10.1.

Two modes. **Paired:** the home runs on a server and the shell is a client. **Embedded:** the shell starts `karb` as a child process and the home runs on this computer (hosting form 4). An embedded home moves to a server with `home pack` and `unpack`; the two are never live at once.

Updates are signed and served from our own host.

### 10.4 Android

The existing design stands: a Kotlin capability agent (collector, executor, bridge), dial-out transport, pairing by QR, a local working set, queued writes with client-made ids, one approvals list. Its owner screens may start as the dashboard in a web view and move to native renderers of views as data. The native agent is not optional: SMS, calls and a foreground service need it.

### 10.5 Chat and voice

The owner's linked chat is a verified principal (envelope design). Chat is a surface for capture, approval and the brief, not a second admin. Voice arrives as `Transcribe` and `Speak` on the model door plus a call capability on a phone runtime.

## 11. Part E: the work graph and the heartbeat

**Box:** customer space (data), engine (the loop). A new module, `work`.

### 11.1 Records

| Record | Meaning | New here |
|---|---|---|
| Party | A person or an organisation the home deals with or contains | no: PRIMITIVES row 7, organisation gap G3; needed first |
| `work.intention` | Something someone wants, in their words, with the envelope it came from and who said it | yes |
| `work.goal` | An outcome with a measure, a target and a period | no: stage 11 plan (H11) |
| `work.project` | A bounded effort toward one or more goals, with members and dates | yes |
| `work.task` | A unit of work with an assignee (a person, an agent role or a runtime), a due time, dependencies and a state | yes |
| Workflow | A repeatable definition | no: engine workflows as data (ADR 0051) |
| Run | One execution | no: `engine_run` |
| Decision | A proposal and its answer | no: ADR 0037 |
| Output | A file, a page, a message | no: artifacts, pages, envelopes |
| Memory | Facts with source, trust and expiry | no: stage 11 plan |

So the module adds three records and one link table (`work_link`: from, to, kind), and references the rest. Task states: `todo`, `doing`, `waiting` (for an approval, a person or an outside event), `done`, `dropped`. A task executed by the engine carries its run id.

**Why records and not only agent memory:** they can be queried, permissioned by unit, shown as views (list, board, calendar), synchronised to a phone, exported, and reviewed by someone other than the agent that wrote them.

### 11.2 Understanding the owner

Three sources, in order of authority: the **profile** (the business brain of ADR 0016, widened with organisation shape per gap G11), the **work graph**, and **memory**. An agent reads them through the read projection, so what it may see is decided by policy, not by the prompt.

### 11.3 The heartbeat

The founder's order is platform, senses, heartbeat. The loop, per home, on a job:
1. **Sense:** newly admitted envelopes, tasks that are due, goals behind their target.
2. **Understand:** a skill classifies an envelope into an intention, a task, a reply, or nothing.
3. **Plan:** propose tasks and runs; they land in the inbox.
4. **Act:** approved work runs as engine runs that call commands. Within a standing grant (the bounded-autonomy plan) a workflow acts without asking, inside its limits.
5. **Learn:** facts go to memory with their source; a better wording of a skill is itself a proposal; evaluation results are kept per skill and model.

Each workflow carries an autonomy level from the L0 to L5 vocabulary. The morning brief is a view and one outbound message.

## 12. Part F: extensibility for people and for agents

**Box:** engine.

One ladder for the three things the founder named. The higher the step, the later the binding and the stronger the gate.

| Step | UI | Data | Logic | Changed by | Gate | State |
|---|---|---|---|---|---|---|
| 1. Settings | look, scales, wording | settings | switches, limits | owner; agent proposes | command | built |
| 2. Composition | pages, pieces, views (Node, Change) | catalogue items | workflows, skills, subscriptions and jobs as data | owner; agent proposes | changeset or proposal | UI built; workflows merged; skills planned; subscriptions and jobs are code today |
| 3. Schema | default list and form views from a definition | custom fields (ADR 0010); **runtime records** | **predicates as data** for validation and branching | owner; agent proposes | proposal with a check against existing rows | not built |
| 4. Extension | a mounted browser app (ADR 0027) | — | a **sandboxed component** | a developer, or an agent with a build runtime | review, tests, hash pinned in the repository, approval | app mounts built; components not |
| 5. Module | catalogue entries that pass the conformance suite (FD-27) | compiled entities | a crate | a developer | pull request and release | built |

**Runtime records.** A Definition of kind `record` (JSON Schema with the closed `x-` vocabulary, ADR 0032) is stored as a versioned document. Rows live in one generic table with a JSON column, and declared fields get generated columns and indexes (the approach ADR 0010 accepted). Create, update and delete commands are generated (`ErasedCommand` is documented as serving "runtime-generated" commands), but the registry is filled once at boot, so a definition added while the home runs needs the registry to be rebuilt and swapped. That is a kernel change, carried by step 7's own plan. Reads come from the read projection; default views are derived from the definition (principle 6). The E1 experiment (2026-12-11) found this layer workable at run time and found three limits, which this design keeps as rules: money computations stay compiled; a read permission by row and field is needed (gap G5); a type change must not strand old rows, so a new version of a definition runs a validation sweep and is refused unless every row passes or a mapping is supplied. A runtime record that proves itself in two homes is promoted to a compiled entity (principle 3).

**Predicates as data.** Conditions in workflows and validations are trees of `(field, operator, value)` joined by `and`, `or`, `not`, over a closed operator list. This is data, not a language, so principle 9 holds.

**Sandboxed components.** For logic that data cannot express and that should not wait for a release: a WebAssembly component, written in Rust, compiled outside the home, loaded by the home after its hash is pinned in the repository, its tests pass, and the owner approves. The component can call only the imports the host gives it: a narrow mirror of `core::sdk` reads, and `commands.run` as the invoking actor, so policy applies unchanged. It has no network and no files unless a door grants them, and it runs under limits on time, memory and instructions. An agent can author one as a proposal (source, tests, built artifact); it never applies itself. This reverses a parked item and touches principle 9 and ADR 0016 point 6; it is decision D1 and is not needed before step 7 of section 18.

**"Any UI".** The catalogue is the bounded part: entries, variants, pieces, looks, motion, all as data. The unbounded part is the mounted app: any browser application, served to signed-in users, which the desktop shell and the Android web view also reach.

**People and agents use the same operations.** Both change declared state through the same commands, both produce the same difference in the repository, and both are reversible through versions.

## 13. Part G: scale, from one person to an international body

**Box:** customer space (inside a home), control room (groups), engine (links).

### 13.1 Inside one home

The organisation architecture (atlas branch) lists sixteen gaps, G1 to G16, each with its two consumers. This design adopts that list as the plan for the inside of a home: staff roles and a role editor, membership with invitation, Person and Party, a unit tree, scope by unit and by own records, approval policy as data, money limits by role, delegation, agents shown as members. Governance bodies with quorum (G16) stay parked.

### 13.2 Between homes: links

One home is not enough when the law separates the parts (subsidiaries), when data must stay in a market, when a unit is itself an organisation, or when a person and their business must stay apart.

| Topology | Entity | Homes |
|---|---|---|
| Solo | an individual | one |
| Pair | a person and their business | two, linked `personal-of` |
| Tree | a holding, a franchise, a ministry and its agencies | a parent and children |
| Mesh | a consortium, a marketplace, an international body | peers, often one per market |

**A link** is declared state (`links/<peer>.json`): the peer's id, public key and endpoint; the relation; and, each way, which commands the peer may *propose*, which named reads it may *query*, which event names it may be *notified* of, the highest sensitivity that may cross, and an expiry.

**Messages** are signed and carry a nonce and a time, as `fleet-proto` messages do today. Four kinds:
- `propose`: a command the peer wants run here. It lands as a proposal from the principal `home:<id>`. Whether it waits for a person is decided by this home's policy, as for an agent.
- `query`: a named read, filtered by the link's ceiling.
- `notify`: an event name and an id, no values (K6); the receiver queries if it wants more.
- `reply`.

When one side cannot be reached from outside, it dials out, as runtimes do, or the control room relays without reading.

**No new write path.** Federation is the proposal store, policy and the envelope, pointed at another home. There is no shared database and no join across homes. A parent's dashboard shows a child's numbers through a named link source, the same idea as a public block reading business data only through a named source (ADR 0036), with the time and origin shown.

**Identity.** Users stay per home (ADR 0014). A person in several homes signs in to each; single sign-on arrives when gap G10 has its consumers, with the person's own home or the control room as the identity provider. An agent is named with its home: `agent:<role>@home:<id>`.

**Groups.** The control room keeps a group record of member homes for provisioning and upgrades (gap G13). It consolidates nothing.

### 13.3 What each kind of entity adds

| Entity | Topology | What it needs beyond a business home |
|---|---|---|
| Individual | solo or pair | the work graph, memory, a phone runtime; personal data dominates, so "local only" matters most |
| Business | solo | today's product |
| Organisation | solo, then tree | units, roles, approval policy, delegation |
| Public body | tree, on-premises | approval chains with separation of duties, retention schedules (`retention.rs` exists), sensitivity ceilings on links, local models only, anchoring of the log, a second database adapter for size |
| International body | mesh across markets | a home per market in its lane, links between them, language and region packs per home, a ledger per currency with reporting at a stated rate |

## 14. Part H: language, region, industry, culture

**Box:** customer space (data), engine (the registry and its checks).

| Pack kind | Holds | State |
|---|---|---|
| Language | code, script, direction, digits, plural rules, search-key rules, font coverage | three languages built in as a closed list (ADR 0028) |
| Region | calendar for display, working week, currency and its format, tax adapter, legal trust marks, phone and address formats, allowed rails, allowed providers by lane, holidays | not built; Jalali display exists |
| Culture | tone, formality, greetings, guidance for images and examples, things to avoid | not built |
| Industry | records, catalogue, pages, skills, workflows, vocabulary | nine starter packs exist (`packs/`) |
| Organisation | units and roles for an organisation type | registry on the atlas branch, proposed |

**Composition order**, later wins: engine defaults, language, region, culture, industry, organisation, then the home's own repository. Ids follow FD-52 (market, locale, language and currency are independent) and FD-58 (stable forever).

**Opening the language list.** A language becomes a pack that must pass a conformance suite before it can be chosen: font coverage for its script, direction in every catalogue entry (the UI catalog's conformance suite is defined over brands × modes × widths), digits, and search-key rules (ADR 0004 for Persian). Storage is unchanged: UTC instants and integers, with calendars and digits only at display (ADR 0002). This amends ADR 0028 and is decision D4.

## 15. Part I: storage

**Box:** engine. **Authority:** the founder's principle of 2026-12-21 and the debt list #719 (storage ports per owner, strangler migration, a second adapter as proof, contract tests).

For this design:
1. New parts (the `work` module, runtime records, receipts, `home_applied`) are written against the module database abstractions (`Db`, `Read`, `Tx`), not against `sqlx` directly, so they add nothing to the debt.
2. The second adapter's first consumer is the large home (a public body, a big organisation).
3. Search is its own port: text search and the embedding index of the stage 9 plan sit behind one `SearchIndex` contract.
4. Blob storage already has two adapters (local, S3).

## 16. Trust and governance, as design requirements

These hold for every part above.
1. **One gate.** A person, an agent, a job, a repository merge, another home and an outside tool all write through `Commands::run`. There is no second door.
2. **Approval is one record** in one inbox, whatever surface shows it and whatever protocol carries it.
3. **Autonomy is per workflow and bounded**: a level, limits, a list of every action taken, and one switch that stops it.
4. **Data carries its label.** Sensitivity and retention travel with a derivation and can only tighten. The label decides which model may see the data and which link it may cross.
5. **Data and instructions are separate.** What comes from outside (a message, a file, a tool's answer, another home) is data and cannot choose a tool or a recipient. A step that holds private data, untrusted content and an outbound path needs a person.
6. **Every actuator is a closed loop**: a meter, a cap, a trip action and a stop outside the normal queue. This covers model spend, messages sent, runtime actions and payments.
7. **Nothing confined runs in the home's process**: converters, browser workers and components run apart, with only what they are given.
8. **Extensions and skills are pinned.** What runs is what was reviewed: a hash in the repository, a version, tests.
9. **The log is evidence.** It is hash-chained today; anchoring (9.5) makes it provable outside.
10. **A home can leave.** Export, pack and unpack are part of the product, not a support task.

## 17. Where we are

Checked by reading `dev` at `4bdbcc51` on 2026-12-22 and the open pull requests. Nothing was run.

| Area | Have | Evidence | Missing |
|---|---|---|---|
| Home unit | one process and one database per business; two deploy targets; backup | ADR 0020; `crates/core/src/backup.rs` | repository of declared state; pack and unpack; embedded mode |
| Grammar | commands, events, proposals and inbox, subscriptions, jobs, policy, definitions | `crates/core/src/{command,eventlog,proposal,inbox,subscription,jobs,policy,definition}.rs` | receipts; change feed; runtime records; scope by unit; subscriptions and jobs as data |
| Agents | durable runs with an owner, approvals, budgets, parking, workflows as data, the AI gate, the chat assistant with read tools | `crates/engine/src/`; ADR 0051, 0052; `crates/core/src/agent/` | skills as data, memory and goals, bounded autonomy (plans #785, #786, #789, drafts) |
| Work graph | — | — | Party; intention, project, task; the heartbeat |
| Models | chat with tools behind one contract; failover; redaction; local flag | `crates/core/src/capability/ai.rs`; `crates/providers/openai_compat` | tasks other than chat; long-running outcomes; model registry |
| Channels | Bale; SMS with three adapters; outbox with retry | `capability/{messenger,sms}.rs`; `crates/providers/{bale,kavenegar,mellipayamak,smsgate}`; `outbox.rs` | the envelope (plans #791, #793, drafts); every other channel; publisher port |
| Files | blob store, uploads in parts, shares, variants, quota | `crates/core/src/storage/` | envelope identity and lineage; importers; exporters |
| Money | two gateways; wallet with holds; ledger entries; plans | `capability/payments.rs`; `crates/providers/{zibal,zarinpal}`; `wallet.rs` | immutable documents; tax adapters; more rails; anchor |
| Hands | host agent with signed, dial-out commands | `crates/agent`; `crates/fleet-proto` | runtime protocol for phone, desktop and browser; capabilities as commands; tool projections |
| Surfaces | dashboard and public site; Bale chat | `web/dashboard`; `crates/hub` | device tokens; desktop shell; Android agent |
| UI as data | definitions, nodes, changes, scales, bindings, actions, pieces, looks, motion, views | ADR 0032 to 0047 | default views from record definitions |
| Extensibility | settings, composition, mounted apps, compiled modules (14) | `crates/modules/*`; ADR 0027 | schema step; components |
| Scale | — | organisation architecture (atlas branch) | everything in 13.1 and 13.2 |
| Packs | nine industry packs; three languages; Jalali display | `packs/`; ADR 0028; `jalali.rs` | region, culture, organisation packs; open language list |
| Storage | SQLite; local and S3 blobs | ADR 0008; `storage/blob.rs` | storage ports and a second adapter (#719) |

The registries on the atlas branch describe the target, not the state: of 132 agent rows 12 exist, of 102 skill rows 2, of 32 workflow rows 8; of 114 tool rows 90 exist, because those are the commands.

## 18. Order of work

Each step delivers something an owner or the founder can see, and each is planned on its own (a plan per step, by the `writing-plans` route). Steps name where they sit in FD-42.

| Step | What | Depends on | Existing plan | Kernel change | Exit test |
|---|---|---|---|---|---|
| 0 | **Decide what is open.** The five draft plans (#791 envelope and files, #793 documents, pictures and voice, #785 skills as data, #786 memory and goals, #789 bounded autonomy) each end in a decision table | — | those plans | — | the tables are answered |
| 1 | **Home as a repository.** `STATE` on entities; export; three-way apply; local git with automatic commits; optional remote; pull as a proposal; pack and unpack | — | this document, section 7 | three small ones: `STATE` on entities, an optional caller-made id on create, the `home_applied` table | on a scratch copy of the founder's own site: two exports are byte-identical; `pack apply` of the exported tree on an empty home, then an export, gives the same tree (ADR 0017's round trip); a page edit in the dashboard gives one commit naming the actor and the command; a file edit shows in `apply --dry-run` and, applied, in the event log; a packed home unpacked on a second host exports the same tree; the tree holds no personal value |
| 2 | **Client contract and tool door.** Receipts, change feed, device tokens, API schema; the commands projection for tool clients, reads and `Ask` only | 1 (for review in the repository) | Android design changes 1, 2, 5, 6; #459 | the once-only guard with the first event; device tokens | a retried command with one key runs once; a paired tool client lists the commands its actor may run, reads a record, and proposes a page change that appears in the inbox |
| 3 | **Senses.** The envelope's phases; files; documents, pictures and voice; the first importers and exporters | 0 | stage 8 and 9 plans | per those plans | per those plans, plus: a product spreadsheet is imported through a proposal that showed a correct dry run |
| 4 | **Work and the heartbeat.** Party; the `work` module; skills; memory and goals; bounded autonomy; the loop | 0, 3 | stage 10 and 11 plans; package K | Party, if it enters the kernel | a message in the owner's chat becomes an intention, then a proposed task, then, approved, a run with an output linked back to the message; the morning brief arrives |
| 5 | **Surfaces.** The runtime protocol; the Android agent; the desktop shell | 2 | Android design; #589 | none expected | a paired phone sends an SMS from the outbox and shows the inbox; the desktop shell admits a dropped file as an envelope; a command queued offline runs once after reconnect |
| 6 | **Channels.** Publisher port; the first foreign channel through the relay; then the rest by demand | 3 | envelope design; content engine (FD-49); ADR 0029 | none expected | one thread per contact across two channels; one post published to the site, a Bale channel and one foreign channel, each within its limits |
| 7 | **Extensibility.** Runtime records; predicates; components if D1 is yes | 1, 2 | this document, section 12 | generic record store; a registry that can be rebuilt when a definition changes | an owner, or an agent through a proposal, adds a record type; list and form views appear; the definition is a file in the repository; a second home applies that file and gets the same type |
| 8 | **Scale.** The inside of a home (13.1); links; region, culture and organisation packs and the open language list; the second database adapter; ledger documents, rails and the anchor; model tasks beyond chat and senses | consumers | organisation architecture; #719 | several, each with its own design | per item, set when its design is written |

**Where the steps sit.** Steps 0, 3 and 4 are FD-42's AI step in the founder's fixed order (platform, senses, heartbeat). Step 1 is not AI work and serves current priorities directly: a ported own site and a client site each become a reviewable repository, which is what the native-coverage rule and per-client design changes need. Step 2 is partly the Android design's server work. Steps 5 to 8 wait for their consumers.

**First consumer.** The founder's own home, as a person and as a business (FD-55: Karbaft is its own first agentic organisation).

## 19. Conflicts with existing rules, and how this document handles them

| # | Existing rule | What this design proposes | Handling |
|---|---|---|---|
| 1 | WASM plugin runtime is parked (`PARKING.md`, 2026-12-06) | sandboxed components at step 7 | decision D1; nothing before step 7 depends on it |
| 2 | Principle 9: no scripting DSL; level 8 stays in Rust | predicates as data (no language); components written in Rust, bound later | consistent in letter for predicates; components are part of D1 |
| 3 | ADR 0016 point 6: the agent stays on settings, layout and schema and never writes code | an agent may *propose* a component | part of D1; without D1 the agent stops at step 3 of the ladder, as ADR 0016 says |
| 4 | Envelope design: MCP and A2A projections come in phase 5 | a commands-only projection at step 2 | decision D2; it projects `GET /v1/commands`, which exists, and leaves the envelope projection where it is |
| 5 | ADR 0028: a closed language list | a registry with a conformance suite | decision D4, at step 8 |
| 6 | ADR 0017 (amended): export is definition and configuration first, then data and assets; it must round-trip through `pack apply`; planned for H1 | section 7 builds that export; the round trip is a requirement and an exit test | none; the repository adds git on top of it |
| 7 | ADR 0014: users are per instance | unchanged; single sign-on later | none |
| 8 | ADR 0015: the server is authoritative, CRDT deferred | unchanged; a command queue with receipts | none |
| 9 | Hard constraint: Iranian providers only at run time | a git remote and foreign channels are optional and off the critical path | none; stated in 7.6 and 9.3 |
| 10 | Several lanes are on hold until the founder settles UI, AI and rebranding (#377, #378, #198, #380, #381) | this design gives #380 and #381 a place (the personal home) | they stay on hold; this document does not start them |
| 11 | "Manifests seed, the dashboard owns" | unchanged for packs; `home apply` is a separate, reconciling command | none |
| 12 | ADR 0051: the engine folder is files, loaded at start and pinned by hash | exported for its history; not installed by apply until those become command-written state | none in step 1 |

## 20. Calls I made, and decisions that are the founder's

**Calls I made (approving this document accepts them; say no to any):**
1. The word "home" in code and documents; the owner-facing word is chosen later.
2. The repository layout and the JSON and Markdown formats of 7.4.
3. Commit author is the actor's `sub`, never `username`, a name, a phone or an email.
4. Apply is three-way, and a conflict becomes a proposal.
5. Changes arriving from a remote are a proposal, not an automatic apply.
6. `Idempotency-Key` and a receipt table for every command.
7. All runtimes dial out and authenticate with the device token of step 2; signing in the `fleet-proto` way is used where a message passes through a relay (links, the control room).
8. Capabilities are a compiled, closed catalogue of commands that a paired runtime lights up; outside tools are reached through one command, `tool.call`.
9. Tauri for the desktop shell; Kotlin stays for Android.
10. The `work` module adds three records (intention, project, task) and references the rest.
11. Predicates are data, with a closed operator list.
12. Anchoring and the asset rail are two separate contracts; signing keys never enter the database.
13. Links carry four message kinds and add no write path.
14. Pack composition order as in section 14.
15. The home owns one branch and never runs a textual git merge; a pulled commit becomes a second parent.
16. `create` takes an optional caller-made id, a kernel change with two consumers; the fallback is a ledger.
17. Apply is a command; from the command line it runs as the system actor; it validates the whole plan first, then writes item by item and can be resumed.
18. The engine folder is exported but not installed by apply in step 1.
19. Provider configuration and secrets stay in the site's configuration file in step 1 and move with `home pack`, which encrypts to the destination's key.
20. A tool client is paired as an agent of a person; a device is paired as its person.
21. The receipt rides on the command's cause and is guarded with its first event; outcomes are not stored.
22. The API schema of step 2 covers command inputs and record shapes, not outputs.

**Decisions for the founder.** None blocks approval of this document. Each has a default that applies if nothing is said.

| # | Decision | Default | Needed by |
|---|---|---|---|
| D1 | Bring WASM back from parking, for sandboxed components only | yes, limited to that use | step 7 |
| D2 | Allow a commands-only tool projection before the envelope's phase 5 | yes, for the founder's own home first | step 2 |
| D3 | Where home repositories live | local git always; for the founder's own homes, private repositories on his GitHub account; for client homes, no remote until the client or the founder asks | step 1 |
| D4 | Open the language list into a registry | yes, with the conformance suite | step 8 |
| D5 | When step 1 starts | now, as a small non-AI lane; the rest follows FD-42 | now |

## 21. Left to the builder

- Final trait signatures, type names, table shapes and crate boundaries.
- The export's debounce, the media caps, the commit message format.
- Which forge interface the branch-and-pull-request adapter speaks first.
- The wire encoding of the runtime protocol (#589 sketched protobuf; `fleet-proto` is JSON over HTTPS).
- How confined workers are confined on Ubuntu, and whether importers run as components once D1 is decided.
- The predicate operator list.
- The order of importers, exporters and channel adapters, by real consumers.
- Screen designs for every new part, through the UI catalog.

## 22. Risks and unknowns

1. **Deterministic export under concurrent edits.** Export must read one consistent snapshot; the debounce must not lose a change.
2. **Repository size.** Media-heavy homes need the caps and pointers of 7.4; a 333-page site is a good first measure.
3. **Reaching a remote from Iran** is unreliable; hence optional, retried and replaceable.
4. **Protocol churn.** MCP changed shape in 2026; the projection must stay thin so a revision is an adapter change.
5. **Component tooling.** Building Rust to a component on a small host, and the size of the host interface, are unmeasured.
6. **Local models.** Serving `Transcribe` and `See` locally in Persian at useful quality on affordable hardware is unproven (the stage 9 plan carries an accuracy check).
7. **Database coupling.** About 1,350 direct `sqlx` uses stand between today and a second adapter (#719).
8. **Android background limits and the Linux web view** may each cost more than the designs assume.
9. **Key management for links and runtimes**: rotation, loss and revocation need their own design before any link carries real authority.
10. **Rules of outside services and of markets.** Each channel adapter and each money rail is bounded by the service's terms and the market's law; both are checked per adapter before it is built.

## 23. Not verified

- No code was run and no test was executed for this document. States come from reading `dev` at `4bdbcc51`, pull-request descriptions and the atlas branch on 2026-12-22.
- `crates/agent` and `crates/fleet-proto` were read at the level of their public names only.
- #589 was read in full only for its topology, Android and protocol sections.
- One fresh reviewer read this document against the code, as a builder would. Its ten questions are answered in the text, most of them as calls in section 20, and the five statements it found wrong are corrected. It could not check the stage 8 to 11 plans or the atlas-branch documents, which are not on this branch.
- Facts about Tauri, WebAssembly components and OpenAI-compatible endpoints come from general knowledge, not from a check made today. The MCP revision date comes from the official specification page, read today in summary only.
- The legal status of on-chain payment in any market was not checked.
- Registry counts were made by script from the atlas branch's CSV files.

## 24. References

- Founder decisions: `docs/architecture/reviews/2026-12-07-fable/FOUNDER_DECISIONS.md` (FD-24, FD-41, FD-42, FD-43, FD-52 to FD-58).
- Kernel invariants: `docs/architecture/ARCHITECTURE_BASELINE.md`.
- ADRs: `docs/adr/README.md`.
- Atlas branch `docs/opportunity-atlas-baseline`: `docs/architecture/2026-12-18-organization-architecture.md`, `2026-12-18-agentic-workflow-architecture.md`, `2026-12-18-universal-module-architecture.md`; `data/platform/org/`, `data/platform/agentic/`.
- Outside: Model Context Protocol specification, revision 2026-07-28 (`modelcontextprotocol.io/specification/2026-07-28`); Hermes Agent documentation (`hermes-agent.nousresearch.com/docs`).
