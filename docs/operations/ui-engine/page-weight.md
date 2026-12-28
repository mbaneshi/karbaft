Status: finished (the measure and its tests). Stuck: nothing calls it, because the place where a save measures is not there yet. Next: `engine-spec` calls `judge` from that place.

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

## When it warns
The page is over `PAGE_BYTES` (1 MiB, **a proposal**) and the save added weight. The warning names one file the owner chose: the smallest that alone brings the page under, else the largest. It never refuses. The fixed 2 KiB of decorative script is checked by `tests/public.rs` and is not judged a second time.

## For `engine-spec`: one place, one function
No save-time place was found on `origin` (`claude/see-through-measure` measures, and says nothing calls it yet). Proposed shape, so that there are not two:

```rust
pub fn judge(before: Option<&Weight>, after: &Weight) -> Vec<Finding>;
pub struct Finding { measure, level: Level /* Refuse | Warn */, found, limit, nearest }
```

- Gathering (`weigh`) is apart from judging. The other measures add their facts to what `judge` receives and their findings to what it returns; `Finding` and `Level` are the one vocabulary for both.
- `weigh` needs the rendered page, which only the server has. If the save place is in the kernel, the server hands it the `Weight`; `Finding` then moves to the kernel with it.
- `found` and `limit` are bytes here; a contrast needs its own unit, to be settled when it joins.

## Checked
`cargo test -p karb-server` (default features, every test file): all passed. Each behaviour below went red with its fault planted:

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

## Not done
- Not wired into a save, and no warning is shown to anyone: both wait for that place, and showing it changes the look.
- Pictures named only by a script are not seen.
