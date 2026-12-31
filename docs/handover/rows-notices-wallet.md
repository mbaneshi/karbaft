# Notices and inbox, and the wallet's shop front

By `provision-fixes`, 31 December, on `train/1` `756475cee`. Read whole, nothing
moved, nothing run but the map's own list (`LEAVES_ROW=... cargo test -p
karb-core --test leaves_map`). Door numbers are those of
`kernel-closing-list-2.md`. Names are proposals.

## In short

- **Notices and inbox (678 lines, 12 doors):** about 80 lines can leave. About
  475 are the kernel itself and are asked to be named as staying.
- **Wallet's shop front (256, 21 doors):** it is money, so it goes alone. Its
  dashboard half needs two named reads; its payment half needs a door that does
  not exist.

## Notices and inbox

| File, lines | What it does | Goes with | Missing |
|---|---|---|---|
| `server/api/outbox.rs`, 48 | the owner's list of messages that did not go out | `Who::Person` with `outbox:retry`, `req.read()`, `sdk::outbox::not_gone_out` (all there) | `?limit=`: the query reaches an address from step 6 (`files-step-takes`) |
| `server/api/inbox.rs`, 35 | what waits for this person | `Who::Person`, people only (12) | a way to ask for the whole inbox: a named read of the kernel's (11), `kernel.inbox` |
| `server/sms_alarm.rs`, 120 | watches the phone gateway, tells the owner | `sdk::notify` | the provider's health, which only the server holds |
| `core/inbox.rs`, 171 | gathers every module's waiting items; `inbox.notice` | stays | - |
| `core/notify.rs`, 304 | `owner`, `owner_via` (every module's, in `sdk`), the `notify` settings, linking the owner's Bale chat | stays | - |

**The decision asked (F):** `core/inbox.rs` collects what modules declare, as the
kernel does for jobs; `notify::owner` is what `sdk` offers. Neither can be a
program that uses the sdk. Name both "Stays: kernel". The one part of them that
could leave is the Bale linking (about 150 lines); it would need a program's
background loop and the messenger's incoming messages, two doors for one caller.
Advice: leave it.

`sms_alarm.rs`: it reads a provider's state, and the server is what builds the
providers. Advice: "Stays: server", until a second provider wants the same.

So after both decisions the row is 83 lines, and they go when (11) has
`kernel.inbox` and step 6 has the query.

Its doors that then remain to close: `CurrentUser`, `AppState`, `Problem`,
`Decision` (the address and its right take their place). `Capabilities`,
`Commands`, `begin_write_in`, `eventlog`, `SettingsStore`, `SiteSettings`,
`search_key` are the two kernel files' own and leave the count with them.

**Others call in:** `brief`, `status`, `colleagues`, `onboarding` read
`NotifySettings`; `brief` also uses `Inbox` and `INBOX_LIMIT`. All stay good if
the kernel files stay.

## Wallet's shop front (money: alone, never in a train with others)

| Part | What it does | Goes with | Missing |
|---|---|---|---|
| `server/api/wallet.rs`, `status` and `ledger` | balance, holds, prices, ledger | `Who::Person` with `wallet:read` | named reads of the kernel's wallet (11); the config's price section (3); the list of modules this build has; `req.may` for "may spend" (12) |
| same, `may_spend` | asked by `api/daftar.rs` | `req.may` (12) | - |
| `server/pay.rs`, `topup` | opens a top-up | POST with a body, `req.run("wallet.topup_request")` | nothing once POST is in |
| same, `callback` | the gateway sends the payer back; verifies and credits | `Who::Anyone`, a GET that writes | **settling a payment**: `db.payments().settle(track)` and `.lookup(track)` (14); the receipt's address of a purchase, which is `plans`' (program calling program, decision D) |
| same, `CoreWallet`, `payments`, `register` | plugs the wallet into payments; registers four kernel commands | stays | - |

`CoreWallet`, `payments` and `register` are the kernel's wiring, done by the
server because the server builds the providers. Advice: they stay in the server
("Stays: server"), about 45 lines; `CoreWallet` itself could as well go into
`core` beside `wallet`.

**The callback is the risk.** It takes no right and moves money; what protects it
is that nothing in the request is trusted and the gateway is asked. A door for it
must keep exactly that: `settle` takes a track id and nothing else. Before a
move: a test of the same redirects for paid, unpaid, repeated, unknown and
gateway-down, written on the old code.

## Order proposed

1. F's word on the two "stays" above (the row falls from 678 to 83 by naming).
2. `kernel.inbox` in (11); then `api/inbox.rs` and `api/outbox.rs` move.
3. Wallet's dashboard half, after (3), (11), (12).
4. The callback, last and alone, after (14) and `plans`' own move is settled.

## Not sure of

Line counts inside `pay.rs` are by eye. Whether a named read may see prices that
come from the config file and not from a table, I have not asked anyone.

## The dashboard half, as named reads

Kernel-owned reads (the closed list's one file), each part typed with
`NamedRead.of::<T>()`, asked through the screen's door. They replace
`GET /v1/wallet` and `/v1/wallet/ledger`.

| Read | Part | Value or rows | Fields | Right |
|---|---|---|---|---|
| `wallet.summary` | `balance` | value | `mode`, `balance_rial`, `held_rial`, `available_rial` | `wallet:read` |
| | `holds` | rows (100 at most) | `id`, `at`, `amount_rial`, `capability`, `expires_at` | |
| | `totals` | rows | `capability`, `spent_rial`, `quantity`, `uses` | |
| `wallet.ledger` | `entries` | rows | `id`, `at`, `kind`, `amount_rial`, `capability`, `provider`, `unit`, `quantity`, `ref`, `hold_id`, `actor`, `note` | `wallet:read` |
| `wallet.prices` | `rules` | value | `ai_hold_rial`, `min_charge_rial`, `ai_markup_percent`, `source` | `wallet:read` |
| | `models` | rows | `model`, `prompt_per_1k_rial`, `completion_per_1k_rial` | |
| | `units` | rows, without `feature:` | `capability`, `unit`, `rial_per_unit` | |
| `wallet.features` | `units` | rows, `feature:` of this build's modules | the same three | `entitlement:purchase` |

`wallet.features` is apart because a named read has one right and is not told
who asks: who may spend gets the second read, the others are refused it. That
takes `may_spend` out of the answer; `api/daftar.rs` still asks it (`req.may`).

**Missing, four things:**
1. **Pages of rows.** The ledger takes `before` and `limit`; a named read has
   neither yet ("page" comes with the screen's step).
2. **The config's prices.** A read's `load` sees the database; the price list may
   come from the config file. The kernel's read has to be given it at start.
3. **Which modules this build has**, inside a kernel read, for `wallet.features`.
4. **`actor` and `note`** in the ledger are a person's: whether they need the
   second line in `debt_guard` is for whoever reads the read.

The same answers before and after, field for field, is the test to write first.
The payment callback waits for F.
