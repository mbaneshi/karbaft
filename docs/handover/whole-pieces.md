# Pages as one whole piece

`claude/whole-pieces`: `/guide`, `/outbox`, `/daftar`, `/daftar/query` and `/translations`. Each page's body moved into one view with no option; five documents; switches off.

## What a person sees differently with the switch on

Nothing. The five pages at 360 and 1280 wide, light: the same pictures, the same text and the same server calls with the switch off and on (measured in Chromium on a test machine, with mocked answers; dark not compared).

One repair was needed for that: a `view-head` with no action drew an empty actions row, 12px of gap on a phone. It now gets none. No screen that draws from its document by default has such a head.

The pictures of these five are in.

## Second batch: `claude/whole-pieces-2`

`/crm/import` and `/charges/setup`, each a `view-head` and one piece. Off and on at 360 and 1280, light, with mocked answers: the same pictures and text.

## The boards: `claude/whole-pieces-3`

`/crm`, `/appointments` and `/content/week`, each one piece that keeps its head. `lib/view/pieceHeads.test.ts` names the five pieces that draw their own head, each with what will end it (`look`, `hidden`, `window`).

Off and on at 360 and 1280, light, with mocked answers: the same text and one heading each. Two wide pages differ in a few pixels by at most 4 of 255 (23 on `/appointments`, 5 on `/content/week`). Dark not compared.

In the gallery the buttons that would open a window open none, since the windows send on their own.

## Still missing

Reference pictures in `web/dashboard/e2e/__screenshots__/catalog.spec.ts/`, `{360,1280}-{light,dark}` of each:

- `crm-import`, `charges-setup` (8, from the second batch)
- `crm-pipeline`, `appointments-day`, `content-week` (12)

## The next three: `claude/whole-pieces-4`

`/crm/queue`, `/modules` and `/shop/orders`, each a `view-head` and one piece. Off and on at 360 and 1280, light, with mocked answers: the same text, one heading and the same server calls; two wide pages differ in a few pixels too faint to see. `/inbox` and `/wallet` are not moved: their heads hold what a document cannot say yet (a count in the title, lesson links).

Also missing: 12 reference pictures, `{crm-queue,modules-list,shop-orders}-{360,1280}-{light,dark}.png`.
