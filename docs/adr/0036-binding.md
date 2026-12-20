# 0036 — Binding: what a public page reads, through public sources declared in code · two-way

**Status.** Accepted 2026-12-21 with the UI primitives program (#670; map `docs/superpowers/plans/2026-12-20-ui-primitives.md`, primitive 5; plan `docs/superpowers/plans/2026-12-21-ui-primitives-stage4-binding-action.md`, Part 4a), built in stage 4a. A kernel change: it needs the founder's `core-change` label. The number is provisional: the next free one at the time of the PR.

**Context.** Before this stage two blocks showed business data on a public page, each in its own way: the posts list was a special case in the renderer (every published post loaded on the main pool, the template cut the list), and the shop's product grid used a block loader (`BlockLoader`) that read the block's props on the read-only snapshot. Nothing said, in one place, what a visitor may read, which fields reach the page, or how many items one block may hold.

**Decision.**

1. **A page block reads business data only through a named public source declared in code.** A module declares one with `ModuleBuilder::source(SourceDecl { name, record, label, key, fields, filters, max_limit, read })`; the server declares the kernel's own `site.posts`. Every source is public by declaration; there is no private source, and no source is generated from a record.
2. **A source reads a record that holds no personal data.** At boot, a source whose record does not exist, is an intake record, or has a retention rule stops the boot. Every source is listed with its record and fields in `REVIEWED_PUBLIC_SOURCES` (`crates/server/tests/h0_safety.rs`).
3. **The kernel projects and limits every read.** `source::read` gives the source's code only the declared filters and a limit clamped to 1 to the source's maximum (at most 48), then keeps only the declared fields of each item and cuts the list to the limit, whatever the code returned. A read runs with no actor: the editor's permissions make nothing public.
4. **A block's Definition says what it reads** (`BlockDef.data.reads`: the source and how its props make the default binding), so a stored page without `bind` reads exactly what it read before. A module block reads only its own module's source (checked at boot).
5. **`bind` on a node replaces the default:** `{from, where, limit}`, allowed only on a block whose Definition reads, `from` that block's source, `where` equality on the source's declared filters with literal values (text of at most 100 characters without `{{`, a number, a boolean), `limit` 1 to the source's maximum. `Page::check` walks every node of the page and refuses anything else (`bind.shape`, `bind.source`, `bind.where`, `bind.limit`, `node.bind`), a reading block whose source is not registered, and more than 8 reading blocks on one page (`bind.count`). `page.change` gains the `bind` operation, for the editor and the assistant alike.
6. **No visitor value reaches a source.** A binding's filters and limit are what the owner saved; the address, the query string and the form never feed one. Booking's free-time read takes the visitor's choices and stays a leaf with its own routes.
7. **One way to read.** The renderer walks the page's tree, reads every reading block through its binding on one read-only snapshot, identical bindings once, each within two seconds; a read that fails or is late skips its block. The template gets `block.data` and, as before, the source's key (`posts`) as a name.

**Consequences.**
- No stored page changes and nothing renders differently: snapshots of the posts list and the product grid (Persian and English, with and without a category, an unknown category, the module off) and of every form outcome, taken before any code moved, pass unchanged.
- The SDK changes: `BlockLoader` and `ModuleBlock.load` are gone; `SourceDecl`, `SourceQuery`, `SourceRead`, `BlockData`, `BlockRead`, `Lang` and `sdk::source` are in. The shop's loader is now the source `shop.products`.
- The posts list reads on the read-only snapshot, and only as many posts as the block shows. A posts read that fails now skips the block, as a module block always was, where it used to show "no posts yet".
- The assistant sets a binding through `page.change` and reaches the owner as a changeset; it sees the page, never what a binding reads.
- Stage 4b adds actions (`on`): what a form block runs, through one visitor path.
- Reversal: revert. A page that carries `bind` keeps rendering in a reverted binary from its props (the field is ignored), as a stored page did before.
