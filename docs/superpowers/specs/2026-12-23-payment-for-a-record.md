# Payment for a module's own record (design)

Status: design reviewed; code follows in two pull requests. The kernel part adds a migration and needs the founder's `core-change` label.

## Whose money, and who is offered it

- A buyer's money goes to **the shop's own gateway account**. Karbaft never holds a shop's money (founder, 2026-12-23).
- A shop's gateway belongs to its **final domain**. On a preview address online payment stays off, and the settings say so to the owner.
- A shop with no gateway key offers what it offers today (card to card, payment on delivery, or the request form). Online payment is not mentioned to its buyers.
- For the first shops the key is set by hand in the site's configuration. A site has one gateway key, so a site that takes shop payments does not also take Karbaft wallet top-ups or plan sales through it.
- A shop's sale is never a wallet entry.

## Users

1. **Shop** (built now): pay an order online.
2. **Appointments** (on paper only): payment before confirmation. It would need: a price in rial on the held booking, a hook that confirms the booking when paid, the slot freed when the attempt expires, and the same owner list for money that arrives after the slot is gone.

## What the kernel adds

- A record intent keeps `purpose = 'purchase'` and carries two new nullable columns, `record_type` and `record_id`. The migration only adds columns and an index; no table is rebuilt. An older program finds no purchase for such a row, rolls back and leaves it open.
- In the SDK: a module declares which record type can be paid for, and asks the kernel to open a payment for one record. The kernel writes the intent in the module's transaction and asks the gateway after commit. It speaks only to the existing payment port, so a second gateway fits without a change here.
- A hook the module implements, called when a payment for its record is verified. It reads the record again inside the verifying transaction and uses only that transaction: no command and no network call.

## What is guaranteed

- **The amount comes from the record**, read by the server. Nothing from the page sets it. While an attempt is open, the order's lines and total do not change.
- **One open attempt per record**, held by a unique index. A second press gets the same attempt back.
- **Paid means verified by the gateway**, for our reference, with the gateway's amount equal to the intent's. The record's amount is compared inside the hook, because an order may have changed after an attempt expired. Amounts are rial everywhere inside; toman is only on screen.
- **A different amount or reference.** When the gateway's amount or reference differs from ours, the attempt is verified and listed for the owner, and the order is not paid.
- **Module switched off.** Asking the gateway and recording the answer do not depend on the module being on; the payment is listed by the kernel's `payment.held` meanwhile.
- **A gateway no longer used.** An attempt made with it is listed for the owner, who checks that gateway's own panel and closes it with `payment.close_attempt` and a reason (confirmed, logged; a signed-in person only). A new attempt may then open.
- **What a public page learns.** Only whether online payment is on for the site.
- **Once.** A second verify, callback or pass changes nothing.
- **Verified at once.** The callback verifies straight away, and the every-minute pass verifies a payment it finds paid and not verified; it never only expires it.
- **Money the gateway has sent back is never "paid".** Where the gateway reports a payment as refunded (15), being refunded (16) or reversed (18), the order says the money went back. For a payment already recorded, the owner can ask the gateway again from the order.
- **Captured money never ends as `failed` or `expired`.** A record payment the gateway has captured is marked verified. The hook runs in a savepoint: if the order can no longer take it, the module is off or the record is gone, the payment is listed for the owner to check or return, with the reason. An error that passes (database busy, disk) is retried; only a lasting one becomes an entry in that list.
- **A late payment is recorded.** An expired record attempt stays settleable for a day: the callback and the every-minute pass both go on asking the gateway about it. Money for an order that can no longer take it (cancelled, or already paid) goes to the same list.
- **An unfinished page frees the goods.** The pass asks about young attempts too, and expires only those older than 15 minutes that the gateway does not report as paid. The shop holds no stock count today, so this matters first to appointments.
- **One attempt never holds up the others:** one that cannot be settled does not stop the rest of the same pass.
- **No buyer data goes to the gateway:** amount, our reference and the return address (Zibal's `request` as our adapter sends it: `merchant`, `amount`, `callbackUrl`, `orderId`).
- **Returning money is by hand** in the gateway's panel. The order records that it was done, by whom and when.
- **People only:** an assistant can neither open a payment nor mark one.
- **Erasing a buyer** keeps the amount, the date and the gateway's reference number, and clears the masked card number of record attempts, which is the buyer's.

## Buyer's path

Checkout offers "pay online" where the shop has a key. The buyer goes to the gateway and returns to the order page, which says paid, or not paid with "try again" and the other ways to pay still open.

## Tests

No real payment is made: the gateway is a fake. Second verify; second press; changed amount; wrong reference; hook failure, passing and lasting; module off; record gone; order cancelled or changed in between; two paid attempts for one order; payment after expiry, by callback and by the pass; one stuck attempt beside good ones; gateway unreachable; an older program meets a record row; erase clears the card number; a shop without a key shows nothing about online payment; an assistant is refused. The first real payment is the founder's to approve.

## What the gateway states

Read from Zibal's public pages on 2026-12-23 (https://help.zibal.ir/ipg/api/ and its help articles).

- **Inquiry status:** -1 waiting, -2 internal error, 1 paid and verified, 2 paid and not verified, 3 cancelled by the buyer, 15 refunded, 16 being refunded, 18 reversed.
- **Verify result:** 100 success, 201 already verified, 202 not paid or failed, 203 unknown `trackId`, 115 server address not registered.
- **Request:** `merchant`, `amount` (rial, at least 1,000) and `callbackUrl` are required; `orderId`, `mobile`, `description` and `nationalCode` are optional. No buyer data is needed.
- **Addresses:** the callback's domain must belong to the website registered for the gateway, that address cannot be changed later, the server's address is registered, and connections from outside Iran are refused.
- **A shop's account needs:** a person or company, a valid Enamad in the applicant's name, a tax file with its tracking code, a licence from mojavez.ir, and an IBAN in the same name. Zibal states under one working day once all of it is there.
- **Test account:** merchant `zibal`, no real money.

## Open questions for Zibal support

To be asked by the founder or the supervisor.

1. How long after `request` can a buyer still pay, on the normal method (request, start, verify)? Not stated.
2. What happens to money that is paid and never verified, on the normal method, and when? Not stated. (Zibal states that on its separate "Lazy" method it returns to the card after 20 minutes without a verify; that is not assumed here.)
