# The Persian number, day and size words stand in karb-words

For G. The first piece of the Members and plans row.

`server/plans.rs` and `server/end_users.rs` had their own copies of the words.
Both now use `karb_words::fa`: `digits`, `number`, `jalali_day`, `bytes`. A
page reads as it did. `toman` stays in `karb_core::money`; a plan's quota
lines stay with the plans pages.

Run on `d264e5c1b`, all green: `scripts/boundary-check`; `karb-words`' tests;
the server's library tests, `end_users`, `plans`, `proof_site`; clippy on
`karb-words` and `karb-server`.

Not run: the server's other tests; no page was opened in a browser.
