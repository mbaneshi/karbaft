# The place of a module: one menu entry, one home card, one page

1. **Menu entry: 0 shared files. Page: 0. Home card: 1** (`SiteOverview.svelte`). A module brings its menu entry, its page and its texts in its own folder.
2. **The price is paid before any of the three:** being a module with one record costs **11 shared files**, whichever is added: 4 for the build, 1 generated, 6 in the server's tests. With the home card, 12.
3. For the home card something is missing: the owner's home names each card by hand. The home of a narrower role already finds its *links* in the modules' folders.
4. The six test files are the larger debt. Each asks one question about a new record that the module cannot answer in its own folder.
5. Done by hand on `train/v0.18.37` a76d408cc, one step at a time; not the agent trial, which has not run. "Page" is a dashboard page.

| File | Needed by | Class | Could the module bring it itself today? | What is missing |
|---|---|---|---|---|
| `crates/modules/all/Cargo.toml` | all three | wiring list | no | the module is named for the build here and in the two files below; one of the three stays while modules are compiled in |
| `crates/modules/all/src/lib.rs` | all three | wiring list | no | the same |
| `crates/server/Cargo.toml` | all three | wiring list | no | the same: the build switch and default list, a second time |
| `Cargo.lock` | all three | workspace file | written by cargo | nothing |
| `docs/architecture/SYSTEM_MAP.md` | all three | others | written by a test | nothing |
| `crates/server/tests/h0_safety.rs` | all three | permissions, in a test | no | the record cannot say in its own crate, for this test, that visitors see none of it |
| `crates/server/tests/home_export.rs` | all three | tests | no | the record cannot say why it is not exported |
| `crates/server/tests/kernel_invariants.rs` | all three | tests | no | the module cannot bring a sample row |
| `crates/server/tests/pack_demo.rs` | all three | tests | no | a list of modules without demo content, written by hand |
| `crates/server/tests/names.txt` | all three | tests | no | meant to grow: stored names are reviewed in one place |
| `crates/server/tests/shapes_allowed.txt` | all three | tests | no | the same for stored shapes |
| `web/dashboard/src/routes/SiteOverview.svelte` | **home card only** | home | **no** | a way for the owner's home to find a card in the module's folder, its order among the others, and whether the module is on (each card asks that itself today) |

**No shared file, though asked about:** dashboard menu (`routes/<module>/menu.ts` is found by itself), routes (the folder is the address), texts (`texts.ts`, `en/`, `pt/`, `names/`).

**Only if wanted, not counted:**
- a new menu section: `lib/menu.ts` and its words;
- a picture of its own: the icon list, which changes a frozen schema (A1 before met this);
- a ready role that should see it: `crates/server/src/colleagues.rs` and `web/dashboard/src/lib/roles.json`;
- a line in the morning brief on the home page: `crates/server/src/brief.rs`.

**Found on the way**
- `lib/moduleTies.test.ts` says the shared dashboard names no module, and stayed green when the home imported `./toybox/Card.svelte`: it looks for the id as a whole string, not in an import path. The home already holds four such ties: two of `crm`, one of `fleet`, one of `shop`; `NextBookings.svelte`, the bookings' card, lies beside it.
- `messages/fixtures/module-entities.json` lists every module's record types by hand. Nothing asked for the new one, so the count of module texts in shared files does not see a new module.

**How it was checked.** A module `toybox` with one record; then menu entry, page and card in this order, with all dashboard tests (1,884) and the type check after each step: green each time. On the server, ten test files that ask about modules went red where listed and green after each entry; also `roles` and `entitlement`. **Not run:** the other server test files, and the pictures (browser tests), where a card on the home would show. A module without a record needs no entry in `h0_safety`, `home_export` or `kernel_invariants`; read from the code, not tried.
