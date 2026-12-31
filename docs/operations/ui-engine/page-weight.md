Status: finished (the measure, its warning text and its tests). Stuck: nothing calls it, because no place asks for warnings at a save yet. It counts the copy a two-pixel phone takes (1280), so every full gallery warns until the picture sizes are repaired. Next: `engine-spec` writes the small crate's page; the founder's number.

# The weight of a page (warning only, FD-84)

Code: `crates/server/src/page_weight.rs`. Tests: `crates/server/tests/page_weight.rs`; the report on our own pages: `tests/page_weight_own_sites.rs`. No kernel change, no new library, nothing stored.

## What is counted
The bytes of the HTML, CSS and script as Rust renders them, plus the stored size of every font, picture, video and linked file the page names, each once. A picture with several sizes counts as the copy a phone with two device pixels takes: the smallest of at least 700 wide, else the largest (today the 1280 one; `sizes` is not read); a video counts its first source. Sizes are as stored or written, before any compression. Every font face a stylesheet declares counts, so fonts are an upper bound. An address whose size is not known is listed, not guessed.

A picture the owner uploaded counts as the stored copy `/media/{id}?w=` would send (`weigh_with_uploads`, read from `storage_variant`); a private file has no public size.

## What our own pages weigh (28 December, the ground for 1 MiB)
Measured in a test, on no server and no customer data: a fresh site, every pack under `packs/` applied to an invented business (its non-demo content), each crawled from the home page over same-site links (up to 60 pages), and every file a page names fetched from that in-process site. KiB as stored or written, before compression.

| site | pages | lightest | middle | heaviest | of the heaviest: font, picture |
|---|---|---|---|---|---|
| fresh site | 1 | 140 | 140 | 140 | 108, 0 |
| dental | 5 | 198 | 200 | 269 | 161, 54 |
| dental-leads | 4 | 200 | 224 | 240 | 161, 41 |
| engineering | 4 | 147 | 160 | 187 | 108, 41 |
| handicrafts | 4 | 147 | 151 | 422 | 108, 261 |
| law-office | 5 | 216 | 219 | 259 | 180, 41 |
| mobile-shop | 4 | 220 | 224 | 478 | 181, 242 |
| one-page | 1 | 260 | 260 | 260 | 108, 108 |
| professional | 5 | 144 | 144 | 153 | 108, 0 |
| restaurant | 5 | 145 | 151 | 253 | 108, 98 |
| salon | 4 | 229 | 232 | 456 | 181, 217 |
| showcase | 6 | 144 | 150 | 194 | 108, 42 |

Golden pages (`not_found`, `home`, `page`, `every_block`, `showcase-home`): 5 to 168 KiB; one address in them has no stored file.

What this says: our heaviest page is 478 KiB, so 1 MiB is about twice it. A page with many photos was measured too, with invented photographs: the full gallery below. What is not measured: how long 1 MiB takes on an Iranian phone line, and no video is in our content. The number stays a proposal.

## The heaviest honest page: a full gallery
**A gallery of 24 photos, the most the block allows, passes 1 MiB.** Invented photographs (2400x1800, smooth colour with grain), stored through `put_small` as media, the path packs use. The rendered page was shown to Chromium at 390x844 with its stored copies served to it, and the requests counted: before any scroll ("at once"), then after scrolling to the end ("whole"). No server. HTML, CSS, script and font add 147 KiB to each picture figure.

| screen, connection | copy taken | plain: at once | plain: whole | detailed: at once | detailed: whole |
|---|---|---|---|---|---|
| 1 device pixel | 640 | 14 pictures, 738 | 24, 1273 | 14, 1571 | 24, 2697 |
| 2 or 3 device pixels | 1280 | 14 pictures, 2995 | 24, 5147 | 14, 5873 | 24, 10091 |
| 2 or 3, slowed to 3G | 1280 | 12 pictures, 2562 | 24, 5147 | 12, 5029 | 24, 10091 |
| page with one uploaded video, before and after play | | not possible today | | | |

- **The gallery does not load everything at once.** Every picture is `loading="lazy"` with a fixed shape; Chromium fetches 12 to 14 of 24 before a scroll (it reads well ahead of the screen).
- **An ordinary phone takes the 1280 copy, not the 640.** The picture is 350 CSS pixels wide there (`sizes`), so two device pixels want 700, and the next stored copy is 1280. The measure now counts that copy: a full gallery weighs 5,295 KiB (plain) or 10,239 KiB (detailed), and warns. It should be close to the 640 figures (1,421 and 2,846 KiB) after the picture-sizes repair (`claude/picture-sizes`). The count does not read `sizes`, so that holds only if the repair gives a copy of about 700 for it to find, or `PHONE_PIXELS` follows the repair.

**Which the limit should watch:** the whole page (what a visitor who reads to the end pays, and what Rust can know; "at once" is the browser's own choice), with the copy a common phone takes.

**Proposed: 3 MiB, once the repair is in**, which lets the detailed gallery through at 640. Today an honest full gallery is 5 to 10 MiB and would warn at that number too. The code says 1 MiB until someone says otherwise, and the 3 glass surfaces are a proposal too.

**No video row:** uploading as site media takes pictures only (JPEG, PNG, WebP, GIF), and no block takes a video. The one video a page can show is the storefront theme's hero, files named in the theme's data; it plays by itself, muted and looping, so all of it loads with nothing pressed.

## When it warns
The page is over `PAGE_BYTES` (1 MiB, **a proposal**) and the save added weight, or it holds more than `GLASS_SURFACES` (3, **a proposal**) blurred surfaces and the save added one. Neither ever refuses (FD-84). Nothing stored makes glass today, so `weigh` counts none: whoever knows the format fills `glass_surfaces`.

`warning(finding, page, lang)` is the warning (Persian, Portuguese, else English): what is heavy, how heavy, what to change. For weight it names one file the owner chose, never the theme's own: the smallest that alone brings the page under, else the largest, and then says that alone is not enough. Shape and tests only; nothing shows it to a person. The fixed 2 KiB of decorative script is checked by `tests/public.rs` and is not judged a second time.

## For `engine-spec`: one `Finding`, and mine gives way
Your `theme/finding.rs` (`fa5a33900`) says everything mine says, so mine goes; not built on yet, while you decide where the type lives.
Nothing in mine is missing from yours: `nearest`'s most bytes is your file's `bytes` less (`found` - `limit`).

- **At once or whole page:** one finding, on the whole page. "At once" is the browser's choice (12 or 14 of 24, by connection).
- **Several heavy files, one `nearest`:** one finding per measure, naming the smallest file that alone brings the page under, else the largest and saying that is not enough.

`weigh` needs the rendered page, which only the server has. Today the save path returns no warning, so nothing calls `judge`.

## The list for the small crate (values, measures, findings)
`page_weight.rs` is 474 lines. No data is kept between calls and nothing is stored.

| goes to the crate (about 420 lines) | stays in the server (about 55 lines) |
|---|---|
| `PAGE_BYTES`, `GLASS_SURFACES`, `PHONE_PIXELS` | `ROUTE_PIXELS` |
| `Kind`, `Part`, `Weight`, `Stored` | `weigh_with_uploads` |
| `weigh`, `Gather`, `tag_end`, `attr`, `for_a_phone` | `upload_size` (reads `storage_variant`, calls `storage::media::pick`) |
| `judge`, `to_change`, `warning` | the call at the save, when there is one |
| `Level`, `Finding` and the two measure names, replaced by yours | |

**What the server hands over:** the rendered HTML; `stored(address) -> Option<Stored { bytes, text }>`, its answer for a file (the text only for a stylesheet); for uploads, the sizes of the `/media/` addresses `weigh` reports in `unknown`, then `weigh` again; the page's weight before the save; the count of glass surfaces (nothing makes glass today); and the owner's language.

**One thing is not free:** `warning` calls `karb_core::jalali::persian_digits`. It is pure and in `core::sdk`, but it is the kernel's: a crate with no kernel part takes the digits function from the caller, or holds its own.

**Until then (`LEAVES.md`, v0.18.43):** the file stands in no row. Its row is "Page builder and look": lines 18,840 -> 19,314, doors 87 -> 88. Not a module, since a site can switch a module off. The crate would be the first of its kind, so making it is a founder question.

## Checked
The full `cargo test -p karb-server` result for the head that carries this text is in the session's report. Each behaviour below went red with its fault planted:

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
| a two-pixel phone's copy is counted | 640, 1280 or 1920 asked for instead of 700 |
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
