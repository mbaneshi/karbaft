# A measure for each thing that opens (2026-12-28). One page, for sv and F.

A site has no browser. So a measure is either **proved from the data** (Rust, at saving) or **needs a drawn page**.

| Measure | From the data, at saving | Needs a drawn page | Opens |
|---|---|---|---|
| **Text readable** | solid pairs (today, `PAIRS`); see-through surface, free colour and gradient (**built**, below) | text straight on a photo or video with no surface under it: refused by rule rather than looked at | free colour, gradient, glass |
| **Text not covered** | only if the format makes it so: text always above see-through and decoration, and two text boxes never placed freely over each other | any free position or negative margin: text height depends on font, width and words | canvas, layers, free values |
| **Phone width** (360 px) | each free value inside bounds that cannot overflow: no fixed width above 360, no unbroken box | wrapping of real words, and everything the bounds do not cover | free values, canvas, fonts |
| **Weight of the page** | bytes of the HTML, CSS and script as rendered in Rust, plus stored sizes of fonts, pictures and video; script already has its 2,048 ceiling | nothing | fonts, video, later code |
| **Glass on a cheap phone** | a budget: how many blurred surfaces, their radius, none animated | frame time, and only on a real phone: a desktop browser slowed down is a guess | glass, endless motion |
| **A new key of the site look** (not a sense of the eye: a way back) | the type and its schema hold only the keys in `stored_shapes::LOOK_KEYS` (**built**, `tests/look_keys.rs`) | nothing | every new key of the look |

**Where each runs.** Data measures: in the kernel, in the one save path, so the editor, API, packs and assistant all
meet it. Drawn measures, three places, none complete: (a) CI, over the shipped blocks and presets with long Persian
text at 360 px: proves our parts, not an owner's page; (b) the editor's own browser: sees the real page, but a save
by API or assistant skips it and the result cannot be trusted as proof; (c) a browser on another machine (the control
room): complete, a new piece to run, and on-premises sites may not reach it. **Suggested:** a and the data rules first.

## A failed measure (decided by the founder, 28 December, `UI_ENGINE.md` point 11)
**The page is not saved**, on three conditions. (1) The message names the nearest value that passes and one click takes
it. (2) Only what is added or changed: what was stored before is not refused when saved again. (3) A measure that does
not stop a visitor (weight of the page, number of glass surfaces) only warns. **Always refused:** the five below.

| Refused | Proved from the data at saving | Ruled out by the format's bounds | Stays unproven |
|---|---|---|---|
| Unreadable text | **built:** default text on a `soft`/`strong` veil, both modes; solid theme pairs (`PAIRS`, already) | nothing more | muted or brand text inside a veiled box; a veil inside a reusable piece; text straight on a picture or video; a later change of the theme's colours |
| Covered text or button | nothing | no key takes a free position or a negative margin | `stay` (sticky) may lie over its neighbours while scrolling; theme CSS |
| Broken at phone width | nothing | style keys are named steps; no free length is taken yet | long words and real fonts; theme CSS |
| Endless motion with no stop | nothing | no style key makes endless motion (`enter`, `hover` run once) | **the storefront theme's hero video loops with no stop button** (hidden only under reduced motion) |
| No access by keyboard | nothing | a page holds named blocks, no script or HTML of its own | whether each block's own markup is reachable: not checked |

"Ruled out" rests on reading the key list and the style CSS, not on a drawn page.

**Built for the veil** (`theme/readable.rs`, `site/readable.rs`): asked in every create, update and dry run of a page.
"Stored before" is the saved row and the page's earlier versions, so a restore or an undo is not refused; a **copy** of
an old page is a new page and is measured. The refusal's code is `contrast.use.strong` (or `.text.default`) at the
veil's pointer, with a Persian message. The editor now puts `strong` on a new picture box (it put `soft`, which would
be refused). **Not built:** the one-click button; the two warnings.

**The cost, for the founder:** `LINES_IN_A_CIRCLE` 17942 -> 18048. Every page write (a command, an approved change,
a module's write) passes through `entity/`, which lies in a circle, so no check there costs nothing.

**One finding** (`theme/finding.rs`), for a refusal and a warning alike: `measure` (contrast, page_weight,
glass_surfaces), `level` (refuse, warn), `found`, `limit`, `at` (a pointer into the record, empty for the whole page),
`nearest` (a veil step, a text role, or a font, picture or video file with its size). `page-weight`'s `judge()` returns
this; its `Kind` maps to `nearest.file.kind`, and only the owner's files are ever named.

## A new key of the look: the order (measured by `contract-file`, `cbd9f120`)
1. **v0.18.40 live first.** It is the first release that keeps the owner's look beside a top-level key it does not
   know; v0.18.39 and older draw the default look.
2. Then a release that **reads** the key (a top-level one is named in `site::theme::LATER_KEYS`).
3. Only then one that **stores** it and adds it to `LOOK_KEYS`. Its release note says the way back ends at step 2.

Since v0.18.41 the theme group also reads past an unknown top-level key (`TOLERANT_READ`).

Two limits. `LATER_KEYS` leaves the key out on read, so **a save on the reading release drops the new key's value**
(the owner's colours stay): that is weaker than STORED_SHAPES rule 3, "keeps it when saved". And **inside `palette` or
`scales` nothing tolerates an unknown key yet**: that reading must be built and live first. The test sees new keys, not
new values of an old key, and it cannot know what is live: naming a key in the list is a person's word that it is.

## Measured examples (needed 4.5)
| What the owner does | Measured | Now |
|---|---|---|
| Body text on a picture, `soft` veil, light mode | 3.70 over a white photo | not saved; `strong` (7.22) is named |
| Muted text on a picture, `strong` veil | 3.45 | no veil passes; the default text colour is named (not measured at saving yet) |
| White text on black glass, opacity 136 of 255 | 4.48 | 137 passes; nothing stores glass yet |
| Black text on a gradient from red to green | 5.25 and 5.36 at the ends, **2.91 in the middle** | nothing stores a gradient yet |

## Built: see-through surfaces (`theme/see_through.rs`)
A browser paints `a·surface + (1−a)·ground` per channel, so **every** ground, blurred or not, lies between the
surface over black and over white. Two numbers decide the worst contrast. `least_alpha` gives the value to offer.
It stays a safe bound when see-through layers are stacked (the lower ones are just another ground).
Presets (5, light and dark), least opacity of a raised surface for 4.5:1: **default text 53–65%, muted 83–84%,
brand 56–78%**. Muted text does not belong on glass.

**Free colour and gradient** use the same function: `seen` turns a free colour or a role into the hex that is painted,
and `gradient_contrast` walks every pair of stops (a gradient can be darker between two stops than at both). **A rule
for whoever writes the CSS:** gradient stops go out as hex, so a browser mixes them in sRGB; as `oklch()` it would mix
through colours nobody measured.

**Does not cover:** see-through *text*; blending other than the normal one; the hand-written `rgba()` values in theme
CSS. The save calls it for the veil only: no stored value is free today.

## Text over a picture (the veil, `scrim`)
The picture is not known; the veil is. It is the inverse band's ground at 55% (`soft`) or 75% (`strong`) under that
band's text, so it is a see-through surface and the same function measures it. Worst picture = all white or all black.
Presets, both modes (10 schemes), 4.5:1:

| Text | `soft` | `strong` | Least opacity needed |
|---|---|---|---|
| default | 5 of 10 pass (worst 3.70) | 10 of 10 | 62% |
| muted | none (1.77) | none (3.45) | 83% |
| brand | none (2.13) | none (3.82) | 82% |

So `soft` is not proven readable even for body text: on these presets no new `soft` veil can be saved. Pages that
hold it keep it. Raising `soft` itself would change how live pages look: a separate question, not asked here.

## The seam with F (to settle)
1. A surface in the free format is **a colour and an opacity, as two values**, with its text colour known with it.
2. Text always draws above see-through and decorative layers, by the format, not by a number the owner types.
3. A gradient is a list of stops; free sizes are numbers in a closed set of units with stated bounds.
4. Blend modes and filters that change what lies under text are not in the first format.
