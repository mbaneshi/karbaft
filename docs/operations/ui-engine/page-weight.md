Status: finished (the measure, its warning text and its tests). Stuck: nothing calls it, because no place asks for warnings at a save yet. A full gallery passes the proposed 1 MiB: 3 MiB is proposed instead (see below). Next: the founder's number; `engine-spec` calls `judge`.

# The weight of a page (warning only, FD-84)

Code: `crates/server/src/page_weight.rs`. Tests: `crates/server/tests/page_weight.rs`; the report on our own pages: `tests/page_weight_own_sites.rs`. No kernel change, no new library, nothing stored.

## What is counted
The bytes of the HTML, CSS and script as Rust renders them, plus the stored size of every font, picture, video and linked file the page names, each once. A picture with several sizes counts as the one a phone takes (640 wide); a video counts its first source. Sizes are as stored or written, before any compression. Every font face a stylesheet declares counts, so fonts are an upper bound. An address whose size is not known is listed, not guessed.

A picture the owner uploaded counts as the stored copy `/media/{id}?w=` would send (`weigh_with_uploads`, read from `storage_variant`); a private file has no public size.

## What our own pages weigh (28 December, the ground for 1 MiB)
Measured in a test, on no server and no customer data: a fresh site, every pack under `packs/` applied to an invented business (its non-demo content), each crawled from the home page over same-site links (up to 60 pages), and every file a page names fetched from that in-process site. KiB as stored or written, before compression.

| site | pages | lightest | middle | heaviest | of the heaviest: font, picture |
|---|---|---|---|---|---|
| fresh site | 1 | 140 | 140 | 140 | 108, 0 |
| dental | 5 | 198 | 200 | 258 | 161, 44 |
| dental-leads | 4 | 200 | 212 | 226 | 161, 27 |
| engineering | 4 | 147 | 154 | 173 | 108, 27 |
| handicrafts | 4 | 147 | 149 | 422 | 108, 261 |
| law-office | 5 | 216 | 219 | 245 | 180, 27 |
| mobile-shop | 4 | 220 | 222 | 375 | 181, 139 |
| one-page | 1 | 212 | 212 | 212 | 108, 59 |
| professional | 5 | 144 | 144 | 153 | 108, 0 |
| restaurant | 5 | 145 | 151 | 210 | 108, 55 |
| salon | 4 | 229 | 231 | 388 | 181, 150 |
| showcase | 6 | 144 | 147 | 184 | 108, 33 |

Golden pages (`not_found`, `home`, `page`, `every_block`, `showcase-home`): 5 to 168 KiB; one address in them has no stored file.

What this says: our heaviest page is 422 KiB, so 1 MiB is about two and a half times it, room for an owner's own photos (a phone takes the 640 wide copy). What it does not say: how heavy a page with many real photos gets, or how long 1 MiB takes on an Iranian phone line; no video is in our content. The number stays a proposal.

## The heaviest honest page: a full gallery
**A gallery of 24 photos, the most the block allows, passes 1 MiB.** Invented photographs (2400x1800, smooth colour with grain), stored through `put_small` as media, the path packs use, so the stored copies are counted. A real site, a real page, no server. KiB.

| row | total | HTML, CSS, script | font | pictures (640 copies) | the 1280 copies instead |
|---|---|---|---|---|---|
| gallery of 24, plain photos (about 53 each) | 1421 | 39 | 108 | 1272 | 5146 |
| gallery of 24, detailed photos (about 112 each) | 2846 | 39 | 108 | 2697 | 10090 |
| page with one uploaded video, before and after play | not possible today | | | | |

**Proposed: 3 MiB** (`PAGE_BYTES = 3 * 1024 * 1024`, one line; the code still says 1 MiB until someone says so). It lets the detailed gallery through and nothing much beyond it.

Two limits of the row. The pictures load lazily, so a visitor who does not scroll gets fewer. And the count takes the 640 copy; a phone with three device pixels to the CSS pixel asks for the 1280 copy, about four times as heavy.

**No video row:** uploading as site media takes pictures only (JPEG, PNG, WebP, GIF), and no block takes a video. The one video a page can show is the storefront theme's hero, files named in the theme's data; it plays by itself, muted and looping, so all of it loads with nothing pressed.

## When it warns
The page is over `PAGE_BYTES` (1 MiB, **a proposal**) and the save added weight, or it holds more than `GLASS_SURFACES` (3, **a proposal**) blurred surfaces and the save added one. Neither ever refuses (FD-84). Nothing stored makes glass today, so `weigh` counts none: whoever knows the format fills `glass_surfaces`.

`Finding::text(lang)` is the warning (Persian, Portuguese, else English): what is heavy, how heavy, what to change. For weight it names one file the owner chose, never the theme's own: the smallest that alone brings the page under, else the largest, and then says that alone is not enough. Shape and tests only; nothing shows it to a person. The fixed 2 KiB of decorative script is checked by `tests/public.rs` and is not judged a second time.

## For `engine-spec`: one place, one function
`judge(before, after) -> Vec<Finding>` is the shared function (NOW.md). On `origin` today `claude/see-through-measure` refuses unreadable veil text at a page's save (`theme/readable.rs`, `site/readable.rs`, its own `Finding`, a `CommandError`); it has no way to return a warning, so nothing calls `judge`, and there are two `Finding` types until that place takes one. `weigh` needs the rendered page, which only the server has.

## Checked
`cargo test -p karb-server` (default features, every test file) passed on `a067348f1`; after joining `dev` 67052936f only the weight tests, clippy for `karb-server` and the source guards were run. Each behaviour below went red with its fault planted:

| behaviour | planted fault |
|---|---|
| a heavy page is warned | the warning removed |
| a page at the limit is not | `<=` made `<` |
| a save that adds no weight is not warned | the page as it was ignored |
| weight never refuses | the level made `Refuse` |
| the nearest file is named | the largest named instead |
| only the owner's files are named | our style and script allowed |
| a file named twice counts once | the check removed |
| files named by inline style count | the style not read |
| a phone takes the 640 copy | the 1280 one taken |
| an upload with no `?w=` is the route's 1280 copy | 640 taken |
| a private file has no public size | the `media` condition removed |
| uploads are counted | the sizes not used |
| the theme's own file is not named | `/static/` allowed |
| glass warns only above the limit, only when added, never refuses | each removed in turn |
| a page just over reads as over | rounded down |
| Persian text has Persian digits | Latin digits |
| a video gets the video's advice; "not enough" is said | each removed |

## Not done
- Not wired into a save, and no warning is shown to anyone: both wait for a place that takes warnings, and showing it changes the look.
- Pictures named only by a script are not seen.
