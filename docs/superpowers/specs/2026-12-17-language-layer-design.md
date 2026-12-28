# Language layer: Persian, Arabic and English public sites

**Status:** approved by the founder on 2026-12-17, including a raised kernel line budget (F20). The `core-change` label is still applied per PR. **Box:** 1 (engine) and 3 (customer space).
**Changes a one-way door** (stored data, public URLs): needs ADR 0028, a spike, a reversal plan and the founder's `core-change` label (ADR 0024).

## 1. Intent

A site can publish its public pages in more than one language. It is offered to customers free, as a selling point, with a per-site on/off switch per language. Underneath, language becomes a property of the engine, so later countries (the "geography pack" axis, #184) build on it instead of being bolted on. Arabic and English ship first.

## 2. Goals

- Every stored text has a known language, and saving and rendering follow it.
- One record, several languages: layout, photos and phone numbers are not copied.
- Arabic text is stored exactly as typed.
- Each site chooses its base language (default `fa`) and which others are on.

## 3. Non-goals

- Dashboard in Arabic or English (later). Owner alerts stay Persian.
- Machine translation (later: an AI draft the owner approves).
- Geography: currency, tax, payments, providers, phone formats. **Consequence:** online booking stays Iranian-only. The contact form accepts foreign numbers (§7.5).
- Per-language layouts, translated slugs, a fourth language, translating custom fields.
- Changing a site's base language after it has content.

## 4. Anti-goals

- A Persian-only site behaves or looks different after this.
- Arabic text altered on save.
- A visitor offered a language that is mostly empty.

## 5. What exists today

- `text::normalize_on_save` turns `ي ى` into `ی` and `ك` into `ک` on **every** saved string, through `validate::normalize_strings`, called from `entity/mod.rs` and `settings/mod.rs` (ADR 0004). Arabic saved through either path is altered and cannot be recovered.
- `themes/default/base.html` and `error.html` hardcode `lang="fa" dir="rtl"`; `render.rs` has a Persian fallback page. Theme templates carry fixed Persian wording.
- Entities are a JSON `data` column in one table per type. Blocks have ids unique within a page; list items inside blocks have none, and the props structs use `deny_unknown_fields`.
- The vendored Vazirmatn covers the Arabic and Latin characters needed (checked 2026-12-17).
- `crates/core/src` is 25,649 lines against a budget of 25,650 (F20).

## 6. Approaches

| | How | Trade-off |
|---|---|---|
| A | Each text field holds `{fa, ar, en}` | One place, but changes data shape, `/v1` and the pack format, and migrates every site |
| **B (chosen)** | The record stays as is; translations are stored alongside, per record and language | Existing data untouched and easy to back out; needs item ids, merging at render and stale detection |
| C | A linked page per language | Simplest and free layouts, but shared facts drift and it is not a layer |

The founder chose B on 2026-12-17.

## 7. Design

### 7.1 Language
A closed list in code: `fa`, `ar`, `en`. Each defines direction, save normalisation, calendar and message catalog. `fa` normalises as today; `ar` and `en` change nothing. `search_key` stays lossy and shared, since it is never shown.

A settings group `languages`: `base` (default `fa`) and `enabled` (extra languages, default empty). Owner-written records are normalised by the base language; translations by their own. **Text a visitor sends is normalised by the language of the page it was sent from** *(builder's-check call)*: the language travels in the command context into validation and is kept on the record, so later owner edits use it too. This kernel change belongs to slice 1.

### 7.2 Storage
One additive table: `translation (target_type, target_id, lang, data, published, updated_at, updated_by)`, key `(target_type, target_id, lang)`. It covers entity records and settings groups (site name, tagline, header, footer, menu).

`data` maps a field path to `{text, source_hash}`. Paths use ids, never positions: `title`, `block:<id>/title`, `block:<id>/item:<id>/name`. A changed source hash marks that field **stale**.

List items get an optional `id`, assigned only on sites that enable a second language.

Only fields marked translatable in the schema are offered (text, image alt text, button labels, price text). Everything unmarked is shared.

Writes are commands (`translation.set`, `translation.delete`) through `Commands::run`: policy, autonomy `Ask` for agents, event log. Deleting a record deletes its translations.

### 7.3 Public site
- Base language keeps today's URLs. Others are prefixed: `/ar/about`, `/en/about`. Slugs are shared.
- A header switcher shows only languages available for that page. `hreflang`, canonical and sitemap follow.
- A page is switched on per language by the owner, and only once every non-empty translatable field is filled. If the base text gains a field later, that field shows the base text, marked with its own `lang`, and is listed as missing.
- A stale translation keeps showing and is flagged in the dashboard.
- *(Calls)* A language becomes available on a site once the site chrome and the home page are on in it. A menu or internal link to a page that is not on in that language is hidden from the menu and, inside content, points to the base page. Posts are switched on one by one like pages. Not-found pages follow the URL's language. Privacy, sign-in, plans and receipts stay in the base language until a later slice. Booking and shop routes gain languages in slice 4.
- Internal links keep the visitor's language. Turning a language off makes its URLs redirect to the base page.
- Fixed wording (templates, form errors, booking steps, visitor SMS) comes from per-language catalogs in the server, not the kernel. A booking or form submission records its language.
- Direction comes from the language; CSS uses logical properties only.
- Dates: Jalali for `fa`, Gregorian for `ar` and `en`. Time zone unchanged.
- *(Call)* Numbers we format: Persian digits for `fa`, Arabic-Indic for `ar`, Latin for `en`; money stays in toman, named in the page's language. Text the owner typed is never rewritten.

### 7.4 Dashboard (Persian)
The page editor gains a translation view: original beside each language, with missing and stale markers.

### 7.5 Foreign numbers on the contact form
On a site with a second language enabled, the lead form also accepts an international number (`+` and country code). Persian-only sites keep today's rule. No SMS is sent to a foreign number; the business calls or messages. The redactor must cover international numbers before this ships, so none reaches an AI call. Ships with slice 2.

## 8. Slices

Each is its own PR and leaves `dev` releasable.

1. **Save rule:** `languages` settings and language-aware normalisation. No visible change.
2. **Pages:** translation store, translation view, pages and site chrome, URLs, direction, wording. Built in two parts: 2a (store, commands, `/en` and `/ar` pages, chrome, SEO, bulk import; first consumer sample customer 1), then 2b (list items with ids, the dashboard translation view) and 2c (foreign numbers on the contact form).
3. **Posts.** (The `faq` module's records have no public page; the FAQ visitors see is a page block, covered by slice 2.)
4. **Shop, booking and visitor SMS.**

First consumer: `sample-customer-1.example`, then `mbaneshi.ir` (both need several languages: Composer spec, FD-17a step 6). That gives the two consumers `KERNEL.md` asks for before the layer is listed as *proposed*.

## 9. Proof

- A Persian-only site renders the same HTML before and after each slice.
- `ي ى ك` survive save, export and render on `ar` content; `fa` behaviour unchanged.
- Reordering a services list keeps each translation on its item.
- Right-to-left and left-to-right screenshots at mobile and desktop widths.

## 10. Risks and reversal

- **Backing out:** clear `enabled`; public output returns to the base language and the table is ignored.
- **Binary downgrade:** an automatic upgrade rollback restores the previous database too, so it is safe. A manual downgrade on a migrated database is expected to fail to start (the migrator does not ignore unknown migrations), and an old binary reading item ids would drop the block. **Checked 2026-12-17 on a scratch database (slice 1, migration 0025):** the old binary refuses to start on a migrated database (`migration 25 was previously applied but is missing in the resolved migrations`); the new binary starts again without harm. The list-item ids are not in slice 1, so that half is checked in the slice that adds them. The runbook says: restore the backup, never downgrade the binary alone.
- **Theme overrides** with hardcoded Persian or `rtl` stay Persian until updated.
- **Kernel budget:** this cannot fit in one spare line. It needs a raised F20 budget, argued in the PR.

## 11. Left to the builder

Module layout, catalog file format, dashboard component structure, redirect status codes.
