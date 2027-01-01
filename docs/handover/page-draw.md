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

## Piece 10 and the frame's read

The mark of a visitor's form is `karb_base::hash::sha256_hex` over the same bytes in one piece, held by a test on a
value recorded from the old code; the questions moved to `karb-tree` with it. Notices take the site's name from the
kernel's own reader, and a translation of `site` or `chrome` is checked against the registered group, by name. The
`site`, `chrome` and `phone` groups are `karb-pages`'s now, in the places they had; stored data is as it was
(`shapes.txt` has no difference). The `site` group's primary colour has no production reader; the stored field stays,
since taking it out changes the stored shape.

`pages.frame` gives `karb-public` the two groups and the phone bar (number, link and words only while the bar is on).
`site.menu`, beside `site.addresses`, gives the published pages of the automatic menu (slug and title, oldest first,
without home and the privacy notice; in a second language the translated ones under their titles), whether the privacy
notice is published and whether the blog has a post. The owner's own menu comes from `pages.frame`, the shop's link
from the shop. The kernel session said yes to both (`docs/answers.md` on `claude/f-answers`, 18:47 UTC): the two
public fields in `PERSONAL_FIELDS_GIVEN`, and `site.menu` as a temporary read that leaves with the pages. The kernel's
lines in a circle: 10,406 at the join, 10,039 after the groups moved, 10,142 with `site.menu`.

Served bytes, `650163dc7` against this head: six sites seeded from packs with invented names, four with the
automatic menu and two with their own, four with a second language, four with the phone bar on: 196 answers,
**0 differ**. Each planted change shows: menu order 128, translated titles 31, the language not passed 31, the privacy
link 95, the phone bar 126.

The server still reads the privacy notice on its own for a form's consent line (`privacy_published`).

"Languages" doors went 16 to 17 in `0eeb6af0a` because `server/language.rs` now asks `public::stored`, a name of the
page builder's row, whether a language has a post instead of reading the rows itself, and it stays until `language.rs`
leaves with the public side (`page-rest.md`, steps 2 and 3).

## Not built, or waiting for another piece

- **A visitor's form.** The block and what it shows are drawn in `karb-public`. `forms.rs` and `action.rs` stay in the
  server: the notice pages need the frame. The field error sentences are F's to `karb-words`, given to another session.
- **The rest of the frame** (`base_ctx_of`, not found, the reads of stored pages) stays in the server.
- **A booking block** is still read and drawn in by the server (F, 13:22: with the Booking row).
- **Routes, blog, static files** (piece 8): not started.

## Checked on the head of step 2

`cargo fmt --all --check`; `scripts/boundary-check`; `scripts/boundary-rises` over `63894ae23..HEAD` (every rise has
its line); clippy with `-D warnings` (default, `-p karb-server --no-default-features`, `--workspace --features mcp`); the
leads build; `scripts/ci-test -p karb-server --locked --no-default-features`: 1,298 passed, 0 failed, 2 ignored (with a
built dashboard); `scripts/ci-test -p karb-core -p karb-public -p karb-sheet -p karb-pages --locked`: 1,379 passed, 0
failed, 2 ignored. Not run: the default-features test run, the modules' own tests, CI.

## After piece 10: the consent line and the menu's titles

`c2384e347` (change): a form's consent line reads `site.privacy_page` from the frame's value; `privacy_published` is gone,
one query fewer on each page. `f79f160b4` (change): `site.menu` takes only the title of each translation; a row that is
not a JSON object is logged and left out, a translation without a title keeps the base title. One difference from before:
a translation whose title is readable and another field is not is now listed in the menu (it was left out).
Rises: the kernel's lines in a circle 10,142 to 10,162, the row's lines 5,674 to 5,678.

Checked at `f79f160b4`: fmt, `scripts/boundary-check`, `scripts/boundary-rises`, clippy with `-D warnings` (default, server
without default features, `mcp`), the leads build, `scripts/ci-test` for `karb-server` without default features (1,305
passed, 0 failed, 2 ignored) and for `karb-core`, `karb-public`, `karb-pages` (1,385, 0, 2). Served bytes against
`b4ab65734`, two separate targets: six sites from packs, each with a form page, 232 answers, 18 with the consent link and
16 with the line without it, **0 differ**; the consent link turned off on purpose: 18 differ. Binaries, SHA-256:
`10742839525ae61fa645d1d03c6805e46b86781474ff78d8c0ff2f3b956b2d6a` (before),
`72cdd510b2b2ef6ac4219a447029da698dcc7a0ab1c68e31a914729efd044536` (after).

## Step 1 of `page-rest.md`: the phone bar

`0ff0a5f9e` (change): the bar takes the booking address in the page's language and the words from the renderer.
`cf1866cb3` (moves only): `server/phone_ui.rs` is `karb_public::phone_bar`; `server/header_ui.rs` is gone and `app.rs`
names `karb-pages`'s type. The bar's test stays in the server, beside the call. No kernel name and no door. The row's
lines 5,680 to 5,653.

Served bytes against `e40e26f0a` (the same tree as `d2143f22f`), two separate targets, four sites with the bar on:
232 answers, **0 differ**; the bar's own words drawn in capitals on purpose: 32 differ. Binaries, SHA-256:
`617e7bf2dc8f58be4cf2ac38bab2aefab1215f98c3c1b6686f99923f5c0f1ad1` (before),
`964cf0572015db722add1b9d76d7638fcc4203478cc974f7a4adea360a6180f1` (after).

## Step 2 of `page-rest.md`, first part: the frame

`0ff0a5f9e` changes nothing a person sees: the same phone bar, drawn from values handed in.

`72cd9530c` (change, nothing different for a person): the server reads what it read before and hands it to one function.
`c29091c22` (moves only): that function is `karb_public::around`. No kernel name and no door. Still read by the server and
handed in, since no name is decided for them: the store front, the currency, member sign-in, the closed addresses; the
`site` and `chrome` groups are read into `karb-pages`'s types there too, which `karb-public` does not depend on. The
row's lines: 5,575.

Served bytes against `99b2a9f41`, two separate targets: 232 answers, **0 differ**; the cart's yes/no turned round on
purpose: 225 differ. Binaries, SHA-256:
`c06dad642e181a3f7ff5a6f9f0b19a0182e5a687be5f7af838e81dd0a47d37eb` (before),
`ef361476fb1aabe6f193af76c486d2ba3c999e937e0f921a3e43e97e11b1cc3e` (after).

## Step 2 of `page-rest.md`, second part: the drawing

`e07769ded` (change, nothing different for a person): the page's HTML is made by one function from values handed in.
`afb46b833` (moves only): it is `karb_public::draw::page_html`. The row's lines: 5,553.

Served bytes against `d142f1edf`, two separate targets: 232 answers, **0 differ**; the second-language mark turned round
on purpose: 58 differ. Binaries, SHA-256:
`91d0acde1a8e579447b45f739d043777b1f53705b2c80c171056b27036608eb0` (before),
`eed0afd83c356f65b97a3ad6f0010aaeb944e0e92a5e2a4e7a8b430615b3cbd3` (after). The comparison asks as a visitor only: a
preview's and the editor's render are held by the tests.

Stopped here, and not decided by anyone:

- `bound_data` stays in the server. It asks the kernel which modules are on, which `sdk` does not say, and reads through
  `sdk::source::read`, which `sdk` offers for a module's tests of its own sources. Either the host keeps handing the
  answer in, or F names it.
- A booking block is read and drawn in by the server; another session works on it.
- The store front, the currency, member sign-in: no named read. The stored `site` and `chrome` groups are read into
  `karb-pages`'s types in the server.
- Routes, forms and change sets: not started.

## Step 2 of `page-rest.md`, third part: the routes, the blog, the posts block (`claude/page-routes`)

On `68545e55e`. Three pairs of commits, each a change (nothing different for a person) and then moves only:
the posts block's link, day and summary (`karb_public::ready_fields`); a theme file's answer (`theme_file`,
`static_etag`); the home, blog and post pages (`home_html`, `blog_html`, `post_html`). `karb-public` takes `sha2`,
which the server already had. The row's lines: 5,553 to 5,511, calls 101 to 100.

Served bytes against `68545e55e`, two separate targets: seven sites from packs (a second language, a Portuguese one),
with status, body, caching headers and the second asking with `If-None-Match`, feeds, sitemap, robots and every theme
file: 0 differ at `1fc60ad05` (1,157 answers, then 1,178 with a bound list) and at `8db9b5cd9` (1,178). Planted: the
block's link 11 differ, the cache header 574, the blog's list 11. Binaries, SHA-256:
`a63ee3da23e3f3271199acacf043163ec4b5c116e6f0d5321cd97aa3bdacb7bc` (before),
`ca8d0ee726021f433b55856655be21bd9abb46075bcaf20d5d6b24d65da9b5d9` (after).

Checked at both heads: fmt, `scripts/boundary-check`, `scripts/boundary-rises`, clippy with `-D warnings` (default,
server without default features, `mcp`), the leads build, `scripts/ci-test` for `karb-server` without default features
(1,305 passed, 0 failed, 2 ignored) and for `karb-core`, `karb-public`, `karb-pages` (1,385, 0, 2). Not run: the
default-features tests, the modules' own tests, CI.

Stopped, not decided by anyone:

- The reads of a stored page (`load_page`) and of the site's own posts (`/blog`, one post, the posts block) have no
  named read. `Post` and the order of the list are not in `sdk`.
- A second language's pages and posts go with `language.rs`.
- The routes stay in the server: no door answers `/`, `/{slug}`, `/blog/{slug}` or `/static/…`. The counted visit, old
  addresses, aliases and the trailing-slash redirect stay the host's.

## Step 4 of `page-rest.md`, the notice pages (`claude/page-next`, on `claude/page-queue` `ada380469`)

`6a3eed038` (change, nothing different for a person): the words of the closed form and of too many tries, the drawing
of `notice.html` and the thank-you address are plain functions over values. `96e9f14f7` (moves only): they are
`karb_public::notice`. F, 31 December, 19:39 UTC. The redraw of a form stays in the server: it reads the translated
page. No kernel name and no door. The row's lines 5,623 to 5,575.

Served bytes against `ada380469`: a temporary test, not committed, sends forms to a Persian and a Portuguese site (one
page also in English) and writes down status, headers and body of 32 answers: **0 differ**. Planted: the thank-you
address changed, 13 differ; the closed form's Persian sentence changed, 2 differ. SHA-256 of both dumps:
`d35608235d813f353db1f3616ff5b2dcdb20aef9602e20b8584948e9ee8efa59`.

Checked at `96e9f14f7`: fmt, `scripts/boundary-check`, `scripts/boundary-rises` against `dev`, clippy with `-D warnings`
(default, server without default features, `mcp`), the leads build, the tests of `karb-core`, `karb-public`,
`karb-pages`, `karb-sheet`, `karb-brand` (1,440 passed, 0 failed, 6 ignored), and of the server's library and its form,
page, public and language files (310 passed, 0 failed). Not run: the rest of the server's tests, CI.
