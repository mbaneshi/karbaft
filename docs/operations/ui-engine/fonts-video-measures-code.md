# Fonts and video: the measures as code

Status 2026-12-28: finished for what a page and its files show, now with refused and warning apart. Stuck: six findings fit neither side (below). Next: whoever decides them; playback and server memory need things that are not here.

Refused is only what stops a visitor: unreadable or covered text or button, a page broken at phone width, endless motion without a stop, no keyboard access (founder, relayed 2026-12-28). Everything else warns. Each message names the measure, the value found, the limit with where it comes from, the nearest value that passes, and what to change. Numbers, and what each finding does, are in `scripts/ui-measures/limits.mjs` only.

```
node scripts/ui-measures/measure.mjs [--before <url>] <url> [<url> ...]   # 0 none refused, 1 refused, 2 not measured
node --test scripts/ui-measures/measure.test.mjs                          # passing, refused and warned pages
```

It needs the Playwright that `web/dashboard` already has; no new library. It is run by hand: nothing in CI calls it, no site runs it, nothing a site stores changes shape.

## Refused

| Finding | When |
|---|---|
| narrow screen | the page is wider than 360 px |
| video text contrast | text over a video, on an opaque layer, under 4.5:1 |
| video covers | a text, button or link whose middle is behind a video |
| video endless motion | a self-starting loop with no stop a keyboard reaches |
| video keyboard | a video a keyboard cannot start, or a stop button without a name |
| video reduced motion | a video that moves by itself when reduced motion is asked (session 5's condition for the loop) |

A silent self-starting loop passes when it stands still under reduced motion and has the browser's `controls`, or a button that Tab reaches, has an accessible name, and calls `pause()` when Enter or Space is pressed.

## Warning

font weight (page, file, faces), font letters, font load, font fit, font jump on swap, video weight before play (bytes, poster), video size (2 MiB loop, 8 MiB clip), video bit rate, video script.

## Fit neither side: refused until someone says

| Finding | Why it is neither |
|---|---|
| font source, video source (another host) | text stays readable, or it may not answer here; the project forbids it either way |
| video format (not MP4 H.264/AAC, or missing) | a video that cannot play is none of the five |
| video sound (starts by itself) | none of the five |
| video long motion (ends, over 5 s, no stop) | the rule says endless |
| video text over frames (no opaque layer) | frames are not read, so readability is unknown |

## Only what is added or changed

With `--before <address of the page as it was>`, a finding the old page already had is not reported. Nothing is stored. Without that address the whole page is measured, so inside the product this holds only where the earlier page can still be served. Findings are compared by measure and value: a part replaced by another with the same value is not reported.

## Not built

- **Starts and keeps playing:** needs a browser that plays H.264 and one cheap Android phone. Nothing is decoded: playing is simulated from `autoplay`, `play()` and `pause()`.
- **Server memory with 20 visitors:** needs video served by a site, with byte ranges.
- **Unreadable or covered text away from a video, and keyboard access to the rest of a page:** not measures of fonts or video; not looked at here.

The golden home, every-block and showcase pages of the server tests pass.
