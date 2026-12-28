# Remove one module: does the rest stand?

Session 15, on `c9c625b8a` (v0.18.37 before its last repair), in a throwaway copy. For each folder under
`crates/modules` except `all`: 20 folders, counting `blocks`, the base catalogue that is not a feature.

**State: finished, except the tests of licenses, fleet, crm and blocks, which cannot run before the code named below is cut.**

**The number: 14 of 20 build with the rest untouched; 1 of 20 (`cad`) also leaves every server test as it was.** 5 of 20 pass
both once the smaller numbers are written into one guard's list, as that guard asks (`cad`, `channels`, `charges`, `content`,
`mcp`), and 7 once the list of names is written too (`studio`, `work`). In none of the red tests did I find working code
that needs the removed module: each one is a shared list, a sample pack or a test's own data.

## What was removed

1. **As asked:** the folder, its lines in `modules/all/Cargo.toml`, its `push` in `modules/all/src/lib.rs`.
   Only **2 of 20** get past cargo's own reading of the manifests: `faq` and `knowledge`. Every other module is named
   a second time in `crates/server/Cargo.toml` (as a feature or a dependency) or in another module's manifest.
2. **So also:** every manifest line that names it. No Rust file was touched. The rest of this page is that second cut.

## Does the rest build?

`cargo check --workspace --all-targets --keep-going`, once with the default features and once with mcp, charges, content,
channels and cad on too. Both gave the same answer for every module. Untouched: green in both.

**14 of 20 build:** aliases, cad, channels, charges, content, faq, journeys, knowledge, leads, mcp, redirects, seo,
studio, work.

**6 do not.** "Seen" is what the compiler reports. It stops at a crate that fails, so what depends on that crate is not
reached; "also named in" is from a text search.

| Module | Places seen | The first ten, by file | Code or test | Also named in |
|---|---|---|---|---|
| shop | 1 | `server/src/wording_pt.rs:412` reads `shop/src/pages.rs` as text | test, inside the source file | code behind the feature only |
| appointments | 1 | `server/src/wording_pt.rs:414` reads `appointments/src/block.rs` as text | test, inside the source file | code behind the feature only |
| licenses | 3 | `journeys/src/pages.rs:77`, `:139`, `journeys/src/source_licenses.rs:25` | code | three journeys test files |
| fleet | 1 | `modules/all/src/lib.rs:25`: gives the CRM the list of clients | code | server: `api/fleet.rs`, `fleet/` (4 files), `app.rs`, `problem.rs`; 6 server tests, 1 core test |
| crm | 16 in 6 files | `leads/src/follow_up.rs:29`, `:422`, `:423`; `channels/src/reply.rs:23`, `:76`, `:98`, `:105`; `channels/src/send.rs:15`, `:83`, `:104` (then `channels/src/views.rs:77`, `appointments/src/approve.rs:14`, `fleet/src/tests.rs` four times) | 12 code, 4 test | `modules/all/src/lib.rs` (brand name, client list), server `api/brief.rs`, `proactive.rs`; 3 server tests |
| blocks | 111 in 29 files | `modules/all/src/lib.rs:7` is the only code; then `core/tests/` `node.rs` 22, `layout.rs` 17, `page_change.rs` 14, `translatable.rs` 8, `place.rs`, `definition.rs`, `catalogue.rs` 5 each, `source.rs`, `site.rs` 3 each | 1 code, 110 test | 28 test files in all, in core and engine |

Three kinds, then:

- **A test only** (shop, appointments): one test reads the two files to check the Portuguese words.
- **A module that uses another module** (licenses by journeys; crm by leads, channels and appointments).
- **The program itself uses the module** (fleet and crm by the server; blocks as the catalogue every site starts with).

## Do the server's tests stay green?

The whole `karb-server` suite, with mcp, charges, content, channels and cad on, once per module. Untouched: 1,909 passed and
2 failed, because of the copy itself (`binding_snapshots`, `proof_site`). Those two are taken off below. A module's own test
files are not compiled without it, so "passed" falls by itself.

| Module | Passed | New red | Why |
|---|---|---|---|
| cad | 1,909 | 0 | - |
| charges | 1,903 | 1 | the guard's list |
| channels | 1,898 | 2 | the guard's list |
| content | 1,893 | 2 | the guard's list |
| mcp | 1,866 | 2 | the guard's list |
| studio | 1,892 | 3 | the guard's list, the names |
| work | 1,901 | 4 | the guard's list, the names |
| redirects | 1,871 | 12 | the lists; the sample pack `showcase` |
| seo | 1,866 | 12 | the same |
| journeys | 1,868 | 12 | the same; one entitlement test uses it as its example |
| aliases | 1,874 | 13 | the same; one export test points at an alias |
| leads | 1,534 | 18 | sample packs; `lead` is the example in `api_keyed`, `entitlement`, `kernel_invariants` |
| knowledge | 1,874 | 35 | the packs `showcase`, `dental`; `knowledge.search` is the example in `h0_safety`, `kernel_invariants`, `engine_boot` |
| faq | 1,832 | 77 | the packs; `faq_item.create` is the example command in at least 7 test files |
| shop, appointments | 1,430; 1,376 | 3; 6 | **run without the server's own unit tests,** which do not compile: the guard's list; shop: one page test; appointments: one pack, one key test |
| licenses, fleet, crm, blocks | - | - | do not build |

The guard's list is `boundary_ratchet.json`: it is red when a number falls and is not written down. It asks for that, and it
is no fault. For shop and appointments the two known failures are not compiled, so nothing was taken off.

What would raise the number, cheapest first:

1. **The two test lines in `wording_pt.rs`** move into the modules: 16 of 20 build.
2. **`faq_item.create` and `knowledge.search` as the example** in kernel tests give way to a toy module that every build of the
   tests has. That is most of what makes faq and knowledge look hard to remove.
3. **A sample pack that names a module this build lacks** leaves that part out and says so, or its test asks only for packs
   whose modules are there. Today one missing module turns every test of `showcase` red.
4. **Real ties, the only ones:** journeys on licenses; leads, channels and appointments on crm; the server on fleet and crm.

## Limits

- Only Rust. The dashboard keeps its screens for a removed module; nobody looked at them here.
- `Cargo.lock` was left to cargo.
- Only the server's tests ran. The other crates' tests were compiled, not run.
- Causes were read from the failure messages, grouped; not every one of the red tests was opened.
- Measured on `c9c625b8a`. The licence, shop and content moves since then may have changed the last table.
