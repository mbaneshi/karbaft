# Heading order in the eleven packs today (base 302c6c80e)

No pack's published page skips a heading level or has two main headings. 29 of 40 have no main heading: only the home pages have one.

| pack | published pages read | with one main heading |
|---|---|---|
| dental | 5 | 1 |
| dental-leads | 4 | 1 |
| engineering | 4 | 1 |
| handicrafts | 3 | 1 |
| law-office | 5 | 1 |
| mobile-shop | 3 | 1 |
| one-page | 1 | 1 |
| professional | 3 | 1 |
| restaurant | 4 | 1 |
| salon | 4 | 1 |
| showcase (with --demo) | 4 | 1 |
| total | 40 | 11 |

How: each pack applied to an empty site, the server run, each slug of `pack.json` fetched, and `<h1>` to `<h6>` read in order from the whole page (script and style removed). Draft pages (not served) and blog post pages were not read.

Booking button (15's 1.83, pinned dark): at 302c6c80e the text on it is dark; the lowest button reading with dark chosen as a visitor does it was 4.9, over the nine packs and showcases that have booking. `theme.mode` is not on this base.
