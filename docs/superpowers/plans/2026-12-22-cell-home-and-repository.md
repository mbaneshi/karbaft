# K1: the cell's home and its repository. Implementation plan

**Goal:** A cell's declarative state (pages, the theme, exportable settings, pieces, workflows) is written as text files into a git work tree in the cell's home. Each change a person or an agent commits becomes a git commit. A commit that arrives from outside becomes one proposal in the inbox.

**Architecture:** The export and the import live in the server crate (`crates/server/src/repo/`), not in the kernel: they read through the stores that exist and write through the commands and changesets that exist. The server process writes files only. Git itself is run by a separate short-lived command, `karb repo commit`, started by a systemd path unit, so the long-running server gains no process spawning and no git library. The database stays the truth; a cell with no `[repo]` section behaves as today.

**Tech stack:** Rust (sqlx on SQLite, tokio, serde_json), the host's `git` binary, systemd units.

**Spec:** `docs/superpowers/specs/2026-12-22-cell-design.md` (K1) and `docs/adr/0808-cell-home-and-repository.md`. Issue #808. Founder's go to plan K1 and K3: chat, 2026-12-22.

**Status:** plan for the founder, revised on 2026-12-22 after the supervisor session gave the export to one builder. **Task 1 is built by the session of pull request #811** as `karb home export` (branch `claude/home-export`); this plan follows its layout, listed in section 14 of the spec. Tasks 2 and 3 are this session's, and start once the export's pull request is up. Tasks 4 to 6 each need the founder's go, because they touch a host.

## Today (read from `dev` at `4bdbcc5`)

- `karb pack apply` is the only text-to-site path. It writes through `Commands::run` as a system actor and adds only what is missing (`crates/server/src/pack.rs`). There is no site-to-text export.
- Pages and the theme keep versions in the document store. Other settings groups keep full values in `revisions`.
- A changeset can carry `page.create`, `page.update`, `page.change` and the theme's `settings.update`, simulates them, and is approved as one transaction (`crates/core/src/changeset.rs`). It has no `page.delete`.
- `Proposals::submit` runs a command at once for a person or the system; only an agent's call to an `Ask` command becomes a proposal.
- Engine workflows, agents and prompts are already text files under `<data_dir>/engine/`, loaded at boot.
- The server and the kernel have no process spawning and no git library. The container image holds no `git` and no shell.
- The unit runs with a dynamic user, `ProtectSystem=strict`, `MemoryMax=96M`; the one writable path is `/var/lib/karb/<site>`.
- The kernel has about 5 free lines under its budget. This plan is shaped to need few: one optional config section.
- A subscription matches one exact event name, and its command does not receive the event's sequence number.

## Global constraints

- One write path. The import never writes a store directly: it builds a changeset or a proposal, and the approver executes it (ADR 0025).
- Nothing personal leaves the database. A settings group is exported only if it is on a reviewed list; a test fails when a registered group is on neither the exported nor the not-exported list.
- The bytes of a stored file never go into the repository. A value that names one is kept as it is, and a later `media.lock` lists each such file's hash and size.
- Serialisation is deterministic: UTF-8, keys sorted, two-space indent, one object per file, a final newline. The same state gives the same bytes.
- File names come from ids, never from titles or addresses: `records/<type>/<id>.json`.
- The export of a state, imported into an empty site and exported again, gives the same files (the fixed point). A test holds it.
- No secret, token or provider key is written under `repo/`. The remote's credential is a systemd credential file, as other keys are.
- SQL stays out of this plan's code: it reads through `Documents`, `SettingsStore`, `EntityStore` and the piece library.
- No new command may be `Auto` for an agent.
- `CARGO_BUILD_JOBS=3` and a build folder of this branch's own, as in the other plans.

## Decisions for the founder

| # | Question | Options, default first |
|---|---|---|
| K1-1 | Who runs git | **(a)** a separate `karb repo commit`, started by a systemd path unit, using the host's `git`. (b) a git library inside the server. (c) our own writer of git objects |
| K1-2 | How commits map to changes | **(a)** one commit per sync, naming what changed since the last one by type and id, with the sequence number and the actor's kind; the files are written within seconds of a change and a commit follows a few minutes later, at most one in five minutes. (a2) a commit within a minute of each change. (b) strictly one commit per event, rebuilt from stored versions |
| K1-3 | File layout | **(a)** one file per object, as ADR 0808 lists; `karb pack apply` learns to read this layout, so a repository is also a pack. (b) one `pack.json`, as packs are today |
| K1-4 | Which settings groups are exported | **(a)** the export's reviewed list as built in #823: `site`, `theme`, `languages`, `chrome`, `layout`. Not `brain`, not `notify` (it holds a phone and a chat id), not `ai`, not `control_room`. (b) all groups, with marked fields removed |
| K1-5 | Posts and other published content (spec C4) | **(a)** the export's reviewed list as built in #823: 17 record types (content, catalogue, booking set-up; none that describes a staff member), and of a type with a `published` field only its published rows. (b) pages and settings only |
| K1-6 | What an outside commit may change in the first version | **(a)** pages (create and update) and the theme, as one changeset. Other files are reported as "not applied". (b) wait until every exported kind can be imported |
| K1-7 | The first cell | **(a)** a throwaway demo site on arvan-box, then karbaft.ir. (b) karbaft.ir first |

## Review focus

1. A page saved twice between two syncs: the commit shows the last state and names both events.
2. A commit from outside against a page that changed since: the changeset is marked stale and cannot be approved; nothing is half-applied.
3. A crash between writing files and committing: the next run commits the same tree once.
4. A settings group added later by a new kernel version: the build fails until it is put on one of the two lists.
5. A file under `repo/` edited by hand on the host: it is treated as an outside change, never silently overwritten.

---

### Task 1: The export (built elsewhere: `karb home export`, the session of #811)

What follows is this plan's first draft of the task, kept for the record. The build differs as section 14.1 of the spec lists: the layout, names by id, a wider reviewed list of record types, `HEAD.json`, translations, and the command's name.

**Files:**
- Create: `crates/server/src/repo/mod.rs` (the tree model), `repo/export.rs`, `repo/canonical.rs`
- Modify: `crates/server/src/main.rs` (a `Repo` subcommand with `Export { config, to }` and `Status { config }`, modelled on `translations_missing`), `crates/server/src/lib.rs`
- Test: `crates/server/tests/repo_export.rs`, a case in `crates/server/tests/cli.rs`

**Produces:**
- `pub struct Tree(BTreeMap<String, Vec<u8>>)`: path to bytes.
- `pub async fn export(state: &AppState) -> anyhow::Result<Tree>`: `cell.json` (format version 1, engine version, enabled modules), `pages/<slug>.json`, `posts/<slug>.json`, `theme.json`, `settings/<group>.json`, `pieces/<type>@<version>.json`, `engine/**` (copied as they are), `packs.lock`.
- `pub fn write(tree: &Tree, dir: &Path) -> anyhow::Result<Changed>`: writes changed files, removes files no longer in the tree, never touches `.git`.

**Tests:** same state gives the same bytes twice; the reviewed-lists test for settings groups; no file holds a value from `notify`; a page's four fields round-trip.

**Done when:** `karb repo export --config site.toml --to /tmp/x` on a demo site writes the tree, and a second run changes nothing.

### Task 2: The fixed point: a repository is a pack

On the built layout the reader maps `records/page`, `records/post` and `records/composition` to the pack's pages, posts and pieces, every other exported type to seed rows (references between rows become `@key`, rows ordered after what they point at), `settings/` to the pack's settings and `translations/` to the translations import. A stored string that starts with `@` or holds `{{` must be escaped or refused, because `pack apply` reads them as a key and a placeholder.

**Files:**
- Modify: `crates/server/src/pack.rs` (read a directory in the Task 1 layout into a `Pack`)
- Test: `crates/server/tests/repo_roundtrip.rs`

**Done when:** export site A, `karb pack apply --dir` into an empty site B, export B: the two trees are equal except `cell.json`'s id. `--dry-run` on A's own tree prints only `=` lines.

### Task 3: Import as a proposal

The command is `karb home apply`, in the same family as the export.

**Files:**
- Create: `crates/server/src/repo/import.rs`
- Modify: `crates/server/src/main.rs` (`Repo::Import { config, from }`)
- Test: `crates/server/tests/repo_import.rs`

**Produces:** `pub async fn import(state: &AppState, tree: &Tree) -> anyhow::Result<ImportReport>`. It compares the tree with a fresh export, turns each changed page into `page.update` with its base version, each new page into `page.create`, a changed theme into `settings.update`, and calls `Changesets::propose` with a summary that names the commit. `ImportReport` lists what was proposed and what was left out with the reason (a removed page, a settings group outside the theme).

**Tests:** a changed page arrives as one changeset in the inbox with a preview; approval applies it and the next export equals the tree; an invalid page is refused with the field errors and proposes nothing; a stale base is flagged.

**Done when:** on a demo site, a hand-edited page file becomes an inbox item, and approving it changes the public page.

### Task 4: The home, the unit and the committer (needs the founder's go)

**Files:**
- Modify: `crates/core/src/config.rs` (an optional `[repo]` section: `dir`, `remote`; a line-budget claim file `crates/core/line-budget/808-repo-config.txt`; the `core-change` label)
- Create: `crates/server/src/repo/sync.rs` (a kernel job `repo.export`, lane `Default`, every 30 s and on demand: export, write, and if anything changed write `repo/.karb/pending` with the last event sequence number and hash)
- Create: `crates/server/src/repo/commit.rs` and `Repo::Commit { config }`: reads `pending`, runs `git add -A` and `git commit` with the home as author and trailers `Karb-Seq:`, `Karb-Hash:` and `Karb-Actor-Kind:` (person, agent or job; never a name), then removes `pending`; it runs as the home's user with no network, and makes at most one commit in five minutes
- Create: `deploy/karb-repo@.path`, `deploy/karb-repo@.service`; update `deploy/README` text
- Test: `crates/server/tests/repo_sync.rs` (the job writes files and `pending`; the committer in a temp repository makes one commit with the trailers; a second run makes none)

**Done when:** on a demo site on arvan-box, a page saved in the dashboard appears as a commit within five minutes; `git log` shows the type and id that changed, the sequence number and the actor's kind; and the trailer matches `karb audit verify`.

### Task 5: Remotes (needs the founder's go)

**Files:**
- Create: `crates/server/src/repo/remote.rs` (`local`: a bare repository of ours, on the host or on a second host of ours; `github`: a private repository per home)
- Create: `deploy/karb-home-push@.service`: a third unit, apart from the export and the commit, run as the home's user with the home's own deploy key, which can write only to that home's repository. The commit code does not push and no host-wide token exists. A failed push leaves the site serving and is tried again.
- Modify: the `fleet` module's site status, so the control room shows each home's last commit and last push
- Modify: the fetch side: on a new outside commit run Task 3's import
- Test: push and fetch against a local bare repository in a temp folder

**Done when:** the demo site's repository is on a private remote; a pull request merged there appears in the site's inbox.

### Task 6: A named user with a home (spec C2; needs the founder's go)

**Files:** `deploy/karb.service`, `deploy/karb-site`, `deploy/karb-job-runner`, ADR 0020's amendment note.

**Also:** `karb-ctl home create` and `karb-ctl home adopt` (backup, move, start, smoke test, roll back), proven in `deploy/test-ctl.sh`: a fresh home serves, an adopted site keeps its data, a failed adopt rolls back.

**Done when:** a new site is provisioned with the named user `k-<name>` whose home `/home/k-<name>` (mode 0700) holds `cell.toml`, `data/`, `repo/` and `work/`; the unit keeps its limits and hardening and gains two lines (`ProtectHome=tmpfs`, `BindPaths` to its own home), and a test shows one home cannot read another; an existing site is adopted by the reversible step above, a throwaway site first and karbaft.ir last.

### Task 6b: Homes from the demo form (needs the founder's go)

**Files:** `crates/agent`, `crates/fleet-proto` (a host-agent verb `home.create`), the `fleet` module's demo request.

**Done when:** a site made by «ساخت دمو» is born as a home.

### Task 7: Record and limit

- ADR 0808 moves from Proposed to Accepted with what was built.
- `KERNEL.md`: no new primitive; one line under "seams" for the repository port.
- `docs/guides/`: a short guide, "a cell's repository".
- Full test run of the server crate; the line-budget test.

## What this plan leaves out

Signing commits with the cell's key. Preview cells from a branch. Mirroring tasks to issues. Importing settings groups other than the theme, and deleting a page from outside. Run-time record types in the repository: they join when K3's first stage is merged.
