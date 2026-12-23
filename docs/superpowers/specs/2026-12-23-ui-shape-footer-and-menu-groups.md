# Shape: the footer as groups, and a second level in the menu

Date: 2026-12-23. Part of #670 (the UI primitives program). Two features of the page chrome (the header, the menu and the footer), both working on a phone, both off until an owner writes data for them, both with no script. A builder holds its pull requests against this note; a reviewer checks them against the same note. Code read on `dev` at `b0a0c356` (nothing compiled, nothing run). Every path is relative to the repository root.

"Rules for whoever builds this" in `docs/superpowers/plans/2026-12-22-ui-expressiveness-steps-badge-connector.md` applies to every pull request below, all twelve, unchanged. The form of this note follows `docs/superpowers/specs/2026-12-22-ui-shape-drawings.md`. It sits beside `docs/superpowers/specs/2026-12-22-ui-shape-phone-menu-and-action-bar.md` (the folded phone menu, #887 (the shape note of a folded phone menu and a bottom action bar), still a note: nothing of it is built) and says how a second level lives inside that note's disclosure.

## Changed while building (2026-12-23): the footer has a group of its own

The footer's new fields are not in the `chrome` group. They are a second kernel settings group, `footer`, with its own on switch `groups`; there is no third `footer_variant`. **Why:** an older program refuses unknown fields and values in `chrome` and falls back to the default header and footer, seal included. It ignores a whole group it does not know, so going back needs nothing cleared first. The group is in the kernel, so it stays translatable (`settings` `footer`), which answers decision F1's objection. The cost: the footer is set in two sections of the settings form, and each says where the other part is. The note, the extra links, the seal and the credit stay in `chrome` and are drawn in both layouts. `groups` with nothing filled in draws today's footer. Where this note says otherwise about the footer (the field table, F1, F2, Back-out, the test names), this section wins: the tests are `crates/server/tests/footer_groups.rs` and `web/dashboard/e2e-site/footer-groups.spec.ts`. The menu's second level (pull request 2) has the same problem going back; its shape is proposed with that pull request.

## What it is

1. **The footer as groups.** A third footer layout, `groups`, that draws up to five kinds of group in a grid: the brand with its note; the address, phone and hours; up to three titled groups of links; the social links; the trust seal and the credit. The owner writes plain fields once; the layout draws them.
2. **A second level in the menu.** A top-level item may hold up to eight sub-items. They open in a native disclosure on every screen (a dropdown from the tablet screen up, an indented list inside the folded phone menu below it), with no script.

## What the code does today (checked, `dev` at `b0a0c356`)

| Fact | Where |
|---|---|
| The header, the footer and the menu are one kernel settings group, `chrome`, read by two chrome blocks (`header`, `footer`) and drawn by templates. They are not nodes of a page | `crates/core/src/site/chrome.rs:1-10`, `crates/server/src/public.rs:451-483` |
| The menu is a flat list of `{label, href}`, at most 12 (label 1 to 40, href one of a fixed pattern). Empty means the automatic menu: every published page, then the blog once it has a post. There is no second level and no field for one | `chrome.rs:41-66`, `public.rs:392-426` |
| Header layouts: `bar` and `centered`. A header button (label and link, both or neither), the language links and the light and dark switch follow the menu. The header has the same markup in the built-in fallback of `base.html` | `chrome.rs:20-27`, `themes/default/blocks/header.html`, `themes/default/base.html:281` |
| Footer layouts: `simple` and `columns`. One note (300 characters), up to 8 extra links (those the menu already holds are dropped), the whole menu repeated, then always a privacy link and the sign-in link, then the eNamad seal (both fields or neither) and the developer credit unless hidden. No groups, no titles, no address, no hours, no social links | `chrome.rs:30-37,58-101`, `themes/default/blocks/footer.html`, `public.rs:456-483` |
| The chrome is translatable: the header button label, the footer note, and each menu and footer link label are keyed by the link's address; links are localised per language by prefix | `crates/core/src/site/translatable.rs:120-135`, `crates/server/src/language.rs:440-465`, `crates/core/src/translation.rs:93-100` |
| A stored `chrome` row that this binary cannot read is not an error: the page falls back to the default chrome and logs it | `crates/server/src/public.rs:381-390` |
| The dashboard draws an array of objects through the generated form: `Items.svelte` renders each item with `SchemaForm`, which can draw an item that itself holds an array. Not proven here for two levels | `web/dashboard/src/lib/widgets/Items.svelte`, `SchemaForm.svelte:70-71` |
| The chrome as nodes was decided later (decision L16 of the stage 5 index): header, footer and menu stay settings and templates in the UI primitives program; the proof site's gap G4 (a header that floats over the hero, a contact column and localised strings in the footer) waits for the nodes | `docs/superpowers/plans/2026-12-21-ui-primitives-stage5.md` (row L16), `docs/adr/0045-the-proof-site.md` (row G4) |
| The storefront theme package draws its own header and footer markup; it inherits the page frame | `themes/storefront/blocks/header.html`, `footer.html` |
| The folded phone menu and the `phone` settings group are a shape note only. `crates/server/src/phone_ui.rs` does not exist | the note above |

## Does this need the chrome as nodes now?

**No.** Both features are fixed structures over data the owner writes once: an address, hours, links and a seal in a footer; a list of links under a link. The chrome as nodes is for what is not fixed: a header that floats over the hero and turns solid on scroll, a footer that holds any block, a different footer on one page. The proof site's gap G4 holds two things that look alike and are not: the contact column and localised strings (this note covers them as data) and the floating header (it needs the nodes, and stays out).

Shipping first costs nothing later: the fields are the data, and the nodes of a later move read them as a binding (L16 says the menu becomes nodes over a binding); an upgrade step maps the fields to nodes then, and the owner re-enters nothing. What the nodes would add is the owner's freedom to compose; what this adds is two layouts that every trade site wants on the first day.

**Kernel or not:** kernel. The chrome group is the kernel's, translation accepts only `site` and `chrome` as settings targets, and the language layer localises these fields. A separate group outside the kernel (as the phone note's `phone` group is) would leave the new text untranslatable and the footer split across two forms. About +190 kernel lines across two pull requests, with the `core-change` label.

## The data an owner writes

All new fields are optional, stored only when set, and the group keeps refusing unknown fields.

**The menu** (`menu`, up to 12 items, as today). `MenuItem` gains `children`:

| Field | Allowed | Limit |
|---|---|---|
| `label`, `href` | as today | label 1 to 40 characters |
| `children` (new) | a list of `{label, href}` of the same two fields and nothing else | at most 8 per item; at most 40 links in the whole menu; depth exactly two (a sub-item cannot hold items) |

A parent keeps its own link: it is a page too. An item with an empty `children` or none behaves as today. The automatic menu has no second level (pages have no parent).

**The footer** (all fields of the `chrome` group, beside the existing `footer_*` fields). They are drawn only by the layout `groups`; set under another layout they are stored and not drawn, and the form says so under the layout's select.

| Field | Allowed | Limit |
|---|---|---|
| `footer_variant` | `simple`, `columns`, and now `groups` (label «گروهی») | |
| `footer_address` | text, translatable | at most 300 characters |
| `footer_phone` | digits, `+`, `-`, space (the pattern the `contact` block uses) | 4 to 20 characters |
| `footer_hours` | a list of `{days, hours}` (the shape of the `hours` block's rows) | at most 7 rows; days 1 to 60, hours 1 to 80 characters, both translatable |
| `footer_groups` | a list of `{title, links}`; `links` is a list of `{label, href}` | at most 3 groups; title 1 to 30 characters; at most 6 links each |
| `footer_social` | a list of `{network, href}`; `network` one of `instagram`, `telegram`, `whatsapp`, `bale`, `eitaa`, `rubika`, `aparat`, `linkedin`; `href` an `https://` address on that network's own host | at most 6, each network once |
| the seal | the existing `footer_enamad_id` and `footer_enamad_code` | as today, both or neither |
| `footer_note`, `footer_links`, `footer_credit_hidden` | as today | as today |

The titles of the address, hours, social and pages groups are fixed wording in the page's language (fa, ar, en: «نشانی»؛ «ساعت کاری»؛ «شبکه‌های اجتماعی»؛ «صفحه‌ها»), the same words on every site, so the owner writes titles only for link groups. A social link is drawn as the network's name in text, never a logo or an icon: no foreign brand asset, nothing loaded, only a link.

**What a pack or an owner writes** (the `chrome` settings, through the form or `settings.update`):

```json
{ "header_variant": "bar",
  "menu": [
    { "label": "خدمات", "href": "/services", "children": [
      { "label": "ایمپلنت", "href": "/services/implant" },
      { "label": "ارتودنسی", "href": "/services/orthodontics" } ] },
    { "label": "درباره", "href": "/about" } ],
  "footer_variant": "groups",
  "footer_note": "…",
  "footer_address": "شیراز، …",
  "footer_phone": "071 3200 0000",
  "footer_hours": [ { "days": "شنبه تا چهارشنبه", "hours": "۹ تا ۱۳ و ۱۶ تا ۲۰" } ],
  "footer_groups": [ { "title": "بیماران", "links": [ { "label": "نوبت‌دهی", "href": "/nobat" } ] } ],
  "footer_social": [ { "network": "instagram", "href": "https://instagram.com/…" } ],
  "footer_enamad_id": "…", "footer_enamad_code": "…" }
```

## The markup

### The menu's second level

Today the menu is bare anchors inside the `nav`. A top-level item with no children is exactly that, byte for byte. An item with children is:

```
<div class="menu-item has-sub">
  <a href="/services">خدمات</a>
  <details class="menu-sub">
    <summary><svg chevron-down aria-hidden><span class="vh">خدمات: زیرمنو</span></summary>
    <ul><li><a href="/services/implant">ایمپلنت</a></li> …</ul>
  </details>
</div>
```

- **One structure on every screen.** CSS decides the layout; nothing is rewritten for phones.
- **From the tablet screen up** (the theme's own `tablet` step, which a site may move between 30 and 56 rem): the `details` is a dropdown. Its panel is placed by `position: absolute` under the item, at least 12 rem wide, at most 20, aligned to the item's inline start for the first half of the top-level items and to its inline end for the second half (the template knows the index, so no script is needed), so no panel leaves the screen in either direction.
- **Below the tablet screen:** the panel is in the flow, full width, each row at least `var(--size-touch)` tall, indented. Inside the folded phone menu of #887 (the shape note of a folded phone menu) the second level is therefore a `details` inside a `details`: the folded menu opens, each parent's chevron opens its own list, and a parent with no children is a plain row. Where a site does not fold, the same in-flow panel takes the whole row of the wrapping bar (`flex-basis: 100%`). Nothing is positioned absolutely below the tablet screen, so nothing can overflow or cover the next element.
- **Why a disclosure and not hover.** A dropdown that opens on hover or focus-within cannot be used on a tablet in landscape, which is above the tablet screen. A `summary` opens with a tap, with Enter and with Space, exposes its state to assistive technology, and moves no focus.
- **The parent's link and its chevron are two controls**, so the page link keeps working. Tab order is the parent, the chevron, then (open) the sub-links, then the next item. A closed panel's links are not focusable.
- **What it does not do:** close on Escape or on a click elsewhere (a disclosure does not, without script); mark the parent when the current page is one of its children. The existing page script (`[data-site-chrome]`) marks `aria-current` on any `.site-nav a`, so the child is marked inside a closed panel. Decision M3 gives the other option.
- **Both header variants** draw it. The footer repeats the top level of the menu only, never the children.
- **The storefront theme package** keeps its own markup until it adopts this.

### The footer in the layout `groups`

```
<footer class="site-footer site-footer-groups">
  <div class="fg-brand"> brand, note </div>
  <div class="fg-contact"> <h2>نشانی</h2><address>…</address><p><a href="tel:…">…</a></p>
                           <h2>ساعت کاری</h2><dl class="hours-compact">…</dl> </div>
  <nav class="fg-links" aria-labelledby="…"> <h2>صفحه‌ها</h2> the menu's top level, the owner's links, privacy, sign-in </nav>
  <nav class="fg-links" aria-labelledby="…"> <h2>(owner's title)</h2> … </nav>   (up to three)
  <nav class="fg-social" aria-labelledby="…"> <h2>شبکه‌های اجتماعی</h2> <ul>…</ul> </nav>
  <div class="fg-seal"> eNamad seal </div>   <p class="footer-credit">…</p>
</footer>
```

- A kind with nothing to show is not drawn, with its title. A `groups` footer with nothing but the brand is the `columns` footer's content.
- The first link group always holds today's links (the menu's top level, then the owner's `footer_links`, then privacy and sign-in), so no link of today is lost by changing layout.
- Each group is a named landmark or a plain region by its title; titles are `h2`. Every link keeps the touch height rule `.site-footer a` already has.
- **Tablet screen up:** a grid, `repeat(auto-fit, minmax(12rem, 1fr))`, the brand first. **Below it:** one column, the groups stacked in the order above; a group's links wrap in rows (as the footer's links do today) rather than standing one under another, so a footer of five groups stays about as tall as a screen and a half on a phone, not four.
- The hours use the `hours-compact` look the `hours` block already has. The eNamad seal keeps its own markup, unchanged, at its fixed height.

## Guarantees, each with the test that holds it

New Rust tests go in `crates/core/tests/chrome_groups.rs` and `crates/server/tests/chrome_groups.rs` (new); the browser proof in `web/dashboard/e2e-site/chrome-groups.spec.ts` (new), modelled on `e2e-site/full-width.spec.ts`.

| # | Guarantee | Held by |
|---|---|---|
| 1 | **A site that sets none of it renders today's bytes**, header and footer, both variants of each | `chrome_groups.rs: a_site_without_the_new_fields_renders_todays_bytes`; the goldens listed below, unrefreshed |
| 2 | **Limits are refused at save, with the field named:** a thirteenth menu item (as today), a ninth child, a forty-first link, a third level (an unknown field), a fourth group, a seventh link in a group, a duplicate network, a link off its network's host, a half address, a raw address in a title | `crates/core/tests/chrome_groups.rs: the_limits_are_refused_with_their_field`, `a_third_level_is_not_representable` |
| 3 | **Unknown fields are still refused** (`deny_unknown_fields` on `MenuItem`, the child and the group) | `crates/core/src/site/chrome.rs` unit tests, grown |
| 4 | **The phone contract: nothing overflows a 360 px page** with 12 parents of 8 children each, labels of 40 characters, and a footer holding every group at its limit, with and without the folded menu | `chrome-groups.spec.ts: nothing scrolls sideways at 360 px` on the three brand sites and the two that hold every scale at its extreme (`scales`, `scales-compact` of `e2e-site/brands.json`) |
| 5 | **No dropdown panel leaves the screen** at the smallest and the largest tablet screen (30 and 56 rem) and at 1280 px, in both directions of writing, for the first, middle and last parent | `chrome-groups.spec.ts: a dropdown stays on screen` |
| 6 | **The keyboard.** Tab order is parent, chevron, sub-links, next item; Enter and Space open and close; closed links are not focusable; focus is never moved by the page | `chrome-groups.spec.ts: the second level is reachable by keyboard` |
| 7 | **Names.** The `nav` keeps its landmark and its name; each chevron has an accessible name that includes its parent's label; each footer group is named by its visible title | `chrome-groups.spec.ts`, axe clean in light and dark on three brands |
| 8 | **Right to left and left to right.** Panels align to the inline start or end; the footer grid mirrors; the emitted CSS holds no physical word | `crates/server/tests/node_style.rs` and `layout_render.rs` logical-properties tests, their lists grown; `chrome-groups.spec.ts: persian_and_english` |
| 9 | **Inside the folded menu.** With the `phone` group's `fold_menu` on, the folded panel holds the second level as nested disclosures in the flow; the wide layout of a folded site is the same as an unfolded one | `chrome-groups.spec.ts: the second level inside the fold` (runs once #887's feature is built) |
| 10 | **No script.** The page's decorative script is the bytes it is today (739 of 2,048 on a new site's home page) | `crates/server/tests/public.rs: public_chrome_icon_switch_and_script_budget` |
| 11 | **Nothing from another host is loaded.** A social link is a link; no logo, no embed, no font | `chrome_groups.rs: social_links_load_nothing` |
| 12 | **Translation and language.** Every new text field is a translatable field of the `chrome` target; every new address is localised by prefix in a second language | `crates/core/tests/translation.rs` grown; `crates/server/tests/language.rs: chrome_groups_are_localised` |
| 13 | **Reduced motion.** The features add no motion | `crates/server/tests/common/motion.rs: motion_breaches` |
| 14 | **The footer repeats only the menu's top level** | `chrome_groups.rs: the_footer_does_not_repeat_the_children` |
| 15 | **Fields set under another layout are kept and not drawn**, and changing the layout back and forth loses nothing | `chrome_groups.rs: fields_survive_a_layout_change` |

## What the assistant can edit

Nothing of the chrome today: it is not offered `chrome` settings, and this note does not widen that (decision M5, the founder's). A person edits all of it in the generated settings form, which draws a repeating group for `menu` and for `footer_groups`, each holding a repeating list; whether the form draws a list inside a list is proven by a component test in the first pull request, and if it does not, that pull request carries the small widget change and says so. If the founder widens it later, `settings.update` of `chrome` takes the same schema, so the assistant gets the same fields, no new vocabulary.

## What stays out

A third level; a mega-menu with pictures or text; a menu item that is a label with no page; the parent opening on hover; closing on Escape or outside click (needs script, decision M3); a header that floats over the hero (needs the nodes); a footer that holds any block; a different footer per page; a logo or icon for a social network; an embedded feed or map; a newsletter form in the footer; owner titles for the address, hours and social groups; per-language field values other than the translation layer; the automatic menu gaining children.

## Back-out

An older binary does not know the new fields, cannot read a `chrome` value that holds them, and draws the default header and footer. So the back-out is done first, never after: in the settings form set the layout back and clear `footer_*` groups, social, address, phone, hours and every child (or `settings.update` of `chrome` with the group stored without them), then deploy the older binary, then revert. No migration; no stored shape changes: the new fields are stored only when set.

## Size and cut

| Pull request | Branch | Carries | Kernel | Label |
|---|---|---|---|---|
| 1 | `feat/ui-menu-second-level` | `children` on `MenuItem`, its check, translation and localisation, the header template's nested markup and rules, the form proof | about +60 | yes |
| 2 | `feat/ui-footer-groups` | the layout `groups` and its fields, translation, localisation, `footer.html`, the rules, the fixed wording (fa, ar, en) | about +130 | yes |

About +190 together; earlier stages measured 1.2 to 2 times their estimates. Each adds its claim file under `crates/core/line-budget/`. Pull request 1 can start now. It does not wait for #887 (the folded phone menu note), because its panel is in the flow below the tablet screen with or without the fold; guarantee 9 is added to whichever lands second. The theme edits in `themes/default/blocks/header.html` and `base.html` meet those of #887 and of `header_stay`: whichever lands second says so in its pull request, keeps its edits apart (a `has-sub` branch, a `data-fold` branch, a `data-stay` rule) and does not catch up with `dev`.

## What must not move, and what moves

**Pass unrefreshed at every commit:** `crates/core/tests/fixtures/derived_css.txt` (648 combinations); `crates/core/src/theme/v1_snapshot.txt`; under `crates/server/tests/fixtures/golden/`: `home.html`, `page.html`, `not_found.html`, `every_block.html` (these hold the default header and footer), `packs.txt`, `pack_fields.txt`, `packs_v2.txt`, `proof.txt`, `looks.txt`, `type_pairs.txt`, `choices.txt`, `block_errors.txt`; every screenshot under `web/dashboard/e2e-site/__screenshots__/`.

**Named moves, each its own commit with its diff read:** `crates/core/tests/fixtures/schemas.json` (settings half: `chrome` gains the fields, `MenuItem` gains `children`, two new definitions); `web/dashboard/e2e/fixtures/settings.json` (`crates/core/tests/settings_form.rs: dashboard_fixture_is_current`); `crates/server/tests/fixtures/golden/catalogue.json` and `layout_catalogue.json` only if the `header` and `footer` entries' variants or schemas are part of them (the builder reads the diff and says which); `crates/core/tests/translation.rs` expectations for the new fields.

## Decisions (defaults)

| # | Decision | Default | Other options | Why |
|---|---|---|---|---|
| M1 | Technique of the second level | **(a)** A `details` per parent, one structure for every screen | (b) hover and focus-within dropdown; (c) a `popover` | (b) fails on a tablet in landscape; (c) puts the panel in the top layer where it can cover the next focusable element |
| M2 | Depth and size | **(a)** Depth two; 12 parents, 8 children each, 40 links in all | (b) Fewer: 6 children | The limits are checked at save, so a longer menu is a decision, not an accident |
| M3 | Escape, outside click, and opening the current section | **(a)** None; no script | (b) About 150 bytes inside the existing `[data-site-chrome]` script: 739 of 2,048 becomes about 890 | Keeps the page's script exactly as it is |
| M4 | The parent | **(a)** Always a link to a page, with its own chevron | (b) A label only | A label that goes nowhere is a dead tap on a phone |
| M5 | Whether the assistant may edit the chrome | **(a)** No, as today | (b) Yes, with its own sentence in its instructions | Widening it is its own decision |
| F1 | Where the footer's fields live | **(a)** Flat fields of the kernel `chrome` group | (b) A group outside the kernel | (b) cannot be translated and splits the form |
| F2 | A new layout or new fields for the old ones | **(a)** A third layout, `groups` | (b) Draw the fields under `columns` | (a) leaves every stored site as it is |
| F3 | Social networks | **(a)** Eight named networks, each once, text only | (b) A free link list with icons | A free list could carry any host; icons are foreign brand assets |
| F4 | Titles | **(a)** Fixed wording for address, hours, social, pages; owner titles for link groups | (b) Owner titles for all | Fixed words are translated once, for everyone |
| F5 | Seal | **(a)** The existing eNamad pair only | (b) A second seal (Samandehi) | A second seal needs its own official markup; add when a site has one |
| F6 | Phone footer | **(a)** One column, each group's links wrapping in rows | (b) Each group a disclosure | (b) hides the address and hours a visitor came for |

## The founder's decisions

1. The `core-change` label on pull requests 1 and 2.
2. M5: whether the assistant may edit the chrome, now or later.
3. M3: whether a tiny script for Escape and outside click is worth 150 bytes of the 2 KiB.
4. The fixed Persian wording of the group titles and the chevron's name («زیرمنو»), defaults for his eye.
5. Whether any shipped pack or the proof site adopts the fields: the default is no. (The dental and law-office packs are the first customers of both features.)

## What could not be determined without a browser

- Whether the generated form draws a list inside a list as it should, and how long a menu of 12 parents with 8 children is to edit; the first pull request proves it with a component test, and if it fails the form gets a small widget change.
- How a `details` inside a `details` reads with a screen reader on a phone; checked once by a person, and the pull request says whether that was done.
- Where a dropdown aligned to the inline end falls in a header that also holds a language link and the header button.

## Checked while writing

Read on `dev` at `b0a0c356`: every file, type, function and test this note names as existing. The tests named `chrome_groups.rs` and `chrome-groups.spec.ts`, the fields `children`, `footer_address`, `footer_phone`, `footer_hours`, `footer_groups`, `footer_social`, the layout `groups`, the classes `has-sub`, `menu-sub` and `fg-*`, and the line estimates, do not exist yet.
