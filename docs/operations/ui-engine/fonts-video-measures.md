# Fonts and video: which measure each needs

Status 2026-12-28: finished (one page, no code). Stuck: nothing. Next: the thresholds marked *proposal* need a yes or another number before anything is built.

For points 7 and 8 D of `docs/architecture/UI_ENGINE.md` (read at `4b75436cd`, branch `docs/lift-seven-refusals`; FD-80). Today's facts are read from `dev` at `89dff2d8e`; nothing was run in a browser.

## Fonts

Today: four faces, all files of this site (`themes/default/static/FONTS.md`): Vazirmatn 111,152 B, Markazi Text 73,376 B, Estedad 75,096 B, Lalezar 54,148 B. A page preloads the faces of its type pair, declares Vazirmatn as the fallback, `font-display: swap`. No upload of a font file was found. For scale: the default home page in the golden fixture is 7,683 B of HTML gzipped, so the font is most of a first view.

| Measure | How, on what | Today | Threshold (*proposal* unless fixed) |
|---|---|---|---|
| Source | Browser request log of every page type; every font request goes to the site's own address | By reading: yes | 0 other hosts (fixed) |
| Weight | Font bytes fetched on a first view, empty cache, per type pair | Default pair preloads 111,152 B; other pairs not measured in a browser | ≤ 200 KiB a page; an added file ≤ 150 KiB; at most two faces beside the fallback |
| Letters | Read the file's character map when it is added: پ چ ژ گ ک ی, ۰–۹, Latin with Portuguese accents | Three subset faces checked (FONTS.md) | All present, or the person is told which text falls back to Vazirmatn |
| Fit | Width of one fixed Persian paragraph against Vazirmatn; then 360 px with that face on every page type | Markazi 26.2 against 33.7 em, corrected by `size-adjust` | Within ±10 % after correction; no sideways scroll (fixed) |
| Jump on swap | Layout shift, 360 px, slowed network, the font arriving late | Not measured | ≤ 0.1 |

## Video

Today: none on public pages. Only raster images are shown inline; any other stored file is downloaded as an attachment (`core/src/storage/content.rs`). A search of `core` and `server` found no answering of byte ranges, which seeking and some phones need. No transcoder is in the program.

| Measure | How, on what | Today | Threshold (*proposal* unless fixed) |
|---|---|---|---|
| Source | Request log, as for fonts | No video | 0 other hosts (fixed) |
| Weight before play | Bytes fetched with the page, nobody pressing anything | No video | No video bytes; a poster ≤ 100 KiB |
| The file | Size, length, bit rate and codec read from the file when it is added | Not measured | MP4 (H.264, AAC); ≤ 1.5 Mbit/s; ≤ 8 MiB a clip; a silent background loop ≤ 2 MiB |
| Starts and keeps playing | Time from press to first picture, and stops on the way; 1.5 Mbit/s, 150 ms delay | Not measured | ≤ 3 s, no stop |
| Motion and sound | Browser test: "reduced motion", keyboard, stop control | Site rule exists for other motion | Reduced motion: poster only, no self-start; longer than 5 s: a way to stop (fixed); no sound without a press |
| Text over it | Contrast on the lightest and darkest frames, or an opaque layer behind the text | Not measured | 4.5 : 1 |
| Narrow screen | 360 px | No video | No sideways scroll (fixed) |
| Server memory | `MemoryCurrent` of the site while 20 visitors play | Not measured (limit 96 MiB) | ≤ 8 MiB over the same site without |
| Script | Decorative script, gzipped | — | Within the 2 KiB a page (fixed); the browser's own controls need none |

## What each measure needs before it can be trusted

- A browser that plays H.264: the open Chromium used in tests may not, so playing needs Chrome or a real phone.
- One cheap Android phone for both "starts and keeps playing" and the glass and motion work of 8 D; CI alone does not stand for it.
- Fonts and video files come from a person: the check that reads them treats them as untrusted input, as the document reader does.

## To decide

1. The proposed numbers above.
2. An added font or video counts in the site's storage and its backups; is a separate ceiling per site wanted?
3. Without a transcoder, a clip over the limits is refused with the reason. Is that enough for the first version?
