# Question 21, a page whose text does not read is not saved: second run (2026-12-28)

**GREEN for ordinary saves, for old pages and for the way back to v0.18.47. One gap to decide on: with the strong veil, text in the muted or the brand colour still falls below 4.5:1, and that page is saved.** CI throughput.

Tested: `claude/unreadable-not-saved-47` at 8e1365b44 (4d8ed17ea adds one page only). Not judged, as 5 said: detaching a reusable piece, the assistant's proposal, a pack that stops halfway. They come on the new head.

## For a decision: what the measure does not see

The measure looks at the main text colour only. `QUESTION-21.md` says the third sentence "cannot occur today: the text over a veil is always that colour". That is not so. Measured in Chromium on a saved
page of the furniture sample, strong veil, over a white picture in light and a black one in dark (the worst cases):

| Standing on the veil | Light | Dark |
|---|---|---|
| Plain text | 7.29 | 8.36 |
| Link inside a text, quiet button, price | **4.35** | **3.91** |
| Paragraph as "lead" or "muted", marker, picture caption, the terms of a facts list | **3.49** | **3.88** |
| Heading (20 px bold and larger; large text needs 3) | 4.35 | 3.91 |

The five built-in looks give the same: brand 3.82 to 4.06, muted 3.44 to 3.56 (`on_veil`, worst of the two modes). A hero is not affected: it brings its own solid ground. For everything to read in this look the strong veil
would have to be about 82 instead of 75 percent opaque (calculated, not tried).

In all 221 looks I tried (5 built in, 216 main colours) the soft veil is refused and the strong one passes. So "Remove the picture" can't occur today either: of the three sentences the owner sees one.

## What was asked

| Asked | Result |
|---|---|
| A page saved by v0.18.47 with the soft veil opens, and is saved after an unrelated change | yes, real programs |
| Published, given another address, another picture in the same box, the box moved into a container | saved |
| The box removed and put back; an older version brought back | saved |
| Back from the trash | **there is no trash for pages**: a delete is final, on v0.18.47 too |
| A new page from an old page (a template) with the soft veil | refused, as a new page is |
| The packs with a picture box | there are **two**, not three (`slider`, `proof/storefront`); both have the strong veil and apply as on v0.18.47 |
| One refusal for owner and API | yes: 422, `contrast.use.strong`, on the box's own veil |
| The sentence under the right box, one click, saved | yes in fa, en and pt at 360 and 1280: of two boxes only the changed one says it, the button is 44 px high, nothing runs over the side, the next save is accepted |
| Back to v0.18.47 | no migration, nothing new stored: the old program opens and saves every page, also those the new one wrote |

## Planted faults

Run against the five test files of the measure and the two of the dashboard, not against the whole workspace.

| Fault | Tests that turn red |
|---|---|
| The light theme is not measured | 6 |
| The dark theme is not measured | **none** |
| An old page is refused on an unrelated change | 1 |
| Earlier versions are not looked at | 1 |
| The server names the refused value | 1 |
| The click sets the soft veil again | 1 |
| "Remove the picture" leaves the veil behind | **none** (the page would still be saved: a veil without a picture is not measured) |

## The whole run

| Part | Result |
|---|---|
| Workspace with `mcp,charges,content,channels` | 4,910 passed, 0 failed, 12 ignored, the author's number |
| Format, clippy (same features), `boundary-check` | clean |
| Public browser suite, CI's image | 153 passed, no picture differs beyond the limit |
| Dashboard browser suite, CI's image | 1,046 passed |

## Small things

- In English and Portuguese the sentence says "strong veil", the note says "scrim" and "soft", and the field is called "Shade over the picture" with "Light" and "Strong". The note also sends the owner to "Layout and look", while the
  fold is called "More: this box's layout" (in Persian too).
- The API's own sentence is Persian whatever the language asked for; the code is the same in all.
- An existing test's page is changed from the soft to the strong veil (`place.spec.ts`), and one expected value (`backdrop.test.ts`); three counters rise. The page names the counters, not the two tests.
