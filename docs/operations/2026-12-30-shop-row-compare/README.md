# The row Shop: the comparison

The result on the named commit is in `RESULT.md`. The script has grown since what follows was written: languages, a pack applied twice, a key's description and tools, the timed check, SMS steps, the upgrade (pass v0.18.52's program as a fourth argument), and the builds carry `mcp`. The old answers are now `old-54a933235.json`.

The script asks one `karb` program from outside (the owner's checklist over HTTP, the check before delivery through `pack apply`) and writes the answers as JSON. Old is `dev` `52a085423`; its answers are in `old-54a933235.json` (339 observations; asked twice, no difference). Made-up data only.

## Run it on the new commit

In a checkout of the commit, with the dashboard built (`pnpm -C web/dashboard build`), make three programs and put them in one folder under these names:

| Name | `cargo build -p karb-server --locked` plus |
|---|---|
| `full` | nothing |
| `noshop` | `--no-default-features --features leads,appointments,licenses,journeys,redirects,seo,aliases,studio,work` |
| `nobook` | `--no-default-features --features leads,shop,licenses,journeys,redirects,seo,aliases,studio,work` |

    python3 shoprow.py run <checkout of 52a085423> <folder> new.json
    python3 shoprow.py diff old-54a933235.json new.json

Always give the checkout of `52a085423` as the first argument, so both runs read the same packs. A run takes about three and a half minutes.

## What it asks

- Seven packs, each as a client's site (not `showcase`, a demonstration), as a sample site, and as system-written rows without the sample mark; the shop switched the other way; every step in review confirmed.
- The shop's two steps through each state by the owner's own writes; `privacy` published and confirmed; the chat linked.
- A sample mark in a text of every row of every record table, with modules on and off, so a type the check gains or loses shows.
- 450 more products than one read returns.
- A site made by the full build and opened by each smaller one, and each smaller build's own site.

Not asked: the `alerts` and `phone` steps (they need an SMS provider), and the morning brief.

## Faults

`faults.py <checkout> G1|G2|G3|G4` plants one; rebuild `full`, run, compare with the unplanted `new.json`, then `git checkout -- crates`. Tried on `7ec3d4df1`; all four are seen:

| | Fault | Observations that change |
|---|---|---|
| G1 | a sixth type marked (delivery method) | 8 |
| G2 | a step's key twice (`first_product`) | 73 |
| G3 | a state never reached (`delivery` done) | 26 |
| G4 | the check blind for one type (category) | 15 |

## Already seen on the unfinished `7ec3d4df1`

**8 observations differ, all from one case:** a site whose database has the shop on, opened by a build without the shop. The old program lists `first_product` (open), and the new one does not. Everything else is the same, line for line. It looks like a repair rather than a loss, but the builder and session 5 should know it is a change.

Handover: docs/operations/2026-12-30-shop-row-compare/README.md | for: 5, contract-crate | run: python3 shoprow.py diff old-54a933235.json new.json
