# 0038: Layout on the page: blocks hold children inside today's sections, containers declare what they hold · two-way

**Status.** Accepted 2026-12-21 with the UI primitives program (#670; stage 5 index `docs/superpowers/plans/2026-12-21-ui-primitives-stage5.md`, part 5b, decisions L1 to L16; plan `docs/superpowers/plans/2026-12-21-ui-primitives-stage5b-layout.md`, decisions B1 to B22; page-model RFC `docs/superpowers/specs/2026-12-20-page-model-layout-as-data-rfc.md` §5.4, §5.5, §5.10), built in part 5b-1. A kernel change: it needs the founder's `core-change` label. The number is provisional: the next free one at the time of the PR.

**Context.** Before this part a page was sections holding a flat list of blocks, and each block's arrangement was fixed by its variant's template. Every new arrangement was a new variant, a developer change; two sites in one industry looked alike. The founder asked for any website as data (2026-12-20).

**Decision.**

1. **One stored shape (L2).** A block may hold `children: Vec<Block>`, inside today's sections. `children` is absent on every page stored before this part, and on every block that holds none, so those pages read and write byte for byte as before. A malformed child is skipped alone with a warning (B22). Every walker of a page (`PageDoc::blocks`, `node::doc_blocks`, `to_node`, `from_node`, translation, the renderer) walks every depth; the limits (depth 8, 400 nodes, 48 children), unique ids, `bind` and `on` are checked at every depth.
2. **What a type holds and which style it takes is data on its entry** (`BlockDef.layout: Layout { accepts, style }`, B2). Every block before this part is `Layout::LEAF`. `page_accepts` and `style_allowed` read that data; a leaf refuses children with `node.parent`. Containers come only from the base catalogue: a module block is a leaf (B18).
3. **Six primitives in the catalogue crate** (`crates/modules/blocks`, group `layout`): three containers, `stack`, `grid` and `box`, that hold any page block, and three leaves, `heading`, `button` and `divider`. Their templates are under `themes/default/blocks/` (B3); each writes one element and no script.
4. **Style stays named steps** (rungs 1 and 2, ADR 0035). Nine keys join `Style`: `direction`, `columns` (steps `"1"` to `"6"`, B5), `tracks` (two unequal columns from the tablet screen up, not with `columns`, B6), `align`, `justify`, `pad`, `radius`, `height` and `scrim`; a box also takes the section's `surface` and `gap`. Five of them may change by screen, written as a step or `{base, tablet, desktop}` (B4); `{base}` alone is refused (B21). A box's decorative `backdrop` is a path on this site and needs `surface: inverse` and a `scrim` (B8). The section's and the block's style forms are unchanged; each container type has its own.
5. **One recursive renderer.** A leaf renders exactly as before; a container renders its children first and then its own template around them, and renders nothing when none of them does (B10). A form, a booking and a bound block work at any depth.
6. **CSS only for what a page uses,** from the site's scales and screens, logical properties only, after today's rules; a page with no container gets the same bytes as before.
7. **The back-out is data.** `page.change` gains `unwrap` (a container's children take its place); `karb pages flatten [--dry-run]` unwraps every container on every page, deepest first, through `page.change` as the system actor (B19).

**Consequences.**
- No page stored before this part changes: every golden and snapshot passes unchanged; the snapshot loops that build "every block" skip group `layout`, and the six have their own goldens (B11).
- A page can be arranged freely through the API, a pack's page or `page.change`'s `add`. Until part 5b-2 there is no switch: the editor offers nothing new and the assistant is not told how (B1).
- A backdrop's contrast is held by the scrim against the inverse surface's text colour, not proven on the photo. No check of heading order exists (B20). No full-bleed width (B7) and `gap` does not change by screen (B4).
- A binary from before this part skips the container types at render (their content is not shown), refuses to save such a page through the editor (`block.unknown`) and drops `children` on any other write: run `karb pages flatten` before going back.
- Back-out: `karb pages flatten --dry-run`, then without `--dry-run`, on each site whose pages hold containers; then revert.

## The switch and the editor (part 5b-2)

Built in part 5b-2 (decisions B13 to B17 of the plan).

**Decision.**

1. **A per-site switch, the settings group `layout`** (`LayoutSettings { enabled }`, off by default, «صفحه‌ساز (نسخهٔ آزمایشی)»). A new group, not a field of `site`, so a binary from before ignores it (L3). It is a product gate, not a security rule: it decides what the editor and `page.change` offer, never what renders, and turning it off hides nothing.
2. **What it gates (B13): new containers only.** With it off, an `add` whose node or descendants hold a container is refused with `layout.off` at that node's `type`, and every `wrap` at the operation. Leaves (`heading`, `button`, `divider`) are always offered; moving into a stored container, `unwrap`, `remove` and every edit of a stored container are always allowed. `page.add_block` (an alias older than containers) refuses a container.
3. **`wrap` joins the operations** (ten kinds): `{ids, node}` puts contiguous sibling blocks, in order, into `node`, a new empty container, at the place of the first (`wrap.siblings`, `wrap.container`, `node.parent`).
4. **Three readers of the switch (B14).** `change::apply_with(.., ApplyRules { layout })` is called by `page.change`, the changeset's simulation and its approval, each reading `settings::layout_on_in` on the connection it holds; `apply` keeps its signature and means "off". So an approval made after the switch was turned off is refused, as a fresh proposal would be.
5. **The assistant** is told in one fixed sentence (B15); with the switch off its proposal is refused with `layout.off` inside the changeset's simulation, and the loop returns that to the model. It cannot flip the switch (`changeset::SETTINGS_GROUPS` stays `["theme"]`).
6. **The editor (B16, B17).** The page editor's form lists each section's blocks as an outline: a container's card lists its own blocks, with its own picker and «برداشتن کادر»; a card moves into the container above it or out of its own. With the switch on, side-by-side cards can be selected and put into a stack, grid or box. Wraps and unwraps of saved blocks are kept in a journal and sent first; everything else is the diff, now at any depth. With the switch off and no container on the page the editor draws what it drew before.

**Consequences.**
- With the switch off no visitor and no owner sees a change; a stored container still shows and can be edited, emptied, unwrapped or removed.
- Back-out of part 5b-2: turn the switch off on every site, then revert; stored containers stay and render (part 5b-1 reads them). The `layout` settings row is ignored by an older binary.
