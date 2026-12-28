# P1 on shop: notes for the session that builds it

From session 6, 28 December. The design is `docs/measurements/booking-out-of-server/P1-P2.md` (on `refactor/booking-out-of-server`) with F's changes as session 5 relayed them; the names are `docs/who-may-call.md` here. Pass line (fixed before the start): shop's limits out of the server with no visible change, every existing test green and unedited; one planted form step for a toy module with no line in the server; a page naming an administrative command refused, shown red. Date: 29 December, 20:00.

## What the server does for shop by hand today (dev / train v0.18.37)

| Where | What | Becomes shop's declaration |
|---|---|---|
| `server/src/action.rs` `BUYER` | the three records a buyer sends (`shop_order` by `items`, a purchase; `shop_request` by `product`, a purchase; `shop_payment_claim` by `page`) | the page's limits |
| `server/src/forms.rs` `BuyerLimits` (180–258) | 60 sends per address, 20 purchases per address, 5 per address and subject, every 10 minutes; given back when nothing was stored | three limits: `shop.sends` by address 60/10 min every send; `shop.purchases` by address 20/10 min stored; `shop.subject` by address and field 5/10 min stored |
| `server/src/action.rs` `ADDRESSED` | `shop_order` gets its own address `/orders/{token}`; the token is an HMAC of what was sent with a per-process secret (`address_token`) | the page names the record's address prefix; the token stays the kernel's (per process, never stored) |
| `server/src/action.rs` `CHOSEN` | `payment_method` posted empty when not chosen, so the refusal lands under its field | the page names the fields a buyer must choose |
| `server/src/analytics.rs` `MASKED` (242) and `module_pages.rs` `private_to_site` (167–175) | `orders`, `checkout`, `cart` are private and may send a referrer to this site only | `Private::ToSite` on those pages |

## What F changed in P1, as relayed

- The **command** declares that a visitor may run it (`Caller::Visitor` in `CALLERS`); naming it on a page is not enough. Shop's three intakes already do (generated intakes name `Visitor`).
- The list of steps allowed below the kernel's floor does **not** live in the kernel (it would carry shop's and booking's names): it lives beside the guards, as a reviewed list in a test.
- A counter shared across modules belongs to the kernel only (`sms_code`); a module's counter name starts with the module's id (`shop.`), since counter names last.
- `see_other` accepts only an address inside the same site.
- "The owner sees who was refused" left P1 (it stores personal data: two-release rule, retention).
- P3 (a code by SMS from a module) is not designed or built; booking's code step is replaced by the site's visitor sign-in (the founder, 28 December 07:00), which provision-fixes builds on top of P1. Leave the visitor's place in the call free for it (`docs/who-may-call.md`).

## Order

Shop first: its pages are already the module's (`PublicPage`), and about 110 server lines carry its name. If shop shows the shape is wrong, stop there and say so. Then booking, except `hold` (about 240 lines), which stays in the server until the sign-in replaces its code.

## Two traps

1. A counter must be shared by name, not per module. Booking's per-phone code count is the very counter sign-in uses (`end_users.codes_by_phone`); separate counters per module would give a phone five codes an hour from each.
2. A build without a module still answers its addresses and blocks. Any word or notice the server shows there needs an owner that is always built (`tests/booking_absent.rs`, `tests/every_word_asked.rs` on `refactor/booking-own-words`). P2's "closed" notice cannot live only in the module.
