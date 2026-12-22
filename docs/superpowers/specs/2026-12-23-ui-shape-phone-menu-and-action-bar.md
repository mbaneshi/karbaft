# Shape of the phone header and the phone action bar: a folded menu, and a bottom bar with "call" and "book"

Date: 2026-12-23. Part of #670 (the UI primitives program). A builder holds its pull requests against this note; a reviewer checks them against it. Code read on `dev` at `b0a0c356` (nothing compiled, nothing run). Every path is relative to the repository root.

Rules for whoever builds this: the section of that name in `docs/superpowers/plans/2026-12-22-ui-expressiveness-steps-badge-connector.md` applies to every pull request below, whole (kernel label, never merge, public repository, snapshots first, the pre-push list, the browser lock, the release image, tests, machine, words, standing guarantees). Where this note says "the rules", it means that section. The form of this note follows `docs/superpowers/specs/2026-12-22-ui-shape-frame.md`.

## Why

A prospect's first look at a client's site is on a phone. On a dental home page rebuilt as data two gaps showed (the first trade the founder wants excellent, different pages for): at 360 px the header takes two rows as soon as a site has a name, two links, a button and the light/dark switch; and there is no bar with "call" and "book" that stays at the bottom of the phone screen.

## What it is

Two features, both **off until the owner switches them on**, both in one new settings group, `phone`, edited in the dashboard through the generated settings form:

1. **A folded menu** (`fold_menu`). Below the tablet screen the header is one row: the site name, the light/dark switch and a button named «منو» (Menu). The links, the header button and the language links sit behind that button, in a panel that opens under the bar. From the tablet screen up the header is what it is today.
2. **An action bar** (`action_bar`). Below the tablet screen a bar with two big buttons, call and book, stays at the bottom of the screen.

## Where it lives

| Part | Where |
|---|---|
| The settings group `phone` (struct, schema, check) | `crates/server/src/phone_ui.rs` (new). It is registered in `crates/server/src/app.rs` next to `registry.register::<...>()` for the other groups, as `crate::fleet::ControlRoomSettings` is. |
| Reading it, handing it to the templates | `crates/server/src/public.rs`: `base_ctx_in` reads the group beside `chrome(state)`, localises the book address as `header_cta_href` is localised in `crates/server/src/language.rs`, and hands the header template a `fold` fact (as an extra context value, next to `menu`) and the base template `site.bar`. An unreadable row gives the defaults (both off), logged, exactly as `chrome(state)` does. |
| The folded markup | `themes/default/blocks/header.html`: a `{% if fold %}` branch in each of its two variants. With `fold` absent the template renders the bytes it renders today. |
| The bar's markup | `themes/default/action_bar.html` (new), included from `themes/default/base.html` after the footer, only `{% if site.bar %}`. |
| The rules | `themes/default/base.html`: two `{% if %}` blocks that emit a `<style>` only for a site that switched the feature on. A site with both off gets no rule and no markup. |
| Fixed wording (fa, ar, en) | `crates/server/src/wording.rs`: `menu_toggle`, `bar_call`, `bar_book`, `bar_label`. |
| Browser proof | `web/dashboard/e2e-site/phone.spec.ts` (new). |

**No kernel line.** `crates/core/src` is not touched, so no claim file under `crates/core/line-budget/` and no `core-change` label. The header block's props (`HeaderProps` in `crates/core/src/site/blocks.rs`), the `chrome` group, `catalogue.json` and `schemas.json` do not change. If a builder finds a kernel line is needed, they stop and report.

**The storefront theme** (`themes/storefront`) has its own `blocks/header.html` and is not changed. It inherits `base.html` and so can show the action bar, which uses only tokens. Its own header keeps its own markup.

## The settings

One group, `phone`, label «نمایش روی گوشی». All fields optional; an empty object is the default. Unknown fields are refused.

| Key | Values | Default | Meaning |
|---|---|---|---|
| `fold_menu` | true or false | false | Fold the header menu below the tablet screen |
| `action_bar` | true or false | false | Show the bar below the tablet screen |
| `bar_phone` | digits, `+`, `-`, space, 4 to 20 characters (the pattern the contact block uses for its phone) | none | The number the call button dials; written as `tel:` with spaces and hyphens removed |
| `bar_book_href` | a site address starting with `/`, or `https://` | none | Where the book button goes |
| `bar_call_label` | text, 1 to 16 characters | none (the language's wording: «تماس») | The call button's words |
| `bar_book_label` | text, 1 to 16 characters | none (the language's wording: «نوبت بگیرید») | The book button's words |

**What a site writes.** Its own phone and its own booking page address. The site has no phone in its settings today (`SiteSettings` holds the name, tagline, logo and icon only; a phone lives in a page's `contact` block), so the group holds the number it needs. **Where the targets come from:** the call target is `bar_phone`; the book target is `bar_book_href`, which the owner points at the page that holds the booking block (for the dental pack, `/nobat`). The server does not scan pages to find it: that would read every page's document on every visit.

**Checks** (`SettingsGroup::check`, errors at the field, as `ChromeSettings` does for a half button): `action_bar` on with neither `bar_phone` nor `bar_book_href` is refused (`required` on both fields). A label without its target is accepted and ignored.

**What stays out.** Colours, sizes or positions of either feature (the bar and the toggle use the theme's own steps); a third button; a number shown as text; a bar on tablets or desktops; a bar that hides when the visitor scrolls (it needs script); a close-on-outside-click or Escape for the menu (see P2); a per-page bar; the assistant setting the group (it is not offered `chrome` or theme settings today and is not offered this one; widening that is its own decision); labels per language (see P12).

## Feature 1: the folded menu

### Technique: a native disclosure, `<details>` with `<summary>`

No script. Reasons, against the other ways:

- **Enter and Space both toggle** a `summary` in every engine. A checkbox toggles with Space only.
- **The browser exposes the state.** A `summary` is a button with a collapsed or expanded state in the accessibility tree; a checkbox says "checked", and CSS cannot set `aria-expanded`.
- **No focus management at all.** Nothing is moved, nothing is trapped: Tab goes brand, light/dark switch, the button, the panel's links when open, then the page.
- **The `:target` technique** moves the page and the history on every open; rejected.
- **The `popover` attribute** would give Escape and click-outside for free, but its panel lives in the top layer and has to be placed with fixed offsets or anchor positioning; an open panel could then cover the first focusable thing of the page after the visitor tabs past it. The disclosure's panel is in the flow and covers nothing. (P1 keeps popover as the other option.)

### Markup (only when `fold` is on and there is something to fold)

```
<nav class="site-nav" data-fold aria-label="اصلی">
  <a class="brand">…<span class="brand-name">نام</span></a>
  <button class="mode-switch" …>…</button>
  <details class="site-fold">
    <summary class="fold-toggle"><svg menu icon aria-hidden><span>منو</span></summary>
    <div class="site-menu"> links, header button, language links </div>
  </details>
</nav>
```

- The nav keeps its landmark and its name. The toggle's accessible name is its visible text («منو»), so voice control and the name agree.
- The light/dark switch comes before the details in the document so that the visual order and the Tab order match: brand, switch, toggle.
- **Nothing to fold, no fold:** a site whose menu, header button and language links are all empty renders the plain bar, with no `details`.
- Both header variants fold (`bar` and `centered`). The centered variant already has a `.site-menu` wrapper; its switch moves out of it only in the folded markup, and from the tablet screen up an `order` rule puts it back where it is today.
- The existing page script that marks the current page (`[data-site-chrome]` in `base.html`) finds `.site-nav a:not(.brand)`; the folded links are still inside `.site-nav`, so `aria-current` works with no change to it.

### Layout below the tablet screen (a sketch; the builder verifies it in a browser)

The bar is one row. The toggle is placed at the inline end of that row (`position: absolute`, `inset-block-start: 0`, `inset-inline-end`), and the `details` is a full-width flex item of the wrapping bar, so a closed disclosure is zero tall and an open one puts its panel as the second row, in the flow. Nothing overlays the page, so the panel cannot hide the focus ring of the next element. The brand name shortens with an ellipsis (it never wraps, never pushes the toggle off the row). The panel is a column of rows at least `var(--size-touch)` tall; the header button is a full-width `.btn`; language links are a row. All spacing is the theme's steps; all properties are logical (`inset-inline-end`, `margin-inline-start`, `padding-inline`).

The rules sit in one `@media not all and (min-width: {{ theme.screen.tablet }})` block, the exact complement of the tablet query already used in `base.html`, so there is no width where both or neither apply. The tablet screen is a theme step a site may move (30 to 56 rem); the fold follows it.

### From the tablet screen up

The `details` is a flex item holding the panel as a row, the toggle is not drawn, and the links show though the disclosure is closed. Closed `<details>` hides its content in the engine; the override is the `::details-content` pseudo-element, guarded by `@supports selector(::details-content)`. **An engine without it keeps showing the toggle at every width**, and the menu works as a dropdown there: it degrades to a working menu, not a broken one. The wide layout of a folded site is the same as without the fold (the proof compares the boxes of the links, see tests).

### Keyboard and screen reader (the guarantees)

- Tab order: brand, light/dark switch, «منو», then (open) each link, the header button, the language links, then the page's first focusable. Closed: the links are not focusable. This is the engine's behaviour for a closed disclosure.
- Enter and Space on «منو» open and close it. **Escape does not close it** (a disclosure does not close on Escape without script; the pattern for a disclosure does not require it). Leaving the panel by Tab leaves it open; it is in the flow, so it hides nothing. A tap on an in-page link (`#…`) leaves it open; the phone header does not stay in view, so an open panel scrolls away with the page. (P2 is the other option.)
- Focus is never moved by the page and never trapped. No `aria-*` is written by hand: the state comes from the engine. The nav landmark, the visible name and the state are checked in the browser suite, and read once by a person with a screen reader on a phone (the builder says in the pull request whether that was done).
- Right to left and left to right: logical properties only; the toggle sits at the inline end in both. The language links (`site.alternates`) make a second-language page `dir="ltr"` for English; the proof opens a page in each direction.
- Reduced motion: the feature adds no motion (no transition, no animation), so there is nothing to gate; the proof asserts `document.getAnimations()` is empty with the panel opening.
- Script: none. The decorative-script measure (`public.rs: public_chrome_icon_switch_and_script_budget`; today 739 of 2,048 bytes on the home page of a new site) does not move.

### How it fits the header that stays in view (`header_stay`)

Package 5 plans a `header_stay` key (the header stays in view from the tablet screen up; a flat field of the `chrome` group, drawn as `data-stay` on the same `.site-nav`). It is not in the repository yet. The two do not meet:

- `header_stay` is a `(min-width: tablet)` rule; the fold is a `not all and (min-width: tablet)` rule. Neither can apply where the other does.
- `data-fold` and `data-stay` are two attributes on the same bar, independent. Neither template branch reads the other's key.
- The two keys live in different groups on purpose: `header_stay` in `chrome` (kernel), `fold_menu` in `phone` (no kernel). The dashboard shows them in two forms; the founder may prefer one form (P4 gives the other option, which costs about 15 kernel lines and the label).
- The two pull requests both edit `themes/default/blocks/header.html` and `base.html`. Whichever lands second says so in its pull request and keeps its edits apart (a `data-fold` branch and a `data-stay` rule); it does not catch up with `dev`.
- Once the fold exists, the header is one row on a phone, which is what `header_stay` on phones would need. That would be a later decision, and it would need a maximum height and a scroll for an open panel; it is not part of this note.

## Feature 2: the action bar

### What a visitor sees

Below the tablet screen, a bar after the footer, in the flow, kept at the bottom of the screen by `position: sticky; inset-block-end: 0`: two buttons side by side, each an icon and a label, each at least `var(--size-touch)` tall, filled as `.btn` (the accent pair the theme derives and checks for contrast). Call: the phone icon and «تماس», a `tel:` link. Book: the calendar icon and «نوبت بگیرید», a link to `bar_book_href`. The bar's own ground is `--color-surface-raised` with a top border of `--color-border-default`. Both icons are in the shared set already (`phone`, `calendar`). From the tablet screen up: `display: none`; the header's own button does that job there.

### The guarantees, and how each is held

- **It never covers the end of the page.** The bar sits after the footer in the document and is sticky, not fixed: it keeps its place in the flow, so at the end of the page the footer ends above it and every footer link is reachable. The page is not given a padding hack.
- **It never covers a field the visitor is using.** While any `input`, `textarea` or `select` has focus, the bar is `visibility: hidden` (`body:has(input:focus, textarea:focus, select:focus)`); `visibility` keeps the space, so nothing jumps, and takes the bar out of the Tab order and the reading order while typing. And `html` gets `scroll-padding-block-end` as large as the bar (a conservative two touch sizes plus the safe-area inset), so a field or link the browser scrolls into view lands above the bar. An engine without `:has` keeps the bar visible while typing; the scroll padding still holds.
- **Safe-area inset.** The bar's block padding at its end is `env(safe-area-inset-bottom, 0px)`, and the scroll padding includes it. The page does not set `viewport-fit=cover` (P11), so a browser that already keeps the page out of the home-indicator area gives 0 and the rule is inert; the rule is there for the day a page or a browser exposes the inset. The `env()` names are physical by the specification and have no logical form; they are in the theme file, not in the page's generated CSS that the logical-property tests scan.
- **A missing target.** Only the buttons that have a target are drawn. One button: it takes the full width. None: refused at save (the check above); and if a stored row reaches the page with `action_bar` on and no target (a pack, an import), the bar is not drawn and no space is reserved.
- **On a page with its own booking form** (a page that holds a `booking` block), the book button is hidden and the call button takes the full width: a link to the page you are on, above the form you are filling, only competes with it. The rule is CSS, `body:has(.booking) .bar-book { display: none }`, so the server stays page-agnostic (the same `site` context is used for the 404 page). On a page with the contact form (`form.lead`) both buttons stay. An engine without `:has` shows both; nothing breaks.
- **The names.** The bar is a `nav` landmark named «دسترسی سریع» («Quick actions», in the language's wording). Each button's accessible name is its visible label: no `aria-label` that differs from the text.
- **No script, no network.** The bar is two links and a style block. Nothing is loaded from another host. The decorative-script budget does not move.
- **Contrast.** The buttons use the `.btn` pair, which the theme derivation checks per brand and mode; the browser suite runs axe over the bar in the three brands and light and dark.
- **Motion.** The bar adds none beyond `.btn:hover`, which the reduced-motion block already stills.
- **Right to left and left to right.** The two buttons are a flex row: the first in the document is at the inline start. The order in the document is call, then book.
- **Longest labels.** The labels are at most 16 characters so that, at 360 px, each button holds its label on one or two lines inside the bar without overflow. The proof sets both labels to 16 characters.

### Language

`bar_book_href` is localised for a second language as `header_cta_href` is. The labels the owner writes show on every language's pages (P12); an owner of a site in several languages leaves them empty and gets the language's own wording.

## What an existing site's page does

**Nothing moves unless the owner switches a feature on.** With both off, `base.html` and `header.html` emit the same bytes as today for every page: no markup, no rule, no extra head tag, no wording. The proof is the existing goldens, passing **unrefreshed** at every commit:

- `crates/server/tests/fixtures/golden/`: `home.html`, `page.html`, `not_found.html`, `every_block.html` (the full markup, header included), and the hash files `packs.txt`, `packs_v2.txt`, `proof.txt`, `looks.txt`, `type_pairs.txt`, `choices.txt`, `bound_blocks.txt` (each hashes pages that include the header).
- `crates/server/tests/blocks_catalogue.rs` (the header's exact markup), `crates/server/tests/auto_menu.rs`, `crates/server/tests/module_pages.rs`.
- Every screenshot under `web/dashboard/e2e-site/__screenshots__/` (107 files; 36 are at 360 px).
- `crates/server/tests/fixtures/golden/catalogue.json`, `crates/core/tests/fixtures/schemas.json`, `web/dashboard/e2e/fixtures/preview.json`.

A diff in any of them is a bug to fix. Nothing in this note names a refresh. The only new checked-in files are the new tests and the new baselines of `phone.spec.ts`.

**Making the fold the default later (not in these pull requests).** If the founder, after seeing a site, wants every site folded, that is a separate pull request. State it plainly: it changes the header of every site at 360 px. Per page it adds the `details` markup (about 300 bytes with the menu icon) and, because the rule would then be unconditional, about 1 KB of rule to the inline style of every public page. It would refresh `home.html`, `page.html`, `not_found.html`, `every_block.html`, every hash file listed above, and the 360 px baselines that show a header with a link (up to 36 of the 107), each as its own commit with the diff read. The first release is opt-out by construction: it ships off, so no site moves; the flip is the opt-out decision (P3).

## The editor and the assistant

- **The owner** switches both features on in the dashboard's generated form for the `phone` group («نمایش روی گوشی»): two switches, a phone number, a booking address (the generated form already has the link widget, `x-widget: link`) and two label fields. Field errors are the settings form's: `required`, `pattern`, `maxLength`.
- **The assistant** is not offered the group (see "What stays out").
- **Packs.** A pack may not seed the group in these pull requests (the pack format holds `chrome`, `theme`, `site` and `brain`; adding a group to it is its own change). The dental pack's owner switches the bar on by hand, with `/nobat`.
- **The dashboard's settings fixture** (`web/dashboard/e2e/fixtures/settings.json`, checked by `crates/core/tests/settings_form.rs: dashboard_fixture_is_current`) holds the kernel's groups; the builder checks whether a server-registered group appears in it, as `control_room` would, and follows what that precedent does.

## Back-out

- **Per site:** untick the switch. Both features then render exactly today's bytes.
- **Per release:** revert the pull request. The `phone` row stays in the settings table as an unknown group, which a binary without the group ignores. A binary that has the first pull request but reads a row written by the second (it holds keys it does not know) cannot read it, logs it and renders both features off; nothing else is affected, because no other group is touched. This is the reason the group is separate from `chrome`, whose `deny_unknown_fields` would make an older binary draw the whole header and footer with their defaults.
- No migration, no stored page changes, no back-out command.

## The cut into pull requests

| | Branch | Contents | Kernel | Size |
|---|---|---|---|---|
| 1 | `feat/ui-phone-menu-fold` | The `phone` group with `fold_menu` only; registration; reading it in `public.rs`; the header branch; the fold rules; the wording `menu_toggle`; server tests; `phone.spec.ts` (fold half) and its baselines | No | About 330 lines of Rust, template and CSS, plus tests and baselines. One day |
| 2 | `feat/ui-phone-action-bar` | The five bar fields added to the group and their check; `action_bar.html`; the bar rules; the wording; the localised book address; server tests; the bar half of `phone.spec.ts` and its baselines | No | About 300 lines plus tests and baselines. One day |

Order: 1, then 2 (2 adds fields to the group 1 creates). Each says `Part of #670 (the UI primitives program)`, names its box (engine, `karb`), and asks for no label. Each runs the whole pre-push list of the rules, and the browser suites one at a time. The bar and the fold share nothing but the group, so the order may swap if the founder prefers to see the bar first.

## Tests the pull requests carry

Server (`crates/server/tests/phone_ui.rs`, new, set up like `crates/server/tests/motion.rs`):

| Guarantee | Test |
|---|---|
| A site with no `phone` row, and one with both off, renders today's bytes | `a_site_with_both_features_off_renders_todays_bytes` (renders `/` and a page before and after and compares; the goldens above prove the rest) |
| The fold wraps the menu once, keeps each link once, keeps the nav's name | `fold_puts_each_link_once_inside_the_disclosure`, for both variants |
| Nothing to fold, no disclosure | `fold_is_left_out_when_the_menu_is_empty` |
| No script is added | `phone_features_add_no_script`: with both on, the count of `<script` and the decorative bytes equal those with both off (the measure of `public.rs: public_chrome_icon_switch_and_script_budget`) |
| Targets | `the_call_link_is_tel_with_spaces_removed`; `a_missing_target_drops_its_button`; `enabled_with_no_target_is_refused_at_save`; `a_stored_bar_with_no_target_is_not_drawn` |
| Language | `the_book_address_is_localised_in_a_second_language`; `labels_default_to_the_languages_wording` |
| Safe area, order | `the_bar_rule_reads_the_safe_area_inset`; `the_bar_follows_the_footer_in_the_document` |
| Unreadable row | `an_unreadable_phone_row_renders_both_features_off` |
| Logical properties | the new rules contain none of the physical substrings the generated-CSS tests refuse, except the `env()` names named above (a test over the two `<style>` blocks, written with `contains`, not a regular expression) |
| Generated form | `crates/core/tests/settings_form.rs`-style check that the group's schema produces a form with the six fields in the order given |

Browser (`web/dashboard/e2e-site/phone.spec.ts`, new; a site with both features on, a menu of two links, a header button, a second language; the three brands, light and dark, right to left, and a left-to-right page; as `layout.spec.ts` does, it makes its pages through the API in `beforeAll`):

| Guarantee | Test |
|---|---|
| **360 px: one header row, nothing overflows** | `the folded header is one row at 360`: the nav's height is within one row of the brand's; `document.documentElement.scrollWidth <= 360`; with the longest allowed brand name |
| Keyboard | `the toggle opens and closes with Enter and Space`; `tab order is brand, switch, toggle, links, then the page`; `focus is never trapped` (Tab from the last link reaches the main content) |
| Screen reader | an ARIA snapshot of the nav closed and open: a button named «منو», expanded only when open, the links present only when open |
| Right to left, left to right | the toggle is at the inline end in both; opening works in both |
| **Wide layout unchanged** | `at 1280 the folded bar lays its links where the plain bar does`: the boxes of the brand and links are equal to a site with the fold off, within one pixel; the toggle is not visible (in an engine that supports `::details-content`) |
| Reduced motion | `getAnimations()` is empty while opening |
| Contrast | axe clean on the closed and the open header and on the bar, three brands, light and dark |
| **Bar stays at the bottom at 360, absent at 1280** | the bar's bottom edge equals the viewport's bottom at three scroll positions; its display is none at 1280 |
| **The bar never covers the end of a form or the footer's links** | scrolled to the end of a page with the contact form: the last field's and every footer link's bounding box ends above the bar's top |
| **Focus in a field hides the bar; a focused link is not under it** | `visibility` is hidden while an input has focus; Tab to the last link of a long page leaves it above the bar |
| A booking page | the book button is hidden and the call button spans the bar |
| One button | with only one target the one button spans the bar |
| Longest labels | both labels at 16 characters: no overflow at 360 |
| No outside host | no request to another origin (as `layout.spec.ts` asserts) |

## Decisions (defaults)

| | Decision | Default | The other option |
|---|---|---|---|
| P1 | The folding technique | **(a)** `<details>` with `<summary>`: Enter and Space, state exposed, no focus handling, panel in the flow | (b) `popover`: gives Escape and click-outside, costs placement and a panel that can sit over the page; (c) a checkbox: Space only, no expanded state; (d) `:target`: moves the page |
| P2 | Escape and click-outside | **(a)** Not provided; no script | (b) About 120 bytes of script that closes the disclosure on Escape and returns focus to the toggle: 739 of 2,048 bytes becomes about 860; it would be written inside the existing `[data-site-chrome]` script |
| P3 | Default of the fold | **(a)** Off in the first release; a site is switched on by its owner | (b) On for every site: changes the header of every site at 360 px, refreshes the goldens named above |
| P4 | Where the keys live | **(a)** A new group `phone`: no kernel line, no label, an older binary ignores it | (b) Flat fields of `chrome` and props of the kernel `header` block, beside `header_stay`: one form, about 15 kernel lines, the `core-change` label, the older-binary back-out of `header_stay` |
| P5 | The header button at phone width | **(a)** Inside the panel, as a full-width button; the bar's book button is the visible call to action | (b) Stays in the first row: the row then holds name, button, switch and toggle, which does not fit at 360 with a long name |
| P6 | Where the bar shows | **(a)** Below the tablet screen only | (b) Also on tablets (a second key `bar_from`) |
| P7 | The book target | **(a)** An address the owner writes | (b) The server finds the first published page with a booking block: reads every page's document per visit |
| P8 | The call target | **(a)** The group's own number | (b) A site-wide phone setting that the contact block and the bar both read: a kernel field, a label, its own note |
| P9 | A missing target | **(a)** Draw only the button that has one; refuse to save with none | (b) Draw a disabled button |
| P10 | Book on a booking page | **(a)** Hidden by CSS (`:has`) | (b) The server tells the template per page |
| P11 | Safe area | **(a)** `env(safe-area-inset-bottom)` in the bar; no `viewport-fit=cover` | (b) Add `viewport-fit=cover` to the page's viewport tag on a site with the bar, and pad the page's sides with the left and right insets |
| P12 | Labels in several languages | **(a)** An owner's label shows in every language; empty gives the language's wording | (b) Make the labels translatable fields: needs the translation view to know a second group |
| P13 | When to fold | **(a)** Always below the tablet screen, if there is anything to fold | (b) Only when there are more than a set number of links: it cannot know the width of Persian names |
| P14 | The storefront theme's own header | **(a)** Untouched | (b) Moved onto the same markup in its own later pull request |

## The founder's decisions

None of these changes a site that has not been switched on.

1. Whether to switch both features on for the first dental site (the one that showed the gaps), so it can be looked at on a phone before anything else is decided. Nothing in the pull requests does it.
2. Whether the fold becomes the default for every site, later, once he has seen one (P3). That is the one decision that moves existing pages.
3. The Persian words: group «نمایش روی گوشی»; toggle «منو»; buttons «تماس» and «نوبت بگیرید»; bar name «دسترسی سریع». These are defaults for his eye.
4. Whether the group stays outside the kernel (P4a, default), or sits beside `header_stay` in `chrome` (P4b, needs his `core-change` label).

## Checked while writing

- Read on `dev` at `b0a0c356`: `themes/default/base.html` (the header rules, the two small scripts, the footer, the `.faq summary` marker rules this note copies), `themes/default/blocks/header.html` and `footer.html`, `themes/storefront/blocks/header.html`, `crates/core/src/site/chrome.rs`, `crates/core/src/site/blocks.rs` (`HeaderProps`, the chrome blocks), `crates/core/src/settings/site.rs`, `crates/server/src/public.rs` (`base_ctx_in`, `chrome`, `menu_items`, `render_chrome`, `render_slot`), `crates/server/src/render.rs` (the `menu`, `phone`, `calendar` icons exist), `crates/server/src/wording.rs`, `crates/server/src/app.rs` (group registration), `crates/server/src/fleet/settings.rs` (a group outside the kernel), `crates/server/tests/public.rs` (`public_chrome_icon_switch_and_script_budget`) and `motion.rs` (`scripts()`), `crates/server/tests/fixtures/golden/*`, `web/dashboard/e2e-site/` (specs, `brands.json`, how `layout.spec.ts` builds its pages through the API), `packs/dental/pack.json` (the booking page `/nobat`, the `booking_settings` row), `crates/modules/blocks/src/props.rs` (`ContactProps.phone`).
- The numbers: the decorative script of a new site's home page is 739 bytes (140 for `data-site-mode`, 599 for `data-site-chrome`), measured over `home.html`; the header in `home.html` is 605 bytes; the golden files that hold `site-nav` are the four named; 107 baselines, 36 at 360 px; the theme screen steps are 22, 40 and 48 rem.
- Not determined here, to be proven by the browser suite and a device: how each engine draws a closed disclosure's content under `::details-content`; the exact accessibility-tree output for the toggle; sticky placement of an end-of-body element in the page's flex column under all three brands; the bar over an on-screen keyboard on iOS and Android; the effect of the safe-area inset on a real device; whether the theme overlay finds `action_bar.html` from the storefront theme the way it finds `looks.html` (the builder checks this first); whether reading one more settings group per public page is cached (the builder reads `SettingsStore::get` and, if it is a database read, reads both groups together).
- Every test marked new, and the files marked new, do not exist yet.
