# move-only on real moves (2026-12-28)

**In short: safe as far as it was tried, but today it saves no second session
for moves out of the server.** No real move from the history passed. The tool
was not changed for these runs, and no move was built to suit it. Work on the
tool ends here.

Script: `scripts/move-only` at `d962f695c`.

## The runs

Each historical commit was applied on its parent in a throwaway clone, with the
`LEAVES.md` map counted on that tree (the recounted falls on the new side were
added by the run, they are not in the old commits). The commits were not built
or tested again.

| Commit | What it is | Verdict | What makes it more than a move |
|---|---|---|---|
| `bec7531e7` | offer preview | NOT (27 reasons) | `with_headers` becomes `async`, a layer is replaced, a new test |
| `1c9149d0b` | members and sign-in | NOT (172) | a call goes to `ensure_rial`, `CurrentUser(User)` becomes `(Actor)` (an alias: same behaviour, other tokens) |
| `44608cfd` | noindex matching into `seo` | NOT (23) | the matching is rewritten as `seo_hidden`; a docs file in the same commit |
| `1e214ec1` | weekly plan into `content` | NOT (139) | commands rewritten, `Cargo.toml` and `Cargo.lock` change |
| `d8421f2f` | booking step into `appointments` | NOT (54) | a constant renamed, new functions, two guard counters up |

`44608cfd` with one more planted change was also NOT, and named it. That tree
was already refused, so this shows the change is reported, not that it alone
would turn a pass into a refusal. The passing case exists only on the made-up
workspace of `scripts/test-move-only`.

## The search for a plain move

A scan of the non-merge commits on `dev` and the leave, train and tag refs for
a top-level item removed from a server or kernel file and added with the same
text under `crates/modules`, the source file staying. It found `1e214ec1`,
`d8421f2f` and a 43-file block catalogue move out of the kernel (not run). It
misses methods inside `impl` blocks, moves edited on the way and moves into
crates outside `crates/modules`.

## One limit seen in the runs

Where the server declares a module under `#[cfg(feature = "...")]` and the
module crate carries no such `cfg`, the tool refuses every item of that file
(`its attributes or those around it differ`). Seen for `content_plan`; read in
`lib.rs` and `api/mod.rs`, not run, the same gating stands on
`content_deliver`, `studio_brand`, `work_rules`, `api/keyed`, `api/mcp`,
`api/partial` and `api/studio`.
