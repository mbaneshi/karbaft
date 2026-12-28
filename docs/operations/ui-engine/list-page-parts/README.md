# The list of a page drawn from data: five points of session 2's verdict

Made-up products, mocked API. In `360.png` from the left, and in `1280.png` from the top: today's page, shop's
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

All of it holds only where the document names a `layout`; every other list looks as before.
