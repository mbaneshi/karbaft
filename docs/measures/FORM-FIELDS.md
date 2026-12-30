# Form fields: the shape, half a page

No code. Nine of the 45 sketch sections wait on it or on badge; fields alone add four.

## Shape

`form` may hold children, laid out by the blocks that lay out everything else. One new leaf, `field`:

    {"type": "form", "props": {"target": "lead", "questions": [...]}, "children": [
      {"type": "grid", "style": {"columns": {"base": "1", "tablet": "3"}}, "children": [
        {"type": "field", "props": {"of": "name"}},
        {"type": "field", "props": {"of": "phone"}},
        {"type": "field", "props": {"of": "submit"}} ]},
      {"type": "field", "props": {"of": "consent"}} ]}

`of`: `name`, `phone`, `message`, `consent`, `q0` to `q3`, `submit`. A field **places** what the form already asks;
it says nothing about what is asked or checked. Text stays in the form's props, look in style, the way of drawing in
the variant (F's rule). Inside a form: `stack`, `grid`, `box`, `heading`, `paragraph`, `icon`, `divider`, `field`.

**Kept by construction:** name, phone, consent and every required question are drawn exactly once; whatever the
children leave out is drawn after them in today's order, so no arrangement can lose a field. A second placing of the
same `of` draws nothing. No form inside a form. A form without children is drawn as today.

**Measures:** tab order and reading order are the written order; after a refused send the focus goes to the first
wrong field in that order (today: a fixed list); every field keeps its label and its error tie; at 360 one column
does not overflow; no motion; labels already in fa, en, pt.

**Stored shape:** children on `form` and the type `field` are new shapes: read in one release, written in the next.

## What the release before does with what it does not know (tried on v0.18.53)

A page holding an unknown block type, variant, style key, or children on `form`: the page is served and the other
blocks are drawn; the editor reads it; **nothing is deleted**. But every save of that page is refused (422), even a
change to another block, until the unknown thing is removed. So the one door "read, not yet written" must make the
reading release accept and keep it; a release without the door cannot be the way back once the word is written.
Not tried: what the dashboard's own editor shows for such a block.
