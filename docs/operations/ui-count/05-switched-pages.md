With the switch on, nothing differs in Persian or English: all 34 pictures of the four specs are 0 pixels apart from the switched-off drawing on the same machine, at allowance 0 and colour threshold 0.
In Portuguese the visits overview differs: six names and titles turn English (the tree has only a Persian and an English document), 4,382 pixels at 1280 and 9,070 at 360.
The Daftar table showed no difference in waiting, empty, error, link with a filter, narrow width, keyboard, editing or export, nor between languages.
On this machine the committed pictures fail 26 times with the switch on and 26 times with it off, with the same pixel counts, so those failures say nothing about the switch.
To switch on for everyone: give the overview Portuguese words, then flip two booleans and update the 8 unit tests and 1 browser test that expect them off.

# Interface count, part 5 of 10: the two switched pages (issue 670)

Read at `a76d408cc` (train/v0.18.37). The switch is `TREE_SCREENS` in `web/dashboard/src/lib/screens/index.ts`. It stays off.

## How it was run

- Not in the official image (the Docker daemon was not running). Playwright 1.66.0 as the project pins it, with `executablePath: /opt/pw-browsers/chromium` (Chromium 159.0.8154.112), trace off, 4 processors. Playwright's own browser build for 1.66.0 was not installed, which is the likely reason the committed pictures do not match; this was not looked into further.
- A temporary config, not committed, set the browser, a port of its own, and the allowance.
- The three runs asked for, against the committed pictures:

| run | allowance | passed | failed |
|---|---|---|---|
| `chromium-tree` as it is | 0.2% | 31 | 26 |
| `chromium-tree` | 0 | 31 | 26 |
| `chromium`, same four specs (control) | 0 | 31 | 26 |

  A test stops at its first failing picture, so the form-error pictures of the gallery were not compared in these runs.
- Because the control fails too, a fourth step: `chromium` wrote its own pictures to a temporary folder, and both projects were compared with those. 57 of 57 passed in each, at allowance 0, and again at allowance 0 with Playwright's colour threshold at 0 instead of 0.2.
- That the tree really drew: `screens.spec.ts` asserts it for the overview. For the Daftar table it was checked once by changing the document's `idPrefix` for one build and reading the search field's id.

## Pictures and states

Pixel columns are `tree / control`, at allowance 0, against the committed pictures. "Own" is tree against control on this machine.

| page | state or picture | differing pixels, tree | differing pixels, control | difference in behaviour | to switch on for everyone |
|---|---|---|---|---|---|
| overview | 360 light, dark | 5,796; 5,619 (own 0) | 5,796; 5,619 | none | nothing for fa and en |
| overview | 1280 light, dark | 7,397; 7,148 (own 0) | 7,397; 7,148 | none | nothing for fa and en |
| Daftar table | 360 light, dark | 16,814; 26,754, picture 30 px taller than committed (own 0) | 16,814; 26,754, also 30 px taller | none | nothing |
| Daftar table | 1280 light, dark | 4,906; 4,581 (own 0) | 4,906; 4,581 | none | nothing |
| visits, not switched | sources, 360 and 1280, light and dark | 6,304 to 8,397 (own 0) | the same | none | not switched |
| visits, not switched | places, 360 and 1280, light and dark | 10,194 to 13,928 (own 0) | the same | none | not switched |
| visits, not switched | live, empty, 360 and 1280 | 3,837; 4,821 (own 0) | the same | none | not switched |
| gallery | sales and case detail sheets, 360 and 1280, light and dark | 987 to 4,147 (own 0) | the same | none | not part of these two pages |
| gallery | sales and case form errors (8 tests' second picture) | own 0 | own 0 | none | not part of these two pages |

## By hand, in a scripted browser

Every case below ran twice, switch off and on, and the two were compared by screenshot, accessibility tree, address, requests sent with their bodies, console messages and, where keys were pressed, the focused element after each press. The pixels column is the two screenshots against each other, so control is the baseline. Interactive Daftar cases differ by 0 to 82 pixels, and the same mode run again differs from itself by 0 to 70, so that is noise.

| page | state | differing pixels, tree | differing pixels, control | difference in behaviour | to switch on for everyone |
|---|---|---|---|---|---|
| overview | waiting; empty; error (fa, en, pt) | 0 | baseline | none: the route draws these itself | nothing |
| overview | error, then retry | 0 | baseline | none | nothing |
| overview | `?compare=1`, `?range=7d`, `?range=today&compare=1`, custom `from`/`to`, a malformed filter | 0 | baseline | none | nothing |
| overview | preset and compare changed on the page | 0 | baseline | none | nothing |
| overview | 1280, 360, 320 wide (fa, en) | 0 | baseline | none; no sideways scroll | nothing |
| overview | 30 presses of Tab at 1280 and 360; arrows on the chart | 0 | baseline | none | nothing |
| overview | Portuguese, 1280 | 4,382 | baseline | English: the group's hidden heading "Summary", "Visitors", "view", "Average time on page", "Bounce rate", "Daily trend". Legend, caption and "previous period" stay Portuguese | Portuguese words for the tree |
| overview | Portuguese, 360 | 9,070 | baseline | the same | the same |
| Daftar table | waiting for the tables; waiting for the rows (fa, en) | 0 | baseline | none | nothing |
| Daftar table | no rows (fa, en); tables fail; rows fail (fa, en) | 0 | baseline | none | nothing |
| Daftar table | link with a filter; chip removed; all filters cleared then search; export after each | 38; 20; 0 | baseline | none; same filters in the requests | nothing |
| Daftar table | link to a row by key; unknown key; unknown column | 7; 0; 0 | baseline | none | nothing |
| Daftar table | search then export; a column hidden then export | 0; 45 | baseline | none; same export body | nothing |
| Daftar table | row opened by Enter, Escape; reopened by click; edit; edit and save | 31; 0; 16; 20 | baseline | none; same command sent | nothing |
| Daftar table | 1280, 360, 320 wide (fa, en); 360 and 1280 (pt); 30 presses of Tab | 0 (Tab at 1280: 51) | baseline | none; no sideways scroll | nothing |

## What switching it on for everyone would take

1. Portuguese words for the overview. `SCREENS` picks the English document for every Latin language (`LATIN ? en : fa`), while the route's own drawing has a Portuguese message file. A Portuguese document chosen the same way, or labels passed in from the messages, would close it. The test that keeps the documents' words equal to the messages covers Persian and English only, so it should cover Portuguese too.
2. Flip the two booleans. Run once with both flipped (then reverted): 8 of 1,880 vitest tests fail, in `screens.test.ts`, `bazdid.test.ts` and `daftar.test.ts`, and one test in `e2e/screens.spec.ts` fails under `chromium`. All of them assert that the switch is off or that the route drew.
3. Then the project `chromium-tree` no longer differs from `chromium` for these two pages; keeping or removing the routes' own markup is a separate choice.

Read, not run: the trend panel's empty words also come from the document, so a Portuguese overview with visits but an empty trend would show them in English. The operator home is drawn only from its document and picks it the same way, so it likely shows English on a Portuguese dashboard today.

Seen in both drawings, so not a difference of the switch: in English at 360 the dates under the stat cards' trend strips read out of order ("Nov 9   Dec: 141 8").

## Not tried

The official Playwright image; a real server (every answer was mocked, made-up data); real phones, other browsers, a screen reader, touch; dark mode in the hand cases; Portuguese at 320 and in the overview's keyboard cases; a second page of rows, delete, create, a revealed masked value, a foreign-key link followed; the whole browser suite with the switch on.
