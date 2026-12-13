# Public pages from a module. Short design

**Status: draft for the founder's approval. Nothing is built.**
**Box:** 1 (engine). **Kernel change:** yes; needs ADR 0025 and the `core-change` label. **Drives:** shop slice 1 (`docs/superpowers/specs/2026-12-12-commerce-design.md` §5.7, "public surface seam"); booking is the second consumer (`2026-12-12-appointments-design.md` §4, option B).

## Intent

A store's catalogue must be visible on its site: a products page, a page per product, and a "request this" form. Today a module cannot do that. On `dev`:

- page addresses are fixed in the server (`crates/server/src/public.rs`, `public_router`);
- templates are only the embedded `themes/default/` (`crates/server/src/render.rs`);
- the page form handler passes exactly four fields (`crates/server/src/forms.rs`);
- a visitor can run no command except `<type>.intake`.

Booking worked around it by putting its page code in the server and its block in the kernel. If the shop does the same, every module with a public face adds its own file to the server and the kernel has to know each one. This design gives modules one small, checked way to serve their own pages.

## Goals, non-goals, anti-goals

- **Goals.** A module declares its pages, ships their templates, lists their addresses for the sitemap, and receives a visitor's form into its own intake entity. Pages render inside the site's header, footer and theme. A site can override a module's template like any theme file. A switched-off module serves nothing.
- **Non-goals (v1).** Blocks from a module inside a composed page (a product grid on the home page): the block catalogue and page validation are static in the kernel, and making them registry-driven costs more kernel than is left (see Budget). Script from a module. Dashboard pages from a module.
- **Anti-goals.** A module writing raw HTML outside the theme. A visitor reaching a command nobody reviewed for visitors. A module's address silently shadowing an owner's page.

## Design

**1. What a module declares** (through the SDK, in `register`):

```rust
m.public_page(PublicPage {
    path: "/products/{slug}",           // the first segment is the module's public prefix
    command: "shop.product",            // a read command; its output is the template's `data`
    template: "shop/product.html",
    intake: Some("shop_request"),       // a POST to the same address runs `shop_request.intake`
});
m.templates(&[("shop/product.html", include_str!("../templates/product.html"))]);
m.sitemap("shop.sitemap");              // a read command returning [{path, lastmod}]
```

**2. Checked at boot; a violation stops the boot.**
- A page's first segment is not one of the kernel's reserved addresses and is not claimed by another module.
- Template names start with `<module id>/`.
- The command exists, is `Autonomy::Auto`, and is marked safe for visitors.
- `intake` names an intake entity of the same module.

**3. Serving** (server, generic; it names no module):
- `GET`: run the command as a visitor with the address parameters and query string as its input. On success render the template with `site`, `theme`, `data`, and the form state (`sent`, `errors`, `values`). On not-found show the site's not-found page.
- `POST` (only when `intake` is set): the same honeypot, rate limit and same-origin check as the page form. The data is every intake field of that entity present in the form. Success answers 303 to the same address with `?sent=1`; field errors re-render the page with them.
- The page form handler is generalised the same way: it passes the entity's intake fields instead of a fixed four.

**4. Reserved addresses.** A module's prefixes join the reserved list, so an owner cannot save a page whose address is `products`. They stay reserved while the module is switched off, so switching it back on can never collide.

**5. Sitemap.** The sitemap appends what each switched-on module's sitemap command returns.

**6. Visitor safety.** A command is reachable by a visitor only if it carries the marker the booking lane already wrote (`Command::VISITOR`, on `feat/appointments`) and appears in the reviewed list in `crates/server/tests/h0_safety.rs`. That marker is extracted from #211 into this change so both lanes share one mechanism.

**7. Templates.** Module templates are added to the same template environment after the theme's and extend `base.html`. A file at `<data dir>/theme/<module>/<name>.html` overrides one, as for any theme file.

## Approaches

| | Approach | Trade-off | Verdict |
|---|---|---|---|
| A | Keep adding a server file per module (as booking did) | Fastest today. Each module's public face edits the server; the shop also needs a kernel edit to reserve its address. The cost grows with every module. | Rejected |
| B | **Pages, templates, sitemap and intake through one seam** | A small kernel surface, designed from two consumers (shop now, booking's `/b/` pages moved after). No module blocks yet. | **Proposed** |
| C | B plus module blocks | The block catalogue and page validation become registry-driven: a larger kernel change than the budget allows now. | Later, when a block has two module consumers |

## Budget

The kernel is at 24,193 of its 24,500-line budget (fitness test F20). The kernel part here is the declaration types, three builder methods, the boot checks, the reserved prefixes and the visitor marker: an estimated 100 to 130 lines. The serving code and its tests live in the server (about 250 lines). If the estimate is exceeded, the builder stops and reports before raising the budget; raising it is the founder's call.

## Acceptance

1. The shop's `/products` and `/products/{slug}` render inside the site's chrome, and no file in `crates/core` or `crates/server` names the shop.
2. With the module switched off both addresses show the not-found page; `products` stays refused as a page address.
3. A form on the product page creates a `shop_request` carrying the product; the honeypot and the rate limit apply; extra fields are dropped.
4. The sitemap lists published products and no unpublished one.
5. A page bound to a command without the visitor marker stops the boot with a message naming the page.
6. A site's own `theme/shop/product.html` replaces the module's template.
7. Follow-up, the second consumer: booking's `/b/` pages move onto the seam with no behaviour change.

## Decisions for the founder

1. Approve approach B, which is a kernel change with ADR 0025 and an entry in `KERNEL.md`.
2. Accept that a product grid inside a composed page (the home page) waits for approach C. Until then the menu links to `/products`.
