# Question 21: a page whose text does not read is not saved
Head `8e1365b44` of `claude/unreadable-not-saved-47`: v0.18.47's join (`f608debed`) with this refusal and `karb-look`. Not merged.

## What is refused
A save (by the owner, the API, the assistant or a pack) that **adds** a box with a picture, or **changes** its veil,
where the main text over that veil can fall under 4.5:1 on some picture, in light or dark. With the default look the
soft veil is refused. Saved before, put back or restored: not refused. An unrelated change to an old page: not refused.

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

| Counter | v0.18.47 | Joined | Of which this refusal | Way back (proposed) |
|---|---|---|---|---|
| Row "Page builder and look", lines | 18,840 | 18,796 (-44) | +74 (the colour file's move to the crate is -118) | leaves when the page's type leaves |
| Its doors | 87 | 89 (+2) | +2 | the same move |
| Kernel circle | 17,942 | 18,048 (+106) | +106 | the same move, through the "how is a proposal of this type applied" door |
| `Stays: kernel` lines | 21,373 | 21,404 (+31) | +31 | the refusal hook on record types stays unless that door replaces it |
| Row `Stays: look, pure` (new) | – | 750 | the verdict and its rounding | the crate is its own question |

## What was run on this head
- Workspace tests with `mcp,charges,content,channels`: 4,910 passed, 0 failed, 12 ignored.
- Dashboard: 2,089 unit tests; browser suite 1,046 passed. Public-site browser suite: 153 passed. Screenshots were
  taken on this machine from `f608debed`, not CI's own images.
- `clippy` for the workspace with the same features, format and the boundary check: clean.

## What stays open
- Only this measure. Not measured: gradients, video, text on other grounds, veils inside reusable pieces; FD-84's
  covered button and phone width.
- History older than the kept versions is gone, so a soft veil removed long ago and put back by hand can be refused;
  it is on the screen with its button.
- Changing the site's look later does not measure existing pages again. Rows written by SQL bypass it.
- A verdict is taken on the ratio cut down to two places (4.499 is refused) (`core/tests/edge.rs`).
- Joined with v0.18.47's join: a later version needs a new join.
