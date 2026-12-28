# The list of a page drawn from data: five points of session 2's verdict

**For session 2:** [360](before-after-360.png) and [1280](before-after-1280.png), the shop's page only: before
(`280dfd610`) and after side by side, light and dark, with the module's own price and stock words.

The other sheets: made-up products, mocked API. In `360.png` from the left, and in `1280.png` from the top: today's page, shop's
page before (`280dfd610`), the same page after. Light, then dark. The mock's product schema is older than the
module's, so no price and no named «موجود / ناموجود» shows on the cards; the real one has both.

| | Today | Before | After |
|---|---|---|---|
| First product from the top, 360 px | 776 px | 862 px | 650 px |
| First product from the top, 1280 px | 545 px | 639 px | 507 px |

1. **"Add" is in the page's header.** The list hands it over (`src/lib/frameAction.svelte.ts`): the route calls
   `provideFrameAction()`, `PageHeader` draws what is offered. Without that the list keeps its own button.
2. **Search has its own label and hint**, from the document.
3. **Tools take one line; on a phone one button**, which shows the number of active filters.
4. **An empty list has a next step** (`steps-360.png`, `steps-1280.png`): nothing found → clear; nothing there →
   the first one, for a person who may create.
5. **A tap on a card opens the shop's editor**: one step, as today. The card is a link.

6. **The system's own columns are left out** (id, version: a column nobody gave a name), in the list and in the
   detail; so is a fact with nothing in it. A masked fact still says it is masked. (Point 8 of the verdict.)

Of the verdict's eight points, still shop's: the words for no price, a colour of its own for «ناموجود», the count
line, and rows without a picture area where a list has no picture.

All of it holds only where the document names a `layout`; every other list looks as before.
