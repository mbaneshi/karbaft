# Row "Page builder and look": what leaves, in which order

For F. Base `b43815984` (`claude/pages-line-settings`). From reading `use` lines, paths and F's answers; nothing built.
Replaces, for this base, the piece table of `row-page-builder.md` (`claude/row-page-builder`, counted before the tree,
theme and settings moved).

## Numbers

- This base: **9,540 lines, 64 doors, 167 calls**. A script copy of `leaves_map.rs`'s counting gave the table's own
  numbers (the cargo test was not run). `10,278 / 64 / 171` is `dev` `a665a113a`, 47 commits past this base's `dev`:
  there `site/theme.rs` (679) and `settings/layout.rs` are still in the kernel.
- Not in the 9,540: `core/changeset.rs` 1,277, `changeset_op.rs` 12, `api/changesets.rs` 175 (**1,464**). F counts them
  to this row (31 Dec 09:35); `LEAVES.md` here still has them under Agent and brief. Writing that raises the row to 11,004.
- Already gone: the tree (`karb-tree`), `theme`, `markdown`, the `theme` and `header` groups and `pages.look` (`karb-pages`).

## The order

`karb-pages` stores and edits, `karb-public` draws; neither calls the other (named read, command, or a library).

| # | Piece | Files (lines) | Lines | To | After |
|---|---|---|---|---|---|
| 1 | Brand | `server/brand.rs` 502 | 502 | `crates/brand` (F: yes) | **today** |
| 2 | Style and token sheets | `style.rs` 1,001, `tokens.rs` 284 | 1,285 | `karb-public` (unsure) | **today** |
| 3 | No move, a line in `LEAVES.md` | `pages_cli.rs` 675; `core/document.rs` 318, `document/commands.rs` 444, `document/sqlite.rs` 358; `site/source.rs` 187, `site/action.rs` 19 | 2,001 | "Stays" | F's word |
| 4 | Phone bar | `phone_ui.rs` 136, `header_ui.rs` 3 | 139 | group to `karb-pages`; `bar()` to `karb-public` with 7 | group: today |
| 5 | Templates and filters | `render.rs` 605 | 605 | `karb-public` | 1 |
| 6 | Drawing the nodes | `public.rs` lines 751-1365 | 615 | `karb-public` | 2, 5, 7 (cut the file first) |
| 7 | The frame of a page | `public.rs` lines 187-750 | 564 | `karb-public` | 2, 5, 10; `language.rs` |
| 8 | Routes, blog, static files | `public.rs` 1-186 and 1366-2079 (900), `posts_source.rs` 105 | 1,005 | `karb-public`; old addresses and aliases may stay | 6, 7 |
| 9 | A visitor's form | `forms.rs` 223, `action.rs` 532 | 755 | the write path stays; the rest to `karb-public` | 6, 7 |
| 10 | Site, chrome, site records | `settings/site.rs` 81, `site/chrome.rs` 299, `page.rs` 30, `post.rs` 52, `reads.rs` 162, `mod.rs` 43, `module.toml` 6 | 673 | `karb-pages` | `translation.rs` with it |
| 11 | Look and pieces over HTTP | `api/theme.rs` 256, `api/compositions.rs` 133 | 389 | `karb-pages`; preview to `karb-public` | 6, 7, 12 |
| 12 | Piece library and page changes | `site/library.rs` 568, `site/change.rs` 439 | 1,007 | `karb-pages` | with 13 |
| 13 | Change sets (outside today's count) | the 1,464 above | (1,464) | beside the pages; preview last | with 12 |

Lines of 1-12: 502+1,285+2,001+139+605+615+564+1,005+755+673+389+1,007 = **9,540**.

## Ties that decide the order

- **12 cannot leave before 13.** `core/changeset.rs` uses 12 names of `site/change`, `site/library` and `site/mod`; the
  kernel cannot call a shared program. Together 2,471 lines: read as two, merged as one, unless F puts the pure parts
  in a library under the kernel.
- **7 needs what 10 stores** (site, chrome) and may not call `karb-pages`: by named read, as `pages.look` does.
  `core/notify.rs`, `core/translation.rs` and `packs` use those types too; they need the read or the type below them.
- **`public.rs` is 2,079 lines:** first one commit that cuts it in four inside the server, moves only (6, 7, two of 8).
- **Calls into `public.rs`** come from booking, members, plans, sample site, demos, whats-new, module pages and
  change sets. A module gets the frame through `Answer::Page`; the host calls `karb-public` as a library.

## What each piece opens

| Who waits | Opened by |
|---|---|
| `brand::install_own` (on `dev`, not on this base; leaves with the brand, k1's note) | 1. It stays a small server function, since it also names the brand to `karb-packs` |
| `karb-packs` reading `brand.toml` through one reader | 1 |
| Studio's rest: `studio_brand.rs` (152) | 10 (`SiteSettings`, logo). Today without us: `karb_theme::FaceId`, `pages.look`, `Site.name`/`address`. `api/studio.rs` uses no file of this row |
| Languages, about 1,000 of 1,508: `language.rs` 665 | 7 (same crate, same move: it and `public.rs` use each other) |
| Languages: `translation.rs` 335 | 10 (F 10:42: it goes with the pages) |
| `changeset.rs` | 12+13 |

## Missing doors

| Piece | Missing on this base | On F's closed list | Who builds (if seen) |
|---|---|---|---|
| 1 | none: the server hands the folder and the lane in place of `Config` | - | - |
| 2 | none | - | - |
| 5 | none: `wording::t` is handed in as a function (F 05:04) | not needed | the piece's maker |
| 7 | `readiness::closed_addresses`, `leads_to` | no | nobody seen |
| 7, 8 | counting a visit, old addresses, aliases (host's work) | no | nobody seen |
| 6 | a booking block drawn inside a page | F's question to the founder | nobody seen |
| 9 | a page's form runs a command (`runs()`) | yes (with Booking) | nobody seen |
| 9 | `Answer::Go`, `req.t`, `req.lang` | yes | nobody seen |
| 11 | a module checks a draft value against a settings schema | no | nobody seen |
| 11, 13 | a module submits a proposal (`db.agent().submit`) | yes (MCP) | MCP's branches (`…-assistant-door`; content not checked) |
| 12 | `layout_on_in` inside a module's own transaction | no | nobody seen |
| 10 | a kernel user of a moved type reads it by name | named reads | nobody seen |

Already there for these pieces: `Who::Person`, writing addresses, `Answer::Page`, `Answer::Text`, `m.settings`, `source::read`.

## Can start today

**Piece 1, brand: `crates/server/src/brand.rs`, 502 lines, no new door.**

- Imports: `anyhow`, `serde`, `toml`, `tracing`, `std`, `karb_theme::{Rgb, contrast}`, and `karb_core::config::{Config, Lane}`.
  `Config` is read for the data folder and the lane only. `install_for` also calls `karb_modules` and `karb_packs`:
  those lines stay in the server.
- Callers keep `crate::brand::…` through a re-export, so `public.rs` is not edited.
- **Cut it again from today's file.** `claude/brand-library` (`f0a25138d`) does this move, but conflicts on this base
  (`brand.rs`, `LEAVES.md`, `leaves_map.rs`, `Cargo.toml`, `Cargo.lock`): colours and `karb_packs` came after it.
- Also: `"brand"` in `SHARED_PROGRAMS` (F) and in `leaves_map.rs`'s crate list; a "Stays" row; the path in `brand_only.rs`.

**Beside it, piece 2, `style.rs` + `tokens.rs`, 1,285 lines, no new door.**

- Imports: `karb_theme`, `karb_look`, `std`, and `karb_core::site::{…, theme, node}`, which only hands on `karb-tree`
  and `karb-theme` names. No `AppState`, no SQL.
- Re-export in `server/lib.rs` keeps `public.rs` and the tests' paths.
- One snag: `tokens.rs` includes `../assets/tokens/*`, which `tokens.mjs` and `tokens.test.ts` name. Keep the files and
  lengthen the include path, or move all three.
- `karb-public` is **not** in `leaves_map.rs`'s crate list: add it with a "Stays" row, or 2, 5-9 vanish from the count.

## Unsure

- Piece 2's home (`karb-public`, or a pure library); piece 3 (only `pages_cli` follows a clear ruling: a command line
  belongs to the host); the line ranges of `public.rs` (cut by function, not tried); how much of 9 stays
  (F's "about 625" was of 1,114 lines, with the limiter, now `server/limiter.rs`).
- Doors reached through a method or a macro are not seen, so 2's and 1's "none" holds for names, not yet for a compile.
