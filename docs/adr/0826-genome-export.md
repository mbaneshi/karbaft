# 0826: The genome: a site's shape as text, committed to git by the host · two-way

**Status.** Accepted 2026-12-22 with the cell spec (`docs/superpowers/specs/2026-12-22-cell-architecture-design.md`, slice C1); the decisions are G1 to G8 of `docs/superpowers/plans/2026-12-22-cell-c1-genome-export.md`. Built: the export, its reader and the host step (#826). No kernel line changed.

**Context.** ADR 0017 (amended) plans an export of a site's definition and configuration that leaves secrets out and round-trips through `pack apply`. A pack already describes a site's shape as a file, and the engine's configuration is already files under the data folder. What was missing is the way back from a running site to text, in a form that git can hold and compare.

**Decision.**

1. **The tree.** `karb genome export --config <config> --out <dir>` writes `cell.toml`, `cell.lock`, `settings/<group>.json`, `pages/<id>.json`, `posts/<id>.json`, `pieces/<type>@<version>.json`, `plans/<slug>.json`, `seed/<type>/<id>.json`, `translations.json`, a copy of the engine's files under `engine/`, a copy of the theme package under `theme/`, and `media.lock`. The guide is `docs/guides/genome.md`.
2. **Two closed lists (G1, G7).** `SETTINGS_IN` and `TYPES_IN` in `crates/server/src/genome.rs` name everything the tree may hold, each with its reason; `SETTINGS_OUT` and `TYPES_OUT` name what it never holds. A test walks the build's registries: a record type or settings group on neither list, or on both, fails it, and so does a held type that declares a retention rule or intake fields. `collect` refuses such a type at run time as well.
3. **Same state, same bytes (G2).** Records are JSON with sorted keys, two-space indent, text as written and one final newline; `cell.toml` and `cell.lock` are TOML. No file carries the time of the export.
4. **Names (G3).** A file is named by the record's id, a settings group's name, a plan's slug or a piece's type and version. A name outside `[A-Za-z0-9._@-]` is refused, not rewritten.
5. **`cell.lock`.** It holds the event log's last sequence number and hash and the binary's version: a backup whose event log reaches that number holds this shape. It moves with every event, so `--check` does not compare it and the host makes no commit for it alone.
6. **Git stays outside the binary (G4, G5).** `karb-ctl genome-commit <site>` starts `karb-genome@<site>` (the export, as the site's own user, into its own scratch folder), refuses a tree that holds anything but plain files, copies it into `/var/lib/karb-genome/<site>` (root only) and commits there. The site's process never holds a repository or a credential for one. No remote is configured; pushing is slice C2.
7. **When (G6).** `karb-genome-commit@<site>.timer` runs it daily. The units are not installed by `provision`; switching them on for a site is a host step.
8. **Stored files (G8).** Never in the tree. `media.lock` lists the id, file name, size and type of each public image a held record refers to; the files travel with the backup.
9. **The way back.** `genome::to_pack` turns a tree into a `Pack`, and `karb pack apply --pack <dir>` accepts a folder that has a `cell.toml`. It keeps the rule of packs: it adds only what is missing. Changing a running site from a tree is slice C3.

**What a pack cannot carry, and so the way back leaves out.** The `ai` settings group, translations, the engine's files and the theme package (reported as notes when a tree is applied). Seeded rows get new ids on the new site, and fields that point at them follow.

**Consequences.** A new record type or settings group must be put on one of the lists before the build's tests pass. A person can read a site's history of shape with git alone.
