# 0808 — The cell's home and its repository: one layout, declarative state as text in git, two flows · one-way

**Status.** Proposed 2026-12-22 with the cell design (`docs/superpowers/specs/2026-12-22-cell-design.md`, #807); waits for the founder's answers C2, C3 and C4 there. Nothing is built. Issue #808.

**Context.** ADR 0017 accepted that a site exports completely and that its configuration can be written back to text; the export does not exist yet. ADR 0020 gave each business one process and one SQLite database under a systemd unit with a dynamic user and a state directory. `karb pack apply` reads text into a site and adds only what is missing. Pages and the theme keep every version (ADR 0043), and a change by an agent waits as a proposal (ADR 0037). The founder asked on 2026-12-22 that each entity live in its own Ubuntu home and be tracked in a private repository. What is missing is one stated layout and the rule for how a change moves between the running database and text.

**Decision.**

1. **One home, one layout.** A cell's home holds `cell.toml` (id, kind, lane, market, languages, parent, public key), `data/` (the database and stored files), `repo/` (a git work tree) and `work/` (the agent's workspace, size-capped). The layout carries a format version in `repo/cell.json`.
2. **What `repo/` holds.** Declarative state only, in the layout `karb home export` writes: `modules.json`, `definitions/<type>.json`, `records/<type>/<id>.json` for the reviewed record types, `settings/<group>.json` for the reviewed groups, `translations/<lang>/<type>/<id>.json` and `HEAD.json` (the event log's head). Later slices add `workflows/`, `skills/`, `grants/`, `views/`, `ext/`, `media.lock` and `packs.lock`. One object per file, named by id, keys sorted, so a change is a small diff.
3. **What `repo/` never holds.** A row of a type that holds personal data, a secret or provider key, wallet balances, payments, sessions, the event log, the bytes of a stored file. What is exported is a reviewed list: a test fails when a new record type or settings group is on neither the exported nor the withheld list, and a listed type with a retention rule or intake fields is refused.
4. **The database is the truth while the cell runs.** `repo/` is its projection. A cell with no repository behaves as today.
5. **Out.** Three steps, each with only what it needs. The site's process writes files only: it never runs git and holds no repository key. A second unit, run as the home's user with no network, commits them. A third pushes. The commit's author is the home; the message names what changed by type and id, never a value; `HEAD.json` and trailers carry the event log's sequence number and hash and the kind of actor (person, agent or job). A commit is made a few minutes after a change, at most one in five minutes, unless the founder chooses otherwise (K1-2). A failed push changes nothing for the site and is tried again.
6. **In.** A commit from outside is turned into Change operations and record writes, and waits in the inbox as one proposal with a preview. The approver executes it with their own permissions (ADR 0025). An incoming change against an older version of an object is refused and says so.
7. **Fixed point.** Export after import writes nothing. A test holds it for every exported kind.
8. **The remote is a port.** `GitRemote` with a `local` adapter (a bare repository of ours, on the host or on a second host of ours) and a `github` adapter (a private repository per home). Each home holds one deploy key that can write only to its own repository; no token that reaches every repository is stored on a host. A mirror is an optional, server-side extra and never on the critical path of an `iran` cell (FD-21, ADR 0029).
9. **The account.** A named system user `k-<name>` per cell whose home is `/home/k-<name>`, mode 0700. The unit keeps its limits and hardening, runs as that user, and sees only its own home (`ProtectHome=tmpfs` with `BindPaths` to it), so one home cannot read another. The path is the founder's to change (C2).
10. **Erasure.** The repository holds no row of a type with a retention rule. When a person asks to be erased from history that names them (a published page), the operator rewrites that one home's repository and its remotes.

**Why.** Text under version control gives review, history, branching, copying and rebuilding with tools every engineer and every agent already knows, and it makes a pack and a cell the same kind of thing. Keeping the database authoritative keeps one write path (principle 3): the repository can propose, only a Command writes.

**Rejected.** The repository as the truth, with the database rebuilt from it: it puts a second write path beside Commands and loses the per-change policy check. Storing records in git: personal data would reach a remote, and git is a poor store for rows. One shared repository for all cells: it breaks the per-business boundary of ADR 0020.

**What is checked.** Nothing yet. The plan must bring: the fixed-point test, the never-exported test, a round trip of a page through a pull request, and a rebuild of a cell from `repo/` plus a restored `data/`.

**Back-out.** Until a cell has a repository, nothing changes for it. After that, removing `repo/` and the two jobs returns the cell to today's behaviour; no stored row depends on the repository.

**What waits.** Mirroring tasks to issues on a remote. Preview cells made from a branch. Signing commits with the cell's key. Records without personal data in the repository (answer C4).
