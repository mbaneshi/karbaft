# "Languages": `merge` and `Merged` leave the page builder

The code is in two commits on top of v0.18.44's head `8a78d4726`. The files of `claude/steward-docs-1` do not carry it; its history does.

| Commit | What |
|---|---|
| `5f80c0c3b487bbd21bcf025845a2c0c86e04be7f` | four pieces of code that stood twice stand once |
| `42d9eebc20166f96faef2bfbd1b92e3a07c36c3c` | `merge` and `Merged` stand in `translation_text.rs`; `set`, `apply_block` and the four `apply_*` take the plain map |

| | Doors | Lines | Calls |
|---|---|---|---|
| Languages | 38 to 36 | 2,614 to 2,611 | 70 to 69 |
| Page builder and look | 87 to 86 | 18,840 to 18,813 | 247 to 244 |
| Kernel lines in a circle | | 17,942 to 17,915 | |

No `Raises` line.

## Two things beyond the order

- The move alone made "Languages" 29 lines longer, which is a raise. The first commit pays for it with real duplicates: the page and the post by slug, the two lists in the file of missing translations, the query for a language's posts, and the text of the page and post checks. The queries and messages are the same.
- The tests needed more than a new import. `apply_page` and `apply_chrome` now take the map, so seven calls in `translatable.rs` and `layout.rs` pass `&m.values`. No test's name or expectation changed. No re-export was added.

`LINES_IN_A_CIRCLE` is lowered in the second commit, because its guard asks for the smaller number.

## The stored paths

`crates/core/tests/translatable.rs` holds the written form (`title`, `block:<id>/<prop>`, list items with their hash, `menu:<href>/label`). `pack_v2_keeps_every_translatable_path_of_v1` in `crates/server/tests/page_snapshots.rs` holds every path of every pack. `a_post_is_translated_by_title_and_body` in `crates/core/tests/translation.rs` holds a post's `title` and `body`. All green.

## Checked

On `42d9eebc2`: the whole workspace with `--features mcp,charges,content,channels` (475 groups, none failed), clippy with warnings as errors, fmt, and `scripts/boundary-check` with `leaves_map`. Not run: `scripts/mac-check` and the browser suites. `translation.rs`, `translation_text.rs` and `site/translatable.rs` are kernel code, so a second session's run is needed.
