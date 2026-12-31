# `CUSTOMER` at +253 lines: what could go (read in the code, nothing changed)

Line figures are estimates by reading `95a4d6ae5`.

1. **The lock.** The kernel cannot set the field itself: a command's context carries no signed-in customer. But staff write a module's record only through the generated `<type>.create` and `<type>.update` (the document and changeset writers are for pages and pieces), so the check can stand in those two: `own`, `create_as`, `update_as` and the `module_db` change go. About 25 lines instead of 60.
2. **Already there.** Nothing of `GOES_WITH` is on `train/b2`. Retention has `EntityStore::remove` (own event without values, side rows, hook): split so it runs on the caller's transaction, `erase_in` can use it instead of `delete_in` (F named `delete_in`, so F's word), and the daily pass can be one more id query in retention's purge loop. The pass shrinks from about 40 lines to about 20.
3. **The 63 on Members and plans:** the daily pass 28, a context helper 10, the record types passed into erase, export and sweep with the report's two counts 20, the dormant-account check 5. A module's hook cannot do it: nothing calls a module when an account goes (`m.on` misses one switched off). The pass can move to `retention.rs`, which is in no leaving row: about 35 of the 63 leave it.
