# The `frame` block: a device around a picture of a site

Status: built with this document (2026-12-22). Box: engine (a catalog entry
in `crates/modules/blocks`; no kernel change). Owner of the shape: the UI
lane.

## What it is

One layout block, `frame`: a container drawn as a device around its
children. It is a **picture** of a site, made of blocks or of one image. A
landing page's opening section uses it to show what the visitor will get.

## Where it lives

- The entry: `defs()` in `crates/modules/blocks/src/layout.rs`, group
  `layout`, beside `box`.
- Its props: `FrameProps` in `crates/modules/blocks/src/layout_props.rs`.
- A sample: `crates/modules/blocks/src/fixtures.json`.
- The drawing: `themes/default/blocks/frame.html` and the theme's
  stylesheet (`themes/default/base.html`).

It uses the kernel's `Accepts::PageBlocks` and `Layout` as they are.

## Variants

| Variant | Drawn as |
|---|---|
| `browser` | a window: a top bar, three dots at the start side, an address line |
| `phone` | a rounded body with a notch, one fixed width (20rem, a constant of the frame's own rule), never wider than its column |

## Props

| Prop | Rule | Meaning |
|---|---|---|
| `label` | required text, at most 160 characters | what the picture shows; the frame's accessible name |
| `address` | optional text, at most 60 characters | the browser's address line, drawn left to right; a phone ignores it |

Nothing else: no size, no colour, no address to load.

## Style

The keys every block has (room after it, hidden under or from a screen
size, `enter`, `hover`) and `align`. The size comes from the column the
frame sits in. No raw value anywhere.

## Children

Any page blocks. The common case is one `image` (a screenshot); the other
is a small tree of `box`, `heading`, `paragraph` and `grid`. A heading inside
a frame is still in the page's outline for search engines, so a picture is
the usual child.

## Guarantees, each held by a test

1. **One image.** The frame is exposed as one image named by `label`. What
   it holds is hidden from a screen reader, so nothing is read twice.
2. **Inert content.** Nothing inside can be focused or clicked, and a form
   inside cannot be submitted from the page.
3. **Nothing live.** No script, no iframe, no request to another address.
   The device is markup and CSS made of the site's scale steps.
4. **Small screens.** At 360 px nothing overflows, an image keeps its shape,
   and a phone never outgrows its column. Without `align` a phone stands in
   the middle of its column.
5. **Right to left.** The device follows the page's direction; the address
   stays left to right.
6. **Motion.** Only the existing motion steps, with reduced motion as
   today.
7. **Nothing a visitor sees today changes.** A page without a frame renders
   as before; the catalogue and schema snapshots gain exactly one entry.

## Depth

A frame is one container level, the same as the `box` it replaces: a phone
mock built as frame → box → leaf costs what box → box → leaf cost before.
The device's own markup is not part of the page tree and costs no depth.

## Same powers for a person and the assistant

`frame` is a catalog entry with one description. The block picker, the
outline, pieces, packs and the assistant's page operations get it with no
special case.

## Stays out

- Children that fold by the frame's own width. Until the `fold_by` change
  lands, a `grid` inside a frame follows the screen, not the frame's
  width, so an image is the better child there.
- Tilt, depth, overlap.
- A moving cursor or a loop.
- Content that changes as the visitor types.
- A live embedded site. Never.

## Tests

- `crates/server/tests/layout_render.rs`: a browser frame around an image,
  a phone around a small tree, the label, the inert content, the address
  direction, and each refusal (a missing or too-long label, a too-long
  address, an unknown prop, a style key other than `align`, an unknown
  variant).
- `crates/server/tests/catalogue_snapshots.rs`: one new entry.
- `web/dashboard/e2e-site/frame.spec.ts`: both variants under the three
  brands, light and dark, at 360 and 1280 px: right to left, no sideways
  scroll, axe clean, nothing loaded from another host, nothing inside
  reachable by keyboard (Chromium; checked once by hand in Firefox and
  WebKit).
- A pack that uses it applies, and its dry run lists it.
