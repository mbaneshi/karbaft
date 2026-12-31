# The packs ask the shop, and no longer read its tables

`claude/files-step-home-links`, on `dev` `182c72021`. `F`'s answer 3 (`9df547279`).

- **With the shop in the build, on or off:** the export of a home asks `shop.unpublished`, a named read of the shop: each product's address and whether it is unpublished. The rule (its category too) stands in the shop.
- **Without it:** nobody can say. A file of the home that names an address under `/products/`, or leads to one, stays as it is: not changed, not removed, and the manifest keeps its word for it. No new one is written. Before, such a build read the shop's tables, if they were there.
- **New in the kernel, for `F`:** `Reads::ask_as_host(read, name)`, 25 lines. For a tool of the host: no module can reach it, since a module is not handed `Reads`. `None` when the owner is not in the build; an error when the read has no such name. It reads in the caller's own snapshot, so the home is still one state of the site.

**An answer that changed:** in a build without the shop, a new row that names a product is not written any more. The test had `!shop` there; it says "never" now, which is `F`'s rule.

**Counted:** `SERVER_TO_MODULE_LINES` 60 -> 58, L1 of `boundary_ratchet` is empty.

**Checked** (debug): `home_export` (30, two of them new) and `boundary_ratchet` in three builds: the default one, one with redirects, seo and aliases but no shop, and one with no feature; clippy on the workspace; the source guards. Not run: the 22 parts, two programs side by side.
