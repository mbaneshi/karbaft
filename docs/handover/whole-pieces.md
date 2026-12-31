# Pages as one whole piece

`claude/whole-pieces`: `/guide`, `/outbox`, `/daftar`, `/daftar/query` and `/translations`. Each page's body moved into one view with no option; five documents; switches off.

## What a person sees differently with the switch on

Nothing. The five pages at 360 and 1280 wide, light: the same pictures, the same text and the same server calls with the switch off and on (measured in Chromium on a test machine, with mocked answers; dark not compared).

One repair was needed for that: a `view-head` with no action drew an empty actions row, 12px of gap on a phone. It now gets none. No screen that draws from its document by default has such a head.

## Still missing

20 reference pictures: `{guide-lessons,outbox-cards,daftar-tables,daftar-query,translation-editor}-{360,1280}-{light,dark}.png` in `web/dashboard/e2e/__screenshots__/catalog.spec.ts/`.
