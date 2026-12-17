# Language layer slice 4: shop and booking pages and visitor SMS in the visitor's language

> Inline execution. Spec §8 item 4; ADR 0028. Stacked on slice 3 (local branch `feat/language-layer-3`). **Founder's cut (2026-12-17): "wording + language addresses".** Product, service and provider *records* stay Persian in this slice; translating module records is a later slice (needs the translation store to accept module records).

**Goal:** `/en/products`, `/en/products/<slug>` and the booking flow speak the visitor's language (fixed wording, errors, thank-you notes, the SMS code text), and a request from an English page is saved with its language.

## Rulings

- **R1 Module wording.** A module supplies its own wording: `ModuleBuilder::wording(&'static [(&'static str, [&'static str; 3])])` (key, `[fa, ar, en]`), keys namespaced `<module>.<name>`. Core keeps them in a static table (like module blocks) and the theme's `t()` falls back to it when its own catalogue has no such key. Modules stay unaware of the server crate.
- **R2 Module page addresses.** Every module public page is also served at `/{lang}<path>` (`/en/products/{slug}`) for a ready language; the base-language route is unchanged. A language that is not ready is 404 there; a retired one is a 301 to the Persian address. A POST to a language address records the language on the intake (`Ctx.lang`) and answers in it.
- **R3 Prices.** The `toman` filter follows the page language: Persian digits and «تومان» for `fa`; Latin digits with thousands commas and `Toman` for `en` (Arabic wording for `ar`).
- **R4 Booking.** Its fixed wording moves to the theme's catalogue (the booking flow is in the server crate). The flow keeps the language through a hidden `lang` field and a `?lang=` query on the `/b/...` pages and redirects; it accepts a language only if ready. Booking still needs an Iranian mobile and an SMS code: a foreign number is refused with a plain message (no SMS can reach it).
- **R5 Visitor SMS.** The booking code SMS text is chosen by the booking's language. Sign-in codes for the member area stay Persian (not in this slice).
- **R6 Not in this slice.** `hreflang`/sitemap for module pages (their content is not translated), owner theme overrides (`theme/shop/*.html`, they stay as the owner wrote them), product/service/provider records.

## Tasks

1. Core: `ModuleBuilder::wording`, static table, `core::wording::module_text(key)`. Server: `t()` falls back to it; `toman` per language. Shop: templates use `t("shop.…")`, links prefix-aware; shop registers its wording.
2. Server: language routes for module pages (GET and POST), `base_ctx_in`, language on intake. Tests in `language_public.rs` (shop).
3. Booking: wording keys, templates, `lang` threading, SMS text. Tests.
4. Docs, budget, gate.

## Review focus

A product slug that looks like a language (`/en/en`); `/en/products` while English is off; a request posted to `/en/products/x` with a bad number answered in English; Persian shop pages byte-identical (existing `module_pages.rs` tests); a theme override with Persian wording on an English address.
