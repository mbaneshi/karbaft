# Row "Page builder and look": brand, style, the cut of public.rs

Branch `claude/row-brand`, on `train/settings` `08dc24a71`. Order: `claude/row-page-builder-order` `5c26a26da`,
ruled by F on `claude/f-answers` `8f18db752`.

## What moved

`server/brand.rs` to `crates/brand` (`karb-brand`), with its seven tests. It takes the data folder and whether the
lane is foreign, so it names no kernel crate. `server/brand.rs` keeps `crate::brand` (the library re-exported),
`install_for` and `install_own`, which also tell the modules and the packs the name. No new door, no new sdk name.

## Measured

- Page builder and look: lines 9,547 to 9,038, doors 64 to 63, calls 168 to 158.
- Stays, server: 9,537 to 9,561. Stays, brand (library): 492.
- 208 responses of the program built from the base and from this head, over invented data (built-in brand, an own
  brand folder, the foreign lane, every pack), are equal by SHA-256. One added character in the brand's style sheet
  turns `/admin/brand.css` red.

## Piece 3: `public.rs` cut in four

`public.rs` (routes), `public/frame.rs`, `public/draw.rs`, `public/blog.rs`. Lines only move; a name used across the
files is `pub(super)`. Each file keeps its own `use` lines, so the leaves counter still sees every door (with
`use super::*` alone it reported 52 doors for 63, a false fall). `node.rs` and `binding_action.rs` read the four
files where they read one. Page builder and look: 9,038 to 9,093 lines (file heads and `use` lines).
Before this cut, one new test in `theme_preview.rs`: a preview with a draft theme keeps the header where the site
has it; red when the preview's look says the header does not stay.

## Asked of whoever merges

This head touches nothing under `.github`. `.github/CODEOWNERS` needs these lines:

    /crates/brand/   @mbaneshi
    /crates/pages/   @mbaneshi

The second is not from this piece: it is on `claude/pages-line-settings` `b43815984` and was lost in merge `2fa70735e`.
