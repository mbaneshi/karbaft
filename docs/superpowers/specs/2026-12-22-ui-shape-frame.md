# Shape of package 3: `frame`, a phone or browser frame that shows the product

Date: 2026-12-22. Part of #670 (the UI primitives program). A builder holds its pull request against this note; a reviewer checks the pull request against it. Checked against `dev` at `5dc096b5`. It is package 3 of six that came out of rebuilding the landing sketches as data (`docs/research/2026-12-22-two-sketches-as-data.md`, when that record has merged): 1 size and colour and 2 the small drawing vocabulary are in `docs/superpowers/plans/2026-12-22-ui-expressiveness-steps-badge-connector.md`.

## What it is

One new layout block, `frame`: a container drawn as a device (a browser window or a phone) around its children. It is a picture of a site, made of blocks or of one image. It is the hero's "show the product working" part.

## Where it lives

- The block: `crates/modules/blocks/src/layout.rs`, an eighth entry of `defs()` in group `layout`, beside `box`; its props in `crates/modules/blocks/src/layout_props.rs`; a fixture in `crates/modules/blocks/src/fixtures.json`.
- Its drawing: `themes/default/blocks/frame.html` and rules in the theme's stylesheet; each of the ten looks may style it in `themes/default/looks.html`.
- **No kernel change.** It uses `Accepts::PageBlocks` and `Layout` as they are (`crates/core/src/site/blocks.rs`). If a builder finds it needs a kernel line, they stop and ask.

## Props, variants, style

- **Variants** (the block's own drawings, as `box` has `card` and `banner`): `browser` (a top bar with three dots at the start side and an address line) and `phone` (rounded body, a speaker notch, a narrow inner measure).
- **Props:** `label` (required, text, at most 160 characters): what the picture shows, in the page's language; it is the frame's accessible name. `address` (optional, text, at most 60 characters): the words in the browser's address line; drawn left to right; ignored by `phone`. Nothing else.
- **Style keys:** those every block has today (room after it, hidden under a screen size, the entrance and hover steps), and `align` for where a phone stands in a wider column. Size comes from the column it sits in; a phone has one fixed inner measure from the Scale, a browser fills its column. No raw value anywhere.
- **Children:** any page blocks. An `image` child is the common case (a screenshot). A small tree of `box`, `heading`, `paragraph`, `grid` is the other (a still sample site).

## What the output guarantees

- **A picture, not a second page.** The frame is exposed as one image with `label` as its name; its content is inert: it cannot be focused, clicked, submitted or read out twice. A test holds each (keyboard order skips it; axe passes; a form inside cannot be submitted from the page).
- **No script, no network.** The chrome is drawn with CSS from Scale steps (radius, the surface steps, the outline of the look). No image file for the chrome, no iframe, no outside site, no screenshot service.
- **Phone contract:** at 360 px nothing overflows; a phone frame never grows wider than its column. Right to left: the dots and the address line follow the page's direction; the address text itself stays left to right.
- **Motion:** only the steps a node already has (`enter`, `hover`), and they respect reduced motion as today.
- **Nothing a visitor sees today changes:** a new entry only. `page_snapshots` and the packs' goldens pass unrefreshed; `catalogue.json` and `schemas.json` gain one entry (named in the pull request); the looks' frozen output moves only if a look gets a rule for it (named).

## Same powers for a person and the assistant

It is a catalog entry with one description (FD-27), so the page editor's block picker, the outline, pieces, packs and the assistant's page operations get it with no special case. It passes the conformance suite: both variants, the brands, light and dark, 360 and 1280, motion on and reduced.

## What stays out (each is another package)

- Children that fold by the frame's width instead of the screen's (container width, package 4). Until then a `grid` inside a phone frame follows the screen; say so in the pull request, and prefer an image child for phones.
- Tilt, depth, overlap of notes over the frame (package 4).
- A moving cursor, a typed line, a loop (package 5).
- A frame whose content changes as the visitor types or picks a look (page-local state, package 6).
- A live embedded site.

## Tests the pull request carries

- `crates/server/tests/catalogue_snapshots.rs`: the catalogue gains exactly one entry.
- `crates/server/tests/layout_render.rs`: a browser frame around an image; a phone frame around a small tree; the label as the accessible name; the content inert; the address drawn left to right.
- The dashboard catalog gallery and the site browser suite: baselines for both variants at 360 and 1280, light and dark; axe; reduced motion.
- A pack fixture that uses it applies with `karb pack apply` and its dry run lists it.

## Size

About 60 lines of Rust (the entry and props), one template, about 80 lines of CSS, tests and baselines. No label needed.
