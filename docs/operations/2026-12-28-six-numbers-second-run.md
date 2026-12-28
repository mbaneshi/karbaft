# Second run: the six numbers of a module that stands alone (#1419, `2f1b62e77`)

Session 13, 28 December, 10:03 Tehran. I wrote none of it. Cloud container, one run each.
Run twice: `2f1b62e77` (tree `8c9943e5b`) alone, and joined with dev `89dff2d8e` (v0.18.39), no conflict, tree `790a4e4f4`.

**Green, and the numbers are right today. It can go in. One gap: the check on foreign reads sees only one way of writing them. I do not hold it for a reason to wait.**

| Ran | Result |
|---|---|
| `debt_guard` and `table_writers`, rustc alone, both trees | 17 and 4 passed, 0 failed |
| the same through `cargo test -p karb-core`, joined tree | 17 and 4 passed, 0 failed |
| `scripts/boundary-check`, `scripts/boundary-rises`, both trees | exit 0 |
| `cargo clippy` for the two test files with `-D warnings`, `rustfmt --check`, joined tree | clean |
| `scripts/module-numbers`, both trees | same table: 151, 0, at least 0, 11, 387, 15 of 20. Changes that stayed in their crate: 35 of 217, joined 37 of 219 |

## Which planted fault turned which check red (joined tree)

| Planted in | Result |
|---|---|
| shop: `SELECT 1 FROM crm_offer` | `reads_of_another_modules_table_may_only_fall` red: 1, 0 listed |
| shop: `UPDATE crm_offer` | `a_table_has_one_writer_unless_it_is_listed` red, names both modules; the table shows 1 |
| shop depends on faq | `crates_tied_to_a_module_may_only_fall` red, `architecture` too |
| seo no longer optional | `modules_that_cannot_be_left_out_may_only_fall` red: 6, 5 listed |
| the listed number raised to 1 without a cause | red: "It fell: lower the number" |
| one of the six counts no longer printed | `scripts/module-numbers` stops, exit 1 |
| the same read with the table on the next line; after a comma; in lower case; after two spaces | **green, all four** |
| shop depends on faq, written as `[dependencies.karb-module-faq]` | **green everywhere**, `architecture` too (older than this branch) |

## Is the zero true today?

Yes, as far as the source shows. I searched the modules' source a different way: every mention of any of the 49 module tables, in any writing. 402 mentions, none in another module. All 49 names start with their module's id. A name put together at run time stays unseen, as the file itself says.

## The small repair, when somebody is in the file

Look for the names of other modules' tables in the SQL itself, instead of for `FROM ` and `JOIN `; that covers all four forms. Until then the note on `READS_OF_ANOTHER_MODULE` should say that it sees upper case on one line only. Same for a dependency written as a table of its own. Owner: `modular`.

## Not covered

- Not run by me: that the server compiles without each of 14 modules (the pull request says so for `9ca369a1`).
- Green, not proven here: the older counts 151 and 387; no fault planted by me.
