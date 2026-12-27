# 0026 — Public pages from a module · two-way

**Status.** Accepted 2026-12-13 by the founder (design `docs/superpowers/specs/2026-12-13-module-public-pages-design.md`, approach B, merged as #226). Built for the shop (slice 1); booking's `/b/` pages are the planned second consumer.

> **Changed since (2026-12-27):** the shop, `licenses`, `journeys` and `crm` (the offer page) declare public pages this way. Booking's `/b/` pages are still served by the server (`crates/server/src/booking.rs`).

**Context.** A store's catalogue must be visible on its site, and a module could not do that: page addresses were fixed in the server, templates came only from the embedded theme, the page form passed a fixed set of fields, and a visitor could run no command but `<type>.intake`. Every command is audited (K1), so a "read command" takes the write lock and appends an event on each call: right for an owner's or an agent's read, wrong for a page view. Booking worked around it by putting its page code in the server and its block in the kernel; repeating that for every module with a public face grows the server and the kernel with each one.

**Decision.**

1. **A module declares its public pages** in `register`, through the SDK: `m.public_page(PublicPage { path, load, template, intake })`, `m.templates(&[(name, source)])`, `m.sitemap(f)`.
   - `load` is a plain function over a read snapshot (`sdk::Read`), not a command: `fn(&mut Read, PageInput) -> PageFuture`, where `PageInput` holds the address parameters and the query string and the result is `Result<Value, PageError>` (`NotFound` or `Failed`).
   - `intake`, when set, names an intake entity of the same module; a POST to the page's address runs `<entity>.intake`.
2. **Boot checks; a violation stops the boot.** A page's first segment is not a kernel-reserved address and is not claimed by another module; template names start with `<module id>/`; each page's template is shipped by the module; `intake` names an intake entity of the module.
3. **Reserved addresses.** Every compiled module's prefixes join the reserved page slugs, whether the module is on or off, so switching a module back on can never collide with an owner's page.
4. **Serving is generic** (`crates/server/src/module_pages.rs`, which names no module):
   - `GET` runs the loader on a pool whose connections are `query_only`, so a view writes nothing and takes no write lock; the template gets `site`, `theme`, `data`, `page.path` and the form state (`sent`, `errors`, `values`). Not-found, or a switched-off module, shows the site's not-found page.
   - `POST` applies the page form's honeypot and per-IP limit plus the same-origin check, passes the entity's intake fields present in the form (and `page` = the address, when the entity has it), answers 303 to `<address>?sent=1` or re-renders with field errors.
   - The page form handler (`/f/{slug}/{block}`) is generalised the same way: it passes the target's intake fields, not a fixed set.
   - Module templates join the template environment after the theme's and extend `base.html`; a file of the same name under the site's theme override directory (`<data dir>/themes/active/<module>/<name>.html`) replaces one.
   - The sitemap appends what each enabled module's sitemap function returns.
5. **Visitor safety.** What a visitor can reach is a fixed list of pages, pinned in `crates/server/tests/h0_safety.rs` (`REVIEWED_PUBLIC_PAGES`): a new public page fails that test until someone adds it with a reason. Writes still go only through `<type>.intake`.

**Not decided here.** Blocks from a module inside a composed page (a product grid on the home page): the block catalogue and page validation stay static in the kernel until a block has two module consumers (approach C of the design). No script from a module; no dashboard pages from a module.

**Consequences.**
- The kernel grew by about 160 lines (the declaration types, three builder methods, the boot checks, the reserved prefixes and `Read::begin`), within the F20 budget; the serving code lives in the server.
- A module's public face no longer edits the server or the kernel. The shop's `/products` and `/products/{slug}` are the first use; its owner/agent commands and its pages call the same reads (`load_catalogue`, `load_product`), so a page and a tool cannot disagree.
- Reversal: the seam is additive. Removing it means moving each module's pages back into the server, one file per module, as booking did.
