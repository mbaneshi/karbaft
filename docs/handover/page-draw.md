# The next cut of the row "Page builder and look"

Branch `claude/page-draw`, on `claude/page-leaves` `7db2cb692` (which holds `claude/karb-sheet` `13a5ddc68`,
`claude/public-cut` `7250eb56f` and the brand, `claude/row-brand-6` `c20956cf1`), with `dev` `63894ae23` merged in.
The order is `claude/row-page-builder-order` `5c26a26da`, as F ruled on `claude/f-answers` (read up to `5f4a1f5c8`).

## Step 1: `dev` merged

No conflict. `dev` brings the dashboard's charges pages and a release note; nothing in Rust. The leaves numbers are
unchanged: Page builder and look 7,271 lines, 68 doors, 111 calls.

Checked on the merged tree (its own target, debug without debug info): `scripts/boundary-check`; `cargo fmt --all
--check`; clippy with `-D warnings` for all targets (default, `-p karb-server --no-default-features`, `--workspace
--features mcp`); the leads build; `scripts/ci-test -p karb-server --locked --no-default-features`: 1,297 passed, 9
failed, 2 ignored with a placeholder for the dashboard build, and the two files that failed (`admin`, `fleet_demos`)
pass whole (11 and 23) with a built dashboard copied from another worktree. CI's full run was not run here.

## Step 2: the drawing of the public page

| Commit | What | Kind |
|---|---|---|
| `3dd4bfe78` | the words, a day in words and the brand are handed to the renderer | change |
| `85590e733` | `render.rs` (templates, filters) to `karb-public`, 608 lines | move |
| `fb3a30343` | `sdk_boundary`: `karb-public` and `karb-pages` may name `karb-tree` and `karb-sheet` (F, 13:58) | guard rule |
| `e3a8ed75a` | the node drawing takes a renderer and values, not the server's state | change |
| `384c98c6f` | nodes, sections, the page's CSS, the preview banner to `karb_public::draw`, 501 lines | move |
| `dc9c8878a` | header and footer drawn from blocks and items handed in | change |
| `f45b8616b` | header, footer, menu to `karb_public::chrome`, 182 lines | move |

The server keeps a thin `render::Renderer` around `karb_public::render::Renderer`, so no caller changes. `karb-public`
now embeds `themes/default` and depends on `karb-markdown`, `karb-sheet`, `karb-tree`, `minijinja`, `rust-embed` and
`mime_guess`. The drawing asks the kernel nothing, so no named read was added.

## Served bytes

Base `6b7907358` (step 1) and `f45b8616b`, each built in its own worktree target. Ten sites seeded from the packs with
invented names (one with `--demo --public-sample`), the same data served by both: 185 responses (pages, 404s, the
sprite, `robots.txt`, `sitemap.xml`, 36 sends of a form with nothing filled or a broken number), status, content type
and SHA-256 of the body: **0 differ**. Planted: one space in the page's CSS gave 87 differing; an emptied footer menu
gave 165. Not covered by this comparison: second-language pages with translations, the phone bar, an owner's own menu
(the snapshot and language tests hold some of these).

## Joined with batch 8

`claude/batch-8-w3` `7cf0e2d1d` merged into this branch at `e2077a255`. Six files conflicted: `Cargo.lock` and
`crates/public/Cargo.toml` (both sides' libraries), `server/brand.rs` (the slim file of this side and batch 8's
`note`), `server/lib.rs` (both changes), `leaves_map.rs` (batch 8's lists, with `brand` and `sheet` counted) and
`LEAVES.md` (both sides' rows and file lists, numbers measured again).

`karb-public` is now counted ("Stays: public side", 2,523 lines), so the 1,291 moved lines that stood in no row are
in that row, and the paragraph about them is gone from `LEAVES.md`. "Page builder and look": 6,143 lines, 67 doors.

Checked on the joined tree: `cargo fmt --all --check`; `scripts/boundary-check`; clippy with `-D warnings` for all
targets (default, `-p karb-server --no-default-features`, `--workspace --features mcp`); the leads build;
`scripts/ci-test -p karb-server --locked --no-default-features`: 1,303 passed, 0 failed, 2 ignored (with a built
dashboard); `scripts/ci-test` for `karb-core`, `karb-public`, `karb-sheet`, `karb-pages` and `karb-brand`: 1,397
passed, 0 failed, 2 ignored. Not run: the default-features test run, the modules' own tests, CI. The served bytes
were not compared again.

## Stopped here: what F has not decided, or needs a piece that is not built

- **The frame of a page** (`base_ctx_of`, not found, the reads of stored pages) stays in the server. F 13:22: it takes
  the site's name and menu by a named read `pages.frame`, after piece 10. The `chrome` and `site` settings groups are
  still the kernel's, and a program cannot name them through `sdk`; the kernel's own users of those types (notices,
  translation, packs) have no way to read them once they move. So `pages.frame` is not built. The frame's direct queries
  on `site_page` (menu, privacy notice) go with it.
- **The phone bar.** The order says its settings group may move to `karb-pages` now. The frame reads that group by type
  in the server, and no answer says which read hands it over afterwards (`pages.look` widened, or `pages.frame`); it
  carries the business's telephone. Left with the frame, `bar()` with it.
- **A visitor's form.** The block and what it shows are drawn in `karb-public`. `forms.rs` and `action.rs` stay: the
  notice pages need the frame. F (05:03) puts the form's own questions in `karb-tree`; their mark needs `sha2`, which is
  not on the tree's closed list of libraries (`tree_crate.rs`), a guard change no answer names. So the mark is handed
  into the drawing. The field error sentences are F's to `karb-words`, given to another session.
- **A booking block** is still read and drawn in by the server (F, 13:22: with the Booking row).
- **Routes, blog, static files** (piece 8): not started.

## Checked on the head

`cargo fmt --all --check`; `scripts/boundary-check`; `scripts/boundary-rises` over `63894ae23..HEAD` (every rise has
its line); clippy with `-D warnings` (default, `-p karb-server --no-default-features`, `--workspace --features mcp`); the
leads build; `scripts/ci-test -p karb-server --locked --no-default-features`: 1,298 passed, 0 failed, 2 ignored (with a
built dashboard); `scripts/ci-test -p karb-core -p karb-public -p karb-sheet -p karb-pages --locked`: 1,379 passed, 0
failed, 2 ignored. Not run: the default-features test run, the modules' own tests, CI.
