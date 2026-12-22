# The home as a repository: `karb home export`

A site's definitions can be written as files, kept in git, and applied to another site. This is stage 1 of `docs/superpowers/specs/2026-12-22-entity-os-architecture.md`, first slice.

```
karb home export --config site.toml --to /path/to/repo            # write the tree
karb home export --config site.toml --to /path/to/repo --commit   # and record it with git
karb pack apply  --config other.toml --pack /path/to/repo --dry-run   # what it would add elsewhere
karb pack apply  --config other.toml --pack /path/to/repo             # add it
```

## What is written

The tree is a pack (`docs/guides/pack-format.md`): `pack.json` and `media/`.

| In `pack.json` | From |
|---|---|
| `theme` | the theme settings |
| `site`, `chrome`, `brain`, `languages`, `layout` | each settings group, when someone has saved it; a group never saved is left out |
| `modules` | the modules that are on |
| `pages`, `posts` | every page and post, in slug order |
| `plans` | every plan, in position order |
| `compositions` | every saved piece, each version |

A `/media/<id>` address in any of these becomes `media/<file>`, and the file is written under `media/` with its own name.

## What is never written

- **No row of any other kind.** Leads, bookings, customers, products, messages and every other record stay in the database. `seed` is always empty.
- **No other settings group**, so no provider key and no wallet figure.
- **No translations.** They have their own file: `karb translations missing` and `karb translations import`.
- **No users, sessions, events or files that no page, post or setting refers to.**

## What does not travel

Each of these is reported as a `note:` line.

- **The logo and the tab icon.** They are ids of stored files; a pack cannot carry them. Set them again on the other site.
- **A picture inside a piece.** Applying a pack uploads no media for a piece, so its reference is kept as stored.
- **A block that does not read.** It is left out of its page.
- **A plan's "on sale" switch.** Every plan arrives archived, as with any pack.

## How it behaves

- **Runs no command.** The site is opened the way every `karb` command opens it, and nothing of it is changed; it may be running.
- **Stable.** An unchanged site rewrites nothing: every line printed starts with `=`. A change shows as the files it touched: `+ pack.json`.
- **Only its own files.** In `--to`, the export writes `pack.json` and `media/`, and removes a file under `media/` it no longer holds. A `.git` folder, a README and anything else are left alone. A directory that holds other files and no `pack.json`, a `pack.json` with another `id` (an authored pack), or a link where the export writes, is refused.
- **Only the site's public media.** A file is written only when it is one the site itself serves at `/media/<id>`. A reference to anything else (a file that is gone, one larger than 64 MiB, or a private file) stays as `/media/<id>` and is reported on standard error as `note: media <n>: …`, with no address and no name.
- **Only the two forms a pack uses.** A whole value `/media/<id>`, or a markdown `](/media/<id>)`. An address written any other way (with `?w=640`, inside raw HTML) is left as it is.

## `--commit`

Runs `git` in `--to`: `git init` when there is no repository, then one commit when something changed. The commit message ends with the number of the site's newest event:

```
home: export

Karb-Event-Seq: 1042
```

It prints `committed at event 1042` or `nothing to commit`. The container image carries no `git`; use `--commit` where git is installed, or commit the directory yourself.

## Applying an export

`karb pack apply` reads the tree as any other pack: it adds what the target site lacks and keeps what is there. Applied to a fresh site, the result exports the same tree again; a test holds that for the dental, engineering and mobile-shop packs.

## Not in this slice

Pushing to a remote, applying a change to something that already exists (today a pack only adds), record definitions, workflows, skills, views and grants as files, and a repository created when a site is provisioned. The spec's §5 lists them under stage 1.
