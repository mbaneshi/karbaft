# The 61 landing sections counted again: 31 can be said, it was 12

**Date:** 2026-12-27. **What this is:** a research record, not a plan. It repeats the count of #844 (five sketches rebuilt as data) and #830 (two sketches) on `claude/lane-a-any-look`: dev `81fddd6db` with #876, #1007, #950, #986, #1013 and #1008 joined.

| Sketch | v0.18.21 | dev `81fddd6db` | lane A | with the field list |
|---|---|---|---|---|
| karbaft | 1 of 8 | 3 | 4 | 5 |
| stage | 2 of 8 | 2 | 3 | 4 |
| ribbon | 1 of 9 | 1 | 3 | 3 |
| film | 2 of 12 | 4 | 6 | 7 |
| showcase | 2 of 8 | 3 | 5 | 6 |
| notebook | 1 of 8 | 1 | 1 | 1 |
| counter | 3 of 8 | 4 | 4 | 5 |
| **All** | **12 of 61** | **18** | **26** | **31** |

## How it was counted, and how far to trust it

Each section's recorded blockers (the tables of #844 and #830) were compared with what the page vocabulary has now. The sections that came free were then written with the new keys, applied with `karb pack apply` and looked at, 1280 and 360 px wide, reduced motion, light mode: none was refused, none scrolls sideways. Those packs and the counting script are in the folder beside this file.

**This session did not have the original sketches, so it compared nothing with them side by side.** It trusts the lists of #844 and #830. The motion blocker is the exception: session 2, which has the seven sketches, read all 21 sections that carried it.

- In ten, `enter`, `sequence` and the connector give the motion: karbaft 1 and 3, stage 2 and 3, ribbon 3 and 4, film 1, showcase 2, 3 and 6. Three of them (ribbon 4, showcase 3 and 6) waited for nothing else and became whole; the other seven still wait for something else. Those three were also looked at with motion on, 1280 and 360 px: the blocks come in one after another and all end fully visible (`motion.cjs`).
- Four want a held scene (karbaft 2, film 2, 3 and 5), one wants `scroll: drift` (ribbon 1).
- Three are loops, which the rules refuse: stage 1, showcase 1 and notebook 1 cannot become whole.
- Three have no word yet: ribbon 6 and 9 (a gradient that flows with the scroll) and film 9 (words lighting up inside a paragraph).

Seen while looking: the shared icon set has no trade icons (tooth, ruler, scissors, scales, cutlery) and no empty circle, which keeps four sections back. A badge at `xl` wraps onto two lines on a phone and its pill becomes a large oval.

## The field list (`claude/form-fields-as-blocks`)

Session 5 read all seven forms in the sketches: name, mobile, a consent tick with the privacy link, one button. Six are stacked in one column; counter puts name, mobile and button in one bar with the consent line under it.

Before the list, the `compact` form already asked exactly these things and stacked them on a phone. On a desktop it always made two columns, with the button beside the consent line, so it said none of the seven there. With the list both layouts can be said (`form-stack`, `form-bar`; looked at 1280 and 360 px). Five sections waited for nothing else and are whole: karbaft 8, stage 8, film 12, showcase 8, counter 8. Ribbon 9 still waits for other things.

The privacy link shows only on a site that has a privacy page. #830 also named trust icons beside counter's form; they are not in its list of blockers here.

## What is missing now, and what would unlock the most

| | Missing | Sections it stops | Whole with it, added in this order |
|---|---|---|---|
| 1 | Drawings and trade icons of a site's own | 16 | 33 |
| 2 | Overlap, tilt and shape on a block | 16 | 37 |
| 3 | A list with a marker for each item (an empty circle for "later") | 5 | 39 |
| 4 | One of four that tie: page-local state, a border on a box, three tracks in a grid, a gradient that flows with the scroll | 6, 4, 3, 2 | 41 |
| 5 | A second of those, or a width that follows the container (stops 7) | | 43 |

Drawings, overlap and the list marker each add two alone; drawings and overlap stop the most, and together they add six. The held scene makes no section whole by itself: each of its four also waits for overlap or page-local state, and the three film chapters for a width that follows the container.
