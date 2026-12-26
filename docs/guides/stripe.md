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

## The config block

```toml
lane = "foreign"
[stripe]
secret_key_file = "stripe-secret.key"   # a key-file reference, never the key itself
webhook_secret_file = "stripe-webhook.key"   # optional: without it, events answer Unsupported
api_version = "..."                      # required: the version the webhook endpoint was made with
allow_live = false                       # a live key is refused unless this is true
# api_base, timeout_secs (default 20)
```

Only a foreign-lane site accepts the block; unknown keys are refused; no error quotes a value; a
missing or empty key file stops the start and names the setting. A site has one payment provider:
`[zibal]`, `[zarinpal]`, `[ifthenpay]` and `[stripe]` together may not be set more than once.

**A site with `[stripe]` cannot take a payment yet.** The payment desk (`crates/core/src/payment.rs`,
`start`) only calls the rial `request`, which this provider answers with `Unsupported`, and nothing
outside the providers and their tests calls `request_money`. The failure is safe: the intent is
closed as failed and the payer sees "payment unavailable". The block and the provider are ready for
the step that teaches the desk to start a payment in a site's own currency.

**For that desk step.** `inquire` and `verify` return the amount in the field named `amount_rial`,
and for this provider it holds the smallest unit of the payment's own currency (cents). Harmless
today, because no such payment can start; before the first euro payment the desk must use
`verify_money`, which carries the currency.

**Rollback.** An older program refuses an unknown block. To roll back, remove `[stripe]` from the
site's config first, then roll back.

## Not done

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
