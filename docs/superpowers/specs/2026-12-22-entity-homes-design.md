# Spec: a home for every entity (one Ubuntu home, its history in git, a private repository)

**Date:** 2026-12-22 · **Status:** draft for the founder. Design only: nothing here is built, and no host, account or repository changes with this document. Written from the founder's note of 2026-12-22 and his choice "start step 2, homes".
**Decision owner:** the founder (section 9).
**Box:** the engine (the export command), the host (the home and its units), the control room (it shows each home's state).
**Builds on:** [ADR 0020](../../adr/0020-deployment-model.md) (one process and one database per business), [ADR 0017](../../adr/0017-export.md) (every site is exportable), [ADR 0005](../../adr/0005-event-log.md) (the event log), [ADR 0029](../../adr/0029-foreign-lane.md) (two lanes), FD-24 (three boxes), FD-41 (build in-house), FD-52 and FD-57 (global by design), `docs/guides/pack-format.md`, `deploy/README.md`.
**Related:** #323 (data in and out), the stage 12 plan for export, import and erase (pull request #794), `PARKING.md` ("sign the event-log head with a key held outside the DB").

## 1. Intent

The founder (2026-12-22): every entity, a person, a business, an organisation, a government body or an international one, has its own digital infrastructure. Each lives in one Ubuntu home, its changes are tracked with git, and they land in a private GitHub repository. People and agents both work on it.

A home is the unit everything later attaches to: the agent's workspace, files, the desktop and Android apps, sync between devices. This spec defines the home and the first thing it does: keep its own history in git.

## 2. What a home is

A home is one entity's whole installation, in one place, owned by one Linux account.

| Part | What it holds | Today |
|---|---|---|
| The account | A real, lasting Linux user for the entity | A user that systemd makes at start (`DynamicUser`) |
| `data/` | The SQLite database and stored files | `/var/lib/karb/<site>` |
| `repo/` | A git working tree: the home's definition, as text | Does not exist |
| `work/` | The agent's workspace: imports, renders, drafts | Does not exist |
| `home.toml` | What the home is: its name, its kind, its lane, its packs | Does not exist |
| Secrets | Provider keys, read as systemd credentials | `/etc/karb/<site>.d/`, root only. **Unchanged.** |

The kind is one of `individual`, `business`, `organisation`, `government`, `international`. In this spec it is a label. Later it chooses packs and limits.

One process and one database per entity stays as it is (ADR 0020). A home changes where they live and who owns them, not how they run.

## 3. The layout

```
/home/k-<name>/                 0700, owned by k-<name>
  home.toml                     name, kind, lane, packs, created
  data/                         karb.db, files/        (the live data)
  repo/                         git working tree       (the definition, no personal data)
    .git/
    home.toml                   a copy, so the repository describes itself
    definitions/<type>.json     record types and their fields
    pages/<id>.json             pages, as documents
    theme/                      the theme document and its tokens
    pieces/ views/ compositions/
    workflows/ skills/          when those exist as data
    settings/<group>.json       settings that hold no secret
    translations/<lang>.json
    HEAD.json                   the event log's head: sequence number and hash
  work/                         agent workspace, emptied by age
```

The site's unit keeps its limits (memory, CPU, tasks) and its hardening. Two lines change: it runs as the named user, and it sees only its own home (`ProtectHome=tmpfs` with `BindPaths=/home/k-%i`). One home cannot read another.

## 4. What goes into git, and what never does

| Goes in | Never goes in |
|---|---|
| Record types and custom fields | Rows of any type that holds personal data (leads, customers, bookings, end users) |
| Pages, the theme, pieces, views, compositions | Secrets, tokens, provider keys |
| Workflows and skills, once they are data | The event log itself, and sessions |
| Settings with no secret in them | Media files: only their content hash and size |
| Translations | Wallet rows and payments |

The rule for personal data already exists: a pack may not seed a type with a retention rule or intake fields (`crates/server/src/pack.rs`). The export uses the same test, so one rule decides both directions. A setting is exported only if its group is marked as holding no secret; an unmarked group is left out.

The full export of a business, personal data included, is a different thing with different rules (audit, encryption, erasure). It stays with #323 and the stage 12 plan (#794). This spec exports the definition only.

## 5. How a change reaches the repository

```
owner or agent ──command──▶ karb (database is the truth)
                               │  event committed
                               ▼
                    export job writes repo/   (no network, no git)
                               │
                               ▼
              karb-home-commit@<name>   git add, commit    (the home's user, no network)
                               │
                               ▼
              karb-home-push@<name>     git push           (the home's user, one deploy key)
                               │
                               ▼
                    private repository, one per home
```

1. **The database stays the truth.** "Manifests seed, the dashboard owns" holds. Git is a mirror of the definition.
2. **The export is deterministic.** One file per record, keys sorted, stable order, no timestamps in the files. Two exports of an unchanged home are byte for byte the same, so a commit appears only when something changed.
3. **The site process never runs git and holds no repository key.** It writes files into `repo/`. A separate small unit commits. A third pushes. Each has only what it needs.
4. **Each commit is anchored to the event log.** `HEAD.json` and a commit trailer carry the log's head (sequence number and hash). The git history then says which audited events produced each state, and a copy of the head lives outside the database. That is the anchor `PARKING.md` asks for.
5. **A commit names who changed what, never personal values.** The message lists record types and ids. The author is the home; the trailer names the actor's kind (person, agent, job).
6. **A push that fails changes nothing for the site.** It is retried. The control room shows the last commit and the last push of each home.

## 6. The remote

The remote sits behind one small port, like every provider.

| Adapter | For | Notes |
|---|---|---|
| A bare repository on the host or on a second host of ours | every home; the only one on the critical path | Works with no international internet |
| GitHub, a private repository per home | the foreign lane, and the founder's own homes | Created with `gh` by the operator's tooling; the home holds a deploy key that can write only to its own repository |

A home has one repository. One key per home: a key can be revoked, and a lost one exposes one home. No token that reaches every repository is stored on a host.

For a home in the `iran` lane, a foreign remote is an optional mirror and never the only copy (FD-21).

## 7. From git back into the home (later slice)

A person edits a file in the repository, or an agent opens a branch. `karb home apply` reads the difference and files it as a **proposal** with a dry run (ADR 0037). The owner sees before and after in the inbox and approves. Nothing from git is written without a command, a policy check and an audit event.

This is how configuration becomes open to people and to agents through the same door: a pull request is a proposal.

## 8. Slices

Each slice is one pull request and can stop there with the system working.

| Slice | Builds | Touches | Proof |
|---|---|---|---|
| **S1** | The home layout, the named user, the changed unit, `karb-ctl home create` and `home adopt` (backup, move, start, smoke, roll back) | `deploy/` only | `deploy/test-ctl.sh`: a fresh home serves; an adopted site keeps its data; a failed adopt rolls back |
| **S2** | `karb home export`: the deterministic tree and the personal-data guard | a new module and the CLI; the kernel only if a read is missing | Two exports are identical; a home with leads exports no lead; a secret setting is absent |
| **S3** | Commits: the export job, the commit unit, `HEAD.json` and the trailer | a job, `deploy/` | One change makes one commit; no change makes none; the trailer matches `karb audit verify` |
| **S4** | The remote port, the two adapters, the push unit, the control room's "last push" | a provider crate, `deploy/`, the `fleet` module | Push to a local bare repository in tests; a failed push leaves the site serving |
| **S5** | `karb home apply`: a change in git becomes a proposal | the module, the inbox card | An edited page file becomes a proposal; approving it changes the page; refusing it changes nothing |
| **S6** | The host agent's verb `home.create`, so «ساخت دمو» makes homes | `crates/agent`, `fleet-proto` | A demo site is born as a home |

S1 and S2 do not depend on each other and can be built side by side. Every step on a real host needs the founder's go, as today.

## 9. Decisions for the founder

| # | Question | Options | Default |
|---|---|---|---|
| H1 | What "each on one Ubuntu home" means | (a) each entity gets a home; (b) each app (web, dashboard, desktop, Android) is built in its own home and repository; (c) both | (a). This spec is written for (a) |
| H2 | Where a home lives | `/home/k-<name>`; `/srv/karb/homes/<name>` | `/home/k-<name>`: an ordinary Ubuntu home |
| H3 | What the repository holds | definition only; definition and an encrypted data backup | definition only. Backups keep their own path |
| H4 | Which remote | a bare repository of ours for every home, GitHub as a mirror where the lane allows; GitHub for every home | the first |
| H5 | Who owns the GitHub repositories | your own account; a new organisation for homes | a new organisation, so homes are apart from the code |
| H6 | How often a commit is made | a few minutes after a change; once a night | a few minutes after a change, never more than one commit in five minutes |
| H7 | Existing sites | new homes only; adopt existing sites one at a time, a throwaway site first, karbaft.ir last | adopt one at a time |
| H8 | The first slice to build | S1 (the home on the host); S2 (the export) | S2: it runs on a laptop, needs no host, and shows the repository's shape early |

## 10. What this stores about a person, and how it is erased

The repository holds no row of a type with a retention rule and no secret. Commit messages hold types and ids, never values. If a definition itself names a person (a page that carries a staff member's name), it is content the owner published, and it leaves the repository the way it leaves the site: the owner changes the page, and an erase request for the history is handled by rewriting that repository, which the operator does by hand until a tool exists.

## 11. Not in this spec

Sync between homes or devices; the desktop and Android apps; the agent's sandbox in `work/`; the full data export and erase (#323, #794); quotas beyond the unit's existing limits; a home for a team of entities (an organisation with departments); pricing.
