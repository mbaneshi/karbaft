# The genome: a site's shape as text

`karb genome export --config <config.toml> --out <dir>` writes what the site *is*
(its settings, pages, posts, pieces, plans, catalogue and booking setup, translations
and agent files) as a folder of small text files. The same site state always gives the
same bytes, so git shows only real changes. Nothing about a person and no key is written.
The decision record is ADR 0826.

## The tree

```
cell.toml                format, site name, base language, enabled modules
cell.lock                the event log's last number and hash, the karb version
settings/<group>.json    site, chrome, theme, languages, layout, brain, ai
pages/<id>.json          one page as stored
posts/<id>.json          one post as stored
pieces/<type>@<n>.json   one version of a piece
plans/<slug>.json        one plan
seed/<type>/<id>.json    other records a pack may seed (services, products, FAQ, ...)
translations.json        translations of the records and settings above
engine/                  a copy of <data_dir>/engine/ (agents, workflows, prompts, ...)
theme/                   a copy of <data_dir>/themes/active/, when the site has one
media.lock               the public images the records refer to: id, name, size, type
```

Left out: users, sessions, leads, bookings, purchase requests, CRM records, the
assistant's source texts, the wallet, the event log, stored files, the `notify` and
`control_room` settings and every provider key. The lists are in
`crates/server/src/genome.rs`; a new record type or settings group must be put on one
of them before the tests pass.

## Commands

- `karb genome export --config <c> --out <dir>` replaces `<dir>` as a whole and prints
  one line per folder with its file count. A `.git` folder in `<dir>` is kept. A folder
  that is not empty and has no `cell.toml` is refused.
- `karb genome export --config <c> --out <dir> --check` writes nothing. It prints
  `+ path` (new), `~ path` (changed) and `- path` (gone) and exits 1 when there is any.
  `cell.lock` is not compared: it moves with every event.
- `karb pack apply --config <c> --pack <dir>` accepts a genome folder. Like any pack it
  adds only what the site lacks, so it is for seeding an empty site. It prints a note for
  each part a pack cannot carry (the `ai` switch, translations, `engine/`, `theme/`).
  Text that holds `{{` is read as a pack placeholder.

## On a host

`karb-ctl genome-commit <site>` exports as the site's own user and commits the tree to
`/var/lib/karb-genome/<site>`, a git repository only root can write. It commits only
when a file other than `cell.lock` changed, and it never pushes. See `deploy/README.md`.

## Reading a diff

`git -C /var/lib/karb-genome/<site> log --stat` shows which pages, settings or pieces
changed and when. The commit subject carries the event number from `cell.lock`; a
backup taken after that event holds the data for that shape.
