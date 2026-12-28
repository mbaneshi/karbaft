# Fonts and video: the measures as code

Status 2026-12-28: finished for what a page and its files show. Stuck: playback and server memory need things that are not here. Next: the founder's word on the proposed numbers.

A page that fails a measure is refused. Each refusal names the measure, the value found, the limit with where it comes from, and what to change. The numbers are in `scripts/ui-measures/limits.mjs` and nowhere else.

```
node scripts/ui-measures/measure.mjs <url> [<url> ...]      # 0 passes, 1 refused, 2 not measured
node --test scripts/ui-measures/measure.test.mjs            # a page that passes and one refused, per measure
```

It needs the Playwright that `web/dashboard` already has; no new library. It is run by hand: nothing in CI calls it, and no site runs it. Nothing a site stores changes shape.

## Built

| Measure | What is read |
|---|---|
| Font source, weight (page, file, number of faces) | the requests of a first view at 360 px |
| Font letters | the character map of each file the page loads (WOFF2, TrueType) |
| Font fit | the fixed paragraph in each face, with the page's `size-adjust`, against Vazirmatn |
| Font jump on swap | layout shift with every font 1.5 s late |
| Narrow screen | page width at 360 px |
| Video source, weight before play, poster | the requests of a first view |
| Video file | size, bit rate, codecs and length from the MP4 boxes |
| Motion and sound | "reduced motion": `autoplay`, a script calling `play()`, no `controls` |
| Text over video | contrast against an opaque background between text and video |
| Script, on a page with video | all of the page's script, gzipped |

The golden home, every-block and showcase pages of the server tests pass.

## Not built

- **Starts and keeps playing:** needs a browser that plays H.264 and one cheap Android phone. Nothing here decodes video.
- **Server memory with 20 visitors:** needs video served by a site, with byte ranges.
- **Contrast on the video's own frames:** frames are not read, so text over a video without an opaque layer is refused.

## Where the numbers meet each other (for the founder, with the proposals)

- A silent loop that starts by itself has a size limit of 2 MiB, yet "no video bytes before play" and "reduced motion: poster only" refuse it. The check refuses it. Allowing it means saying that the loop may start where motion is not reduced.
- A stop control is the browser's `controls`; a page with its own button is refused.
- "Or the person is told which text falls back" cannot be seen by a check, so a missing letter is refused.
