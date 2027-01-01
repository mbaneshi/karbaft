# The last of the page builder out of the kernel (base ada380469)

For F. Read from imports; nothing built or run. "?" = unsure.

**Yes, in two moves, but not into `crates/pages`.** karb-pages is a shared program, so `sdk_boundary` holds it to `core::sdk`;
this code needs about a dozen things sdk does not give. karb-plans left as an ordinary library (`c634aff41`: one commit,
`src/store/`, tables by name, its own write count). Do the same: a new library (name: F's) that server, engine and packs
depend on and the kernel never names.

1. **Free first: `changeset.rs`, 1,277 lines.** It calls `site/`; `site/` does not call it (only the 12-line `Op`). So it is the
   one half that can go alone. Site is bigger (1,432) but cannot go first: the kernel's changeset would name the library, a circle.
   `changeset_op.rs` stays one move, because `library.rs:225,247` builds `Op`.
   `api/changesets.rs` (175) can stay in server. SQL: 2 writes (lines 394, 912); the retention delete stays in `retention.rs`.
   For your 13:22 condition: the engine is a library, so it depends on the new crate directly (no door), and approval stays one
   `begin_write` transaction with each op authorized as the approver (`approve_in`), unchanged.
2. **Then the site files**, after #1664 (booking), with `translation.rs` (346; no caller in the kernel; already ruled to go with
   the pages). `page.rs` (30) should stay: `Page` is karb-tree's type and `Entity` the kernel's, so no third crate can hold the
   `impl` (a wrapper type could, but that changes what every caller names). `source.rs` and `action.rs` stay, as ruled.

You ruled pieces 12 and 13 "together and last"; two commits is my proposal. One move of about 2,700 also works.

**Kernel must open (`pub`)** for move 1: `entity::{create_in, update_in, piece_versions, refuse_place_keys}`,
`EntityStore::{pool, changed}`, `EntityDef::validate`, and `library::{prepare, validate}` until move 2. For move 2 also
`entity::delete_in`, `EntityStore::{begin, update}`. Whether the sdk-boundary spirit allows this widening is yours to say.

| File (lines) | Kernel callers | Outside callers (src) | Beyond sdk | Circle, and the break | Move |
|---|---|---|---|---|---|
| `changeset.rs` (1,277) | none import it (`command_error` has its variants; `retention.rs` its table) | server `app.rs:23,84,1242`, `api/changesets.rs`; engine `agent/turn.rs:24`, `assistant/{mod.rs:19,tools.rs:15,turn.rs:34}` | `Commands`, `EntityStore`, `SettingsStore`, `layout_on_in`, `eventlog::append`, `begin_write`, the `entity::*_in` above | none | 1 |
| `changeset_op.rs` (12) | `library.rs` | as above | none | would be one in move 1: leave it | 2 |
| `site/change.rs` (439) | `changeset.rs:21` | server `pages_cli.rs:10`; engine `agent/answer.rs:15` | `ErasedCommand`, `EntityStore`, `layout_on_in` | changeset: gone after 1 | 2 |
| `site/library.rs` (568) | `changeset.rs:25` | server `app.rs:1220`, `api/compositions.rs:66,100`; packs `pack.rs` (3) | `entity::{create_in,delete_in}`, `layout_on_in`; reads `event_log` by name | same | 2 |
| `site/mod.rs`+`module.toml` (58) | none | server `app.rs:40,1178` | `store_commands` | keep module id `site`; kernel keeps a small `site/mod.rs` for what stays | 2 |
| `site/post.rs` (52) | `translation.rs:15`, `reads.rs:4` | server `posts_source.rs:10`, `public/blog.rs:13`, `language.rs:11`; packs `pack.rs:45`, `pack_demo.rs:34` | `slug_ok` (take `karb_base`'s) | `translation.rs`: moves with it | 2 |
| `site/reads.rs` (285) | none | asked by name only; `public/blog.rs:138` takes `newest_first!` | `translation_text` (take `karb_tree`'s) | none | 2 |
| `site/page.rs` (30) | `registry.rs:446`, `translation.rs:15`, `changeset.rs:20` | `Page` is karb-tree's | `RESERVED`, `is_public_prefix` | orphan rule, above | stays |
| `site/source.rs` (187) | `module/mod.rs:121,264`, `registry.rs:428,442`, `sdk.rs:132,169` | server, engine, shop, appointments | | | stays |
| `site/action.rs` (19) | `module/mod.rs:286`, `registry.rs:431`, `sdk.rs:131` | through sdk | | | stays |

**After #1664** (read on `train/13`, 761b5242b): nothing in `action.rs` becomes free; `check_page_intake` is still called. All of
`reads.rs` can go, including the new `site.block`: `appointments` asks it by name. #1664 edits `reads.rs` and `site/mod.rs`,
so move 2 waits for it; move 1 need not (?: its guard numbers will conflict).

**Tests and guards.** Move 1 takes `tests/changeset*.rs`. Many core tests boot `SiteModule`; for move 2 they move too or core takes
the library as a dev-dependency (?). Lower `PAGE_BUILDER_TIES` and `LINES_IN_A_CIRCLE`; add the crate to `OTHER_CRATES`,
`leaves_map`, `LEAVES.md`, `table_writers`.

**A second worker** can take `server/public*`, `forms.rs`, `action.rs`, `posts_source.rs`, `render.rs`, `modules/*`, karb-public
or the dashboard (not `app.rs`, not the engine's turn files). The guard files and `LEAVES.md` will collide whoever works.
