# Page builder and look: the 5,674 lines left

On `claude/page-draw` `80580b6ca` (65 doors, 102 calls). From reading the code and `claude/f-answers` `d0b91ecf1`;
nothing built or run.

## The order

| # | What leaves | Lines | Names and doors it needs |
|---|---|---|---|
| 1 | Phone bar's drawing (`phone_ui.rs`, `header_ui.rs`) | 52 | none |
| 2 | Frame and drawing in (`public/frame.rs`, `public/draw.rs`) | 636 | closed addresses: no door, the host hands the answer in (13:22). Store front, currency and member sign-in as the frame reads them: none named yet. The booking block stays in the server until Booking brings its named read (19:08) |
| 3 | Routes, blog, posts source (`public.rs`, `public/blog.rs`, `posts_source.rs`) | 969 | visits, old addresses and aliases stay the host's (13:22). Translated posts go with `language.rs`; the base-language read in `posts_source.rs` has no name yet |
| 4 | A visitor's form (`forms.rs`, `action.rs`) | 701 | `Answer::Go` and `run` exist; the request's words and language (`req.t`, `req.lang`) were not found |
| 5 | Change sets, piece library, page changes, page and post records, their reads, the two APIs | 3,254 | `tx.settings::<G>()` and `db.check_settings::<G>()`, own group only (13:22); a module submitting a proposal. Not found on this base. Before code, half a page to F: how the engine proposes, and how "all or nothing, with the approver's rights" holds in a shared program (13:22) |

Those lines and `render.rs` (62, stays) make 5,674. Piece 5 is last because the kernel's `changeset.rs` calls the piece
library and the page changes, and the engine calls the change sets; the preview needs 2.

**Ask F before 4:** at 05:34 the visitor's write path (about 330 lines) was to stay in the server, as the one place of
that boundary; at 19:36 it is not among what stays.

## What stays for good

Nothing in the kernel. In the server only `render.rs` (the host's renderer: words, dates, brand) and a thin edge around
the pages in `public.rs` and `blog.rs` (counting visits, old addresses), which F guesses at a little over a hundred
lines, to be counted with step 3 (19:36).

The change sets (1,464: `changeset.rs` 1,277, `changeset_op.rs` 12, `api/changesets.rs` 175) are in this row because
their work is the page: their operations are pages, pieces and the site's colour, and the agent is only one caller
(09:35). They stay where they are until step 5 and then leave too; being counted here is not a fall.

Not in the 5,674, but F gave it to this row: `/v1/sources` (18:24).

## The privacy notice in a form's consent line

It waits for no piece and can go now (F, 19:36). `public/draw.rs` asks `privacy_published` and, a few lines lower, calls
`base_ctx_of`, whose `site.privacy_page` already holds the same answer from `site.menu`. Move that call (and `look`,
which it needs) above `block_site`, read the field, and remove `privacy_published` from `public/frame.rs`: one query
fewer on each page.

## Can start now: step 1

`phone_ui.rs` imports `karb_core::text::Lang` (in `sdk`), `karb_public::Phone`, `minijinja` (already a dependency of
`karb-public`), `wording::t` and `language::localize`. The words are already handed to `karb-public` (`Host.words`).
`localize` uses `karb_core::module`, so it stays: `frame.rs` localizes `bar_book_href` before it calls `bar`. No new
name and no door. The test asserts the server's English word, so it stays in the server or gets words of its own.
`header_ui.rs` only hands on `karb_pages`'s type; its one user, `app.rs`, can name it directly. The consent line needs
no name either. Both are checked against `use` lines and paths, not compiled.
