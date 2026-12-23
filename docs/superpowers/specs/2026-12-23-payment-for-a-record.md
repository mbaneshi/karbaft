# Payment for a module's own record (design)

Status: design for review. No code yet. The kernel part adds a migration and needs the founder's `core-change` label.

## Whose money, and who is offered it

- A buyer's money goes to **the shop's own gateway account**. Karbaft never holds a shop's money (founder, 2026-12-23).
- A shop with no gateway key offers what it offers today (card to card, payment on delivery, or the request form). Online payment is not mentioned to its buyers.
- For the first shops the key is set by hand in the site's configuration. A site has one gateway key, so a site that takes shop payments does not also take Karbaft wallet top-ups or plan sales through it.
- A shop's sale is never a wallet entry.

## Users

1. **Shop** (built now): pay an order online.
2. **Appointments** (on paper only): payment before confirmation. It would need: a price in rial on the held booking, a hook that confirms the booking when paid, the slot freed when the attempt expires, and the same owner list for money that arrives after the slot is gone.

## What the kernel adds

- An intent purpose `record`, with the record's type and id. One migration.
- In the SDK: a module declares which record type can be paid for, and asks the kernel to open a payment for one record. The kernel writes the intent in the module's transaction and asks the gateway after commit. It speaks only to the existing payment port, so a second gateway fits without a change here.
- A hook the module implements, called when a payment for its record is verified.

## What is guaranteed

- **The amount comes from the record**, read by the server. Nothing from the page sets it. While an attempt is open, the order's lines and total do not change.
- **Paid means verified by the gateway**, for our reference, where the gateway's amount, the intent's and the record's are equal. Amounts are rial everywhere inside; toman is only on screen.
- **Once.** A second verify, callback or pass changes nothing.
- **Verified money is kept.** The hook runs in a savepoint inside the verifying transaction. If it fails, or the module is off, or the record is gone, the intent stays verified and the payment is listed for the owner to check or return, with the reason.
- **A late payment is recorded.** The callback asks the gateway again for a record payment whatever our state says, including expired. If it was paid and the order can no longer take it (cancelled, or already paid), it goes to the same list.
- **An unfinished page frees the goods.** An attempt the gateway does not report as paid expires after 15 minutes. The shop holds no stock count today, so this matters first to appointments.
- **No buyer data goes to the gateway:** amount, our reference and the return address (Zibal's `request` as our adapter sends it: `merchant`, `amount`, `callbackUrl`, `orderId`).
- **Returning money is by hand** in the gateway's panel. The order records that it was done, by whom and when.
- **People only:** an assistant can neither open a payment nor mark one.

## Buyer's path

Checkout offers "pay online" where the shop has a key. The buyer goes to the gateway and returns to the order page, which says paid, or not paid with "try again" and the other ways to pay still open.

## Tests

No real payment is made: the gateway is a fake. Second verify; changed amount; wrong reference; hook failure; module off; record gone; order cancelled in between; two paid attempts for one order; payment after expiry; gateway unreachable; a shop without a key shows nothing about online payment; an assistant is refused. The first real payment is the founder's to approve.

## To confirm from Zibal's documentation before code

Our adapter already relies on: `verify` answers 100, then 201 for a repeat; `inquiry` status 1 is paid and verified, 2 paid and not verified, -1 waiting. Not yet read from Zibal's own documents (not reachable from the authoring session):

1. How long after `request` a buyer can still pay.
2. What happens to money that is paid and never verified, and when. This decides how long late payments are asked about.
3. What a shop needs to get its own gateway account.

Reference page: https://help.zibal.ir/ipg/api/
