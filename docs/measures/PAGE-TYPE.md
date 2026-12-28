# How the page's type leaves (engine-spec, 2026-12-28. Read only; nothing moved.)

## The pieces
- `Block`, `PageDoc`, `Page` (`site/page.rs`): a page as stored.
- `Node` (`site/node.rs`): the same content as a tree, which the edit operations work on.
- `Style` (`site/node.rs`): steps only; its types are the enums of `theme/scale.rs`, with their schema and words.
- `ChangeOp` (`site/change.rs`): the operations on the tree.
- `StyleUse` (`server/style.rs`): "this key with this step stands here". Strings only; not stored.

## What each is tied to
| Tie | Where | How hard |
|---|---|---|
| **Dashboard views use the same tree.** `Node`, its limits, the tree rules and `apply_tree_with` | `view.rs` | **The one that decides the shape.** The tree cannot leave with the page unless views leave with it, or the tree stays as a generic kernel thing and only the page's rules leave |
| The assistant: previews by replaying `page.*` operations, names `Page` | `changeset.rs`, `agent/answer.rs`, `agent/turn.rs` | **Tightest.** The kernel would have to ask the record type to replay, not know it |
| Saving: `Page` is a record type and registers its commands | `site/mod.rs` (`entity`, `store_commands`) | Easy: already the same doors a module uses |
| Saving: the slug check reads the reserved words and modules' public addresses | `site/page.rs` `check_doc` | Two doors, or two questions in the SDK |
| Revisions | `document/commands.rs` | Loose already: it takes an `EntityDef`, not `Page` |
| Languages: translated pages are checked with `Page::check`; `site/translatable.rs` | `translation.rs` | Medium: ask the `EntityDef`, and `translatable` goes with the page |
| Modules declare blocks and sources at boot | `module.rs`, `sdk.rs` | The declarations stay in the kernel's SDK; only the catalogue's check is the page's |
| Stored forms | `Style`, `Block`, `Node` are in every saved page | `stored_shapes` must follow them, as it now follows `karb-look` |
| The server reads the types | 19 files, 62 places | Mechanical, after the type has a home |

## The order
1. **First, one step: `StyleUse` moves to `karb-look`.** About 55 lines, no stored form, no kernel name; the kernel
   and server paths can stay with one `pub use`. It is data between "which keys does this page use" and "write their
   CSS", so the page walks (drift's included) can then be written outside the server.
2. The kernel stops naming `Page` where it only needs a record type: translation, then the changeset preview. This is
   the real work and it changes the kernel, so it needs its own yes.
3. Decide the tree: views and pages share `Node`. My proposal: the tree and its operations stay; the page's rules,
   catalogue check and `Page` leave.
4. `Style` and the step enums leave with `Page`, their stored forms held by the guard from the same commit.

## The shared-program crate, made with its first inhabitant
**The page-weight warning:** the sentences an owner reads from a `Finding`. It cannot live in `karb-look` (words a
person reads), needs only `sdk::Lang`, `sdk::jalali` and `karb_look::finding`, so it starts with **zero doors**, and it
is not born in the server. The crate is made with it, not before. The same commit teaches `leaves_map` to read the new
crate. Name: F's and the founder's.

## F's answer and step 1 (2026-12-28)
F: the tree stays in the kernel; the page's rules, the catalogue's check and `Page` leave. The new crate is `pages`.

| Step 1: `StyleUse` to `karb-look` | before | after |
|---|---|---|
| Row "Page builder and look": lines, doors, calls | 18,722, 87, 247 | 18,682, 87, 247 |
| Row "Stays: look, pure": lines | 743 | 797 |

**The new row, shown and not drawn:** "interface engine: tree", stays. `LEAVES.md` counts whole files, and no file holds
only the tree: `site/node.rs` (767 lines) and `site/change.rs` (948) also hold `Style`, the page's kinds, the page
commands and `Page`. So the row needs a split into files first (a move, no behaviour): `Node`, its limits, `TreeRules`
and `apply_tree*` in one, the page's rules in the other. Its numbers can only be counted after that split.
For F: `KERNEL.md` already has ledger entries for `Node` and for `View`.
