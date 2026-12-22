# Cell slice C1: the genome export Implementation Plan

**Status:** the founder accepted the eight defaults on 2026-12-22. The supervisor session then gave the export to one builder, the session of #811 (`karb home export`, branch `claude/home-export`), so this plan is **not built as its own slice**. It stays as the record of what C1 asks for; the section "What this plan has that the home export does not" lists what is still open. **Issue:** #826.

**Goal:** A cell can write its own shape (its settings, pages, pieces, texts and agent configuration) as a folder of small text files, the same bytes every time for the same state, and a host step can commit that folder to a git repository. Nothing personal and nothing secret is ever written to it.

**Architecture:** A new server-side module `crates/server/src/genome.rs` reads the cell's shape through the stores that exist and writes it as a tree under an output folder. It is the first half of the export that ADR 0017 already plans ("definition and configuration first, then data and assets; secrets excluded; must round-trip through `pack apply`"). The tree is a pack, exploded into one file per record, plus the engine's config files and the site's own theme package, which are already files. A reader turns the tree back into a `Pack`, so the round trip is tested with the `pack apply` that exists. Git is not in the binary: a host step in `karb-ctl` runs the export as the site's user and commits the result, on a timer beside the backup timer.

**Tech Stack:** Rust (`serde_json`, `toml`, `sha2`, all already in the workspace), bash for `karb-ctl`, systemd units.

**Spec:** `docs/superpowers/specs/2026-12-22-cell-architecture-design.md`, section 5.1 and slice C1; decisions D2 (keep today's per-unit user), D3, D5 (export first, apply later) and D9. ADR 0017 and its amendment.

**Box:** 1 (engine: the export) and the host (the commit step).

## Global Constraints

- Export only. This slice changes no stored state: no migration, no new table, no new Command that writes. Applying a genome is slice C3. Pushing to a remote and making a repository are slice C2.
- No kernel change is planned: everything is in `crates/server` and `deploy/`. If a store lacks a read the export needs, stop and ask before touching `crates/core`.
- The export never opens the site's config file or its credentials directory. It reads the database and the two folders named below, and nothing else.
- A record type is exported only if it is on the export's own closed list. A type that declares a retention rule or intake fields is refused by a test, the rule packs already use for seed rows.
- Same state, same bytes. Keys sorted, two-space indent, `\n` line ends, one trailing newline, UTF-8 without escapes for Persian text, no timestamps of the export itself in any file.
- A file's name never comes from text a person typed: records are named by id, settings by their group name.
- The engine's config and the theme package stay where the running site reads them (`<data_dir>/engine/`, `<data_dir>/themes/active/`). The export copies them; it does not move them.
- Nothing is installed on a host by this plan. The unit and the timer ship in `deploy/`; switching them on for a site is the founder's step.
- `CARGO_BUILD_JOBS=3` on every cargo command, and this branch's own build folder.

## The tree

```
<out>/
  cell.toml               format version, site name, lane, base language, enabled modules
  cell.lock               the event log's head (sequence number and hash) at export; the karb version
  settings/
    site.json  chrome.json  theme.json  languages.json  layout.json  brain.json  ai.json
  pages/<id>.json         one page: slug, title, sections and blocks, as stored
  posts/<id>.json         one post
  pieces/<type>@<version>.json   one stored version of a piece (composition)
  plans/<slug>.json       one plan
  seed/<type>/<id>.json   rows of the types a pack may seed (no personal data)
  translations.json       the file format of `karb translations import`
  engine/…                a copy of <data_dir>/engine/ (agents, workflows, prompts, routing, budgets, policy, nodes)
  theme/…                 a copy of <data_dir>/themes/active/, when the site has one
  media.lock              every stored object a page, post or piece refers to: name, size, content hash
```

`cell.lock` is how a commit and a backup find each other: a backup whose event log reaches that sequence number holds this shape. It carries a number, a hash and a version, never a value.

Left out on purpose: the `notify` and `control_room` settings groups, users, sessions, leads, bookings, messages, the wallet, the event log, stored files themselves, and every provider setting.

## Decisions for the founder

| # | Question | Options, default first |
|---|---|---|
| G1 | What the genome holds in this slice | **(a)** what a pack can carry (theme, site, chrome, languages, layout, business profile, AI switch, pages, posts, pieces, plans, seed rows), translations, the engine's files and the theme package. (b) the same without posts: posts are content, written often, and stay with the backup |
| G2 | The file form | **(a)** JSON for records (the form packs and the page tree already have), TOML for `cell.toml` and the engine's files as they are. (b) TOML or YAML everywhere |
| G3 | File names for pages and posts | **(a)** the record's id, so a changed address does not rename a file. (b) the slug, easier to read, with Persian file names |
| G4 | Where git runs | **(a)** outside the binary: `karb-ctl genome-commit <site>` runs the export as the site's user and commits as the host. No git library in `karb`, and the site's process never holds a repository credential. (b) inside `karb`, with a git library |
| G5 | Where the working tree lives | **(a)** `/var/lib/karb-genome/<site>/`, beside the backups folder, owned by the host step; the site's own state directory is untouched. (b) `<data_dir>/genome/` inside the site's state directory |
| G6 | When a commit is made | **(a)** a daily timer, at a different hour from the backup, plus on demand. A commit happens only when the tree changed. (b) after every approved change, through a Job (waits for a kernel hook) |
| G7 | The business profile (`brain`) | **(a)** in the genome: it is what the owner wrote about the business for the assistant. (b) left out until the owner can mark it private |
| G8 | Stored files | **(a)** never in the genome; `media.lock` lists name, size and hash, and the files travel with the backup. (b) small public files (logo, favicon) inside the genome |

## Review Focus

1. A site with a lead, a booking, a user and an owner phone number in `notify`: the exported tree contains none of those values. The test writes known marker strings into each and searches every exported byte. Owner: Task 3.
2. Two exports of an unchanged site are byte-identical, across a restart and on a second machine. Owner: Task 1.
3. A tree read back and applied with `pack apply` to an empty site, then exported again, gives the same tree, except `cell.lock`. Owner: Task 5.
4. A page that refers to a stored file exports its reference unchanged and one line in `media.lock`; a missing file is reported, and the export still completes. Owner: Task 2.
5. The commit step on a tree that did not change makes no commit and exits 0. Owner: Task 6.

---

### Task 1: The canonical writer

**Files:** new `crates/server/src/genome.rs` and `crates/server/src/genome/write.rs`; `crates/server/src/lib.rs` (one `mod` line).

- [ ] Tests first: a value with unsorted keys, nested arrays, Persian text and a zero-width non-joiner is written with sorted keys, two-space indent, no `\u` escapes and one trailing newline; writing it twice gives equal bytes.
- [ ] `write_json(dir, relative_path, &Value)` and `write_text(dir, relative_path, &str)`. A path must be relative, without `..`, made only of the characters the tree above uses; anything else is an error, not a sanitised name.
- [ ] The writer builds the whole tree in a new temporary folder beside `<out>` and renames it into place at the end, so a failed export never leaves half a tree. A file that existed before and is not written this time is gone after the rename.

### Task 2: Collecting the shape

**Files:** `crates/server/src/genome/collect.rs`.

- [ ] Tests first, on an in-memory site seeded from the `professional` pack: every settings group on the list, every page, post, piece version and plan appears once, under the name the tree gives it.
- [ ] Read through the stores and types that exist (`SettingsStore` for each listed group, the page and post stores, the composition rows, the plans, the translation store, the module registry for enabled modules). No SQL in `genome/`.
- [ ] Seed rows: for each entity type a pack may seed, export every row. The list of types is computed the way `pack.rs` decides what cannot be seeded (`check_seed`), not written by hand.
- [ ] `translations.json` uses the row shape of `docs/guides/translations-file.md`, sorted by target, then language.
- [ ] `media.lock`: walk every exported value for stored-object references (the walk `pack.rs` has for `media/<file>` references is the model), look each up in storage, and write name, size and content hash, sorted by name.
- [ ] `cell.toml` and `cell.lock` from the site settings, the module registry, the event log's head and the binary's version.

### Task 3: The guard

**Files:** `crates/server/src/genome/guard.rs`; `crates/server/tests/genome_privacy.rs`.

- [ ] The closed list of settings groups and record types lives in one constant with one line of reason each.
- [ ] A test walks the module registry: any entity type on the list that declares a retention rule or intake fields fails the test, with the type's name. A new settings group that is neither on the list nor on a second "left out" list fails the test too, so a new group cannot be forgotten.
- [ ] The marker test of Review Focus 1.
- [ ] The engine's files are copied only from the names the engine's loader reads (`agents/*.toml`, `workflows/*.toml`, `prompts/*.toml`, `routing.toml`, `budgets.toml`, `policy.toml`, `nodes.toml`). A file with any other name in that folder is not copied, and is reported.

### Task 4: The command line

**Files:** `crates/server/src/main.rs` (a `Genome` subcommand beside `Pack` and `Backup`); `crates/server/src/genome/cli.rs`.

- [ ] `karb genome export --config <config> --out <dir>`: writes the tree, prints one line per kind with its count, exits 0.
- [ ] `karb genome export … --check`: writes nothing, compares with the tree at `<dir>`, prints the files that differ, exits 1 when any does. This is how a host or a person asks "has the shape changed since the last commit".
- [ ] It opens the database read-only, the way `karb status` does, so it is safe while the site runs.
- [ ] Tests: the two exits; a second export over an existing tree removes a file whose record was deleted.

### Task 5: The reader and the round trip

**Files:** `crates/server/src/genome/read.rs`; `crates/server/tests/genome_roundtrip.rs`.

- [ ] `genome::read(dir) -> anyhow::Result<Pack>`: builds the `Pack` the tree describes (settings, pages, posts, pieces, plans, seed rows), refusing an unknown file or an unknown format version in `cell.toml`.
- [ ] The round-trip test of Review Focus 3, for the `professional` pack and for one industry pack that seeds rows.
- [ ] `karb pack apply <dir>` accepts a genome folder as well as a pack folder. It keeps today's rule: it adds only what is missing. Changing an existing site from a genome is slice C3 and is not reachable here.

### Task 6: The host step

**Files:** `deploy/karb-ctl` (a `genome-commit` verb); new `deploy/karb-genome@.service` and `deploy/karb-genome@.timer`; new `deploy/test-genome.sh`; `deploy/README.md`.

- [ ] `karb-ctl genome-commit <site>`: makes the working tree folder if needed and runs `git init` in it once; runs `karb genome export` as the site's user (`run_as_site`) into a scratch folder the site's user can write; copies the result into the working tree as the host; runs `git add -A`; commits only when something is staged. The commit message is one line: the site, the count of changed files and the event sequence number from `cell.lock`. No remote is configured and nothing is pushed.
- [ ] The unit and the timer follow `karb-backup@`: daily, with a random delay, persistent.
- [ ] `deploy/test-genome.sh`, in the style of `deploy/test-ctl.sh`, with a fake `systemd-run`: first run commits, second run commits nothing, a changed file commits once, a site name that fails `valid_site` is refused.
- [ ] `git` missing on the host: the verb says so and exits non-zero before it exports anything.

### Task 7: Record and full run

**Files:** a short ADR, numbered by the slice's issue (`docs/adr/README.md` is filled by the release pull request); new `docs/guides/genome.md`; `docs/architecture/SYSTEM_MAP.md` if the map test asks for it.

- [ ] The ADR states: what the genome is, what it never holds, why git stays outside the binary, and how `cell.lock` ties a commit to a backup.
- [ ] The guide shows the tree, the two commands and how to read a diff.
- [ ] Run the tests of `crates/server`, format and lint, `deploy/test-genome.sh` and `deploy/test-ctl.sh`. State in the pull request exactly which ran.
- [ ] One fresh reviewer reads the whole branch once before the pull request opens.

## What this plan has that the home export does not

Read from `claude/home-export` at `40c3919` (`crates/server/src/home.rs`, `tests/home_export.rs`). That build writes `modules.json`, `definitions/`, `records/<type>/<id>.json`, `settings/`, `translations/` and `HEAD.json`, from a reviewed list of record types and settings groups, and touches only the files it owns. It is the export; the points below are what this plan adds to it.

| # | In this plan | Why it matters |
|---|---|---|
| 1 | **The way back** (Task 5): a reader that turns the tree into a `Pack`, and `karb pack apply` accepting the folder. References between records become `@key` and rows are ordered after what they point at | Without it the tree can be read but cannot seed a site, and ADR 0017's round trip is not tested |
| 2 | **The host step** (Task 6): `karb-ctl genome-commit <site>`, the export run as the site's user, the repository kept where only root writes, a daily timer | The site's process must not run git or hold a repository credential |
| 3 | **The tie to a backup**: the commit subject carries the event number of the head file, and no commit is made when only that file moved | A commit and a backup can be matched; restore from repository plus backup (slice C2) needs it |
| 4 | **Plans** (`plans/<slug>.json`) | A pack carries them; they are not a record type, so a list of record types misses them |
| 5 | **The engine's files** (`engine/`: agents, workflows, prompts, routing, budgets, policy, nodes) and **the theme package** (`theme/`) | They are the shape of the site's agents and look, and live as files outside the database |
| 6 | **The `ai` settings group** | The site's switch for model calls is shape |
| 7 | **`media.lock`**: every stored image a held record refers to | The files travel with the backup; the tree must say which ones it needs |
| 8 | **`--check` with an exit code** | A host or a person can ask "did the shape change" without writing |

**Findings from building it once.** This plan was built on a parked branch (`claude/cell-c1-genome-parked`, no pull request, not for merge) before the export was given to one builder. An independent review of that build found points the one export and its host step should be weighed against:

1. A host step that copies a tree written by the site's user must refuse every hidden name (`.git`, `.gitignore`, `.gitattributes`, `.gitmodules`) and any name outside `[A-Za-z0-9._@-]`, and run git with hooks and the file-system monitor switched off. Checking for plain files alone is not enough.
2. The check and the copy must work on the same bytes: move the tree into a folder only root owns, then check it, then copy. Refuse hard links and cap size and file count.
3. Images are referred to in two ways: as `/media/<id>` inside text, and as a bare id in fields with the `image_file` widget (site logo and favicon, product photos, search images). A list of needed files must follow both.
4. A stored string that starts with `@`, at any depth, is read by `pack apply` as a key; a stored string with `{{` is read as a placeholder. The way back must say so or escape them.
5. The engine's files should be copied only when they parse under the engine's own types, not as raw bytes.

## Not in this slice

A remote, a repository per cell and restore from a repository (C2). Applying a changed genome to a running site (C3). Views and screens, record types defined at run time, skills and grants as genome files: each joins the tree when it exists as stored data. Moving the database or changing the site's operating-system user.

## Not verified

- Whether every listed store offers a "list all" read today, or whether one needs a small addition.
- Whether a site's user can write a scratch folder that the host can then read, under the unit's current sandbox settings.
- The size of the tree for karbaft.ir and for the largest demo site.
- Whether the event log's head is readable from a read-only connection the way `karb status` reads it.
