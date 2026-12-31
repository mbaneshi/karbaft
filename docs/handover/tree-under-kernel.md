# The pure part of the page tree: name by name, before the move

After F, `claude/f-answers` 66d6c39a4: two pieces, the pure one first, under the kernel beside `karb-theme`, without
`sqlx` and without `karb-core`. Read on `train/2` `206476e48`; nothing moved.

## The 36 kernel names the tree's eleven files use

| Verdict | Names |
|---|---|
| **Pure, goes down with the tree** (21) | `FieldErrors`, `CommandError` (both in `command_error.rs`, only `BTreeMap`); `definition::{Definition, Kind, SlotDecl, Translatable, VariantInfo, check_schema, ensure_schema, translatable}`; `validate::schema_errors`; `translation_text::source_hash` (needs `sha256_hex`); `text::Lang`; `stored_shapes::{PLACE_HELP, PLACE_REFUSED, PLACE_STYLE, WRITES_PLACE_KEYS, refuse_place_writes, written_help}`; `public_page::{RESERVED, slug_ok}` |
| **A list the app fills: handed in** (2) | `module::is_public_prefix`, `view::read` |
| **Not pure: stays above** (13) | `command::{Command, ErasedCommand, Autonomy}`, `ctx::Ctx`, `entity::{Entity, EntityDef, EntityStore}`, `module::{Module, ModuleBuilder}`, `public_page::{PageError, PageFuture}`, `module_db::Read`, `settings::layout_on_in` |

So the move takes about 660 kernel lines down with it (`definition`, `validate`, `text`, `stored_shapes`,
`command_error`): moved, never copied.

## File by file

| File (`core/site/`) | Goes | Stays in core |
|---|---|---|
| `node`, `layout`, `expand`, `composition`, `translatable` | whole | |
| `blocks` | the descriptions and checks | `BlockRead`/`SourceDecl` wiring |
| `action` | paths and actions | `intake` over `EntityDef` |
| `page` | types and checks | `impl Entity for Page` (core's trait: allowed there) |
| `source` | `Bind`, `BindSpec`, `REPEATS`, `MAX_ITEMS` | the sources and their reading |
| `change`, `mod` | | all: commands and registration (later `crates/pages`) |

## The one knot, for F

`blocks`, `page`, `composition` and `node` check a bind against the registry of sources (`may_bind`, `check_binds`,
`sources_json`), and a source carries a function over `Read`. Proposal: the pure crate holds what a source
**declares** (name, filters, fields, limit); core keeps the reading function beside it. Is that the shape? And the
crate's name: `karb-tree`?

## Proofs on the base, before any move

- Server, 14 test files, 176 passed, 0 failed: binding_snapshots, blocks_catalogue, brand_golden,
  catalogue_snapshots, empty_section, language_public, layout_render, node_style, offer_preview_golden,
  page_snapshots, palette_render, pending_proposal_v0_18_35, proof_site, scale_snapshots.
- `karb-core` (testkit) and `karb-theme`: 1,303 passed, 0 failed.
- Byte for byte: no file under `crates/*/tests/**/golden*`, `schemas.json` or `layout_catalogue.json` changes in the
  move's commit.
- After the move, not yet run: there-and-back, 11 packs, against v0.18.54.

## Handover

- **contract-file:** D1 does not go into `karb-pages`; it goes under the kernel. `karb-pages` gets what stores, edits
  or asks the database, and will name the pure crate as a dependency (with `source`'s reading and `change`).
- **cell-spec:** `server/style.rs` and `tokens.rs` go into this same pure crate, after the tree. Its dependencies:
  `karb-theme`, `karb-look`, `serde`, `serde_json`, `schemars`, `jsonschema`, `anyhow`; no `sqlx`, no `karb-core`.
