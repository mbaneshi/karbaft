# Piece 1, second merge: the public pages become addresses

Paper, no code. Read on `dev` 460489e65 and the first merge. "Estimate" means not measured.

## Three things to decide first

1. **Existing tests name what is to go.** `public_page`, `PublicPage` or `public_pages()` stand in `core/tests/public_pages.rs` (12 places), `core/tests/module.rs`, `server/tests/module_form_errors.rs`, `server/tests/h0_safety.rs` and one guard line in `core/tests/architecture.rs`. "PublicPage goes" means these are rewritten, one for one, asking the same thing of the new form. That needs your yes: the rule is that no existing test is redefined. If they may not change, `PublicPage` stays and the loan cannot be paid this way.
2. **The first paper was wrong about "four names leave".** `PageError` and `PageFuture` also serve block sources (`appointments`, `shop`), `server/posts_source.rs`, `core/site/source.rs` and `api/views.rs`: they stay. `PageInput` stays while the loaders keep their signature (a test in `shop` builds one). So this merge gives back `PublicPage` and the way `public_page`: names 108, ways 17. To reach **105**, three names that no module uses leave the sdk with it: of `Flow`, `Provenance`, `Submitted`, `SourceRead`, `outbox::not_gone_out`. Tried: with all five taken out the whole workspace still compiles (all targets, `mcp,charges,content,channels`).
3. **Shop comes last.** Two of the five files are `shop/pages.rs` and `shop/order_pages.rs`. They do not touch the files of the row Shop (`server/shop_facts.rs`, its callers `pack.rs` and `api/onboarding.rs`). But an unmerged branch (`claude/trusting-cray-sgnwz2`) changes `shop/order_pages.rs` and `shop/lib.rs`, and `contract-crate` works in `shop` now. The loan is paid only when the last page has moved, so: one merge, made after that work is merged.

## The five files, 14 pages

| File | Pages | Forms |
|---|---|---|
| `crm/offer.rs` | `/proposal/{token}` | yes |
| `journeys/pages.rs` | `/assessment`, `/roadmap` | no |
| `licenses/pages.rs` (loaders also in `sector_pages.rs`, `compare_page.rs`) | 5 | no |
| `shop/pages.rs` | `/products`, `/products/{slug}` | one |
| `shop/order_pages.rs` | `/cart`, `/checkout`, `/checkout/{key}/{items}`, `/orders/{token}` | two |

The loader functions and the templates do not change.

## The doors: what a page needs that an address does not give yet

| Need | Form |
|---|---|
| The query string | `req.query` |
| Reading the database, never writing | `req.read()` gives `Read`, on the query-only pool |
| The form of the page | `const INTAKE: Option<&str>`: the server's one visitor path, unchanged; a refused send asks the address again |
| The same page under `/{lang}`, "not open yet", a visit counted | one `const PUBLISHED: bool` |
| The page in the site's frame with errors, values, sent, business contact | `Answer::Published`, its path the one asked |
| A module switched off and a page a token opens | the data field `readable_while_off`, as today: no door |
| Another address on this site | the data field `see_other`, as today: no door |

## What F named for this merge, and where it goes

- `sent => false` in `server/public.rs` and the path in `Answer::Page`: `Published` carries the asked path, the server fills `sent`.
- Prefixes reserved as for pages: `check_pages` reads the published addresses.
- "Not there" becomes the 404 page in one place: the server, for any `Refuse::Command` on a page that says not found.
- Settings not read on every request: `forms_closed` is read only for an address that declares it asks.

## Open

- **14 near-equal `impl Address` blocks** (about 200 lines in modules, estimate), because path and intake are constants of a type. The other way is to make them methods, so one adapter carries all 14; that changes the first merge's form. I propose constants, and F decides.
- **Who else reads the list of pages:** `readiness.rs` (menu links of a waiting module) moves to the published addresses.
- **Kernel lines:** `PublicPage`, `Loader` and two methods go; the `PUBLISHED` and `INTAKE` declarations and the read handle come. Estimate: about level. **Server:** `module_pages.rs` changes its type, not its behaviour; `addresses.rs` hands the published ones to it.

## Accepted when

The page tests are green with their questions unchanged; the 14 pages draw byte for byte the same, in both languages; names 105 and ways 17, and the loan guard is gone with them.
