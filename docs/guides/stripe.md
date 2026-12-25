# Stripe Checkout (foreign lane, optional per site)

The `karb-provider-stripe` crate takes a payment on Stripe's hosted page. The payer
pays on Stripe's site, so no card data reaches the site. It is a provider behind the
payment port: a site has it only when its configuration lists it.

## Who may use it

Opening a Stripe account is the business's own eligibility check with Stripe. The
account must be the client's own, opened with true details about who runs the business.
Nothing here helps with, or advises, hiding that. If Stripe refuses a business, that
site uses another provider.

## Keys

- Test keys only in the repository, in CI and in chat: `sk_test_` or `rk_test_`. A key
  is read from its own key file by the site's configuration, never typed into config text.
- A live key (`sk_live_`, `rk_live_`) is refused unless the site explicitly allows live mode.
- The webhook signing secret (`whsec_`) comes from the webhook endpoint made in the
  Stripe dashboard. Create that endpoint with the same API version the site pins.

## What it does

| Port call | Stripe |
|---|---|
| `request_money` (EUR, AED, USD) | creates a Checkout Session; the track id is the session id; `success_url` is the callback with `session_id={CHECKOUT_SESSION_ID}` |
| `inquire`, `verify`, `verify_money` | reads the session; only `payment_status = paid` is paid |
| `refund` | refunds the session's payment intent (full or partial), with an idempotency key |
| `parse_event` | checks `Stripe-Signature` (300 s tolerance), then maps `checkout.session.completed` (when paid), `async_payment_succeeded`, `async_payment_failed`, `expired`, and the refund events |

Rial (`request`) is `Unsupported`. A test-mode site refuses live-mode events and the reverse.

## Not done

- Config block and registration: the `[[payments]]` entry for this provider and its
  key files are a core change (issue 1364), held with the other config wiring.
- Refund events carry the payment intent, not the session id. Every refund we start is
  marked with the session id (`metadata[karb_track]`), and `refund.created` /
  `refund.updated` read it back: succeeded is `Refunded`, pending is `Ignored`, failed or
  cancelled is an error. A refund that was not started here (made in the Stripe
  dashboard) has no marker and is an error too: it is never dropped silently, because
  a missed refund is a money error. `charge.refunded` repeats the same fact and is `Ignored`.
- Multibanco and MB WAY through Stripe: `checkout.session.completed` means a voucher was
  issued, not paid; the adapter waits for `async_payment_succeeded`. The order of events
  is unconfirmed until a test account is read.
- The pinned API version is the caller's; confirm it against a test account.
