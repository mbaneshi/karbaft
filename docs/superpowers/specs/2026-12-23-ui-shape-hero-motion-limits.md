# Hero motion: the limits for a looping film (b), and what CSS alone can do (a2)

**What exists now** (read in the code at `a76d408cc`, 2026-12-28): the film (b) as a `video` block is not built; the storefront theme has a film of its own in its hero, which was not held against this table. Of (a2), the block `drawing` is built; the opening `sequence` and the light sweep are not.

Date: 2026-12-23. Written by the `ui` lane for `sv`; to be sent with the phone menu and call bar shapes.

## (b) A looping hero film: the limits I would accept

Where it lives: the `video` block of slice F1 (a `hero` variant), not a new block. Nothing here lifts the rule for ordinary pages: a page that is not a demo look keeps no autoplay.

| Limit | Value | Why |
|---|---|---|
| Who may use it | Demo looks only, in the first version. An owner opt-in for any site is a later decision after the first customers | A film is the heaviest thing a page can load; a demo is the one place where the feeling is the product |
| Attributes | `muted`, `playsinline`, `loop`, `autoplay`, never with sound, `preload="metadata"` until the page has painted | Browsers only autoplay muted; metadata first keeps the first paint fast |
| Poster | Required: a still of the film's first frame, always shown first, and the only thing shown when the film cannot play | The page must look finished with no film at all |
| Pause | A visible button, at least the touch height, always reachable by keyboard, with an accessible name, placed on the film (the accessibility rule for moving content longer than five seconds beside other content) | This is the one requirement that makes autoplay acceptable; the choice is remembered for the visit |
| Reduced movement | The device's reduced-motion setting: the poster only, no film requested at all (not downloaded then hidden) | Respect and saved data |
| Data saver and slow links | The poster only when the visitor has asked for saved data or the connection reports a slow type | A clinic's prospect on mobile data |
| Size on a phone | At most 1.2 MB for the phone rendition (about 8 seconds at 360 by 640, 24 frames a second, H.264 baseline, no audio track); a wider rendition (at most 3 MB) only from the tablet width up, chosen by the `media` attribute of two `source` elements | A page must stay light; this is a real budget the upload check can refuse |
| Length and loop | 4 to 10 seconds, seamless loop, no flashing (never more than three flashes in any second) | Safety and the loop looks deliberate |
| No script | The pause button needs a small script (a play and pause toggle); it counts against the 2 KiB decorative budget, about 0.3 KiB | Say it plainly in the pull request |
| Where it may sit | Only the first section of a page, one film per page | Two moving films on a screen is noise |
| Hidden details | A video that carries a location tag is already refused by slice F1's upload check | Privacy |

Tests: a unit test for each limit that can be asserted (poster required, the attributes, the reduced-motion and saved-data paths, the size cap at upload); a browser test that the pause button exists, is focusable, stops the film, and that with reduced motion no video request is made (network log); axe; 360 px nothing overflows.

Decision for the founder: whether demo looks may autoplay a muted looping film, under these limits. Default: yes for demo looks only, after he has seen it beside option (a2).

## (a2) A drawn hero that moves by CSS alone

Yes, it can give much of the same feeling for a clinic, and it needs no film, no script and no download.

- What it is: the hero's picture or a drawn mark appears as if being drawn (a line that draws itself along an outline: a tooth, a smile curve, a map pin), then a soft light passes once across the headline or the picture, then everything rests. Total within four seconds, once, on arrival.
- Built from pieces already planned: `sequence` on the hero container (the opening on the clock, capped at about three seconds), and a vector drawing (the `icon`/drawing work of package 2 supplies the drawing; a stroke drawn by `stroke-dashoffset` needs the asset kind, not the shared icon set, so until the vector asset kind exists a still drawn with CSS borders and gradients, or a raster picture revealed by a mask sweep, gives the light-pass half of the effect on its own).
- Why it suits a clinic: calm, short, never repeats, and a visitor who scrolls is never caught by movement. It is also the version that is acceptable on every site, not only on demos.
- What it cannot do: continuous life (a looping product film, a drifting ribbon). For a clinic that is a feature, not a loss.

Recommendation: ship (a) the opening sequence now, add the light sweep as one `scroll`/`sequence` step beside it, show the founder (a2) and (b) side by side, and let his eye decide whether (b) is worth its weight.
