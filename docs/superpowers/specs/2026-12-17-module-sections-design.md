# Page sections from a module

**Date:** 2026-12-17 · **Status:** draft; a kernel change, so it needs the `core-change` label to merge · **Workstream 2** of `2026-12-17-experience-program-design.md`
**Builds on:** ADR 0026 (public pages from a module, which left blocks inside pages "until a block has two module consumers"), the block catalogue (`crates/core/src/site/blocks.rs`).

> **Changed since (2026-12-27):** built in #411: a module offers its own page sections, first the shop's product section. The `core-change` label no longer exists (FD-63).

## 1. Intent
A module should be able to offer its own page sections (a product grid, a booking strip, a licence search box) that an owner places on any page like a built-in block, with no edit to the core. Two consumers now exist (shop and appointments already own page code), which is ADR 0026's condition.

## 2. Today
- Block types are a fixed list inside the core (`all_blocks()`), indexed by position in a static validator table.
- `Page::check(data)` is a static function of the entity (no registry): it validates block types and props from that list.
- `server/src/public.rs::render_block` finds the block in the same list, validates props, picks a variant template, and renders with a fixed context. Booking and posts are special-cased by name there.

## 3. Approaches
| | How | Trade-off |
|---|---|---|
| A | Keep adding blocks to the core | Nothing new to build; the core grows with every module, which ADR 0026 rejected |
| **B (recommended)** | A module declares blocks through the SDK; the core merges them into one catalogue | One new seam; validation uses a process-wide table, so a site without the module accepts the block type but renders nothing |
| C | Pass a per-site catalogue through every validation call | Exact, but `Entity::check` has no access to a registry today, so every entity trait changes |

## 4. Design (B)
- `ModuleBuilder::block(ModuleBlock { def: BlockDef, load: Option<BlockLoader> })`. `BlockDef` already holds only `&'static str` and a schema value, so a module can build one. Its `type_` must start with `<module id>_`.
- `BlockLoader = fn(&mut Read, &Value) -> BlockFuture`: reads on the same read-only snapshot as public pages, from the block's props, and returns data the template shows as `block.data`.
- Templates come from `m.templates` (names start `<module id>/`), checked at boot, overridable per site as today.
- Boot checks (a violation stops the boot): prefix, unique type, at least one variant, each variant's template shipped by the module, schema compiles.
- **Process-wide table:** modules' block defs are added to an append-only table at registration, read by `Page::check`, the catalogue (`doc_schema`) and the renderer. The same type with a different definition is a boot error.
- **Render:** the server asks the registry whether the block's module is enabled; if not, or the loader fails, the block is skipped (as today, never a 500).
- **Catalogue:** module blocks appear in the editor's picker and in the agent's description, grouped under their own group (`<module label>`).

## 5. First consumer
`shop_products`: a product grid for a category, from the shop's own loaders. Proof that a second module needs no core edit: `appointments_strip` after it.

## 6. Not decided here
Blocks in the chrome (header/footer) slots; a module changing an existing block; per-site catalogue narrowing (approach C), which can replace the table later without changing module code.

## 7. Consequences if wrong
The table is process-wide, so tests that build sites with different module sets in one process share it. Cost: a page with a module block validates on a site lacking the module; the owner sees nothing rendered. Reversal: the seam is additive; removing it means moving each module's blocks back into the core.
