# Shape: the `facts` block (term and value, in rows or in cells)

Date: 2026-12-23. Part of #670 (the UI primitives program). A builder holds the pull request against this note; a reviewer checks it against the same note. Every path is relative to the repository root. "Rules for whoever builds this" in `docs/superpowers/plans/2026-12-22-ui-expressiveness-steps-badge-connector.md` apply, all twelve, unchanged.

## What it is

One page block for the small, repeated facts every business site states and today writes as loose paragraphs: where, when, how to reach us, licence number, years in business, areas served. A fact is a **term** and a **value**. The block draws them as aligned rows (term beside value) or as cells (term above value), with optional lines between. All five trade pages in the design exercise use it on their first or second screen (dental: where, when, how; surveyor: where, when; law office: three cells and a five-row case list; salon and shop: hours and address), and it is no kernel work.

## Where it lives

- `crates/modules/blocks/src/lib.rs`: one new entry `facts` in group `content`, with its props in `crates/modules/blocks/src/props.rs`, the template `themes/default/blocks/facts.html`, a fixture in `crates/modules/blocks/src/fixtures.json`, and the rules (once per page that holds one, in the page's own style, by the style module that already does this for the layout blocks).
- No kernel line, no `core-change` label, no new settings group, no script.
- It sits beside `hours` and `contact`, which stay as they are: `hours` knows weekdays and an open-now state; `contact` knows phone, address and a map; `facts` knows nothing about its content, it is the plain pair.

## Props

| Prop | Allowed | Default |
|---|---|---|
| `title` | text, at most 120 characters, translatable | none |
| `items` | 1 to 24 entries, each `{term, value}` | required |
| `term` | text, at most 60 characters, translatable | required |
| `value` | text, at most 300 characters, translatable; plain text, one paragraph (no markup) | required |
| `href` on an entry | optional: a `tel:`, `mailto:`, `sms:` or site-relative address (the same pattern the `button` block's link takes) | none: the value is plain text |
| `note` | text, at most 300 characters, translatable | none |

Variants (a variant is the way a block is drawn, as `box` has `card` and `banner`):

| Variant | Meaning |
|---|---|
| `rows` | each fact is one row: term at the start, value at the end of the same line while it fits; on a narrow screen the term is above the value |
| `cells` | facts stand in cells side by side (two to four per row by the width), term above value; one column on a phone |

Style keys: those every block takes today (room after, hidden under a screen size, `enter`, `hover`), and, from Part A, `size` (the value's step). No other key: lines between facts come from the look and from the `divide` step when it exists (the surface-of-a-piece note), never a prop of this block.

## What the page does

- **Markup.** A definition list: `dl` holding `div` groups of `dt` and `dd`, in the stored order, so a screen reader announces term and value as a pair. A value with `href` is one link inside its `dd`, at the touch height; a phone number is drawn left to right inside right-to-left text (`bdi`), digits as stored.
- **Right to left.** Every rule uses logical properties; `rows` puts the term at the inline start.
- **Phone.** At 360 px nothing overflows: a long term or value wraps; `rows` falls back to term over value under the tablet width; `cells` is one column.
- **Empty and missing.** A block with no items does not pass the check (at least one); an entry with an empty term or value is refused at save, not drawn.
- **No data of its own.** It reads nothing from the site: the owner writes the words. (A later step may let a value bind to a site setting such as the address; not in this block.)

## What a pack writes

```json
{ "id": "where-when", "type": "facts", "variant": "rows",
  "props": { "title": "کجا و کی",
    "items": [
      { "term": "نشانی", "value": "شیراز، معالی‌آباد، خیابان ۱۲" },
      { "term": "ساعت کار", "value": "شنبه تا چهارشنبه، ۹ تا ۱۷" },
      { "term": "تلفن", "value": "۰۷۱ ۱۲۳۴ ۵۶۷۸", "href": "tel:+987112345678" } ] },
  "style": { "space_after": "l" } }
```

## Guarantees, each with the test that holds it

1. **Closed content.** A value is text, never markup; an `href` outside the allowed pattern is refused with the same field error the `button` block gives; a block over the limits is refused. Test: `crates/modules/blocks/tests` (or the server's block-error golden) with one bad case per rule.
2. **Accessible by construction.** The output is a `dl`; each link has the touch height and a visible focus; axe is clean in both variants, both modes. Test: the site browser suite's layout spec (`web/dashboard/e2e-site/layout.spec.ts`) gains the block, no horizontal scroll at 360 and 1280, the same accessibility tree for every brand.
3. **Phone and right to left.** At 360 px no overflow with the longest allowed term and value (a fixture with the maximum lengths); the term is at the inline start in right-to-left and left-to-right pages. Test: rectangle checks in the same spec.
4. **Contrast.** Term in the muted text colour at 4.5 to 1 on every surface the block may stand on (the four bands and, once Part A is built, the palette steps); value in the default text colour. Test: the existing contrast checks over every brand and both modes include the block's page.
5. **Nothing a visitor sees today changes.** A new entry only: `catalogue.json`, `schemas.json` and `layout_catalogue.json` gain one entry, named in the pull request; every page and pack golden passes unrefreshed.
6. **Same powers for a person and the assistant.** A catalogue entry with one description, so the block picker, the outline, pieces, packs and the assistant's page operations offer it; its items list uses the same repeated-item editor the services block uses, so the form is generated from the schema.
7. **Light.** No script; the shared rules are under 600 bytes once per page that holds a block.

## What stays out

Markup or images inside a value; a value that binds to data; sorting or filtering; a table with columns (a real table is the `data-table` view in the dashboard and a later block for the site); an "open now" state (that is `hours`); icons per fact (a later step, with the `icon` block); lines between facts as a prop of the block.

## Back-out

Remove the block from pages; a stored block of the type, if the entry is switched off, renders nothing and the page still saves. Nothing is stored beside the block itself.

## Size and cut

One pull request, about 250 lines of Rust, template and rules, a fixture, the golden entries, tests and the gallery baselines (both variants, 360 and 1280, light and dark). One working day. It can be built at once and in parallel with Part A, the drawing block and the opening sequence; the only shared files are the catalogue goldens (the second to land takes the first in).

## Decisions (defaults)

| # | Question | Default | Other option |
|---|---|---|---|
| X1 | A new block or a variant of `hours` or `contact` | A new block: neither knows what a plain pair is | Variants of `contact` |
| X2 | One block with two variants | Yes (`rows`, `cells`) | Two blocks |
| X3 | Value as plain text with an optional link | Yes | Rich text (a markup surface to defend) |
| X4 | The lines between facts | From the look and from `divide` later; none in the block | A `lines` prop |
| X5 | Limit of 24 items | Yes: a long list is a table or a page | No limit |

No decision here is the founder's: it changes no existing site.
