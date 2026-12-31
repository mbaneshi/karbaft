# `/appointments/all` from its documents: what the founder decides on

The two pictures to show, left today's page, right the document, the same bookings (invented). On `claude/appointments-all` 57d462fa8:

- `docs/handover/appointments-all-1280.png` (a desktop)
- `docs/handover/appointments-all-360.png` (a phone)

The switch is off.

Every heading, every row and every value is the same, in Persian, English and Portuguese, on a phone and a desktop, and it now looks as today's page does: no frame, no grey head, on a phone each value at the card's edge.

**What still differs**

1. The past bookings have an address of their own (`/appointments/past`), so the browser's back button and a sent link keep the side one was on.
2. A few pixels: on a phone the first card begins 9 px lower.

**The weight of a first visit, all the program, packed, in KB** (measured with the program itself; G's way of counting gives about 35 more for every page)

| Page | off | on |
|---|---|---|
| `/appointments/all`, `/appointments/past` | 287 | 401 |
| `/appointments`, beside them, no document | 289 | 289 |
| `/guide` | 283 | 399 |

With the switch off nothing of the document is loaded (`e2e/switch-off.spec.ts` holds it). On, a first visit straight to the page costs about 114 KB more, as every page from a document: to be seen before a switch goes on for everybody.
