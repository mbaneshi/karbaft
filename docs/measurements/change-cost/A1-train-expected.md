# A1 on `train/v0.18.36` (9ca369a1): what is expected, written before the run

Read from the code, not measured. The run waits for the founder's word. Numbers in brackets are those of `A1-ties.md`.

**Expected: 20 to 26 files outside the module, against 34 on `dev` b812767b8.** So below 30, and still far from none.

- **Should be gone: the 14 texts** (17 to 30). A module now has `texts.ts`, `en/`, `pt/` and `names/` in its own screen folder, and the dashboard finds them by itself. Least sure: the names of an inbox item's facts ("with", "due"), up to 3 files.
- **May be new, up to 3:** `crates/server/tests/names.txt`, `crates/server/tests/shapes.txt` and `web/dashboard/src/lib/messages/fixtures/module-entities.json`. They list every module's record types.
- **Should be left, 20.** In the files among them that name modules today, the number of lines doing so is the same as on b812767b8.

| Left | What would remove it |
|---|---|
| build lists: `all/Cargo.toml`, `all/src/lib.rs`, `server/Cargo.toml` (1 to 3) | one list. The server's switches could be passed on from `modules/all`; naming a module once is unavoidable while modules are compiled in |
| `Cargo.lock`, `SYSTEM_MAP.md` (4, 14) | nothing needed, a program writes them |
| `readiness.rs` (5) and its test in `entitlement.rs` (7) | the module answers "what is still missing" itself, through its own declaration; the server only asks. The list `MODULES` of four names is still there |
| `boundary_ratchet.json` (6) | a new module starts at zero, or its own tables are not counted |
| `h0_safety.rs`, `home_export.rs` (8, 9) | "who may see it" and "why it is not exported" are declared beside the record |
| `kernel_invariants.rs`, `role_reads.rs` (10, 12) | the module brings its own sample row and sample call, for tests only |
| `pack_demo.rs`, `modules.test.ts` (11, 34) | the list is read from the program instead of written down |
| `KERNEL.md` (13) | no counts of modules in prose |
| `menu.ts` (15), `inbox/+page.svelte` (32) | nothing: they are comments |
| `messages/index.ts` (16) | a module's own errors stand with its texts |
| `inbox/logic.ts` and its test (31, 33) | the inbox item says itself that it may be approved on the card, and with which word. `INLINE_APPROVE` still holds one name |

**Largest next step by this list:** what a record says about itself for the tests (8, 9, 10, 12), four files for every new record type.

## Which running piece removes each reason (read on 28 December, before the run)

Checked: v0.18.36 for "texts with the module"; `refactor/owner-work-train` for the owner's-work door (`ModuleBuilder::waiting`). For "registration per module" I found no branch that does it; where it is named below, it is what such a piece would have to do.

| File | Why it has to be touched | Removed by |
|---|---|---|
| the 14 texts (17 to 30) | the dashboard kept every module's words | texts with the module, in v0.18.36 |
| `all/Cargo.toml`, `all/src/lib.rs`, `server/Cargo.toml` (1 to 3) | the module is named for the build, three times | registration per module; one of the three stays |
| `readiness.rs` (5) | the list of modules that can be incomplete | the owner's-work door: the list is gone on that branch |
| `entitlement.rs` (7) | the test for (5) stands in the server | nothing yet: the test needs prices and a site, which a module's own tests do not have |
| `boundary_ratchet.json` (6) | the module writes its own SQL | nothing yet |
| `h0_safety.rs`, `home_export.rs` (8, 9) | who may see the record, why it is not exported | nothing yet; registration per module could carry both |
| `kernel_invariants.rs`, `role_reads.rs` (10, 12) | a sample row and a sample call | nothing yet; the same |
| `pack_demo.rs`, `modules.test.ts` (11, 34) | the list of modules written into a test | registration per module |
| `KERNEL.md` (13) | counts in prose | nothing yet |
| `messages/index.ts` (16) | the sentence for the module's own error | nothing yet; belongs to texts with the module |
| `inbox/logic.ts`, `inbox.test.ts` (31, 33) | the button's word, approval on the card | nothing yet: the door carries what waits, but the dashboard's `INLINE_APPROVE` is unchanged on that branch |
| `names.txt`, `shapes.txt`, `module-entities.json` | lists of every record type | nothing: they are meant to grow, and should be counted apart |
| `Cargo.lock`, `SYSTEM_MAP.md` (4, 14) | written by programs | nothing needed, count apart |
| `menu.ts`, `inbox/+page.svelte` (15, 32) | comments | nothing needed |

**For the checkpoint's "2 shared files":** by this reading it is out of reach for v0.18.36, and with the owner's-work door too, which takes away one file. Most of what is left stands in the server's tests, and no running piece takes it from there.
