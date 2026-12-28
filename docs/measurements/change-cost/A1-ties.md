# Where a new module is tied to things that should not know it

Read from the A1 run on `dev` b812767b8 (module `keyloan`: one record, one command, late keys in the inbox, one screen). Hidden test passed, all checks green. 47 files changed: 13 are the module's own (crate, screen, its own texts), **34 lie outside**. Every line below is a file that had to learn the word `keyloan` or `key_loan`.

The last column is my reading of the change, not the agent's word. "No check asked" means nothing we know of would have gone red without it.

| # | File | What it is for | Kind |
|---|---|---|---|
| 1 | `crates/modules/all/Cargo.toml` | the dependency, the build switch, the default list | list of modules |
| 2 | `crates/modules/all/src/lib.rs` | puts the module in the program; a new list `START_ON_A_SCREEN` for modules without a public page | list of modules + a new hook |
| 3 | `crates/server/Cargo.toml` | the same build switch and default list a second time | list of modules, copy |
| 4 | `Cargo.lock` | written by cargo | generated |
| 5 | `crates/server/src/readiness.rs` | "what is still missing" was a list of four modules with public pages; now also asks the hook of line 2 | **program code that knows modules by name** |
| 6 | `crates/server/tests/boundary_ratchet.json` | baseline: this module has SQL of its own, 4 places | baseline |
| 7 | `crates/server/tests/entitlement.rs` | the new test for line 5; it stands in the server, not in the module | the module's test in the wrong place |
| 8 | `crates/server/tests/h0_safety.rs` | states that visitors see no `key_loan` | statement about a record, kept in a server test |
| 9 | `crates/server/tests/home_export.rs` | states why `key_loan` is not exported | statement about a record, kept in a server test |
| 10 | `crates/server/tests/kernel_invariants.rs` | a sample row, and a sample call of `key_loan.return` | sample data, kept in a server test |
| 11 | `crates/server/tests/pack_demo.rs` | the list of modules a demo leaves empty | list of modules in a test |
| 12 | `crates/server/tests/role_reads.rs` | makes a late key, so that who may read the inbox is tested | sample data, kept in a server test |
| 13 | `KERNEL.md` | counts of modules per kernel part ("fourteen" to "fifteen"), by hand | a number in a document |
| 14 | `docs/architecture/SYSTEM_MAP.md` | written by a test | generated |
| 15 | `web/dashboard/src/lib/menu.ts` | a comment listing the taken order numbers | list in a comment; no check asked |
| 16 | `web/dashboard/src/lib/messages/index.ts` | the sentence for the error `key_loan.back` | **program code that knows a module's error** |
| 17-19 | `web/dashboard/src/lib/messages/{,en/,pt/}guides.ts` | the lesson for `/keyloan` | text, three languages |
| 20-22 | `web/dashboard/src/lib/messages/{,en/,pt/}modules.ts` | what the module is, and what it needs after it is bought | text, three languages |
| 23-25 | `web/dashboard/src/lib/messages/{,en/,pt/}usage.ts` | its name on the usage screen | text, three languages; the name is already in `module.toml` |
| 26-27 | `web/dashboard/src/lib/messages/{en,pt}/server-names.json` | translations of the labels the server sends | text, two languages |
| 28-29 | `web/dashboard/src/lib/messages/{en,pt}/inbox.ts` | the inbox source's name and its two facts | text, two languages |
| 30 | `web/dashboard/src/routes/inbox/messages.ts` | the same in Persian, in another folder | text |
| 31 | `web/dashboard/src/routes/inbox/logic.ts` | the word on the button, that it may be approved on the card, how its facts are shown | **program code that knows a source by name** |
| 32 | `web/dashboard/src/routes/inbox/+page.svelte` | a comment | no check asked |
| 33 | `web/dashboard/src/routes/inbox/inbox.test.ts` | the test for line 31 | the module's test in the wrong place |
| 34 | `web/dashboard/src/routes/modules/modules.test.ts` | the list of modules that say what is missing | list of modules in a test |

## What stands out

1. **Texts: 14 of the 34 files.** Everything the dashboard says about a module lies in files shared by all modules, once per language. The module cannot bring its own.
2. **Server tests that keep statements about records: 5 files** (8 to 12). A new record is explained in five places nobody would guess; one learns of them only by running the full check.
3. **Three places of real program code** (5, 16, 31) where the server or the inbox decides by a module's name.
4. The list of modules is kept twice for the build (1, 3) and twice more in tests (11, 34).

On `v0.18.35` another agent, given the same task, changed 33 files outside the module; 30 of them are on this list. Not touched there: 6, 12, 13, 16. So this list is mostly the code and not the agent, and the refactoring up to b812767b8 has not shortened it.
