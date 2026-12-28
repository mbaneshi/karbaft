# Question 21: a page whose text does not read is not saved
Head `7de5c9daa` of `claude/unreadable-not-saved-47`: v0.18.47's join (`f608debed`) with this refusal and `karb-look`. Not merged.

## What is refused
A save (by the owner, the API, the assistant or a pack) that **adds** a box with a picture, or **changes** its veil,
where the main text over that veil can fall under 4.5:1 on some picture, in light or dark. With the default look the
soft veil is refused. Saved before, put back or restored: not refused. An unrelated change to an old page: not refused.

Three other doors to the same rule:
- **A detached piece:** what the page already showed through the piece is not refused; a new soft box beside it is.
- **A proposal** (the assistant's) is measured when it is made, so it can be corrected before the owner sees it. One
  waiting from before keeps its preview; approving it says why and on which box. (Approving what was shown was the other
  choice: it needs a mark on old proposals, a migration, and lets the soft veil in.)
- **A pack:** every page it would add is measured before anything is written; apply and dry run refuse.

## What the owner reads, under the box
| Case | Persian | English | Portuguese |
|---|---|---|---|
| Strong veil reads | متن روی این پرده خوانا نیست؛ پردهٔ «پررنگ» را انتخاب کنید. | The text does not read on this veil. Choose the strong veil. | O texto não se lê sobre este véu. Escolha o véu forte. |
| No veil reads | متن روی این تصویر خوانا نیست؛ تصویر را بردارید. | The text does not read over this picture. Remove the picture. | O texto não se lê sobre esta imagem. Retire a imagem. |

A third sentence (take the main text colour) exists and cannot occur today: the text over a veil is always that colour.

## What one click does
"Use the strong veil" sets the veil; "Remove the picture" takes the picture and the veil off the box. The owner then
saves. Checked in a browser against the real server at 360 and 1280.

## Which counters rise, and by how much
On the joined tree, against v0.18.47's join. **The ways back are proposals: none is built.**

| Counter | v0.18.47 | Before the three repairs | Now | Way back (proposed) |
|---|---|---|---|---|
| Kernel circle | 17,942 | 18,048 | **18,118** (+176) | the move of the page's type, through the "how is a proposal applied" door |
| Row "Page builder and look", lines | 18,840 | 18,796 | 18,863 (+23; the colour file's move out is -118) | leaves when the page's type leaves |
| Its doors | 87 | 89 | 89 (+2) | the same move |
| `Stays: kernel` lines | 21,373 | 21,404 | 21,416 (+43) | the refusal hook stays unless that door replaces it |
| Row "Agent and brief", lines and doors | 7,321 / 110 | 7,321 / 110 | 7,341 / 111 | the same hook, asked through the door |
| Row "Packs and samples", lines and doors | 5,712 / 39 | 5,712 / 39 | 5,745 / 40 | leaves when a pack asks through a page door |
| Row `Stays: look, pure` (new) | – | 750 | 750 | the crate is its own question |
| Core line budget | 43,302 | within | claim of 83 (`line-budget/question21-veil.txt`) | the claim goes with the code |

| Repair | Core lines in the circle | Core lines outside it |
|---|---|---|
| Detach (`site/readable.rs`) | +58 | 0 |
| Proposal (`entity/mod.rs`; `changeset.rs`) | +12 | +20 |
| Pack check (`theme/readable.rs`; the rest is in the server) | 0 | +9 |

The proposal and pack parts already stand outside the circle where they can. The detach part reads pieces and pages, so
it belongs where they are; moving it out would need them handed to it, which is bending the code for the number.

**Red, on purpose, nothing raised:** the circle guard and the rows map (`boundary-check`).

## What was run on this head
- Workspace tests with `mcp,charges,content,channels`: 4,910 passed, **3 failed**, 12 ignored. The three are the guards
  for the line budget, the circle and the rows map. The claim above was added after the run; with it the budget guard
  passes, the circle guard stays red.
- Dashboard: 2,090 unit tests; browser suite 1,046 passed. Public-site browser suite: 153 passed. Screenshots were
  taken on this machine from `f608debed`, not CI's own images.
- `clippy` for the workspace with the same features and the format check: clean.

## What stays open
- Only this measure. Not measured: gradients, video, text on other grounds, veils inside reusable pieces; FD-84's
  covered button and phone width.
- History older than the kept versions is gone, so a soft veil removed long ago and put back by hand can be refused;
  it is on the screen with its button.
- Changing the site's look later does not measure existing pages again. Rows written by SQL bypass it.
- A verdict is taken on the ratio cut down to two places (4.499 is refused) (`core/tests/edge.rs`).
- Joined with v0.18.47's join: a later version needs a new join.
