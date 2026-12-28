# A module brings its page (proposal, for F and then the founder)

1. **One registration**, `m.dashboard(..)`: a module's pages (document, address, right, place in menu and home), with room for reads and views of its own. Actions are the commands it already has.
2. The document lives **in the module's crate**. The server hands the dashboard only the screens of modules that are on and that this person may see. Menu and pages are made from that list, so no shared file learns a module's name.
3. The home page needs nothing new for what is a number: it draws what the one door (`ModuleBuilder::waiting`) already says.
4. **Three of the seven open rows are not needed for the shop's product list:** a module's own view, its own read, and an action in the document. One thing that is not among the seven is needed: a shared list view that can draw a card.
5. A read without a right that can be checked cannot be written, so it cannot start. The document ships with the module and is **not stored in a site**. Nothing is built before F has read it and the founder has answered. Read from code at `train/v0.18.37` a76d408cc; nothing was tried.

## How a module registers the three

```rust
m.dashboard(Dashboard {
    screens: &[Screen {
        id: "shop.products",
        path: "/shop",
        permission: "shop_product:read",
        document: include_str!("../screens/products.json"),
        menu: Some(MenuPlace { section: "shop", icon: "images", order: 34 }),
        home: None,
    }],
    reads: &[],
    views: &[],
});
```

One call per module. What comes later is a filled field, not another way to register.

| | How | In the first step |
|---|---|---|
| **View** | F: a module's own piece, described like every other. The description can come from the crate; the drawing is Svelte code and must be in the dashboard's build, in `routes/<module>/`. So a module with its own view stays in two places | field stays empty: the product list needs a *shared* piece |
| **Read** | (a) Its records, through one general read, `records`: the existing `GET /v1/entities/{type}`. (b) Anything else is a command that declares `reads()`, with its fields named here. Neither needs dashboard code per read | (a) only |
| **Action** | The name of a command; right, approval and audit are the command's. The document only names it, in `on`. A link to another page is not an action but a prop of the view | not needed |
| **Document** | one per page, in the crate | yes |
| **Place** | menu and home card here. Templates of public pages have their own calls today (`public_page`, `templates`, `sitemap`); folding the three into one is a separate step | menu |

**The right of a read is a value, never a sentence.** In (a) it is `<type>:read`, worked out from the record; in (b) it is the command's own permission. The module writes neither, so it cannot forget or misstate one. A screen's `permission` must be one the build knows, or the program does not start. The seven reads the server declares today carry a sentence in `views.rs`; it becomes one of three values: holds this right, holds `<type>:read` of the type asked for, or signed in and the route decides per row. The third is for the server's own reads only (inbox, daftar), never for a module.

**The frame is not in the document:** header, waiting, failed, empty and off belong to the shared page. **Special pages** (page editor, conversation, drag board) become one shared piece each, not a free page.

At start every document goes through `check_view`; a wrong one fails the tests before it can reach a site. Its words are keys of the module's own `wording`, so there is one document and no twin per language. (`wording` is described for public pages today; screens would be its second use.)

## How menu, page and home are made

- **One answer:** `GET /v1/screens` gives this person's screens: address, label in their language, menu place, document.
- **Menu:** `buildMenu` takes these beside the `menu.ts` files. On the same address the screen from the server wins.
- **Page:** one new shared route, `routes/[...screen]/+page.svelte`, draws the frame and the document of any registered address. It is written once. An address that still has its own route file keeps it, so pages move one at a time, by deleting that file. Addresses stay as they are: `/shop` remains `/shop`.
- **Home:** one block draws the counts of the one door: number, words, link and right are already in it. The four cards written by hand today (follow-ups, funnel, new requests, next bookings) are lists, not counts. They become screens with a `home` place once two of them can be drawn by the same view.

## When it does not fit

| Case | What the person sees |
|---|---|
| Module off | its menu entry and count are gone; the address says "this part is off", with a link to the modules screen for whoever may switch it on. The server still knows the address, so it can say so |
| Not paid for | the lock the menu has today |
| Module not in the build | the ordinary "no such page"; its rows stay in the database, untouched |
| An older program | never meets the document: it is compiled into the program, not stored. Going back a version brings back that version's screens |
| A browser tab older than the server | today an unknown view draws **nothing** and only warns in the console. It must say "reload this page". This is a repair to make in any case |

An owner's own changes to a page would be a stored shape, with the rule of two releases. That is a later question of its own.

## First consumer: the shop's product list

Today 177 lines. Needed, in order:

1. **A shared list view with cards** (picture, title, note, price, badges, a link per row, a "new" link, a filter, empty words). Count 6 found this to be the largest gap; it is not among the seven rows. It is a new view, so it falls under "no new pattern before this is settled" and is part of the founder's question.
2. **The read `records`.** Search, paging and category names are in the route. A filter by field is not: today's page loads up to 1,000 rows and filters them itself. Money and reference are marked in the record (`x-money`, `x-ref`). **A picture is not**: the photos field carries no mark, so the view is told which field it is.
3. **The frame's waiting, failed and empty states**, with one retry.
4. `m.dashboard`, the route and the menu. Then `routes/shop/+page.svelte` goes.

Done when both drawings show the same products at 360 and 1280, off, empty and failed included, and a new module with one screen changes no dashboard file outside its own.

## The seven rows

| Row in part 4 | For this page |
|---|---|
| 6b1-a a module declares its own view | **not needed**; the field is there, and is refused until a second module cannot use a shared piece |
| new-1 a module declares its own read | **not needed** for records; later through `reads()` commands (the bookings day) |
| new-2 a read without hand-written dashboard code | needed: `records` |
| new-3 a document that comes from a module | needed: `m.dashboard` |
| 6b-2 two screens as documents, switched off | the format is used as it is; the switches do not matter here |
| 6b2-a the tree reads for itself | needed |
| 6b2-c an action in a document | **not needed** here; needed for the next page, orders |

## Held against what exists

- **The one door** (`refactor/owner-work-train`): kept as it is, and used for the home. Not on `train/v0.18.37`; this waits for it.
- **The daftar:** not the source for a module's page. It names storage tables (`shop_shop_product`) and masks fields for an operator.
- **ADR 0047:** its check and renderer stay. "Reads are names for routes that exist" holds. `ModuleBuilder::view` keeps waiting.
- **ADR 0670 (screens):** two decisions change for modules. The document moves from the dashboard into the crate, and one shared route holds the frame for all of them.
- **F's thirteen things:** this is row 10. Rule 6 wants a door to go when one comes. The one door made 16 of 17 again by replacing `inbox_with`; `dashboard` makes 17. My candidate to go is `sitemap`, folded into `public_page`; F decides.

## What it costs

- **Lasting names:** `ModuleBuilder::dashboard`; `Dashboard`, `Screen` and `MenuPlace` in the SDK; the read `records`; the address `GET /v1/screens`; the screens' ids; the name of the card list.
- **What it does not solve:** of the 11 shared files a new module costs before it shows anything, it removes none (next section).
- **Reach:** by count 0, 55 to 58 of the 68 dashboard pages lack two things or more. This is a way for lists first, not for all 68.

## The eleven shared files of count 7

"Only the build list stays shared" is not the aim. **Six stay, five may go**, each by its own work, not by this page.

| File | | Why |
|---|---|---|
| `crates/modules/all/Cargo.toml`, `all/src/lib.rs` | stay | the one place that says which modules are in the program |
| `names.txt`, `shapes_allowed.txt` | stay | shared on purpose: stored names and shapes are reviewed in one place |
| `Cargo.lock`, `SYSTEM_MAP.md` | stay | written by programs |
| `crates/server/Cargo.toml` | may go | the same switches a second time |
| `h0_safety.rs` | may go for records no visitor sees | a record with a public rule should still need its line there: that is a review |
| `home_export.rs` | may go | the reason can stand beside the record |
| `kernel_invariants.rs` | may go | the module can bring its sample row, for tests only |
| `pack_demo.rs` | may go | the list can be read from the program |

The twelfth, `SiteOverview.svelte`, goes with this proposal for whatever is a count.

## Turned down

- **The document in the dashboard, under `routes/<module>/`,** found by itself as `menu.ts` is: cheaper today, but the module stays in two places and its page outlives it when it is left out of the build.
- **Each module ships its own compiled page:** free in form, but every module then carries its own look, loading states and mistakes, and the dashboard can check none of it.

## Questions for F, then the founder

1. **F:** is `records` one general read, or one named read per record type?
2. **F:** may `wording` serve the dashboard too?
3. **F:** the field `views` is there but refused at first. Agreed, or should it work from the start?
4. **The founder:** may these names and the one card list be made, with the shop's product list as the only page until it has been seen working?
