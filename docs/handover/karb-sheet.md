# `style.rs` and `tokens.rs` in a pure library, `karb-sheet`

Branch `claude/karb-sheet`, on `claude/public-cut` `7250eb56f` (which holds `dev` `7dda0aa75` and the brand,
`claude/row-brand-6` `c20956cf1`). Piece 2 of the row "Page builder and look", as F ruled on `claude/f-answers`
(31 December, 13:58): neither `karb-public` nor `karb-look`.

## What moved

`server/style.rs` and `server/tokens.rs` to `crates/sheet`. It sees `karb-tree`, `karb-theme` and `karb-look`, never
the kernel, the web or a database (`crates/core/tests/sheet_crate.rs`). The token
files stay in `server/assets/tokens`; only the include paths are longer. The server hands on `style` and `tokens`, so
`public.rs` and its files are not edited. No door, no sdk name. `karb_sheet` is added to the names a module may not use.

## Measured

- Page builder and look: 9,093 to 7,808 lines. Stays, sheet (pure): 1,293.
- `crates/sheet/tests/same_css.rs`: for each preset, the tokens, the node rules (every primitive, every step the style's
  schema names), the palette schemes and the joins, by SHA-256. The values were written by the old files in the server.
  A space added to the layout reset, or to the token sheet, turns it red.
- 208 responses of the program before and after, over invented data, are equal by SHA-256; with the space in the token
  sheet, 102 differ.

## Asked of whoever merges

Nothing under `.github` is touched. `.github/CODEOWNERS` needs:

    /crates/sheet/   @mbaneshi

## For the later checks head

This head changes nothing under `scripts/` or `.github`: a change there holds a head at the merge gate. Two things are
left for the head that carries the checks:

- `scripts/boundary-check`, in `checks=(`, after the line of `tree_crate.rs`:
  `"crates/core/tests/sheet_crate.rs crates/core"`
- `.github/CODEOWNERS`, the line above (`/crates/sheet/   @mbaneshi`).

Until then the sheet's guard is not in `scripts/boundary-check` (nor in the CI job that runs it alone). It is an ordinary
test of `karb-core`, so the workspace tests run it: `cargo test -p karb-core --test sheet_crate`.
