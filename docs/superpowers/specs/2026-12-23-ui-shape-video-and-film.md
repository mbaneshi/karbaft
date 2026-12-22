# Shape: the `video` block, and a silent film behind a section

Date: 2026-12-23. Part of #670 (the UI primitives program). One note for two things that both play a film: (a) a `video` block a visitor starts, and (b) a silent looping film behind the first section of a page. A builder holds the pull requests against this note; a reviewer checks them against the same note. Code read on `dev` at `b0a0c356`, and on the branch that carries part one of public files (nothing compiled, nothing run). Every path is relative to the repository root.

"Rules for whoever builds this" in `docs/superpowers/plans/2026-12-22-ui-expressiveness-steps-badge-connector.md` apply to every pull request below, all twelve, unchanged. The form of this note follows `docs/superpowers/specs/2026-12-22-ui-shape-drawings.md`.

## The verdict

- **(a) Build it.** It is slice F1 part two of the files work. A clinic's tour or a repair demo, a poster, a tap to play, and nothing loaded before the tap. This note only fills what is missing there.
- **(b) Do not build it in the first months.** The founder chose, for the hero, a drawing that plays once and rests. Of the five trade directions, none needs a film: their moving ideas are drawn, scrolled or tapped, all in CSS. A film costs the visitor data on a mobile line, costs the page a script, and needs a person to judge every frame (flashing, a loop that seams, a face). This note keeps the shape ready, because it is small (about 800 bytes of script, 5 kernel lines, and a parse of the film's facts that (a) needs anyway), so that it can be built in days when a paying client asks and a demo has shown it beside the drawing. Until then the page is finished with the poster alone.

## What the code does today (checked, `dev` at `b0a0c356`)

| Fact | Where |
|---|---|
| There is no `video` block, no `audio` block and no `download` block on `dev` | `crates/modules/blocks/src/layout.rs` and the catalogue |
| `media`, the public kind of stored file, accepts four picture types and nothing else; any other type can only be a private `file`, served as an attachment | `crates/core/src/storage/mod.rs`, `content.rs` |
| A public picture is served by `GET /media/{id}?w=`, which redirects to a short-lived address of the nearest size variant; a picture's source may be at most 20 MiB | `crates/core/src/storage/media.rs:36-43` |
| The storefront theme package draws its own hero with a `video` element that plays on its own, muted and looping, from sources its site data names. It is a theme package's own markup, not the default theme's, and it is not governed by this note | `themes/storefront/blocks/hero.html:4`, `themes/storefront/css/look.css:130-132` |
| The default theme has no film, no player and no pause control; its decorative script on a new site's home page is 739 of 2,048 bytes | `themes/default/base.html`, `crates/server/tests/public.rs: public_chrome_icon_switch_and_script_budget` |
| The box takes a `backdrop` (a picture path) and a `scrim` with two steps, `soft` (0.55) and `strong` (0.75) of the page surface, drawn as a veil under the text | `crates/server/src/style.rs:204-212`, `themes/default/blocks/box.html` |
| No script or markup anywhere reads the connection type, the saved-data hint or the `Save-Data` header | a search of `crates` and `themes` |
| **Public files, part one, is built on the branch `claude/public-files` and not on `dev`:** the `media` kind accepts PDF, MP4, WebM, MP3, M4A and OGG, each recognised by its first bytes; one door `GET /media/{id}/file`; `mp4_has_location` refuses an MP4 that says where it was recorded; its design, `docs/superpowers/specs/2026-12-22-public-files-design.md`, gives the `video` block as part two with props `src`, `poster`, `label`, `caption`, `ratio`, "the browser's own controls, nothing loaded before play, never autoplay, never a loop" | that branch |

## (a) The `video` block: only what is missing or in conflict

The design above and the files slice note agree on the core. These are the points where they differ from each other or from what a visitor needs. Each has a default.

| # | Point | Conflict or gap | Ruling (default) |
|---|---|---|---|
| V1 | Props | The slice note lists `src`, `poster`, `caption`; the design adds `label` (required) and `ratio` | Use the design's: `src`, `poster` (both required), `label` (required, translatable: what the film shows, which names the player), `caption` (optional), `ratio`, and the new `transcript` of V4 |
| V2 | Variants | The slice note has `contained` and `wide`; the design names none | `contained` (the page's measure) and `wide` (the section's full measure, never wider than the screen); and, in (b), `film`. Default `contained` |
| V3 | The `ratio` step | Named by the rulings, values not written | A closed list: `16-9` (default), `4-3`, `1-1`, `9-16`. The block reserves its box from the step before anything loads, so the page never shifts; the poster fills it, covering. The film's own size is never read |
| V4 | Captions | The design puts captions and subtitles out; a film with speech then has no text alternative, which an accessible site owes its visitor | Add `transcript` (optional, translatable, at most 4000 characters), drawn under the player in a native `details` titled with fixed wording («متن فیلم»). The picker says: a film with speech needs a transcript. Caption tracks (`track`) stay out |
| V5 | Size | The design's ceiling is the picture source's 20 MiB, because a published file is read whole to be checked | Keep 20 MiB as the ceiling. The picker warns above 8 MiB in plain words: many visitors are on mobile data. No other cap in (a) |
| V6 | The poster | The `poster` attribute loads one address | The block asks the picture door for one width by variant: 960 for `contained`, 1600 for `wide`. The poster is the first thing drawn and the only thing drawn when the film cannot play |
| V7 | Never loop | The design says never a loop; (b) is a loop | The rule is per variant: `contained` and `wide` never autoplay, never loop, `preload="none"`, `playsinline`, with controls; `film` is (b), below. A test asserts the attributes of each variant |
| V8 | Range requests | The design adds range requests to the local-disk adapter in part two | Needed for seeking; the cloud adapter's short-lived address already serves them. A test reads a range from each adapter |
| V9 | A file the page cannot play | A deleted file draws nothing | Same for a file of the wrong type: the block draws nothing, not a broken player |
| V10 | Facts read at upload | `mp4_has_location` already walks the top-level boxes | The same walk also stores, once, the film's facts: duration, width, height, whether there is an audio track, the video codec. (a) uses the duration and the codec to say «mp4/H.264» or not in the picker; (b) needs them all. About +60 kernel lines in `crates/core/src/storage/content.rs` |
| V11 | Path in the slice note | It says templates live under `themes/default/templates/blocks/` | They live in `themes/default/blocks/` |

**What (a) guarantees, with the test:** nothing is requested before the visitor presses play (`crates/server/tests/video_block.rs: nothing_loads_before_play`, and a browser network log in `web/dashboard/e2e-site/video.spec.ts: no media request before play`); the page's decorative script is unchanged (the block uses the browser's own controls); the ratio box holds its size at 360 and 1280 px with no layout shift; both modes, right to left, axe clean; an MP4 with a location tag is refused (part one, held); the block with a deleted file draws nothing.

## (b) A silent film behind the first section

### What it is

A `film` is a looping, silent, muted video drawn behind the content of the page's first section, under a veil, with its poster always drawn first. Written once as a `video` block of variant `film` placed as the first child of a full-width `box`, which holds the headline and the buttons. It is the section's background, not a player.

It is **not** the hero's opening drawing (a line that draws itself once and rests, `drawing`, the founder's choice). It is for a section background, or for an owner who wants a film, later.

### Where it lives

- **Blocks module** (`crates/modules/blocks`): the variant `film` of `video`; its template `themes/default/blocks/video.html`.
- **Kernel:** one more `scrim` step, `film` (about +4 lines in `crates/core/src/theme/scale.rs`), and the film's facts of V10 (about +60 lines, shared with (a)).
- **Server:** `crates/server/src/style.rs` (the veil's rule and the film's rules, only on a page that holds one); `crates/server/src/public.rs` hands the first section a fact so that only it may draw a film; a small settings group `film` (`allowed`, off by default), registered like the `phone` group of the phone-menu note, so it is outside the kernel.
- **Theme:** one `<script>`, written only on a page that draws a film, about 800 bytes, inside the decorative budget; one `<style>` block, only on that page.
- **Dashboard:** nothing by hand; the form is generated; the `file` widget says what a film must be.

### The limits (every one has a test)

| Limit | Value | Held by |
|---|---|---|
| Who may use it | Only a site whose `film` group says `allowed`, set by the operator on demo sites. An owner cannot set it in the first version | `video_block.rs: a_film_is_drawn_only_when_allowed`; with it off the block draws nothing, and not even the poster |
| Where it may sit | Only as a child of a box that has `scrim: film`, in the page's first section, and only the first film of the page. Any other place draws nothing | `video_block.rs: a_film_outside_its_box_or_after_the_first_section_is_not_drawn`, `a_second_film_is_not_drawn` |
| What it is | MP4 with H.264 video, no audio track, 4 to 10 seconds, at most 640 by 360, at most 800 KB. Read from the facts stored at upload (V10) when the page is drawn | `video_block.rs: a_file_outside_the_film_limits_is_not_drawn_as_a_film` (the poster is drawn alone), one test per limit |
| The poster | Required, the film's first frame, a picture of the site's own; drawn first and the only thing drawn when the film cannot play, will not play, or must not | `video_block.rs: the_poster_is_required`; `video.spec.ts: the poster stands alone when the film is off` |
| Attributes | `muted`, `playsinline`, `loop`, `preload="none"`, `aria-hidden="true"`, `tabindex="-1"`, no `controls`; **no `src` in the markup**: the address sits in `data-src` and only the script sets it | `video_block.rs: the_markup_has_no_src_and_never_sound` |
| The veil | The box's `scrim` must be `film`: 0.85 of the page surface, chosen so that every text role reads over the lightest and the darkest frame a film could hold | `crates/core/tests/theme_scale.rs: the_film_veil_reads_over_any_frame` (below) |
| Pause | A visible button on the film, at least `var(--size-touch)`, reachable by keyboard, with an accessible name (fixed wording «توقف فیلم پس‌زمینه» and «پخش فیلم پس‌زمینه», in fa, ar, en), drawn as the accent button the theme derives and proves, so its contrast never depends on the frame behind it | `video.spec.ts: the pause button is reachable and works`; axe over the film in three brands, both modes |
| Reduced motion, and the site's own motion setting | The poster only, and **no request for the film at all** (not fetched and hidden) | `video.spec.ts: with reduced motion no film request is made` (the network log) |
| Saved data and a slow line | The poster only, no film request, the visitor may press play | the rule below; `video.spec.ts` under emulated saved data and slow types |
| Loop and flashing | Seamless; never more than three flashes in any second | Cannot be asserted by a test; a person looks, and says so in the demo's handover |
| Script | One script, about 800 bytes, only on a page that draws a film; the page stays under 2,048 bytes of decorative script | `public.rs: public_chrome_icon_switch_and_script_budget` grown by a case with a film |
| Phone | The film fills its box and is cropped to cover; nothing overflows; the pause button stays inside the box | `video.spec.ts: nothing scrolls sideways at 360 px`, on the three brand sites and the two that hold every scale at its extreme |
| Right to left | The pause button sits at the inline end; only logical properties are emitted | the logical-properties tests, their lists grown |

**The veil, proved.** With the page surface and each text role of every scheme the derivation can write, the colour of the veil over a frame of pure white and over a frame of pure black must keep every text role (default, muted, brand) at 4.5 to 1 or better, light and dark, over the presets and over the sweep of palettes Part A already uses (36 hues, 5 lightnesses, 2 chromas). The test computes it from the derived tokens. The step is 0.85 because an arithmetic check with illustrative colours showed it clears 4.5 to 1 for every text role over both extreme frames; the test above is the proof on the platform's own tokens. If the sweep finds a palette where 0.85 is not enough, the step is raised, never the test relaxed.

### "Never on a slow line": how a page can tell

A browser tells a page about the line in three ways, none of them everywhere. Support below is **from memory and must be re-read in the browsers' own compatibility tables on the day of building**; nothing here was run in a browser.

| Hint | What it says | Support (to re-check) |
|---|---|---|
| `navigator.connection.effectiveType`, `.downlink`, `.saveData` | A rounded class of the line (`slow-2g` to `4g`), an estimate of its speed in Mbit/s (capped at 10), and whether the visitor asked for saved data | Chromium browsers (Chrome, Edge, Opera, Samsung Internet, Android WebView). Not Firefox. Not Safari or any browser on iOS |
| The `Save-Data: on` request header | The same saved-data choice, on the page request | Chromium browsers, when the setting is on, which is a minority of visitors. It would also make the page cache vary by header, so this note does not use it |
| `@media (prefers-reduced-data)` | The saved-data choice in CSS | Not in a released browser as far as I know; not used |
| `@media (prefers-reduced-motion)` | The visitor does not want movement | Everywhere. Always honoured |

`effectiveType` is a coarse class: `4g` is the best class it has, and it says nothing of a congested cell. So it is not enough on its own.

**The rule the script applies** (decision L2), in this order, and a film starts only if every step passes:

1. The visitor has not asked for reduced motion.
2. `navigator.connection` exists. If it does not (Safari, Firefox, iOS, an old browser, no script), the page **cannot tell**, and cannot tell means slow: the poster stays, with a visible play button, and the visitor decides.
3. `saveData` is not true, `effectiveType` is `4g`, and `downlink` is at least 5.
4. The page has fired `load` and the browser is idle (a timeout of about two seconds is the fallback), so the film never competes with the page's own files.
5. The page is visible (`document.visibilityState`), and it pauses when hidden or when the film's box is out of view.
6. If the film has not buffered enough to play through within six seconds of starting, it is dropped: the `src` is removed, the poster stays, and the play button is offered. A failed `play()` (iOS in low-power mode refuses it) does the same.

The cost of rule 2: on iOS and Firefox, a visitor never sees the film unless they press play. The page is finished and good-looking without it, which is the design's point.

### What a film costs on a phone in Iran, and the budget that follows

**Assumptions** (none verified here; the founder or an operator's published page must confirm them before any price is quoted):

| # | Assumption | Value used |
|---|---|---|
| A1 | A visitor on a phone is on mobile data more often than on Wi-Fi, and buys data in capped packages | Yes (unverified) |
| A2 | Planning lines: poor, ordinary, good | 1, 4 and 15 Mbit/s, with 100 to 400 ms of delay (unverified, from general knowledge of mobile networks, not from measurements in Iran) |
| A3 | Price of mobile data to the visitor | 30,000 to 100,000 toman per GB, so 30 to 100 toman per MB (unverified; operator tariffs change often; some operators bill domestic traffic differently, which is not relied on) |
| A4 | Where the film is served from | An Iranian host (ArvanCloud storage), so it does not cross a filtered border; the founder's own hosting price per GB is not known to this note |

**What follows (arithmetic done in Python):**

| File | Size | At 1 Mbit/s | At 4 Mbit/s | At 15 Mbit/s | Visitor's data cost at A3 |
|---|---|---|---|---|---|
| The poster (WebP, 960 wide) | at most 60 KB | 0.5 s | 0.1 s | 0.03 s | about 2 to 6 toman |
| The film | at most 800 KB | 6.4 s | 1.6 s | 0.4 s | about 24 to 80 toman |
| Poster and film | at most 860 KB | 6.9 s | 1.7 s | 0.5 s | about 26 to 86 toman |

A film of 800 KB is not expensive in money; it is expensive in waiting on a poor line, and in a capped package for a visitor who opened ten pages. For the owner, 1,000 visitors who play the film are 0.8 GB of traffic.

**The budget:**

- **Per film: at most 800 KB**, so about 800 kbit/s over 8 seconds at 640 by 360. The upload's facts refuse more.
- **Per page: one film, and the film and its poster together are at most 900 KB, and at most the weight of the page they sit on.** The film is requested only after the page's own files (rule 4).
- **Per visitor on a poor line: zero**, because rules 2 and 3 keep a film off it.
- **A wider rendition is out** in the first version: there is one file, one size. It is composed with its subject in the middle third of the picture, because a phone crops the sides.

**The encoding recipe** (run by whoever makes the demo, once; the platform does no transcoding):

```
ffmpeg -i source.mov -t 8 -an -map_metadata -1 \
  -vf "scale=640:-2:flags=lanczos,fps=24" \
  -c:v libx264 -profile:v main -level 3.1 -pix_fmt yuv420p -preset slow \
  -crf 30 -maxrate 700k -bufsize 1400k -g 48 -movflags +faststart \
  film.mp4
ffmpeg -i film.mp4 -frames:v 1 -vf "scale=960:-2" poster.png
```

`-an` drops the audio track, `-map_metadata -1` drops the tags (including any place), `+faststart` puts the index first so playing can begin before the file is whole. H.264 is chosen because phones decode it in hardware (low battery cost); WebM and AV1 are not offered. Make the last frame meet the first by a short cross-dissolve in the editor. Check the file against the limits above before uploading.

## A person and the assistant get the same powers

- **A person** places the `video` block from the picker (the `film` variant appears only on an allowed site, and only inside a box with `scrim: film`), picks the file and the poster with the `file` widget, and sets `ratio`.
- **The assistant** can place a `video` block that names a file already published; it cannot upload, and it is not offered the `film` variant (decision L3). The `style` operation's schema lists the new `scrim` step like any other step; its instruction sentence says a film only goes behind a full-width box with the film veil, never writes a raw value, and that the owner chooses the film.

## What stays out

(a): captions as tracks, transcoding, thumbnails made from a video, streaming formats, a loop, an autoplay, a video attached to a record, anything private, a playlist. (b): audio in a film, more than one film on a page, a film below the first section, a film that is an owner's own in the first version, a wider rendition, WebM and AV1, a film on a site that is not allowed, a film in the hero as a replacement of the drawing, the saved-data header, and any claim about a visitor's line beyond the rule above.

## Back-out

- (a): remove the `video` blocks (the page's `page.change` operations; a block whose file is gone already draws nothing); the stored files stay as published files. No stored shape changes besides the new block type.
- (b): `karb pages unstyle --key scrim --value film` (the narrowed command of the lines-and-order pull request) clears the veil step; setting the `film` group back to off draws the poster alone on every film at once, with no page edit. Then revert. An older binary does not know the step `film`: it keeps the box's other keys and draws the box without a veil; the film is not drawn there, as the block variant is unknown too.

## Size and cut

| Pull request | Branch | Carries | Kernel | Label |
|---|---|---|---|---|
| 1 | `claude/public-files` (part one, exists) | the storage part, the door, the `file` widget, `download` | already counted by its claim file | yes |
| 2 | `feat/ui-video-block` | (a): `video` and `audio` blocks, range requests, V1 to V9 and V11, the facts of V10 | about +60 | yes |
| 3 | `feat/ui-film` (not in the first months) | (b): the variant `film`, the `scrim` step `film`, the `film` group, the script, the proofs | about +5 | yes |

Pull request 2 can start once part one merges. Pull request 3 waits for a client who asks and for the demo beside the drawing.

## What must not move, and what moves

**Pass unrefreshed at every commit** of pull request 3: `crates/core/tests/fixtures/derived_css.txt` (648 combinations); `crates/core/src/theme/v1_snapshot.txt`; under `crates/server/tests/fixtures/golden/`: `home.html`, `page.html`, `not_found.html`, `every_block.html`, `packs.txt`, `pack_fields.txt`, `packs_v2.txt`, `proof.txt`, `looks.txt`, `type_pairs.txt`, `choices.txt`; every screenshot under `web/dashboard/e2e-site/__screenshots__/`. **Named moves:** `crates/core/tests/fixtures/schemas.json` (the `scrim` list gains `film`); `crates/server/tests/fixtures/golden/catalogue.json` and `layout_catalogue.json` (pull request 2 adds the blocks; pull request 3 adds a variant). A page that holds no film renders today's bytes, and a page with no `film` group set gets no script and no style block.

## Decisions (defaults)

| # | Decision | Default | Other options | Why |
|---|---|---|---|---|
| L1 | Build (b) in the first months | **(a)** No; build (a) first and keep (b) shaped | (b) Yes, demo looks only, after the founder has seen it beside the drawing | None of the five trade directions needs a film; the cost is borne by the visitor on a poor line |
| L2 | When a film may start | **(a)** Only when the browser reports a good line and no saved data; cannot tell means poster and a play button | (b) Autoplay unless the browser reports a poor line | (b) autoplays on iOS and Firefox, which report nothing |
| L3 | The assistant and the film | **(a)** Not offered the variant | (b) Offered on an allowed site | A film is a judgement a person makes |
| L4 | The film's veil | **(a)** A new `scrim` step `film` at 0.85 | (b) Reuse `strong` (0.75) | The film's frames are unknown, so its veil is chosen by the worst frame, with its own proof |
| L5 | One rendition | **(a)** One file, 640 by 360, 800 KB | (b) A phone and a wide file as the limits note had (1.2 MB and 3 MB) | The upload has no transcoding; a smaller file is what a poor line can take. A wider rendition is a later decision |
| L6 | Captions in (a) | **(a)** A `transcript` text, not tracks | (b) Tracks later | A transcript needs no new file type |
| L7 | Ceiling of the player | **(a)** 20 MiB, with a warning above 8 MiB | (b) A tighter cap | The ceiling comes from reading the file whole to check it |
| L8 | The loop's flashing and seam | **(a)** A person checks, recorded in the demo's handover | (b) A tool | There is no honest automatic check for a film we do not transcode |

## The founder's decisions

1. L1: whether (b) is built in the first months. The recommendation is no.
2. The `core-change` label on pull requests 2 and 3.
3. The assumptions A1 to A3: he or an operator confirms the line speeds and the data prices before the budget is quoted to a customer.
4. The Persian wording defaults: «متن فیلم», «توقف فیلم پس‌زمینه», «پخش فیلم پس‌زمینه».
5. Whether the storefront theme package's own hero video is later moved onto this block, so that it too has a pause button, a poster-first rule and the line rule. That theme is a customer's package; the default here is to leave it until its owner asks.

## What could not be determined

- The real speed and the real price of mobile data for a visitor in Iran in 2026: assumptions only.
- Browser support of the connection hints today: written from memory, to be re-read.
- Whether 0.85 is enough across the whole palette sweep: the test decides; the veil step is raised if it is not.
- Whether the film looks right behind a headline on a 360 px phone with the pause button inside the box: by eye, once, in a browser.

## Checked while writing

Read on `dev` at `b0a0c356`, and on `claude/public-files` for the storage part: every file, type, function and test this note names as existing. The `video` block, the variant `film`, the `scrim` step `film`, the `film` group, the stored facts of V10, the tests named `video_block.rs` and `video.spec.ts`, and the line estimates do not exist yet. The 0.85 figure and the transfer times were computed in Python from illustrative colours and the planning lines above, not from the kernel's own tokens.
