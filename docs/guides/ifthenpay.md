# ifthenpay (MB WAY and Multibanco, foreign lane)

The `karb-provider-ifthenpay` crate takes MB WAY and Multibanco payments in euro. It is behind the
payment port and a site has it only when its config has an `[ifthenpay]` block.

## The config block

```toml
lane = "foreign"
[ifthenpay]
mbway_key_file = "ifthenpay-mbway.key"             # one of mbway_key_file, multibanco_key_file is required
multibanco_key_file = "ifthenpay-multibanco.key"
backoffice_key_file = "ifthenpay-backoffice.key"   # for refunds
callback_key_file = "ifthenpay-callback.key"       # the shared key the provider appends to callbacks
# api_base, refund_base, timeout_secs (default 20)
```

Every key is a key-file reference (a bare name in the site's key folder, or an absolute path), read
once at start. Only a foreign-lane site accepts the block; unknown keys are refused; no error quotes a
value; a missing or empty key file stops the start and names the setting. A site has one payment
provider.

## What it cannot do yet

**A site with `[ifthenpay]` cannot take a payment yet.** The payment desk only calls the rial
`request`, which this provider answers with `Unsupported`, and nothing outside the providers and
their tests calls `request_money`. The failure is safe: the intent is closed as failed and the payer
sees "payment unavailable". Starting an MB WAY payment needs the payer's phone number and a
Multibanco payment answers with an entity and a reference to show, and the payment contract carries
neither; that is a proposal for the core, not done here.

The endpoint paths and field names in the crate are assumed until a test account or the provider's
own collection settles them (see the facts spec).

## Rollback

An older program refuses an unknown block. To roll back, remove `[ifthenpay]` from the site's config
first, then roll back.
