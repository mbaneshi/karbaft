# Row "Page builder and look": who carries which piece

After G's map (`claude/g-answers`, "eight pieces") and F's order. Counted on batch 1's tree, `69621b8cd` (not yet in
`dev`): 15,079 lines; `theme` and `markdown` are already out. Read from `use` lines and paths; nothing was built.

## Goes now: no new door, `server/public.rs` not edited

| Order | Piece | Lines | Files | Needs | Who | Proof that nothing changes |
|---|---|---|---|---|---|---|
| 1 | Brand, to a library over `karb-theme` | 499 | `server/brand.rs`; import lines in 9 files that call it, not `public.rs` | batch 1 in `dev`; two values (data folder, lane) handed in instead of `Config` | **cell-spec** | its tests move with it; the brand golden pages byte for byte; there-and-back, 11 packs, same pages |
| 1 | The tree, small sample (F: first) | about 400 of D1 | `core/site/layout.rs`, `expand.rs`, the `Node` type out of `node.rs` | batch 1 in `dev`. `expand.rs` names `action`, `composition`, `node`, `page`, `blocks`: the sample may show the three cannot go alone, and it then says so | **engine-spec** | `layout_render`, `node_style`, `catalogue_snapshots` unchanged; no name added to `core::sdk` |
| 2 | The tree, whole (D1) | 5,320 | `core/site/`: `node`, `blocks`, `composition`, `expand`, `layout`, `page`, `action`, `source`, `translatable`, `change`, `mod` | the sample; r1's public row in first (it edits `site/mod.rs`, `site/reads.rs`); line A decided first (it edits `node`, `blocks`, `layout`, `page`); about 16 kernel names turned round; `SourceDecl` stays in core | **engine-spec** | the same tests; every golden page and `schemas.json` byte for byte; stored shapes read and written by v0.18.54 (there-and-back) |
| 3 | Style and token sheets | 1,284 | `server/style.rs`, `tokens.rs`; one line each in `server/lib.rs` so `public.rs` keeps its paths | D1 (they read `site::node`, `site::theme`; `theme` must be reachable from the library) | **cell-spec** | the generated CSS byte for byte for the golden themes |

No file stands in two hands: cell-spec has `brand`, `style`, `tokens`; engine-spec has `core/site/` except `theme`,
`chrome`, `library`, `post`, `reads`. Both edit `Cargo.toml`, `lib.rs` and the counts: whoever comes second joins.
Every commit moves one piece and nothing else.

## Waits (not for the two of us now)

| Piece | Lines | What it waits for |
|---|---|---|
| Stored settings and library: `site/theme`, `chrome`, `library`, `settings/{layout,site}`, `pages_cli`, `header_ui`, `phone_ui` | about 2,500 | settings in the sdk (step 3); D1; a way for a tool to run beside the server |
| A visitor's form: `forms.rs`, `action.rs` | 1,114 | limits and writing addresses (steps 5 and 1) |
| `api/theme.rs`, `api/compositions.rs` | 385 | writing addresses (step 1) |
| Drawing and the blog: `public.rs`, `render.rs`, `posts_source.rs`, `site/post.rs`, `site/reads.rs` | about 2,900 | r1 holds them |
| Versions of a document: `core/document*` | 1,120 | stays in the kernel (G's advice; F's word) |

## The small sample, answered by reading (nothing built)

`expand.rs` takes `ExprPath`, `Root` (action), `PieceDef`, `piece`, `is_piece`, `is_instance` (composition), `Node`,
`block_node`, `SLOT` (node), `Block`, `Page` (page), `Bind` (source) and `block_def`, `module_block` (blocks). So
`layout`, `expand` and `Node` cannot leave alone: they pull the tree with them. D1 goes as one move, or `expand.rs`
is left for last. It therefore starts when r1's public row is in and line A is in or set aside; a question for 5:
which of the two for line A.
