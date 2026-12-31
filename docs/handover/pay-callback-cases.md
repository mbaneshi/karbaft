# The payment callback: five cases, on today's code

Tests only, `crates/server/tests/pay_callback.rs`; made-up data, the fake
gateway. Each holds the address the payer is sent to, the wallet's balance, the
intent's state and its events, so they stay true if the handler moves.

| Case | Sent to | Wallet | Intent |
|---|---|---|---|
| paid | `?topup=ok` | credited once | `verified` |
| not paid, whatever the address claims | `?topup=failed` | nothing | `failed` |
| twice, and both at once | `?topup=ok` (at once: or `pending`) | credited once | gateway not asked again |
| unknown or missing track id | `?topup=unknown` | nothing | untouched, gateway not asked |
| gateway silent | `?topup=pending` | nothing | stays open; the same address settles it later |

Seen to fail: with "unreachable" answered as "not paid" in the core, the last
one fails. Ran: these five, clippy. Not covered: the purchase callback (plans),
which `tests/plans.rs` has; the real gateway.
