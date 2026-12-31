# The shop's three forms: what each does today

Read from the code of `76ae08776`, before anything moves. Train E.

## The way in, the same for all three

A module page with `intake` takes a `POST` at its own address and at
`/{lang}<address>` (`server/module_pages.rs`, `server/action.rs`):

1. Same origin is asked; the body is a form, at most `forms::BODY_LIMIT`.
2. A second language that is not ready: not found (or 301 once retired).
3. No intake, or a record no enabled module takes in: the "closed" notice
   (404, `intake.closed`). A module that is off: the site's not-found page.
4. The hidden field `website` filled: 303 to `<address>?sent=1`, nothing done.
5. Only the record's intake fields are read, each trimmed, the first value of
   a repeated name. Anything else posted is dropped.
6. The limits (below). Over one: nothing runs, what was typed is shown again.
7. `<type>.intake` runs as an anonymous visitor, in the page's language.

| Outcome of the command | Answer |
|---|---|
| stored | 303 to the record's own address (order) or `<address>?sent=1` |
| `again` on `/data/token` (the same thing twice) | the same 303 as stored |
| field errors | the page again with the errors and what was typed |
| field errors that name no field | 500 |
| forbidden, not found, module off or unknown | the "closed" notice |
| no write lock in time | the page again, 503, `Retry-After: 5` |
| anything else | 500 |

A page at a visitor's own address (`analytics::is_private`: the checkout and
an order's page) does not draw a refusal in the `POST`: it answers 303 to
`<address>?again=<id>` (`server/flash.rs`), and that `GET` draws it with the
same status. The product page draws it in the `POST`.

## The limits (`forms::BuyerLimits`), per 10 minutes

| Name | Number | Key | Counts |
|---|---|---|---|
| sends | 60 | caller | every send past the honeypot, never given back |
| subjects | 5 | caller and subject | only what was stored |
| purchases | 20 | caller | only what was stored; order and request |

Taken in this order: `sends`; then `subjects` and `purchases`, both or
neither. `subjects` and `purchases` are given back when the command failed,
the `again` of a repeated send included. The subject is kept hashed. Refused:
429, `Retry-After: 600`, the page with `errors.limit`.

## Order (`shop_order`), page `/checkout/{key}/{items}`

- Posted: `items`, `delivery`, `quoted`, `payment_method` (sent empty when
  missing), `name`, `mobile`, `province`, `city`, `address`, `postal_code`,
  `note`, `agree`, `key`, and the honeypot.
- The server writes `token` over whatever was posted: a MAC of all that was
  sent, under a secret made at each start. Success: `/orders/{token}?placed=1`.
- Subject of the limit: `items`. A purchase.
- Refusals by the record: length limits; `required`, `phone`, `postal_code`,
  `province`, `consent`; `key`; `key: sent` (same key, other content);
  `payment_method`; `delivery`; `items` (`unknown`, `stock`, `price`,
  `quantity`); `quoted: price` (a price changed since the form was shown).
- Stored: the order with the catalogue's names and prices, the next number,
  the consent's words and time; the owner is told the number and the total.

## Request (`shop_request`), page `/products/{slug}`

- Posted: `name`, `phone`, `message`, `product`, and the honeypot; `page` is
  set by the server (the form's address).
- Success: `?sent=1`.
- Subject: `product`. A purchase.
- Stored: the request; the owner is told the name and the product's name
  (not for the demo actor).

## Payment note (`shop_payment_claim`), page `/orders/{token}`

- Posted: `digits` and the honeypot; `page` is set by the server and names
  the order, and is emptied once read.
- Success: `?sent=1`.
- Subject: `page`. **Not** a purchase.
- Refusals: `digits` (`maxLength`, `digits`, `order`, `closed`, `many`); the
  same digits twice by a visitor answers as stored.
- Stored: the claim; an unpaid order becomes `claimed`; the owner is told the
  order's number only.

## What has moved: the counting

The shop declares `sends`, `subjects` and `purchases` (`m.limit`), the server
takes them from the page's own limits (`server/action.rs`, `admit`), and
`forms::BuyerLimits` is gone. The order of steps is unchanged: only the
intake's fields are read, the key is made, the form's own part is filled in,
the limits are asked, the intake runs. The keys are now hashed by the kernel
with a secret made at each start, and are dropped by its keeping every minute.

The order's own part (`token`, `payment_method`, where to go after) is said by
the shop's page (`Address::fill`, `Address::then`); `page` is the server's and
is filled for every record that has one. The request and the payment note
needed no `fill`.

Still in `server/action.rs`: `BUYER`, three shop record names with the field
each limit is about and whether the send is a new order or request (7 lines).
No `Address` method can say that yet. It needs one more, for example
`asks(&self, sent, caller) -> Vec<(&'static str, String)>` with the kernel
taking them, and `sends` taken before the fields are read, as today: a new
public name, so the reader's answer first.

## Before and after

Run on `76ae08776` and on `175ca0c2d` with one temporary test (not committed):
201 sends over the rows above, their status, headers and page (for a redirect
with `again=`, the page it leads to), then what was stored. Equal in both, once
keys, ids and times are masked.

Not run: a busy database (503), a 500, a module that is off, the "closed"
notice, a second language that is ready.

