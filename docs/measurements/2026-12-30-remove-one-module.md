# Remove one module: does the rest stand?

Session 15, on `c9c625b8a` (v0.18.37 before its last repair), in a throwaway copy. For each folder under
`crates/modules` except `all`: 20 folders, counting `blocks`, the base catalogue that is not a feature.

**State: the build part is finished. The server's tests are running; that column comes next.**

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

## Limits

- Only Rust. The dashboard keeps its screens for a removed module; nobody looked at them here.
- `Cargo.lock` was left to cargo.
