# From an old shape to a new one: a design for F (2026-12-28). Nothing built.

## What v0.18.36 does with a new key (probed: throwaway test on `shop_product`, rows set by SQL, invented data)
| stored row | read | saved again unchanged |
|---|---|---|
| `price_rial` and a new `price` | price shown right | saved; **`price` silently dropped** |
| `price` only | **no price shown** | refused: `price_rial` required |
| `price_rial` and `_shape: 2` | right | saved; `_shape` dropped |

`Product` takes unknown keys and saves through its struct. A record type that refuses unknown keys would refuse
instead (which types do: not checked).

## The answer: no number on the row
- In `data`, v0.18.36 drops it on save. As a column, v0.18.36 would rewrite `data` and leave the number, which then
  lies. And it is itself a new stored key that needs its own reading release.
- `Entity::VERSION` stays where it is, in the definition. **The mark is the new key's presence.**
- This holds only if **a new meaning takes a new key name.** The same key with a new unit cannot be told apart.

## The way, for the trial: `price_rial: 1000` → `price: {amount: 1000, currency: "IRR"}`
| release | reads | writes | way back |
|---|---|---|---|
| R | both; **keeps `price` through a save**; if they differ, `price_rial` wins and `price` follows it | `price_rial` only | to v0.18.36: nothing new stored |
| R+1 | both | both, always equal; converts old rows | to R: reads all, keeps all |
| R+2, when no site can go back below R+1 | `price` | `price` | to R+1: needs `price_rial` optional from R+1 on |

- **The old key is the truth** while a release that writes only it can still be gone back to. So a change made after
  going back is kept (FD-72 rule 2), and the next upgrade carries it into `price`.
- **v0.18.36 cannot be R**: it does not keep the key. Going from R+1 past R to it loses `price`, which is derived,
  so nothing the owner typed is lost, and converting again restores it.
- **One place (d):** `shop/src/product.rs` holds the two fields and one pure `carry(data) -> data`. `on_save` and the
  one-time conversion both call it. No server or kernel code. (A kernel hook can come with the second record that
  needs it; adding one now is a lasting contract.)
- **Conversion:** a shop command run once as a job: `Db::list` pages all products (by creation, so saving does not
  move the pages), `Tx::update` saves each that `carry` would change. It ends by counting rows still old and reports
  the ids it could not save (a row that today's validation refuses; a version conflict is retried).
- **Ledger (b):** untouched. Each converted row adds one ordinary `shop_product.updated` event, which also moves
  `updated_at`.
- A currency that is not rial has no `price_rial`: no older release can read it. That is the euro feature, on hold.

## Do raw queries make it impossible today?
**No, for R and R+1**: the conversion needs only `Db::list` and `Tx::update`, and the old key stays where the SQL
looks. **They bite at R+2**: 4 statements in `shop/src/catalogue.rs` read `$.price_rial` by name, and nothing fails
at build time when the key goes; they show a missing price instead.

## The trial's tests (after F has read this; 1 January 18:00)
| planted mistake | the test that turns red |
|---|---|
| a row skipped | every product has `price` equal to `price_rial`, rows counted, not trusted from the job's report |
| a row converted twice | the job run twice: same bytes, same row versions, no new event |
| a carry that is not repeatable (e.g. ×10) | `carry(carry(x)) == carry(x)` |
| an old program meets the new shape | v0.18.36's real binary on the converted folder: price shown, product saved, then R+1 again: equal |
| R that does not keep the key | save through R: `price` still there |

Questions for F: is "old key wins until R+2" the contract? Is a module-only conversion enough until a second record?
