# Module sections Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans.

**Goal:** A module declares a page section; an owner places it on a page; it renders.
**Architecture:** An append-only block table fed by `ModuleBuilder::block`, read by page validation, the catalogue and the renderer.
**Tech Stack:** Rust, schemars, minijinja.
**Spec:** `docs/superpowers/specs/2026-12-17-module-sections-design.md`

## Global Constraints
- Modules use `karb_core::sdk` only; the SDK boundary test must pass.
- Kernel budget (F20): the seam stays small; serving code lives in the server.
- A block never makes a page 500; failures skip the block.
- Release needs the founder's `core-change` label.

## Review Focus
- Two modules declaring the same block type: boot fails with a clear message.
- A page using a module block on a site where the module is off: saved, not rendered.
- A loader error or slow loader: the block is skipped, the page renders.
- Props with HTML or script: escaped in the template.

### Task 1: Declare and check module blocks
**Files:** Modify `crates/core/src/module.rs`, `crates/core/src/sdk.rs`, `crates/core/src/site/blocks.rs`; Test `crates/core/tests/module_blocks.rs`
**Interfaces:** Produces `ModuleBuilder::block(&mut self, b: ModuleBlock)`; `pub struct ModuleBlock { pub def: BlockDef, pub load: Option<BlockLoader> }`; `pub type BlockLoader`.
- [ ] Tests: a module with a valid block boots and its type appears in `describe()`; wrong prefix, duplicate type, a variant template the module does not ship, and a bad schema each stop the boot with a message naming the module and block.
- [ ] Run (FAIL); implement; run (PASS); commit.

### Task 2: Validate and describe
**Files:** Modify `crates/core/src/site/page.rs`, `blocks.rs`; Test `crates/core/tests/module_blocks.rs`
- [ ] Tests: `Page::check` accepts a page using the module block with valid props and reports `block.unknown`/props codes otherwise; the page schema's `x-blocks` lists it with its group.
- [ ] Implement via the table; commit.

### Task 3: Render
**Files:** Modify `crates/server/src/public.rs`; Create `crates/server/src/module_blocks.rs`; Test `crates/server/tests/module_blocks.rs`
- [ ] Tests: a page with the block renders the module template with `block.data`; module off, loader error and invalid props skip the block and keep the page 200; an `<script>` prop is escaped.
- [ ] Implement; commit.

### Task 4: First consumer
**Files:** Create `crates/modules/shop/src/block.rs`, `templates/products_block.html`; Test `crates/modules/shop/tests/block.rs`
- [ ] Tests: `shop_products` with a category slug lists its published products; unknown category renders nothing.
- [ ] Implement with `load_catalogue`; add to `REVIEWED_PUBLIC_PAGES`'s sibling review list; commit.

### Task 5: Gates
- [ ] `cargo test --workspace`, `cargo clippy`, SDK boundary test; PR to `dev` labelled for the founder's `core-change`.
