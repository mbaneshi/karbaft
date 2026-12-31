# The wallet's three reads are kernel screen reads

31 December 2026, `claude/wallet-reads-4`, on `dev` as `be1fb55e7`. For 5, F2 and contract-crate. F's yes of 10:41: a kernel read may have
a screen.

| Read | Right | Gives |
|---|---|---|
| `kernel.wallet` | `wallet:read` | value: mode, balance, held, available, where the prices come from, the AI prices; rows: open holds, totals, AI models, prices without features |
| `kernel.wallet_ledger` | `wallet:read` | rows `entries`, newest first, narrowed by `before` and `limit` (1 to 200); value `page.next` |
| `kernel.wallet_features` | `entitlement:purchase` | the price of each feature this build sells |

A kernel read is for a module or for a screen, never both; a module that asks a screen read stops the start. Another one
(`kernel.members`): declare it in `KernelReads::screens`, give each part a type with words, answer it in `answer`.

## The two removed routes (`GET /v1/wallet`, `/v1/wallet/ledger`)

- **API keys and the control room:** neither could read them. `/v1` takes a session cookie only (bearer tokens are the bot's and MCP's own
  routes), and neither the agent, the hub nor the fleet module calls them. No release note for keys. Something that signs in with a
  password and reads them from outside this repository would now get 404: not knowable from the code.
- **A dashboard tab opened before the upgrade:** its wallet, usage and home money blocks show the general error sentence (try again), not
  "load the page again". Trying again does not help; loading the page does. Read from the code, not tried in a browser.

## Checked

Server, core and dashboard tests, clippy, the leads-only check. Browser tests of the pages that call these: same screenshot mismatches as
on the base; the CI image was not used.
