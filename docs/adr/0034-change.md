# 0034 — Change: one list of operations on a page, for the editor and the assistant · two-way

**Status.** Accepted 2026-12-20 with the UI primitives program (#670; map `docs/superpowers/plans/2026-12-20-ui-primitives.md`, primitive 3, decision U4; plan `docs/superpowers/plans/2026-12-20-ui-primitives-stage2-node-change.md`, Part 2b), built in stage 2b. A kernel change: it needs the founder's `core-change` label. The number is provisional: the next free one at the time of the PR.

**Context.** Before this stage the assistant could do two things to a page (`page.set_block`, change one block's props; `page.add_block`, add a block as a new section), while the dashboard's page editor had seven operations (add and remove a section, add and remove a block, move a block, set a band, pick a layout) that existed only in the browser, and it saved by sending the whole page. A person and the assistant did not have the same powers over a page, and nothing on the server could say what an edit did.

**Decision.**

1. **A page is edited through one list of operations** (`ChangeOp` in `crates/core/src/site/change.rs`): `add` (a node, with its children, under a parent after a sibling), `remove`, `move`, `set` (shallow merge into props, null removes a key), `style` (shallow merge into style; `surface` and `space_block` only, on a section only, until map stage 3) and `variant` (`null` is the type's default). They work on the page tree of ADR 0033 at any depth.
2. **Applied in order, checked once at the end, pure.** `apply_tree` edits a copy and names the first failing op (`/ops/{n}/{field}`, codes `node.not_found`, `node.root`, `node.taken`, `node.id`, `node.parent`, `node.cycle`, `node.after`, `node.variant`, `style.*`, `type`, `node.bind`, `node.on`), then checks the limits. `apply` adds the page fields (title, address, published) and runs `Page::check` on the whole page, so its errors keep the pointers a whole-page save reports.
3. **`page.change` is the one command** (`page:write`, Ask), used by the dashboard editor and by the assistant. It saves through the entity update path, so versions, revisions and events are as before. Its schema carries the block catalogue, built when asked for.
4. **A page change is one call inside a changeset,** which stays a separate, previewable batch (U4, AI decision P3): changesets replay and apply `page.change` like any page op, and the card shows added, changed, moved and removed blocks.
5. **`page.set_block` and `page.add_block` are aliases for one release** (decision N3): they translate to `set` and `add` and keep their old error pointers and codes; changesets stored before this stage still preview and apply.
6. **Creating a page and restoring a revision stay whole-page writes** (decision N4). Every other save of the page editor sends the operations that turn the saved page into the edited one (`web/dashboard/src/lib/pageOps.ts`, `diffDoc`).
7. **The dashboard's diff and the kernel's apply share one case file** (`crates/core/tests/fixtures/page_ops.json`): for each case, the operations the diff must emit are the ones the kernel must apply to get from before to after. The list of kinds is in the same file, and both the assistant's tool schema and the dashboard are checked against it.
8. **The page schema's block catalogue is refreshed once every module has registered** (`page::refresh_catalogue`, called by the module registry): the page schema was built when the site module registered, first, so on a fresh boot module blocks such as `shop_products` were missing from it. Found by a test written first in this stage.

**Consequences.**
- The editor's operations exist on the server, so a person and the assistant have the same powers over a page, and the assistant can now move and remove a block and change a layout or a band.
- No stored page changes shape. A props-only change stores the page exactly as before; a move or an insertion in the middle writes the ids of the sections whose derived id would otherwise shift (ADR 0033).
- A stored page that holds a block a section does not accept (a header or footer block inside a section, which renders nothing and which `Page::check` still allows) can no longer be edited through operations until that block is removed; a whole-page save still accepts it.
- `wrap`, `unwrap`, `pin` and `detach` arrive with compositions (map stage 5); the aliases go in the release after this stage.
- Reversal: revert. Stored data keeps its shape; section ids already written are ignored by a binary from before stage 2a and read by one from 2a.
