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

**A failed measure: the founder chooses. Not decided here.**

| | Refuse at saving | Publish with a warning |
|---|---|---|
| Visitor | never meets unreadable text | may |
| Owner and assistant | stopped until fixed; the message must name the nearest value that passes | free; warnings get ignored |
| Old pages when a measure tightens | need a rule: keep what is stored, refuse only new | nothing breaks |

## A new key of the look: the order (measured by `contract-file`, `cbd9f120`)
1. **v0.18.40 live first.** It is the first release that keeps the owner's look beside a top-level key it does not
   know; v0.18.39 and older draw the default look.
2. Then a release that **reads** the key (a top-level one is named in `site::theme::LATER_KEYS`).
3. Only then one that **stores** it and adds it to `LOOK_KEYS`. Its release note says the way back ends at step 2.

Two limits. `LATER_KEYS` leaves the key out on read, so **a save on the reading release drops the new key's value**
(the owner's colours stay): that is weaker than STORED_SHAPES rule 3, "keeps it when saved". And **inside `palette` or
`scales` nothing tolerates an unknown key yet**: that reading must be built and live first. The test sees new keys, not
new values of an old key, and it cannot know what is live: naming a key in the list is a person's word that it is.

## Examples for the founder: refuse, or publish with a warning? (measured; needed 4.5)
| What the owner does | Measured | If **refused** | If **warned** |
|---|---|---|---|
| Body text on a picture, `soft` veil, light mode | 3.70 over a white photo | «ملایم» cannot be saved in light mode; `strong` gives 7.22 | publishes; reads over a dark photo, not over a bright one |
| Muted text on a picture, `strong` veil | 3.45 | no veil passes: muted text is not possible on a picture at all | publishes; the grey line fades into bright parts |
| White text on black glass, opacity 136 of 255 | 4.48 | refused for a difference nobody can see; the message offers 137 | publishes, and no harm |
| Black text on a gradient from red to green | 5.25 and 5.36 at the ends, **2.91 in the middle** | refused, though both colours look fine when picked | publishes a muddy middle the owner may not notice |

**Old pages:** sites already hold the `soft` veil. A refusal has to apply to what is added or changed, or every later
save of such a page fails over something nobody touched.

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
CSS. **Nothing calls it yet:** no stored value is see-through or free today, so nothing is refused yet either.

## Text over a picture (the veil, `scrim`)
The picture is not known; the veil is. It is the inverse band's ground at 55% (`soft`) or 75% (`strong`) under that
band's text, so it is a see-through surface and the same function measures it. Worst picture = all white or all black.
Presets, both modes (10 schemes), 4.5:1:

| Text | `soft` | `strong` | Least opacity needed |
|---|---|---|---|
| default | 5 of 10 pass (worst 3.70) | 10 of 10 | 62% |
| muted | none (1.77) | none (3.45) | 83% |
| brand | none (2.13) | none (3.82) | 82% |

So today `soft` is not proven readable even for body text. A given picture may read well; only a **drawn page** can say
so for that picture. Nothing is changed here: raising `soft` changes how live pages look.

## The seam with F (to settle)
1. A surface in the free format is **a colour and an opacity, as two values**, with its text colour known with it.
2. Text always draws above see-through and decorative layers, by the format, not by a number the owner types.
3. A gradient is a list of stops; free sizes are numbers in a closed set of units with stated bounds.
4. Blend modes and filters that change what lies under text are not in the first format.
