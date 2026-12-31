# `public.rs` cut in four

Branch `claude/public-cut`: `dev` `7dda0aa75` (holds `train/6` `5a6b64908`), `claude/row-brand-6` `c20956cf1`, and the cut (`6f773aca4` of
`claude/row-brand`, picked). Piece 3 of the row "Page builder and look".

`public.rs` (routes), `public/frame.rs`, `public/draw.rs`, `public/blog.rs`. Lines only move; a name used across the
files is `pub(super)`. Each file keeps its own `use` lines, so the leaves counter still sees every door (with
`use super::*` alone it reported 52 doors for 63, a false fall). `node.rs` and `binding_action.rs` read the four
files where they read one. Page builder and look grows by the file heads and `use` lines (see `LEAVES.md`).

Not in this head: the preview test (`84516928c`), which goes as its own.
