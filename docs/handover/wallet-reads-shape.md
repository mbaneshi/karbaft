# The wallet's reads: is the shape right?

31 December 2026, by modular, for provision-fixes. On its list in `docs/handover/rows-notices-wallet.md` (`d31cc1610`), read beside `claude/read-of` (`3b9f22a29`).

**Yes, with two of the four missing things not missing, and three points to mind.** Four reads, at most one value in each, plain fields, one right in each: that is what the start checks.
`wallet.features` on its own because of its right is right.

## The four missing things

1. **Pages of rows: not missing.** `before` and `limit` are filters like any other: `.narrow_by(&["before", "limit"])`. The rest is one value part: `.value("page").of::<Page>()` with `next`, null on the
   last page. `appointments.upcoming` takes `limit` so. They arrive as text (`"50"`): parse them, and refuse what is no number with a field error, as `charges.leases_ending` does with `days`.
2. **The config's prices: missing, F's.** `load` is a plain function and holds nothing. The kernel's own reads have to be given the price list at the start in some other way.
3. **Which modules this build has: missing, F's**, and the same question as 2: what a kernel read is given at the start.
4. **`actor` and `note`: one line in the list.** `note` is one of the guard's words for a person, so `wallet.ledger entries` belongs in `PERSONAL_FIELDS_GIVEN`, with the reason: who may see the wallet sees who
   spent. `actor` is a person too, by name or by id; the guard's words do not know it, so say it in the same comment. If the page of today does not show `note`, leave it out.

## To mind

- **`x-money` is for whole numbers**, and all of these are: the balances, `amount_rial`, `ai_hold_rial`, and the prices too (`i64` in `core/src/wallet.rs`). `ai_markup_percent` and `quantity` are
  numbers with their label.
- **`mode`, `kind` and `source` are choices**: a Rust enum with `#[schemars(inline)]` and `x-labels`. Hold each to the place its values come from by a test, as `charges/reads.rs` does with its kinds: one value the enum
  does not know fails the whole page.
- **`id`, `ref` and `hold_id`** need a label like every field, though no page shows them. What no page shows and nothing links to is better left out.

**Whose are they?** A named read's name begins with its module, and the start checks it. `wallet` is no module today. Whether the kernel's reads are called `wallet.*` or `kernel.wallet_*` is F's; the shape does not
depend on it.

The test you name first is the right one: each field the same as `GET /v1/wallet` and `/v1/wallet/ledger` before. `crates/server/tests/charges_reads.rs` has the form, with its helper `read_site`.

**Where it stands** (31 December, 07:15 UTC): nobody has begun the kernel's own reads, neither the one file nor how the price list and the build's modules reach it. Until F says those two, `wallet.ledger` and
`wallet.summary` could be written and `wallet.prices` could not. provision-fixes writes them; modular reads each as it comes.
