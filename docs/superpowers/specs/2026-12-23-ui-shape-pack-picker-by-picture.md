# Shape: choosing a design by its picture, in the form that makes a site

**What exists now** (read in the code at `a76d408cc`, 2026-12-28): built. The form that makes a site shows the packs and looks as cards with pictures (`PickCards.svelte`, `scripts/pack-previews.mjs`).

Date: 2026-12-23. Part of #670 (the UI primitives program). In the control room's form that makes a site, the operator chooses a pack and one of its looks by name today. They should choose by picture: each pack, and each of its directions, as a small picture of its first screen on a phone, with the trade's name. One page of work for one builder, about a day. No kernel line, no label. "Rules for whoever builds this" in `docs/superpowers/plans/2026-12-22-ui-expressiveness-steps-badge-connector.md` apply, all twelve, unchanged.

## What it is

The form at `web/dashboard/src/routes/fleet/requests/` shows a **picture picker** in place of the two selects for pack and look: a group of cards, each a small picture of the pack's (or look's) first screen at 360 px wide, the trade's name beneath, one short line (`about`). Choosing a card sets the same two values the selects set. The two colour fields stay as they are; the chosen colours are shown as two swatches beside the picture (a recoloured picture is a later step: pictures are raster).

## Where the pictures come from

Generated from the pack itself, committed with it, and checked for freshness so they can never be out of date:

1. A script `scripts/pack-previews.mjs` (run in the same CI image as the site browser suite) applies each pack, with sample data, and each of its looks, to a fresh site with `karb pack apply`, serves it, and takes one screenshot of the first screen at 360 by 640 pixels, light mode, motion at rest (reduced-motion flag, so the picture is the finished page). It writes two renditions to `web/dashboard/static/pack-previews/<pack>--<look>.webp`: a thumbnail (180 px wide, about 6 KB) and a preview (360 px wide, about 25 KB), and a manifest `web/dashboard/static/pack-previews/manifest.json`.
2. The manifest records, for each picture, a hash of the pack file and its media folder, and the program version the pictures were drawn with. A fast test (no browser) recomputes the pack and media hashes and fails when a pack or its media changed without the pictures being regenerated: that is what keeps a picture current when the pack changes, without comparing pixels. The theme files are deliberately **not** in the hash: the theme changes in nearly every pull request, and each would otherwise redraw forty-five pictures or turn red. Instead the script runs **once per release** when a theme file changed since the version named in the manifest, as a named step of the release (the release session's list); the manifest's version field says how old the pictures are, and the form's page shows nothing about it.
3. Regenerating is one command in the CI image; the failing test names it, and the release step runs it.

## The page

| Where | What it shows | Weight |
|---|---|---|
| Phone (360 px) | A two-column grid of thumbnails, trade name under each; the chosen one is shown at the top at preview size with its swatches | about 6 KB per thumbnail, lazy-loaded; the preview loads when a card is chosen |
| Desktop | Five columns of thumbnails; the preview beside the form | same |
| Fifteen packs with three looks each | Forty-five pictures exist; only the thumbnails of the packs (fifteen) load at first, about 90 KB in all; a pack's looks load when it is chosen | under 150 KB before a choice |
| No picture for a pack | The card shows the pack's name and `about` on a plain surface; the form works as it does today | no cost |

## What stays out

A live preview (a recoloured picture, or an iframe of the pack): raster stills only; an upload of a picture by the operator; a picture of anything but the first screen; pictures served to anyone but the control room's own form (they live under the dashboard's static folder).

## Keyboard and screen reader

- The group is a native radio group: `fieldset` with a `legend` («طراحی»), one `input type="radio"` per card, the picture inside its `label`. Arrow keys move the choice, Space chooses, Tab leaves the group: no script for any of it.
- Each picture's `alt` is «پیش‌نمایش صفحهٔ اول، <trade name>»; the label's text is the trade name and its line, so a screen reader announces the choice by name, never by picture alone.
- The chosen card is marked by a thick outline and a check mark, not by colour alone, with the contrast of the kit's focus ring; the swatches have a text value beside them («#RRGGBB»).
- At 360 px the cards are at least the touch height and nothing overflows; right to left puts the first card at the inline start.

## Guarantees, each with the test that holds it

1. **Current with the pack, and refreshed with each release.** The hash test above, in the dashboard's unit tests; it fails with the regeneration command's name when a pack or its media has changed; and a release check fails when the manifest's version is older than a release in which a theme file changed.
2. **The same values as today.** Choosing a card sets exactly the `pack` and `look` the selects set, so the request that is sent is byte for byte what the form sends today. Test: the existing form tests (`form.test.ts`, `requests.test.ts`) pass unchanged, plus one that drives the cards by keyboard.
3. **Works without pictures.** With the manifest absent or a card's picture missing the form shows the names and still submits. Test: a unit test with an empty manifest.
4. **Accessible.** Native radios, labels, alts, outlines; axe clean at 360 and 1280, light and dark. Test: the form's browser spec (`web/dashboard/e2e/fleet-requests.spec.ts`) gains the picker, a rectangle check that no card clips at 360, and the keyboard path.
5. **Light.** The weights above: a test sums the thumbnail sizes in the manifest and fails over 200 KB for the first load; each picture at most 40 KB.
6. **Nothing else moves.** No pack, theme or public page changes; the pictures are a new folder under the dashboard's static files; the existing baselines of the form move only where the two selects were (named in the pull request, images from CI's artifact).

## Back-out

Delete the picker component and restore the two selects (kept in the file behind one boolean while the picker is new); the pictures folder can stay or go.

## Size and cut

One pull request: the script (about 120 lines), the manifest and its test (about 80), the picker (about 150 lines of Svelte, as a catalog entry of the kit so a later screen can reuse it), the form change (about 40), tests and baselines. One day for one builder. The first generation runs in CI once the five new trade packs exist; until then the cards fall back to names for packs that have no picture.

## Decisions (defaults)

| # | Question | Default | Other option |
|---|---|---|---|
| Q1 | Where the pictures come from | Generated by a script from the pack, committed, hash-checked on pack and media, redrawn once per release when a theme file changed | Generated at build only (a larger build); drawn by hand (goes stale) |
| Q2 | Light or dark in the picture | Light, at rest | Both (doubles the weight) |
| Q3 | The chosen colours | Two swatches beside the picture | A recoloured picture (needs live rendering) |
| Q4 | Sample data in the picture | Yes, with the pack's made-up rows, since a bare pack looks empty | The pack as written |
| Q5 | Native radios or a custom group | Native radios | The kit's toggle group (does not give a labelled picture) |

No decision here is the founder's.
