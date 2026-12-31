# The theme's choices into `karb-theme`, and `pages.look`

31 December 2026. Branch `claude/row-theme-settings`. The head holds `train/3` `517e2ecf4`, `claude/row-pages` `5b17202f9` and `claude/row-public` `9000bce6c`. `claude/karb-base` is not in it: nothing here needs it. Asked by F (`claude/f-answers`, 05:34 and 06:21 UTC).

## What moved

| What | Now |
|---|---|
| `ThemeSettings` with its derive, scales, fonts, `look_css`, `upgrade_value` | `karb_theme::settings`; `karb_core::site::theme` is kept as a name for it. `choices` is public now, for the group's check |
| the `theme` group and its check | `karb_pages::settings::theme::ThemeGroup`, a transparent shell |
| `theme` and `header` | declared by the built-in program `pages` (`karb_pages::Pages`) |
| how a public page gets them | `karb_public::look` asks `pages.look` once a page; the server draws with the answer |

`core/site` changed by two files: `theme.rs` left, `mod.rs` got one `pub use`.

## Whose group it is (F, 06:21 UTC)

Until `cbfc5722b` the second half could not be done: `Read::settings` (`core/record_hook_calls.rs:30` there) asked `group_is_of` (`core/site_facts.rs:115` there) with the asking module's name. A named read's load has no module name, and the two stored names, `theme` and `header`, are not named for `pages`.

Now:

- What a module declares with `m.settings::<G>()` is kept beside its records (`module_db::Own`), and `Read::settings` asks that.
- The declare rule stays (`core/module/registry.rs`, `group_is_of`). `OLD_GROUPS` got `("pages", "theme")` and `("pages", "header")`: stored names that are not their module's id.
- `Registry::keep_place::<G>()`: the server says where the two groups stand in the list, the program registers them there. So `/v1/schema` keeps its order. Only the same type takes a kept place.

Every group that a module reads today is still read: the one caller outside tests is `work` (`task_rules`), which declares it. Two more names fit the old rule without being declared by that module, `site` (module `site`) and `public_sample` (module `public`); nothing reads them through `Read::settings`, and they are not readable that way now. For F.

## Behaviour

Same bytes (below). Different, and not in any answer:

- `theme` and `header` are read in one snapshot, on the read-only pool. The rest of the page is read as before; a page has no single snapshot.
- The two warnings keep their words; their log target is now `karb_pages` or `karb_public`.
- A preview with a draft theme asks too, for `header.stay`.
- Cost, not measured: one read transaction a page, and `Read::settings` builds the schema of a tolerant group (`theme`) each time a row is there. To be measured with `pages.look`.

## Proof

A throwaway test wrote one file from invented data: `/v1/schema`, `/v1/modules`, the two groups and their revisions, the refusals, the derive and preview routes, the rows of `settings`, `revisions`, `document_version`, `event_log`, `site_modules` and the table names, and the public pages with the groups absent, set, old, of a later release and unreadable. Ids and moments were made steady. Base: `row-public` joined with `row-pages`, its own tree and target.

| | SHA-256 |
|---|---|
| base, twice | `e1c253a71995c897215e10a324b304cf269bf43f7cc00d8a5d121f9b16d67285` |
| this branch | the same |
| planted: the group's label one mark longer | `3d9274884a9a903fc7e4d14737046ef8db3c6347e102bdd332285f8bbf5e07a9` |
| planted: `stay` always false | `2216c9ca3e37d65fa34a2837a86250a792420f39f2ec595508d5ebb986aadbd2` |

Planted faults held by `crates/core/tests/pages_look.rs`: another module that declares a type named `theme` is refused at the start, one that only reads gets an error, a module whose id is `theme` cannot take the kept place; `pages` cannot be switched off.

## Counts that rose

Each has its `Raises:` line (`scripts/boundary-rises` shows them).

## Checks

| What | Result |
|---|---|
| `karb-server`, all of it | 1,943 passed, 0 failed, 2 ignored (`public_same_bytes` 6 among them) |
| `karb-core` | 1,298 passed, 4 ignored |
| `karb-engine` | 404 passed |
| `karb-theme`, `karb-pages`, `karb-public` | 33 passed |
| `karb-modules` | 5 passed |
| `clippy -D warnings` (the six changed crates), `fmt`, the `leads` build, `boundary-check`, `boundary-rises` | exit 0 |

Some server tests read the dashboard's build: with a placeholder page in its place they fail for that reason alone.
