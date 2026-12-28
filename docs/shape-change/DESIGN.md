# Change of shape: from an old stored shape to a new one. One page for F (2026-12-28). Nothing built.

**Why it is a kernel matter (the entry rule):** an upgraded site that is sent back must lose nothing (FD-72), and
**the guarantee lost outside the kernel is that every save path keeps what a newer release stored.** The trial
starts inside one module; the kernel's part is frozen only after it.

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
- **One place (d):** `shop/src/product.rs` holds the two fields and one pure `carry`, run by the struct's own
  deserialisation (`serde(from)`): every create and update already goes through it, so no hook is needed (**not yet
  tried**; the store has no hook before a write, so this page's earlier "`on_save`" was wrong). Raw writes to an
  entity table skip it (7 today, two in `shop/order.rs`).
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

## People (nothing is stored anew before this is agreed)
Today a person is kept in four places (enquiry, contact, booking, order). Joining them is a change of shape across
records, and three more rules apply. **Reasoned from the store's code, not run.**
1. A link from an old record to a person is a new key on it: an older program drops it on save. So the link is
   **derived** (from the phone number, again after every upgrade), never the only copy of anything.
2. What a person decides by hand (these two are one; these two are not) goes in **a new record**, never a key on an
   old one: an older program leaves what it does not know.
3. An older program that erases or expires a customer does not know the new record, so **personal data would stay
   after an erasure**. Therefore: the reading release R already erases the new record with its sources, and nothing
   writes one while a site can go back below R.

## The trial's tests (after F has read this; 1 January 18:00)
| planted mistake | the test that turns red |
|---|---|
| a row skipped | every product has `price` equal to `price_rial`, rows counted, not trusted from the job's report |
| a row converted twice | the job run twice: same bytes, same row versions, no new event |
| a carry that is not repeatable (e.g. ×10) | `carry(carry(x)) == carry(x)` |
| an old program meets the new shape | v0.18.36's real binary on the converted folder: price shown, product saved, then R+1 again: equal |
| R that does not keep the key | save through R: `price` still there |

Questions for F: is "old key wins until R+2" the contract? Are the three rules for people enough to let the person
record be designed?
