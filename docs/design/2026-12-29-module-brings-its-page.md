# A module brings its page (proposal, for F and then the founder)

1. **One registration**, `m.dashboard(..)`: a module's pages (document, address, right, place in menu and home), with room for reads and views of its own. Actions are the commands it already has.
2. The document lives **in the module's crate**. The server hands the dashboard only the screens of modules that are on and that this person may see. Menu and pages are made from that list, so no shared file learns a module's name.
3. The home page needs nothing new for what is a number: it draws what the one door (`ModuleBuilder::waiting`) already says.
4. **Three of the seven open rows are not needed for the shop's product list:** a module's own view, its own read, and an action in the document. One thing that is not among the seven is needed: a shared list view that can draw a card.
5. A read without a right that can be checked cannot be written, so it cannot start. The document ships with the module and is **not stored in a site**. The same action, and the same way to declare a read, can serve a public page; what the public may see stays its own declaration. Nothing is built before F has read it and the founder has answered. Read from code at `train/v0.18.37` a76d408cc; nothing was tried.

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

An owner's own changes to a page would be a stored shape, with the rule of two releases. That is a later question of its own. Before the first document is stored in a site, two things must be settled: a version on each piece's type, and an owner's change kept by node id. Both belong to engine-spec's page on how a shape changes, not to this first step.

## First consumer: the shop's product list

Today 177 lines. Needed, in order:

1. **A shared list view with cards** (picture, title, note, price, badges, a link per row, a "new" link, a filter, empty words). Count 6 found this to be the largest gap; it is not among the seven rows. It is a new view, so it falls under "no new pattern before this is settled" and is part of the founder's question.
2. **The read `records`.** Search, paging and category names are in the route. A filter by field is not: today's page loads up to 1,000 rows and filters them itself. Money and reference are marked in the record (`x-money`, `x-ref`). **A picture is not**: the photos field carries no mark, so the view is told which field it is.
3. **The frame's waiting, failed and empty states**, with one retry.
4. `m.dashboard`, the route and the menu. Then `routes/shop/+page.svelte` goes.

Done when both drawings show the same products at 360 and 1280, off, empty and failed included, and a new module with one screen changes no dashboard file outside its own.

## Can a public page use the same read and the same action?

**Yes for the action. For the read: one way to declare it, but a public read is always its own declaration.** (Read at 302c6c80e; `Caller` read at `refactor/visitor-form-step` 5c869047, not on `dev` yet.)

The two worlds are closer than they look. Both documents are the same `Node` with the same `bind {from, where, limit}`, and a dashboard document can already repeat over a public source (`GET /v1/sources/{name}`). Both sides already run commands through the same gate. What differs is who may, and what may be asked.

| | Today | One contract would be |
|---|---|---|
| **Read, dashboard** | seven names, right as a sentence, any person signed in | `for: Person(right)` |
| **Read, public** | three sources: declared fields only, at most 48 rows, no personal data (checked at start), no value from a visitor, no caller | `for: Visitor`, and **every one of those limits stays** |
| **Action, dashboard** | a command by name, from code | `on` names a command that accepts `Person` |
| **Action, public** | a block: only `<type>.intake`. Outside blocks: five reviewed commands marked for visitors | `on` names a command that accepts `Visitor`, under P1's limits |

**The visitor's right is its own value**, never a permission a person could also hold: `Caller::Visitor` on the command, `for: Visitor` on the read. Two rules follow:
- A read for visitors may be shown on the dashboard. A read for persons can **never** be bound on a public page; the page is refused when saved. So `records` stays off public pages for good.
- The same data for both means two declarations over one record: `shop.products` gives published products with a few fields; `records` gives everything the person may see. That is not duplication, it is the decision about what the public sees, and it stays in the reviewed list (`REVIEWED_PUBLIC_SOURCES`).

### What each choice costs

| | One contract (my advice) | Two worlds stay |
|---|---|---|
| **Gain** | a module learns one form; the assistant and the editor read one list; an action built once works in both places | nothing moves; the public side is reviewed and works |
| **Work** | `source` becomes a case of the one registration; `on` accepts a visitor command, not only an intake; P1 first | every new ability is built twice: a filter, a refusal in words, an empty state |
| **Lasting** | one word on each read (`for`); `on` in stored pages may name more commands, so **a stored shape grows**: two releases, first read, then written | none new |
| **Risk** | one mistake in `for` shows private data to everybody. Hence: no default, the checks at start stay, and the reviewed list stays | the two drift apart, and the difference is found by a customer |
| **Ways to register** | `source` goes in, so the count returns to 16 | 17 |

### What does not become one

- **The drawing.** A public page is HTML from the server, with at most 2 KiB of script; the dashboard is Svelte. A view is not shared, only its read and its action.
- **Which action a page may choose.** On a public page the *block* says which commands it can run; the owner or the assistant chooses among those, never from all commands.
- **A visitor's own choices in a read** (a day, a category). No visitor value reaches a source today (ADR 0036, 6). Free booking times go through a command instead (`appointment.find_slots`). Options B and C below open this.
- **"My orders", "my bookings".** That needs a signed-in member and rows that are theirs. Neither side has it. `who-may-call.md` keeps the place free; it is a later question.
- **Workflow** (first this, then that, with a wait or an approval). Neither document says it, and it should not: a document names one command, and the steps belong to the command. If the founder means that the owner draws the steps, that is a new thing and not in this page.

### Order, if it is one

1. The dashboard first, as above, with `for` on the read from the first day, so nothing has to be renamed.
2. P1 on shop, as session 6 has it.
3. Then `on` for one public block with one visitor command. The public names stay as they are until the founder has been asked.

**One consequence now:** if public reads come in, `m.dashboard` is the wrong name for the one registration, and names last. It should be a neutral one, such as `m.surface`. I leave `dashboard` in the sketch until F has chosen.

## Put back as options

An earlier plan's "no" decides nothing here. This is what the page left out, sorted by why. None of it is needed for the shop's product list.

**Left out only because a plan said no or not yet. Open again:**

| Option | Who said no | What it gives | What it costs | My advice |
|---|---|---|---|---|
| A. A module brings its own view, for use from the first day | ADR 0047, "waits for the first module with a view" | freedom for the pages a shared view does not fit | Svelte code in the dashboard's build, so the module stays in two places; its own guards for width, dark and keyboard | open the field `views`, with the same conformance tests as a shared view; no use without them |
| B. The address chooses the record (one page for one product, booking or customer) | stage 5, L13; ADR 0036 (6) | the detail page of every record as a document, on both sides. Without it only lists become documents | the first visitor value that reaches a read: one declared key, exact match, "not found" for all else. An unpublished row must look the same as a missing one | **yes, and next after the list** |
| C. A visitor's choice filters a read (category, day, price) | ADR 0036 (6) | a real shop list on a public page | each declared filter gets a type and a limit; more versions of a page to cache; heavy reads by strangers need P1's counters | after B, same mechanism |
| D. A block may read another module's source | ADR 0036 (4) | a page that shows products and free times together | the page must survive when one of the two is off; the block no longer knows its fields in advance | only with fields named in the block |
| E. The tree reads for itself, frame and content in one document | stage 6b-2, Z1 | a page without any route code | the document needs words for waiting, failed and empty; two requests where one was enough, unless shared | half: the frame stays shared, the tree reads |
| F. The assistant's view may hold a button | stage 6, X12 | "do it" beside an answer | a press must become a proposal to approve, never a run | later, on the same `on` |
| G. More than a path in a document: a condition, a sum | ADR 0036 (10) | "show if sold out", a total | a small language to check, translate and keep for ever | one comparison of a field with a value, as the map allows for conditions; no sums: those belong to the read |
| H. The owner changes a module's page | this page | every business its own screen | a stored shape: two releases, and what happens when the module's own document changes under it | later, own question |
| I. The owner draws the steps (workflow) | this page | logic without a programmer | the largest of all: waiting, repeating, failing halfway, who approves; and it must be seen running | not in a page document; **its own design, from the brief** |
| J. A view drawn by both sides | this page | one look, built once | the server would have to draw the dashboard's view, or the public page load its script | only for a few plain ones (card, price, badge), once the list card exists |
| K. A named slot: a module's document leaves a place where another module may put a piece (a "bookings" box on the customer's page) | nobody yet | modules that enrich each other without importing each other | a lasting name per slot; order and width when several fill it; the page must hold when the guest is off; the guest gets only the record's id, and reads under its own right | **one slot, when a real module asks**; no build now |

**The way out for a page no document can say** is a coded piece: one catalogue piece in Svelte, under the shared tests, named in the document like any other. It is the exit, not the habit, so it is counted: once the first one exists, `debt_guard` gets a number for them, which may only fall. Before that there is nothing to count.

**Left out for a reason that still holds, whoever wrote it first:**

- A read for persons on a public page: it would show private data.
- A read without a right that can be checked.
- A page that may name any command it likes: the block, or the module, says which.
- Script inside a document.
- An address written by the assistant. It cannot write one today: `view-section`, the view with a link, is not among the five it is offered, and `check_view` refuses the rest (`view.not_offered`). The rule for the day it is offered: **a link is a screen's id, and the server turns it into an address**; an id that does not exist, or that this person may not see, gives no link. A test comes with it: a written address is refused, a known id passes.
- More than 2 KiB of decorative script on a public page (FD-27): a founder's decision, not a plan's default. If it is to change, that is asked by itself.

**What this changes above:** the field `views` is open instead of refused (A), and the read carries a declared key from the first day (B), so that it need not be renamed later. The order of work stays: list, then B, then C.

## The seven rows

| Row in part 4 | For this page |
|---|---|
| 6b1-a a module declares its own view | **not needed** here; the field is open to a module whose view passes the shared tests (option A) |
| new-1 a module declares its own read | **not needed** for records; later through `reads()` commands (the bookings day) |
| new-2 a read without hand-written dashboard code | needed: `records` |
| new-3 a document that comes from a module | needed: `m.dashboard` |
| 6b-2 two screens as documents, switched off | the format is used as it is; the switches do not matter here |
| 6b2-a the tree reads for itself | needed |
| 6b2-c an action in a document | **not needed** here; needed for the next page, orders |

## Held against what exists

- **The one door** (`refactor/owner-work-train`): kept as it is, and used for the home. Not on `train/v0.18.37`; this waits for it.
- **The daftar:** not the source for a module's page. It names storage tables (`shop_shop_product`) and masks fields for an operator.
- **ADR 0047:** its check and renderer stay. "Reads are names for routes that exist" holds. Its "waits" for `ModuleBuilder::view` is open again (option A), and would be the field `views`, not a call of its own.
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

### A made-up module as a check

Wanted: a module folder that exists only for the check; if anything outside a named list has to change for it, the build goes red. **It cannot be an ordinary test.** The guards that ask about a module look at the modules compiled into them, so the made-up one has to be compiled in, and the server's tests built again.

| Way | Measured or read | Verdict |
|---|---|---|
| Search the code for files that name modules, in an ordinary test | tried: 96 files name three or more modules, a new module touches 11 | says nothing useful |
| A script puts the folder and its lines in, in a throwaway copy, then runs the guards | tried by hand with `toybox`: 6 minutes to build in a nearly empty target; 40 seconds when only the module changed; 4 minutes to run eight guard files, of which `kernel_invariants` 139 s and `pack_demo` 70 s (4 processors) | **my advice**; to run in CI it needs one step in `ci.yml` |
| The guards take a list of modules as input, so the made-up one is handed to them | not tried; every guard file changes | cleanest, later: the four "may go" rows in the table above lead there |

In the second way the list of files stands in one place, the script: the lines it may add are the list, each with its reason (`names.txt`, `shapes_allowed.txt`: reviewed on purpose). Not covered yet: `names_list` needs four more features (`mcp`, `charges`, `content`, `channels`), so a build of its own, which was not timed. It also cannot see a file that ought to change but that no guard asks for.

## Turned down

- **The document in the dashboard, under `routes/<module>/`,** found by itself as `menu.ts` is: cheaper today, but the module stays in two places and its page outlives it when it is left out of the build.
- **Each module ships its own compiled page:** free in form, but every module then carries its own look, loading states and mistakes, and the dashboard can check none of it.

## Questions for F, then the founder

1. **F:** is `records` one general read, or one named read per record type?
2. **F:** may `wording` serve the dashboard too?
3. **F:** which of the options A to K belong in the first contract, because leaving room for them later would cost a renamed name? I say A and B.
4. **F:** one contract for dashboard and public page, or two? If one: which name instead of `dashboard`?
5. **The founder:** may these names and the one card list be made, with the shop's product list as the only page until it has been seen working?
