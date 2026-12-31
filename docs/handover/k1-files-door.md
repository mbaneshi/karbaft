# `db.files()`: the site's files for a module's command

**Where I stand (for 5):** the files' three reads of `storage_object` are calls of `karb-files` since `df6f26fe8`; no batch had taken it. Now on `train/settings` `08dc24a71`: **`claude/files-step-door-d`**, not `-door-c`. The rest of Studio is begun on it, `pack_seed` with it. The shop's two tables in `packs/home_links.rs` are a question, below.

**Take `claude/files-step-door-c`** (on `claude/batch-5` `b17d56107`): the last code commit is `4ffbef074`, and the three below it are the addresses' piece, `df6f26fe8`, `e36f6f9e3`, `fba7097be`. Not `claude/files-step-door`, `-door-b` or `claude/files-step-addresses-b`: the first has a commit that does not build, and all three carry `394b134e2` of batch 4, a rise without its `Raises:` line, which batch 5 has left out. The code is the same. The name is on `F`'s closed list ("only when Studio's turn has come"); 5 asked for it now. **For `F` to read: this is a new door of the kernel.**

| In a command | Meaning |
|---|---|
| `db.files()?` | the files, for this run; "missing capability" where nobody holds them |
| `files.keep(ctx, name, type, bytes)` | keeps a file of the site: `{id, name, size}` |
| `files.take_back(ctx, id)` | takes back a file which this same handle kept; any other is "not found" |
| `files.picture(id, max)` | the bytes of a picture the site shows to anyone; a private file or a chat's is "not found" |

**What the kernel holds:** the second right (`storage:write` of the caller, asked before the bytes go anywhere) and "only what this run kept". **What `karb-files` holds** (`shelf.rs`): the site's room, the quota, the types. A refusal is `{status, code, text}`, the shape of `Refuse::Said`, so that the two become one when MCP is in.

- **No new `sdk` name.** A module uses the handle without naming its type.
- **108 lines in the kernel, not the 40 guessed:** 87 are the new file, half of them words and signatures.
- **It can't be used inside a `Tx`:** keeping a file writes, and would wait for the lock the `Tx` has. The comment says so; nothing refuses it.

**In the server:** the words of a refusal go to `karb-files` as well, one list for both ways: the row Files 1,631 -> 1,591 lines. The store is built a little earlier at start, before the modules. No address answers otherwise.

**Checked on this head** (debug): `site_files` is new (three tests: the second right and the room; taking back; only a public picture). `karb-files`, `disk` and nine test files of the server around them: 135 passed, none failed. Clippy on the workspace, the source guards, `boundary-rises` as CI runs it. Not run: the 22 parts.

## For `F`

1. **Is `picture` narrow enough?** It reads files of the site of the kind `media` only. Today Studio reads the logo from any file at all. A site whose logo is not `media` would lose it on a template page; its own pages do not show such a logo either.
2. **Inside a `Tx`:** is the comment enough, or should the handle be refused while this module holds one?

**Next, in Studio:** its `Shelf` is filled by this handle, and the export becomes a command. That needs `Refuse::Said`, so it waits for MCP.

3. **The shop's tables in `packs/home_links.rs` (found by `provision-fixes`).** I have not changed it, for two reasons. A named read is asked by a module, and the packs are a tool of the host: there is no door by which they ask. And the code reads the tables on purpose: "a build without the shop still knows which product addresses another build left unpublished". A named read says nothing there, or with the shop switched off, and the export of a home would then carry addresses of hidden products. Proposal: a door for the host (`ModuleRegistry::ask_as_host(name)`) for a built shop, and with no shop in the build the export leaves out every address under `/products/`, the safe side. Which?
