# The shop's direct writes: what is left, and what each would need

Read on `train/b2` `f34ba46ea`; nothing here is changed. Done in this branch:
`shop_claim_noted` (a declared side table). `RecordHook` today reads records and
the site and tells the owner; it writes nothing.

| Statement (`order.rs`) | Called | Event | Form it would need |
|---|---|---|---|
| `save`, the order (436) | from `Order::on_created`, the connection, no `Tx` | silent: the create's `created` event is logged before it | a create hook that hands the finished record back, and the kernel writes it (number, prices, total, consent are computed there) |
| `save`, the claim (437) | from `PaymentClaim::on_created` | the same | the same |
| order counter (647) | `Order::on_created` | silent | stays by name |
| claims of a deleted order (695) | `Order::on_deleted`, after the order's event, also on erase and the purge | silent: the claims log nothing of their own | the record declares that its claims go with it, erased as the order is |
| claim moves the order to `claimed` (969) | `PaymentClaim::on_created` | silent by design: the claim's event covers it, the version is left alone, `note_claim` writes the order's line later | a hook's write of one field of the module's own other record, with no event and no new version |
| `moving` (411) | from the claim's hook, and with a `Tx` (`conn()`) by three commands | silent: a permit the database's trigger reads | a side table (`shop_order_move`): `add_row` serves the three commands today; the hook needs `add_row` on `RecordHook` |
| `moved` (419) | the same four places | silent | `drop_rows`, the same |

So: the three commands could use the side table now, but `moving` and `moved`
are shared with the claim's hook, so they would be written twice until
`RecordHook` can. The claim's move (969) and the two `save`s are the hard ones:
each is a write without an event inside a record hook.
