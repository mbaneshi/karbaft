# Shop, step 1: a store that looks like a store

**Date:** 2026-12-22. **Box:** customer space (module `shop`, the public site and the site's dashboard). **Builds on:** the catalogue with a "request to buy" form (decision of 2026-12-12, slice 1a #230, public pages #245, ADR 0026).

## Goal

A visitor who opens a demo shop sees a store: product photos, clear prices, a tidy grid, a product page worth reading, and a way to find a product. An owner manages products from a shop screen, with photo upload.

The structure follows what large store platforms have proven, in Karbaft's own look. It copies nobody's design.

## What is built

1. **The grid.** Equal cards: three or four in a row on a desktop, two on a phone, none double-width. A card is a photo, a name, a price and a state (in stock, out of stock, "call for price"). Services get their own section or card style.
2. **The product page.** A gallery (several photos, one large), a price block, the stock state, the specifications as a table from the category's attributes, the description, four related products from the same category, and the request form below as the way to buy until step 2.
3. **Finding.** Search by name and code; sort by newest, cheapest and dearest; filter by category, price range and "in stock". All of it lives in the address, so a filtered page can be shared.
4. **Demo data.** Each demo product in `packs/mobile-shop`, `packs/handicrafts` and `packs/restaurant` has one to three pictures, shipped through the pack's `media` folder, and each pack has at least 12 products. The pictures are drawn by us in the site's own colours; the script that draws them is kept in the repository. They carry no brand's logo and are no maker's own product photo.
5. **The dashboard.** A shop section: products as cards with their photo, a product form with photo upload and drag to order, categories, and requests.
6. **Everywhere.** Both colour modes, right to left, phone width first. Search, sort and filters work without script; the public page's decorative script budget stays 2 KiB gzipped.

## Rules

- Modules use `karb_core::sdk` only. No kernel change is expected.
- **Public pages.** Search, sort and filters stay in the shop module's own pages (ADR 0026). They take only the category's declared attribute keys and a closed list of sort names, and never widen what a visitor may read. A page block still reads products only through its declared public source. CSS uses logical properties and theme tokens only. Each look still draws the cards.
- **One description of a field (FD-27).** The product form stays generated from the type's schema. A better form comes from better words on the type (`x-label`, `x-widget`, `x-order`, `x-hint`). Photo upload is the existing `image_file` widget.
- **Built from the kit.** A pattern the dashboard kit lacks (a product card with a photo) is added to the kit as a catalog entry with fixtures and gallery baselines, not written inside a route.
- **Data through the site's API** and the commands that exist. No new kernel route.
- **The three shop types stay in the records list.** The menu may point to the new screens; the types remain listable there.
- **Words** live in the dashboard's message files with their English twin: Persian digits, rials through the existing helper, Jalali dates.
- Anything an owner or buyer sees that this document does not describe: the simplest thing a large store platform does, listed in the pull request.

## Order of work

1. A pack can seed a field that holds a file id (a product's photo, the site's logo).
2. The public side: grid, product page, finding, demo data and pictures.
3. The dashboard side: the shop section.

## Done when

- The module's tests cover search, sort, filters and the product page's data.
- The browser checks pass, with screenshots of the grid and the product page at phone and desktop width.
- The three packs apply cleanly and show pictures.

## Not in this step

Cart, checkout, orders, payment, variants and stock counts. Step 2 is the cart and the order, paid by card-to-card or on delivery.
