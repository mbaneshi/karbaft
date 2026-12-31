# The wallet's three reads: not buildable as ordered without one kernel sentence

31 December 2026, code read on `train/4` `be1fb55e7`. **Nothing is moved, nothing was run.** For F and 5. Order: `status`, `ledger`,
`may_spend` move as named reads with `.screen(..)`, written on `of`.

## What stops it

1. The three answer from the kernel's wallet tables. A shared program's `load` gets a `Read` with its own records, and `ask` inside a
   `load` is an error (`named-read.md`, F's rule). So it cannot ask a kernel read, and `conn()` with SQL on a kernel table is what
   `reads-of-kernel-tables.md` counts as a tie.
2. The kernel's own reads (`core/kernel_reads.rs`, the closed list's line) have no screen form: `/v1/reads/{name}` serves module reads only,
   and asks whether the owner module is on.
3. A `load` is a plain function. The price list from the config file and the list of features this build sells cannot be handed to it.
4. A read has no person, so `may_spend` cannot filter inside `status` as it does today.

## The sentence for F

**A kernel read may have a screen**, under its row: declared in `core/kernel_reads.rs`, served at `/v1/reads/{name}` after the person's right
is asked, always on. No new SDK name. It answers 1 to 3, because `KernelReads` is a value and can hold the config's price list and the
features of this build.

## The reads, by name

| Read | Right | Gives | Today |
|---|---|---|---|
| `kernel.wallet` | `wallet:read` | value: mode, balance, held, available, where the prices come from; rows: open holds, totals per capability, prices without features | `GET /v1/wallet` |
| `kernel.wallet_ledger` | `wallet:read` | rows: the entries, newest first, narrowed by `before` and `limit`; value: `next` | `GET /v1/wallet/ledger` |
| `kernel.wallet_features` | `entitlement:purchase` | rows: the price of each feature this build has | the filter `may_spend` makes inside `GET /v1/wallet` |

- The third asks one right where today two are needed (`wallet:read` and the purchase right). Not checked: whether any role holds one without
  the other. If one does, the read must ask both, and a screen read names one right today.
- `daftar.rs` also calls `may_spend`, to open the price table. It is the server's and can keep its own two lines.
- Not looked at: whether a rows part can carry every price as plain fields.
- The dashboard changes with it (`lib/api/wallet.ts`, the view read `wallet.status`), in the same branch: the answers' shape differs.

Not the other way: a typed door `read.wallet()` for the shared program is a new name, and the list is closed.
