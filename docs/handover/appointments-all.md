# `/appointments/all` from its documents: what the founder decides on

Left today's page, right the document, the same bookings (invented): [1280](appointments-all-1280.png), [360](appointments-all-360.png). The switch is off.

Every heading, every row and every value is the same, in Persian, English and Portuguese, on a phone and a desktop. The two buttons, the button in the head and the search link stand and look as today.

**What still differs**

1. The table is the dashboard's shared one: a frame, a grey head, smaller letters, the day in bold.
2. On a phone the day is the card's heading, and the values stand in the middle of the card, not at its far side.
3. The past bookings have an address of their own (`/appointments/past`), so the browser's back button and a sent link keep the side one was on.

**Mended since:** in Portuguese at 1280 the table scrolled 86 px sideways; it breaks its lines now, as today's page does (b5e71e663, measured with the same seven bookings: 0 px).

**For cell-design, small:** a cell of two lines touches the lines of its row; today's page leaves room above and below.
