# Question 21: a page whose text does not read is not saved
Head `29f63114e` of `claude/unreadable-not-saved-look` (from `train/v0.18.44`, `karb-look` included). Not merged.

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

## Which counters rise, and by how much (against the same branch without this refusal)
| Counter | From | To | Way back |
|---|---|---|---|
| Row "Page builder and look", lines | 18,722 | 18,796 (+74; under today's 18,840) | leaves when the page's type leaves: the refusal goes with the page |
| Its doors | 87 | 89 (+2) | the same move |
| Kernel circle | 17,942 | 18,048 (+106) | the same move, through the "how is a proposal of this type applied" door |
| `Stays: kernel` lines | 21,373 | 21,404 (+31) | the general refusal hook on record types; it stays unless that door replaces it |

The ways back are proposals: none is built. The crate itself (row `Stays: look, pure`, 743 lines) is its own question.

## What was run on this head
- Workspace tests with `mcp,charges,content,channels`: 4,884 passed, 0 failed, 12 ignored.
- Dashboard browser suite: 1,044 passed. Public-site suite: 153 passed. Both against screenshots taken on this machine
  from the base commit, not CI's own images.
- `clippy` for the workspace with the same features: clean. Format: clean.

## What stays open
- Only this measure. Not measured: gradients, video, text on other grounds, veils inside reusable pieces; FD-84's
  covered button and phone width.
- Changing the site's look later does not measure existing pages again. Rows written by SQL bypass it.
- The verdict's edge test (`9c27df5f3`) is on the crate branch, not on this head.
- When this meets `claude/error-on-the-box`, the box's general errors must leave out `contrast.use.*`, or the sentence
  shows twice. That repair is not in this head.
- Built on v0.18.44: it must be brought onto the version it enters.
